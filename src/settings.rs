//! R4 settings + requests + schedules. Recorded from v1
//! `b482d8f` (rust-anything judge): reference snaps in
//! `parity/r4/reference-b482d8f/` (docs/refs-r4-b482d8f.md),
//! geometry/tokens/copy from `apps/gpuix/src/settings/*`,
//! `requests/*`, `schedules/*`:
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
//! - Switch: 32x20 track radius 10, on `#0169cc`/lime `#d8f795`,
//!   off `#d4d4d4`/`#4a4a4a`, white 16 thumb travelling 12
//!   (kit/Switch.tsx, kit/controls.ts).
//! - Requests: only the front pending approval paints, over
//!   the composer, with queue slivers + `1 of N` badge when
//!   more wait (transcript/Requests.tsx): header glyph tile
//!   24 r7 + title + badge + folder chip, content well
//!   radius 9, numbered rows min-height 32 radius 10 bled 8
//!   into the gutter (digits follow visible order, Decline
//!   last), hint line + Cancel turn. Titles/rows from
//!   requests/model.ts ("Run this command?", "Run once",
//!   "Decline and tell …").
//! - Schedules is a rail page: list in the sidebar's place
//!   (44 rows, project dot, timing line, Suggested templates)
//!   + choose-a-schedule empty page with starter templates.
//!
//! Daemon wiring (src/daemon.rs): `settings.get` document
//! applied on connect; control changes record the patch and
//! queue a whole-document `settings.update` (v1 store.ts
//! shape, with `base`); `schedules.list` rows replace the
//! seed, enable toggles send `schedules.set_enabled`;
//! `threads.get` pending approvals become the request queue
//! and answers send `approvals.respond`. Without a daemon
//! document (seeded snaps) patches/answers record locally
//! in `patches`/`answered` and nothing is claimed sent.

use rune::{Color, El, Icon, LiveRegion, ScrollSpec, TextEdit, col, el, icon, row, text_input};

use crate::{
    AGENT_KINDS, AGENTS, ALERT, ARROW_UP, BELL, CALENDAR, CHECK, CHEV_D, CHEV_R, FOLDER, GEAR,
    LOCK, Mode, PERMISSION_MODES, PERMISSION_WIRE, PLUS, SEARCH, SHIELD, State, Tokens, font,
    glyph, hue, label,
};

static SUN: Icon = glyph(
    "sun",
    r#"<circle cx="12" cy="12" r="4.5" fill="none" stroke="currentColor" stroke-width="2.1"/><path d="M12 2.5v2.5M12 19v2.5M2.5 12H5M19 12h2.5M5 5l1.8 1.8M17.2 17.2 19 19M19 5l-1.8 1.8M6.8 17.2 5 19" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#,
);
static UPLOAD: Icon = glyph(
    "upload-01",
    r#"<path d="M12 15V4m0 0L8 8m4-4 4 4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M4 16v3a1.5 1.5 0 0 0 1.5 1.5h13A1.5 1.5 0 0 0 20 19v-3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
);
static DOTS_S: Icon = glyph(
    "dots",
    r#"<circle cx="5" cy="12" r="1.7" fill="currentColor"/><circle cx="12" cy="12" r="1.7" fill="currentColor"/><circle cx="19" cy="12" r="1.7" fill="currentColor"/>"#,
);
static CLOCK: Icon = glyph(
    "clock",
    r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M12 7.5V12l3 2" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static CAL_LINES: Icon = glyph(
    "calendar-lines",
    r##"<rect x="3.5" y="5" width="17" height="15.5" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M3.5 10h17M8 3v4M16 3v4" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/><path d="M7 14h6M7 17.5h4" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"##,
);
static MOON: Icon = glyph(
    "moon",
    r#"<path d="M20 14.5A8.5 8.5 0 1 1 9.5 4a7 7 0 0 0 10.5 10.5Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/>"#,
);
// System theme mark (refs): monitor + phone outlines.
static DEVICES: Icon = glyph(
    "devices",
    r#"<rect x="2.5" y="4.5" width="14" height="11" rx="1.8" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M6 19.5h7M9.5 15.5v4" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/><rect x="16.5" y="9" width="5.5" height="11" rx="1.6" fill="none" stroke="currentColor" stroke-width="1.9"/>"#,
);
static USERS: Icon = glyph(
    "users",
    r##"<circle cx="9" cy="8.5" r="3.5" fill="none" stroke="currentColor" stroke-width="2.1"/><path d="M3 20c.6-3.2 3-5 6-5s5.4 1.8 6 5Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/><path d="M16 5.6a3.5 3.5 0 0 1 0 5.9M17.8 15.4c1.7.7 2.8 2.2 3.2 4.6" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"##,
);
/// Agent-providers nav mark: round bot head with antenna
/// and ears (04b022b ref), not a briefcase rectangle.
static ROBOT: Icon = glyph(
    "robot",
    r##"<path d="M12 7V4" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/><circle cx="12" cy="3" r="1.4" fill="currentColor"/><rect x="4" y="7" width="16" height="12" rx="4" fill="none" stroke="currentColor" stroke-width="2.1"/><path d="M2.5 11.5v3M21.5 11.5v3" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/><circle cx="9" cy="12.5" r="1.3" fill="currentColor"/><circle cx="15" cy="12.5" r="1.3" fill="currentColor"/><path d="M9.5 16h5" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"##,
);
/// Integrations nav mark: cable with a plug at each end
/// (04b022b ref), not a single mains plug.
static PLUG: Icon = glyph(
    "cable",
    r#"<path d="M6.5 2.5v3.5M10.5 2.5v3.5M5 6h7v3a3.5 3.5 0 0 1-7 0Z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/><path d="M8.5 12.5v1.8a3.7 3.7 0 0 0 3.7 3.7h1.3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><path d="M17.5 21.5V18M13.5 21.5V18M19 18h-7v-2.2a3.5 3.5 0 0 1 7 0Z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" transform="translate(-1.5 -1)"/>"#,
);
/// Plugins nav mark: plug body with prongs right
/// (04b022b ref); the puzzle piece stays in-pane.
static PLUG_NAV: Icon = glyph(
    "plug-nav",
    r#"<path d="M3.5 8.5A2.5 2.5 0 0 1 6 6h4a2.5 2.5 0 0 1 2.5 2.5v7A2.5 2.5 0 0 1 10 18H6a2.5 2.5 0 0 1-2.5-2.5Z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/><path d="M12.5 9.5H17M12.5 14.5H17M17 7v10" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><path d="M7.5 6V3.5M7.5 20.5V18" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
);
static PUZZLE: Icon = glyph(
    "puzzle",
    r#"<path d="M10 4.5a2.2 2.2 0 1 1 4 0h4.5v5a2.2 2.2 0 1 0 0 4v5h-5a2.2 2.2 0 1 1-4 0H5v-5a2.2 2.2 0 1 0 0-4v-5Z" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/>"#,
);
static BOOK: Icon = glyph(
    "book",
    r##"<path d="M12 6c-1.8-1.6-4.2-2.2-7.5-2.2v14c3.3 0 5.7.6 7.5 2.2 1.8-1.6 4.2-2.2 7.5-2.2v-14C16.2 3.8 13.8 4.4 12 6Z" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/><path d="M12 6v13.8" stroke="currentColor" stroke-width="2.1"/>"##,
);
/// Computer-use nav mark: monitor + phone (04b022b ref,
/// same devices shape as the System theme mark).
static MOUSE: Icon = glyph(
    "monitor-phone",
    r#"<rect x="2.5" y="4" width="14.5" height="11.5" rx="1.8" fill="none" stroke="currentColor" stroke-width="2"/><path d="M5.5 20h8M9.75 15.5V20" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><rect x="16.5" y="9.5" width="5.5" height="11" rx="1.6" fill="none" stroke="currentColor" stroke-width="2"/>"#,
);
/// General nav mark: gear outline (v1 ref); the shared
/// filled GEAR stays for in-pane rows.
static NAV_GEAR: Icon = glyph(
    "gear-outline",
    r##"<path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.38a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><circle cx="12" cy="12" r="3.2" fill="none" stroke="currentColor" stroke-width="1.9"/>"##,
);
/// Keyboard nav mark: command symbol (v1 ref).
static COMMAND: Icon = glyph(
    "command",
    r#"<path d="M9 9V5.5a2.5 2.5 0 1 0-2.5 2.5H9Zm0 0h6m-6 6H6.5A2.5 2.5 0 1 0 9 18.5V15Zm6-6h2.5A2.5 2.5 0 1 0 15 5.5V9Zm0 6v3.5a2.5 2.5 0 1 0 2.5-2.5H15Zm-6-6v6h6V9Z" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/>"#,
);
/// Tools nav mark: crossed wrench + screwdriver
/// (04b022b ref), not a lone wrench.
static WRENCH: Icon = glyph(
    "tools-crossed",
    r#"<path d="M13.5 4.5a3.6 3.6 0 0 0-4.6 4.4L3.5 14.3a2 2 0 1 0 2.8 2.8l5.4-5.4a3.6 3.6 0 0 0 4.4-4.6l-2.5 2.5-2.1-.6-.6-2.1Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><path d="m15.5 13.5 4.8 4.8a1.9 1.9 0 1 1-2.7 2.7l-4.8-4.8M18 6l2.5-2.5M16.5 4.5l3 3" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static SERVER: Icon = glyph(
    "server",
    r#"<rect x="3.5" y="4" width="17" height="7" rx="2" fill="none" stroke="currentColor" stroke-width="2.1"/><rect x="3.5" y="13" width="17" height="7" rx="2" fill="none" stroke="currentColor" stroke-width="2.1"/><circle cx="7" cy="7.5" r="1" fill="currentColor"/><circle cx="7" cy="16.5" r="1" fill="currentColor"/>"#,
);
static PHONE: Icon = glyph(
    "phone",
    r#"<rect x="7" y="2.5" width="10" height="19" rx="2.5" fill="none" stroke="currentColor" stroke-width="2.1"/><path d="M10.5 18.8h3" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#,
);
static WIFI: Icon = glyph(
    "wifi",
    r#"<path d="M2.5 9a15 15 0 0 1 19 0M5.5 12.5a10.5 10.5 0 0 1 13 0M8.6 16a6 6 0 0 1 6.8 0" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/><circle cx="12" cy="19.2" r="1.3" fill="currentColor"/>"#,
);
/// Background-activity nav mark: archive tray with a
/// plus (04b022b ref), not a download arrow.
static TRAY: Icon = glyph(
    "tray-plus",
    r#"<rect x="3" y="4.5" width="18" height="4.5" rx="1" fill="none" stroke="currentColor" stroke-width="2"/><path d="M5 9v9.5A1.5 1.5 0 0 0 6.5 20h11a1.5 1.5 0 0 0 1.5-1.5V9" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 12v5M9.5 14.5h5" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
);
/// Storage nav mark: hard-drive slab (04b022b ref),
/// not a floppy disk.
static DISK: Icon = glyph(
    "hard-drive",
    r#"<rect x="2.5" y="7" width="19" height="11" rx="2.5" fill="none" stroke="currentColor" stroke-width="2"/><path d="M2.5 14.5h19" stroke="currentColor" stroke-width="2"/><circle cx="18" cy="16.2" r="1.1" fill="currentColor"/><path d="M6 10.5h5" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
);
static INFO: Icon = glyph(
    "info",
    r#"<circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="2.1"/><path d="M12 11v5.5" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/><circle cx="12" cy="7.8" r="1.1" fill="currentColor"/>"#,
);
static TERM: Icon = glyph(
    "term",
    r#"<rect x="3" y="4.5" width="18" height="15" rx="2" fill="currentColor" fill-opacity="0.3" stroke="currentColor" stroke-width="2.1"/><path d="m7 9.5 3 2.5-3 2.5M12.5 15h4.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static PENCIL: Icon = glyph(
    "pencil",
    r#"<path d="M16.5 4.5a2.1 2.1 0 0 1 3 3L8 19l-4.2 1.2L5 16Z" fill="currentColor" fill-opacity="0.55" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/><path d="m14.5 6.5 3 3" stroke="currentColor" stroke-width="2.1"/>"#,
);
static EYE: Icon = glyph(
    "eye",
    r#"<path d="M2.5 12S6 5 12 5s9.5 7 9.5 7-3.5 7-9.5 7-9.5-7-9.5-7Z" fill="currentColor" fill-opacity="0.35" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/><circle cx="12" cy="12" r="3" fill="none" stroke="currentColor" stroke-width="2.1"/>"#,
);
/// Back-to-workspace mark: straight left arrow
/// (04b022b ref), not a curved return arrow.
static ARROW_L: Icon = glyph(
    "arrow-left",
    r#"<path d="M20 12H5M11 6l-6 6 6 6" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>"#,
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
        glyph: &NAV_GEAR,
        keywords: "defaults workspace behavior",
    },
    Tab {
        id: "appearance",
        label: "Appearance",
        // v1 8b581ff: no description line; page segmented
        // sits under the heading instead.
        desc: "",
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
        glyph: &COMMAND,
        keywords: "shortcuts keybindings hotkeys",
    },
    Tab {
        id: "memory",
        label: "Memory",
        desc: "What your Pals saved about you and your work. Edits apply to new conversations.",
        group: "Personal",
        glyph: &crate::pals_memory::BRAIN,
        keywords: "pals remember forget saved memories about you",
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
        glyph: &WRENCH,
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
        glyph: &PLUG_NAV,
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
        keywords: "phone pair qr pair a device",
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

/// Index of the Accounts tab in `TABS` (v1 order); the
/// usage sign-in action lands here (v1 `openSettingsTab
/// ('accounts')` fallback when no account sheet runs).
pub const MEMORY_TAB: usize = 4;
pub const AGENTS_TAB: usize = 5;
pub const ACCOUNTS_TAB: usize = 6;
pub const TOOLS_TAB: usize = 8;
pub const DEVICES_TAB: usize = 14;
pub const COMPUTER_TAB: usize = 12;
pub const PROJECTS_TAB: usize = 11;

/// Index of the Appearance tab in `TABS` (v1 order); the
/// theme search entries below land here.
pub const APPEARANCE_TAB: usize = 1;

/// One settings search entry (v1 `sections.ts`
/// `SETTINGS_SECTIONS` / `SETTINGS_CONTROLS`): stable id,
/// the section it lands on, shown title, search keywords.
/// This lane indexes the theme-studio entries (slice 1);
/// the full v1 index for the other tabs is still owed, so
/// other tabs keep matching on label/keywords/description.
struct SearchEntry {
    id: &'static str,
    section: &'static str,
    title: &'static str,
    keywords: &'static str,
    /// Tab the entry lands on (v1 sections.ts `tab`).
    tab: usize,
}

const fn search_entry(
    id: &'static str,
    section: &'static str,
    title: &'static str,
    keywords: &'static str,
) -> SearchEntry {
    SearchEntry {
        id,
        section,
        title,
        keywords,
        tab: APPEARANCE_TAB,
    }
}

/// Theme-studio search entries, v1 titles/keywords verbatim
/// (`sections.ts` at `8b581ff`), sections first then the
/// background/translucent-composer controls in v1 order.
const SEARCH_ENTRIES: &[SearchEntry] = &[
    search_entry(
        "theme",
        "theme",
        "Theme",
        "light dark system appearance color scheme",
    ),
    search_entry(
        "window-material",
        "window-material",
        "Window material",
        "dark theme light theme contrast window translucent glass solid opacity blur sidebar content surface backdrop clear mica acrylic advanced reset",
    ),
    search_entry(
        "color-theme",
        "color-theme",
        "Color theme",
        "palette preset custom theme koko lime catppuccin tokyo night dracula gruvbox nord rose pine import export share code",
    ),
    search_entry(
        "background-canvas",
        "background-canvas",
        "Background",
        "wallpaper custom background gradient image live animated aurora mesh liquid nebula horizon reactive blur tint scrim",
    ),
    search_entry(
        "translucent-composer",
        "composer-style",
        "Translucent composer",
        "blur messages scroll behind input controls glass",
    ),
    search_entry(
        "background-type",
        "background-canvas",
        "Backdrop",
        "none gradient image live animated wallpaper background",
    ),
    search_entry(
        "background-scope",
        "background-canvas",
        "Show in",
        "sidebar whole window new chat draft background scope",
    ),
    search_entry(
        "background-presets",
        "background-canvas",
        "Gradient presets",
        "koko lime glow obsidian forest dusk mist gradient",
    ),
    search_entry(
        "background-angle",
        "background-canvas",
        "Angle",
        "gradient direction rotation degrees",
    ),
    search_entry(
        "background-colors",
        "background-canvas",
        "Colors",
        "gradient stops start end custom hex",
    ),
    search_entry(
        "background-image",
        "background-canvas",
        "Image",
        "wallpaper photo custom picture png jpeg webp svg",
    ),
    search_entry(
        "background-image-fit",
        "background-canvas",
        "Image fit",
        "cover contain stretch scale wallpaper",
    ),
    search_entry(
        "background-live-preset",
        "background-canvas",
        "Live effect",
        "aurora mesh liquid ink nebula warm horizon living workbench animated",
    ),
    search_entry(
        "background-live-speed",
        "background-canvas",
        "Motion speed",
        "live animation speed rate",
    ),
    search_entry(
        "background-live-intensity",
        "background-canvas",
        "Intensity",
        "live color glow strength",
    ),
    search_entry(
        "background-live-reactive",
        "background-canvas",
        "React to agents",
        "living workbench agent running approval amber pulse",
    ),
    search_entry(
        "background-live-pause",
        "background-canvas",
        "Pause in background",
        "unfocused battery power save pause animation",
    ),
    search_entry(
        "background-blur",
        "background-canvas",
        "Backdrop blur",
        "soften blur wallpaper live background",
    ),
    search_entry(
        "background-scrim",
        "background-canvas",
        "Readability tint",
        "scrim overlay dim contrast readability background",
    ),
    // Memory (v1 sections.ts at 7d6028d): the two
    // Settings > Memory sections, titles/keywords
    // verbatim, landing on the Memory tab.
    SearchEntry {
        id: "memory-scope",
        section: "memory-scope",
        title: "Whose memories",
        keywords: "pals about you saved memories remember forget scope pal memory",
        tab: MEMORY_TAB,
    },
    SearchEntry {
        id: "memory-entries",
        section: "memory-entries",
        title: "Saved memories",
        keywords: "search edit delete memory entries preferences projects references feedback",
        tab: MEMORY_TAB,
    },
    // General > Threads title agent (v1 primary.tsx
    // searchId title-agent), landing on General.
    SearchEntry {
        id: "title-agent",
        section: "general-threads",
        title: "Title agent",
        keywords: "thread titles recaps generate provider",
        tab: 0,
    },
    // Storage > Worktrees (v1 a29d4c6 sections.ts),
    // landing on the Storage tab.
    SearchEntry {
        id: "storage-worktrees",
        section: "storage-worktrees",
        title: "Worktrees",
        keywords: "worktrees checkouts disk space free up remove clean branches",
        tab: STORAGE_TAB,
    },
    // Agent providers (v1 sections.ts at 7d6028d).
    SearchEntry {
        id: "muse",
        section: "muse",
        title: "Muse Code",
        keywords: "muse meta api key billing",
        tab: AGENTS_TAB,
    },
];

/// Appearance sub-page for a section id (v1
/// `appearancePageFor`): search and deep links open the
/// sub-page containing their target. Indices match
/// `appearance_page` (0 All, 1 Theme, 2 Background,
/// 3 Interface, 4 Workspace); unknown/`None` is Theme,
/// as in v1.
pub fn appearance_page_for(section: Option<&str>) -> usize {
    match section {
        Some("background-canvas") => 2,
        Some("icons" | "size" | "motion" | "privacy") => 3,
        Some("composer-style" | "transcript" | "reading" | "panels" | "editor" | "diffs") => 4,
        _ => 1,
    }
}

/// Search entries matching `query` (already trimmed and
/// lowercased), best first: exact title, title prefix,
/// title/id substring, then keyword substring (v1
/// `searchSettings` tiers, simplified to this index).
fn search_entries(query: &str) -> Vec<&'static SearchEntry> {
    if query.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<(u8, usize, &'static SearchEntry)> = SEARCH_ENTRIES
        .iter()
        .enumerate()
        .filter_map(|(order, entry)| {
            let title = entry.title.to_lowercase();
            let tier = if title == query {
                0
            } else if title.starts_with(query) {
                1
            } else if title.contains(query) || entry.id.contains(query) {
                2
            } else if entry.keywords.contains(query) {
                3
            } else {
                return None;
            };
            Some((tier, order, entry))
        })
        .collect();
    hits.sort_by_key(|(tier, order, _)| (*tier, *order));
    hits.into_iter().map(|(_, _, entry)| entry).collect()
}

/// Index of the Machines tab in `TABS` (v1 order); the
/// machines surface is this settings pane, not a page.
pub const MACHINES_TAB: usize = 13;

/// Index of the Storage tab in `TABS` (v1 order); entering
/// it re-asks the terminal-history total (v1 Storage.tsx
/// `useResource('terminals.history.list', { limit: 1 })`).
pub const STORAGE_TAB: usize = 16;
pub const ABOUT_TAB: usize = 17;

/// One queued request card (v1 approval/question shapes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// Daemon approval id (`approvals.respond` key); seeded
    /// rows carry the seed ids.
    pub id: String,
    pub title: String,
    /// Folder chip (thread cwd tail, v1 folderLabel).
    pub chip: String,
    /// Content-well body (command / path / question detail).
    pub well: String,
    pub mono_well: bool,
    /// (row label, daemon decision kind); Decline is last.
    pub options: Vec<(String, String)>,
    /// Daemon tool name (`AskUserQuestion`, `ui_input`, …);
    /// empty on seeded rows.
    pub tool: String,
    /// Thread the request belongs to.
    pub thread_id: String,
    /// Secret question: typed answers are never kept or
    /// returned (v1 2919c24).
    pub secret: bool,
    /// A typed answer field paints (v1 `custom && !secret`,
    /// plus the ui_input/ui_editor form).
    pub custom: bool,
    /// Form prefill (`ui_input`/`ui_editor` input value).
    pub prefill: String,
    /// Summary line for the returned-answer prefix.
    pub summary: String,
}

/// Seeded queue: command approval, edit approval, question —
/// the three card families the tray stacks (1 of 3 badge).
pub fn seed_requests() -> Vec<Request> {
    vec![
        Request {
            id: "r4-approval-1".to_owned(),
            title: "Run this command?".to_owned(),
            chip: "/seed".to_owned(),
            well: "cargo test --test checkout -- --nocapture".to_owned(),
            mono_well: true,
            options: vec![
                ("Run once".to_owned(), "allow_once".to_owned()),
                (
                    "Allow `cargo test` commands for this session".to_owned(),
                    "allow_always".to_owned(),
                ),
                (
                    "Decline and tell Claude what to do instead".to_owned(),
                    "decline".to_owned(),
                ),
            ],
            tool: String::new(),
            thread_id: String::new(),
            secret: false,
            custom: false,
            prefill: String::new(),
            summary: String::new(),
        },
        Request {
            id: "r4-approval-2".to_owned(),
            title: "Apply this edit?".to_owned(),
            chip: "/seed".to_owned(),
            well: "src/checkout.rs".to_owned(),
            mono_well: true,
            options: vec![
                ("Apply edit".to_owned(), "allow_once".to_owned()),
                (
                    "Allow edits for this session".to_owned(),
                    "allow_always".to_owned(),
                ),
                (
                    "Decline and tell Claude what to do instead".to_owned(),
                    "decline".to_owned(),
                ),
            ],
            tool: String::new(),
            thread_id: String::new(),
            secret: false,
            custom: false,
            prefill: String::new(),
            summary: String::new(),
        },
        Request {
            id: "r4-approval-3".to_owned(),
            title: "Which retry budget should the webhook use?".to_owned(),
            chip: "/seed".to_owned(),
            well: "Three retries · Five retries".to_owned(),
            mono_well: false,
            options: vec![
                ("Three retries".to_owned(), "allow_once".to_owned()),
                ("Five retries".to_owned(), "allow_always".to_owned()),
                (
                    "Decline and tell Claude what to do instead".to_owned(),
                    "decline".to_owned(),
                ),
            ],
            tool: String::new(),
            thread_id: String::new(),
            secret: false,
            custom: false,
            prefill: String::new(),
            summary: String::new(),
        },
    ]
}

/// A file or picture added to a question card (v1
/// `QuestionDraftAttachment`, 2919c24).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionDraftAttachment {
    pub kind: String,
    pub name: String,
    pub asset_id: Option<String>,
    pub path: Option<String>,
}

/// One question's kept answer (v1 `QuestionDraftAnswer`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionDraftAnswer {
    pub id: String,
    pub title: String,
    pub selected: Vec<String>,
    pub custom: String,
    pub attachments: Vec<QuestionDraftAttachment>,
    pub touched: bool,
}

/// Draft answers to a pending question (v1
/// `QuestionDraft`, 2919c24): kept so a question that
/// closes without a recorded answer (expired, declined)
/// can give the user's words and attachments back. Secret
/// answers are never kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionDraft {
    pub key: String,
    pub thread_id: String,
    pub answers: Vec<QuestionDraftAnswer>,
    pub updated_at: i64,
    /// Closed without an answer and no composer took the
    /// draft back yet: stays for the restore notice.
    pub restore_pending: bool,
}

/// The follow-up "Reply in chat" sends (v1
/// `replyInChatMessage`).
pub fn reply_in_chat_message(question: &str, answer: &str) -> String {
    let question = question.split_whitespace().collect::<Vec<_>>().join(" ");
    format!("For “{question}”: {answer}")
}

/// The answer values one draft answer holds: picks, then
/// typed text (v1 `draftAnswerValues`).
pub fn draft_answer_values(answer: &QuestionDraftAnswer) -> Vec<String> {
    let mut values = answer.selected.clone();
    let custom = answer.custom.trim();
    if !custom.is_empty() {
        values.push(custom.to_owned());
    }
    values
}

/// A draft is worth keeping only when a touched answer
/// says something or carries an attachment (v1
/// `draftWorthSaving`, 2919c24).
pub fn draft_worth_saving(draft: &QuestionDraft) -> bool {
    draft.answers.iter().any(|answer| {
        answer.touched
            && (!draft_answer_values(answer).is_empty() || !answer.attachments.is_empty())
    })
}

/// Composer lines a draft restores, in question order
/// (v1 `draftRestoreLines`).
pub fn draft_restore_lines(draft: &QuestionDraft) -> Vec<String> {
    draft
        .answers
        .iter()
        .filter_map(|answer| {
            let values = if answer.touched {
                draft_answer_values(answer)
            } else {
                Vec::new()
            };
            (!values.is_empty()).then(|| reply_in_chat_message(&answer.title, &values.join(", ")))
        })
        .collect()
}

/// Attachments a draft returns, each file/upload once
/// (v1 `draftRestoreAttachments`, 2919c24).
pub fn draft_restore_attachments(draft: &QuestionDraft) -> Vec<QuestionDraftAttachment> {
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for answer in &draft.answers {
        if !answer.touched {
            continue;
        }
        for item in &answer.attachments {
            let key = if let Some(asset) = &item.asset_id {
                format!("asset:{asset}")
            } else if let Some(path) = &item.path {
                format!("path:{path}")
            } else {
                continue;
            };
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            out.push(item.clone());
        }
    }
    out
}

/// Merge restored lines into composer text: lines already
/// present are skipped, the rest append after the
/// existing draft (v1 `mergeRestoreText`).
pub fn merge_restore_text(existing: &str, lines: &[String]) -> String {
    let fresh: Vec<&String> = lines
        .iter()
        .filter(|line| !line.is_empty() && !existing.contains(line.as_str()))
        .collect();
    if fresh.is_empty() {
        return existing.to_owned();
    }
    let joined = fresh
        .iter()
        .map(|line| line.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    if existing.trim().is_empty() {
        joined
    } else {
        format!("{}\n\n{joined}", existing.trim_end())
    }
}

/// Saved drafts read back defensively (v1
/// `parseQuestionDrafts`, 2919c24): malformed entries
/// drop, attachment-only drafts survive, restore-pending
/// survives.
pub fn parse_question_drafts(raw: &serde_json::Value) -> Vec<QuestionDraft> {
    let Some(map) = raw.as_object() else {
        return Vec::new();
    };
    let strings = |value: Option<&serde_json::Value>| -> Vec<String> {
        value
            .and_then(serde_json::Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(serde_json::Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut out: Vec<QuestionDraft> = Vec::new();
    for (key, value) in map {
        let Some(thread_id) = value.get("threadId").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let Some(answers_raw) = value.get("answers").and_then(serde_json::Value::as_array) else {
            continue;
        };
        let answers: Vec<QuestionDraftAnswer> = answers_raw
            .iter()
            .filter_map(|answer| {
                let id = answer.get("id").and_then(serde_json::Value::as_str)?;
                let title = answer.get("title").and_then(serde_json::Value::as_str)?;
                let attachments: Vec<QuestionDraftAttachment> = answer
                    .get("attachments")
                    .and_then(serde_json::Value::as_array)
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(|item| {
                                let name = item.get("name").and_then(serde_json::Value::as_str)?;
                                let kind = item.get("kind").and_then(serde_json::Value::as_str)?;
                                if name.is_empty() || !matches!(kind, "image" | "file" | "window") {
                                    return None;
                                }
                                let asset_id = item
                                    .get("asset_id")
                                    .and_then(serde_json::Value::as_str)
                                    .filter(|id| !id.is_empty())
                                    .map(str::to_owned);
                                let path = item
                                    .get("path")
                                    .and_then(serde_json::Value::as_str)
                                    .filter(|path| !path.is_empty())
                                    .map(str::to_owned);
                                (asset_id.is_some() || path.is_some()).then(|| {
                                    QuestionDraftAttachment {
                                        kind: kind.to_owned(),
                                        name: name.to_owned(),
                                        asset_id,
                                        path,
                                    }
                                })
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                Some(QuestionDraftAnswer {
                    id: id.to_owned(),
                    title: title.to_owned(),
                    selected: strings(answer.get("selected")),
                    custom: answer
                        .get("custom")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    attachments,
                    touched: answer.get("touched").and_then(serde_json::Value::as_bool)
                        == Some(true),
                })
            })
            .collect();
        let draft = QuestionDraft {
            key: key.clone(),
            thread_id: thread_id.to_owned(),
            answers,
            updated_at: value
                .get("updatedAt")
                .and_then(serde_json::Value::as_i64)
                .unwrap_or(0),
            restore_pending: value
                .get("restorePending")
                .and_then(serde_json::Value::as_bool)
                == Some(true),
        };
        if draft_worth_saving(&draft) {
            out.push(draft);
        }
    }
    // Prune to the newest 50 (v1 `pruneQuestionDrafts`).
    out.sort_by_key(|draft| std::cmp::Reverse(draft.updated_at));
    out.truncate(50);
    out
}

/// Drafts as the persisted JSON object (v1 store shape).
pub fn question_drafts_json(drafts: &[QuestionDraft]) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for draft in drafts {
        map.insert(
            draft.key.clone(),
            serde_json::json!({
                "key": draft.key,
                "threadId": draft.thread_id,
                "updatedAt": draft.updated_at,
                "restorePending": draft.restore_pending,
                "answers": draft.answers.iter().map(|answer| serde_json::json!({
                    "id": answer.id,
                    "title": answer.title,
                    "selected": answer.selected,
                    "custom": answer.custom,
                    "touched": answer.touched,
                    "attachments": answer.attachments.iter().map(|item| serde_json::json!({
                        "kind": item.kind,
                        "name": item.name,
                        "asset_id": item.asset_id,
                        "path": item.path,
                    })).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
            }),
        );
    }
    serde_json::Value::Object(map)
}

/// One schedules-list row (v1 `Schedule` subset the list
/// paints: name, timing/project line, enabled).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleRow {
    /// Schedule id (`schedules.set_enabled` key).
    pub id: String,
    pub name: String,
    /// Second line (listLine: timing · project, or Paused).
    pub line: String,
    pub enabled: bool,
    /// Owning project id; the line names it once lists land.
    pub project_id: String,
    /// The whole daemon `Schedule` as JSON text: the editor
    /// seeds its draft from it and an update sends the draft
    /// fields back without dropping ones this build does not
    /// paint (script, pre-run check, repo/proposal marks).
    pub raw: String,
    /// `last_run` identity (id|outcome|queued): the PastRuns
    /// reload key (v1 ScheduleEditor.tsx effect deps).
    pub last_run_key: String,
    /// Next due stamp, empty when paused/finished.
    pub next_run_at: String,
}

/// v1 PastRuns reload key: a run starting, finishing, or
/// queueing changes one of these three.
pub fn last_run_key(schedule: &serde_json::Value) -> String {
    let run = schedule.get("last_run");
    let text = |key: &str| {
        run.and_then(|run| run.get(key))
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
    };
    let queued = run
        .and_then(|run| run.get("queued"))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    format!("{}|{}|{queued}", text("id"), text("outcome"))
}

/// One past run of a schedule (v1 `ScheduleRun` subset the
/// Past runs list paints, ScheduleEditor.tsx `PastRuns`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleRun {
    /// Run id (row key).
    pub id: String,
    /// starting / started / succeeded / failed / skipped.
    pub outcome: String,
    /// manual / catch_up / scheduled trigger word.
    pub trigger: String,
    /// Prompt waiting in the kept thread's queue.
    pub queued: bool,
    /// Due times this run stands for (missed coalesce).
    pub occurrences: u32,
    /// Lateness followed sleep.
    pub after_sleep: bool,
    /// Thread the run opened, when it started one.
    pub thread_id: Option<String>,
    /// RFC 3339 start stamp.
    pub started_at: String,
    /// Person-worded lateness, when meaningfully late.
    pub late_note: Option<String>,
    /// Failure/skip reason; paints over the machine name.
    pub reason: Option<String>,
    /// Where it ran; empty for the home machine.
    pub machine_name: String,
    /// Script/check output, first three lines paint.
    pub output: Option<String>,
}

impl ScheduleRun {
    /// v1 `outcomeLabel` (schedules/format.ts), exact words.
    pub fn outcome_label(&self) -> String {
        if self.queued {
            return "Queued".to_owned();
        }
        let missed = if self.occurrences > 1 {
            format!(" \u{b7} {} missed runs", self.occurrences)
        } else {
            String::new()
        };
        match self.outcome.as_str() {
            "starting" => "Starting\u{2026}".to_owned(),
            "started" | "succeeded" => {
                let verb = if self.trigger == "manual" {
                    "Ran now"
                } else if self.after_sleep {
                    "Ran late after sleep"
                } else if self.trigger == "catch_up" {
                    "Ran late"
                } else {
                    "Ran"
                };
                format!("{verb}{missed}")
            }
            "skipped" => {
                let verb = if self.after_sleep {
                    "Skipped after sleep"
                } else {
                    "Skipped"
                };
                format!("{verb}{missed}")
            }
            "failed" => {
                if self.thread_id.is_some() {
                    "Failed".to_owned()
                } else {
                    "Didn\u{2019}t start".to_owned()
                }
            }
            other => other.to_owned(),
        }
    }
}

/// Folds a `schedules.get` answer: the runs (newest first,
/// daemon order) plus `older_runs_exist` (v1 945bf8c;
/// absent on older daemons reads false).
pub fn parse_schedule_runs(value: &serde_json::Value) -> (Vec<ScheduleRun>, bool) {
    let text = |row: &serde_json::Value, key: &str| {
        row.get(key)
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    };
    let runs = value
        .get("runs")
        .and_then(serde_json::Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    Some(ScheduleRun {
                        id: text(row, "id")?,
                        outcome: text(row, "outcome").unwrap_or_default(),
                        trigger: text(row, "trigger").unwrap_or_default(),
                        queued: row
                            .get("queued")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(false),
                        occurrences: row
                            .get("occurrences")
                            .and_then(serde_json::Value::as_u64)
                            .and_then(|n| u32::try_from(n).ok())
                            .unwrap_or(1),
                        after_sleep: row
                            .get("after_sleep")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(false),
                        thread_id: text(row, "thread_id").filter(|id| !id.is_empty()),
                        started_at: text(row, "started_at").unwrap_or_default(),
                        late_note: text(row, "late_note"),
                        reason: text(row, "reason"),
                        machine_name: text(row, "machine_name").unwrap_or_default(),
                        output: text(row, "output").or_else(|| text(row, "check_output")),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let older = value
        .get("older_runs_exist")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    (runs, older)
}

/// v1 `fullWhen`: "Wed, Dec 23, 9:00 AM" on the
/// reader's clock (the OS zone from Rune's
/// `LocalTime`, DST included). A schedule's named
/// `time_zone` conversion is still owed (no tz
/// database for named zones). Unparseable paints empty.
pub fn full_when(iso: &str) -> String {
    let Some(secs) = crate::features::parse_iso_unix(iso) else {
        return String::new();
    };
    let offset = rune::LocalTime::at(secs.saturating_mul(1000)).offset;
    full_when_at(iso, offset)
}

/// [`full_when`] at a fixed offset east of UTC, for
/// tests that pin a zone.
fn full_when_at(iso: &str, offset: i32) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    let Some(secs) = crate::features::parse_iso_unix(iso) else {
        return String::new();
    };
    let local = rune::LocalTime::at_offset(secs.saturating_mul(1000), offset);
    // Weekday from the local civil date (Howard
    // Hinnant; 1970-01-01 was Thu).
    let (year, month, day) = (
        i64::from(local.year),
        i64::from(local.month),
        i64::from(local.day),
    );
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let weekday = DAYS[usize::try_from((days + 4).rem_euclid(7)).unwrap_or(0)];
    let (hour12, suffix) = match local.hour {
        0 => (12, "AM"),
        1..=11 => (local.hour, "AM"),
        12 => (12, "PM"),
        hour => (hour - 12, "PM"),
    };
    format!(
        "{weekday}, {} {day}, {hour12}:{:02} {suffix}",
        MONTHS[usize::try_from(month - 1).unwrap_or(0).min(11)],
        local.minute
    )
}

/// Seeded schedules, same rows the r4 fakedaemon serves.
pub fn seed_schedules() -> Vec<ScheduleRow> {
    let raw = |name: &str, prompt: &str, timing: serde_json::Value, enabled: bool| {
        serde_json::json!({
            "name": name, "prompt": prompt, "project_id": "alpha",
            "provider": {"kind": "claude-code", "instance": "default"},
            "model": null, "effort": null, "permission_mode": "supervised",
            "machine": {"kind": "home"}, "timing": timing, "time_zone": "",
            "thread_policy": "new_each", "delivery": "queue",
            "missed": "run_once", "enabled": enabled,
        })
        .to_string()
    };
    vec![
        ScheduleRow {
            id: "morning-triage".to_owned(),
            name: "Morning triage".to_owned(),
            line: "Weekdays at 9:00 AM · Alpha Service".to_owned(),
            enabled: true,
            project_id: "alpha".to_owned(),
            raw: raw(
                "Morning triage",
                "Triage overnight failures and summarise what needs a person.",
                serde_json::json!({"kind": "weekly", "days": [1, 2, 3, 4, 5], "time": "09:00"}),
                true,
            ),
            last_run_key: last_run_key(&serde_json::Value::Null),
            next_run_at: String::new(),
        },
        ScheduleRow {
            id: "dependency-sweep".to_owned(),
            name: "Dependency sweep".to_owned(),
            line: "Mondays at 10:00 AM · Alpha Service".to_owned(),
            enabled: true,
            project_id: "alpha".to_owned(),
            raw: raw(
                "Dependency sweep",
                "Check for outdated dependencies and open a pull request with safe updates.",
                serde_json::json!({"kind": "weekly", "days": [1], "time": "10:00"}),
                true,
            ),
            last_run_key: last_run_key(&serde_json::Value::Null),
            next_run_at: String::new(),
        },
        ScheduleRow {
            id: "release-notes-draft".to_owned(),
            name: "Release notes draft".to_owned(),
            line: "Paused".to_owned(),
            enabled: false,
            project_id: "alpha".to_owned(),
            raw: raw(
                "Release notes draft",
                "Draft release notes from the merged pull requests.",
                serde_json::json!({"kind": "weekly", "days": [5], "time": "16:00"}),
                false,
            ),
            last_run_key: last_run_key(&serde_json::Value::Null),
            next_run_at: String::new(),
        },
    ]
}

/// Maps one daemon `ApprovalRequest` to a request card
/// (requests/model.ts subset: command, edit, question,
/// generic). `chip` is the thread cwd folder label.
pub fn request_from_approval(v: &serde_json::Value, chip: &str) -> Request {
    let get = |k: &str| v.get(k).and_then(serde_json::Value::as_str).unwrap_or("");
    let tool = get("tool_name");
    let input = v.get("input").cloned().unwrap_or(serde_json::Value::Null);
    let decline = (
        "Decline and tell Claude what to do instead".to_owned(),
        "decline".to_owned(),
    );
    let (title, well, mono, options) = if tool == "Bash" || tool == "bash" || tool == "shell" {
        let command = input
            .get("command")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_owned();
        let mut options = vec![("Run once".to_owned(), "allow_once".to_owned())];
        // Session rule suggestion names the allowed prefix.
        if let Some(rule) = v
            .pointer("/suggestions/0/rules/0/ruleContent")
            .and_then(serde_json::Value::as_str)
        {
            let prefix = rule.trim_end_matches(":*");
            options.push((
                format!("Allow `{prefix}` commands for this session"),
                "allow_always".to_owned(),
            ));
        }
        options.push(decline);
        ("Run this command?".to_owned(), command, true, options)
    } else if tool == "Edit" || tool == "Write" || tool == "apply_patch" || tool == "edit" {
        let path = input
            .get("file_path")
            .or_else(|| input.get("path"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_owned();
        let title = if tool == "Write" {
            "Create this file?"
        } else {
            "Apply this edit?"
        };
        (
            title.to_owned(),
            path,
            true,
            vec![
                ("Apply edit".to_owned(), "allow_once".to_owned()),
                (
                    "Allow edits for this session".to_owned(),
                    "allow_always".to_owned(),
                ),
                decline,
            ],
        )
    } else if tool == "AskUserQuestion" {
        let q = input.pointer("/questions/0");
        let title = q
            .and_then(|q| q.get("question"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or("A question is waiting")
            .to_owned();
        let labels: Vec<String> = q
            .and_then(|q| q.get("options"))
            .and_then(serde_json::Value::as_array)
            .map(|opts| {
                opts.iter()
                    .filter_map(|o| o.get("label").and_then(serde_json::Value::as_str))
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let mut options: Vec<(String, String)> = labels
            .iter()
            .map(|l| (l.clone(), "allow_once".to_owned()))
            .collect();
        options.push(decline);
        (title, labels.join(" · "), false, options)
    } else if tool == "ui_input" || tool == "ui_editor" {
        // Pi form (v1 UserInputPanel): typed answer field,
        // Send + Decline rows.
        let title = if get("summary").is_empty() {
            "Question".to_owned()
        } else {
            get("summary").to_owned()
        };
        (
            title,
            input
                .get("placeholder")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            false,
            vec![("Send".to_owned(), "allow_once".to_owned()), decline],
        )
    } else {
        (
            if get("summary").is_empty() {
                format!("Allow {tool}?")
            } else {
                get("summary").to_owned()
            },
            tool.to_owned(),
            true,
            vec![("Allow once".to_owned(), "allow_once".to_owned()), decline],
        )
    };
    // Question spec flags (v1 questionsFor): normalized
    // `questions` win, else the harness input shape.
    let spec = v
        .pointer("/questions/0")
        .or_else(|| input.pointer("/questions/0"));
    let flag = |keys: &[&str]| {
        spec.is_some_and(|spec| {
            keys.iter()
                .any(|key| spec.get(key).and_then(serde_json::Value::as_bool) == Some(true))
        })
    };
    let secret = flag(&["secret", "isSecret"]);
    let custom = if tool == "ui_input" || tool == "ui_editor" {
        !secret
    } else if tool == "AskUserQuestion" {
        !secret
            && spec.is_none_or(|spec| {
                spec.get("allow_custom")
                    .and_then(serde_json::Value::as_bool)
                    != Some(false)
                    && spec.get("custom").and_then(serde_json::Value::as_bool) != Some(false)
                    && spec.get("isOther").and_then(serde_json::Value::as_bool) != Some(false)
            })
    } else {
        false
    };
    Request {
        id: get("id").to_owned(),
        title,
        chip: chip.to_owned(),
        well,
        mono_well: mono,
        options,
        tool: tool.to_owned(),
        thread_id: get("thread_id").to_owned(),
        secret,
        custom,
        prefill: input
            .get("prefill")
            .or_else(|| input.get("value"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        summary: get("summary").to_owned(),
    }
}

/// A daemon write a control queued; `poll` drains these into
/// daemon commands (no client = recorded only, never faked).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Out {
    /// Whole-document `settings.update` from the stored doc.
    SettingsDoc,
    /// `approvals.respond` for one answered request.
    Respond { id: String, decision: String },
    /// `threads.interrupt` for the front request's thread
    /// (v1 requests/actions.ts `cancelTurn`).
    Interrupt { thread_id: String },
    /// `schedules.set_enabled` for one toggled schedule.
    ScheduleEnabled { id: String, enabled: bool },
    /// One settings-pane call (registry/devices/check).
    Call(Call),
    /// Storage > Reset Koko confirmed (v1 FactoryReset):
    /// main starts the bundle reset run.
    FactoryReset,
}
/// One settings-pane daemon call (v1 8e4c057 shapes):
/// ACP registry/install, paired-device tokens/exposure,
/// harness update check. Settled via
/// `daemon::Event::SettingsCall`; offline mutations settle
/// named in `poll`, never faked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Call {
    /// `acp.registry.list {}`: agents you can add.
    Registry,
    /// `acp.agents.install {registry_id}`.
    Install(String),
    /// `harness_updates.run {kind}`: check one harness.
    CheckHarness(String),
    /// `access.tokens.list {}`: paired devices.
    Devices,
    /// `access.exposure.get {}`: reachability strip.
    Exposure,
    /// `access.tokens.revoke {token_id}`.
    Revoke(String),
    /// `access.tokens.revoke_all {except_self: true}`.
    RevokeAll,
    /// `access.pairing.create` (pair dialog invitation).
    PairCreate {
        /// ClientRole wire word.
        role: String,
        /// Required for operator/admin.
        allow_elevated: bool,
        /// Token lifetime; `None` = never expires.
        expires_in_secs: Option<u64>,
    },
    /// `access.pairing.create {role: "operator",
    /// expires_in_secs: 600}` (v1 onboarding ConnectScene
    /// live QR; no `allow_elevated`, exactly as v1 sends).
    OnboardPairCreate,
    /// `access.exposure.set {tailscale, mode?}`.
    ExposureSet {
        /// Reachable over Tailscale.
        tailscale: bool,
        /// TailscaleAccessMode when enabling.
        mode: Option<String>,
    },
    /// `access.tokens.restore {token_id}`.
    Restore(String),
    /// `access.tokens.delete {token_id}`.
    DeleteToken(String),
    /// `mcp_gateway.get {}`: Tools pane view.
    ToolsGet,
    /// `mcp_gateway.found {}`: servers in agents' settings.
    ToolsFound,
    /// `mcp_gateway.set_enabled {enabled}`.
    ToolsSetEnabled(bool),
    /// `mcp_gateway.save_server` (server JSON serialized:
    /// `Call` stays `Eq`).
    ToolsSave {
        server: String,
        previous_name: Option<String>,
        found: Option<(String, String)>,
    },
    /// `mcp_gateway.remove_server {name}`.
    ToolsRemove(String),
    /// `mcp_gateway.check {name}`: start/check a server.
    ToolsCheck(String),
    /// `mcp_gateway.operations {server, limit: 5}`.
    ToolsOperations(String),
    /// `schedules.get {id, run_limit: 50}`: past runs for
    /// the open schedule (v1 `loadRuns`).
    ScheduleRuns(String),
    /// `schedules.create` with the editor draft (JSON text,
    /// `Call` stays `Eq`); v1 `createSchedule`.
    ScheduleCreate(String),
    /// `schedules.create` with a paused copy's draft (JSON
    /// text); v1 `duplicateSchedule`. Settles like a
    /// create (the copy joins the list and opens) plus
    /// the "Copy created, paused" notice.
    ScheduleDuplicate(String),
    /// `schedules.update {id, draft}`; v1 `saveSchedule`.
    ScheduleUpdate { id: String, draft: String },
    /// `schedules.preview {timing, time_zone, count: 5}`:
    /// next runs / timing error for the When card.
    SchedulePreview { timing: String, time_zone: String },
    /// `schedules.run {id}`: Run now (v1 `runScheduleNow`).
    ScheduleRunNow(String),
    /// `schedules.delete {id, sessions: "keep"}` (v1
    /// delete dialog's preselected choice).
    ScheduleDelete(String),
    /// `schedules.approve {id, content_hash}`: let a
    /// shared/proposed schedule run (v1 approveSchedule).
    ScheduleApprove { id: String, content_hash: String },
    /// `providers.accounts.list {}`: composer account list
    /// for the schedule editor's Agent account pick (v1
    /// `ensureLoaded` -> `readAccounts` on editor open).
    ScheduleAccounts,
    /// `schedules.mark_seen {id}`: opening clears the
    /// unseen-failed count (v1 markScheduleSeen).
    ScheduleMarkSeen(String),
    /// `storage.stats {}`: Storage sizes (v1 Storage.tsx
    /// `useResource('storage.stats', {})` on tab entry).
    StorageStats,
    /// `storage.reclaim {}`: start compacting (v1
    /// Reclaim space / Try again press).
    StorageReclaim,
    /// `storage.worktrees {}`: every Koko-managed
    /// worktree (v1 a29d4c6 StorageWorktrees, asked on
    /// Storage entry when the daemon lists the feature).
    StorageWorktrees,
    /// `storage.worktrees.free {paths, project_id?}`:
    /// remove the safe rows in the current view; the
    /// daemon re-checks each just before removal.
    StorageWorktreesFree {
        paths: Vec<String>,
        project_id: Option<String>,
    },
    /// `cleanup.worktree.usage {path}`: measure one
    /// unmeasured row, one at a time (v1 effect).
    WorktreeUsage(String),
    /// `computer.status {}`: Computer use driver status
    /// (v1 Computer.tsx poll on tab entry).
    ComputerStatus,
    /// Pals saved memories (v1 `pals/memory.ts`):
    /// scopes/list/search/read/update/delete.
    Memory(crate::pals_memory::MemCall),
}

impl Call {
    /// Wire method + params, exactly as v1 sends them.
    pub fn rpc(&self) -> (&'static str, serde_json::Value) {
        use serde_json::json;
        match self {
            Self::Registry => ("acp.registry.list", json!({})),
            Self::Install(id) => ("acp.agents.install", json!({ "registry_id": id })),
            Self::CheckHarness(kind) => ("harness_updates.run", json!({ "kind": kind })),
            Self::Devices => ("access.tokens.list", json!({})),
            Self::Exposure => ("access.exposure.get", json!({})),
            Self::Revoke(id) => ("access.tokens.revoke", json!({ "token_id": id })),
            Self::RevokeAll => ("access.tokens.revoke_all", json!({ "except_self": true })),
            Self::PairCreate {
                role,
                allow_elevated,
                expires_in_secs,
            } => {
                let mut params = json!({ "role": role });
                if *allow_elevated {
                    params["allow_elevated"] = json!(true);
                }
                if let Some(secs) = expires_in_secs {
                    params["expires_in_secs"] = json!(secs);
                }
                ("access.pairing.create", params)
            }
            Self::OnboardPairCreate => (
                "access.pairing.create",
                json!({ "role": "operator", "expires_in_secs": 600 }),
            ),
            Self::ExposureSet { tailscale, mode } => {
                let mut params = json!({ "tailscale": tailscale });
                if let Some(mode) = mode {
                    params["mode"] = json!(mode);
                }
                ("access.exposure.set", params)
            }
            Self::Restore(id) => ("access.tokens.restore", json!({ "token_id": id })),
            Self::DeleteToken(id) => ("access.tokens.delete", json!({ "token_id": id })),
            Self::ToolsGet => ("mcp_gateway.get", json!({})),
            Self::ToolsFound => ("mcp_gateway.found", json!({})),
            Self::ToolsSetEnabled(enabled) => {
                ("mcp_gateway.set_enabled", json!({ "enabled": enabled }))
            }
            Self::ToolsSave {
                server,
                previous_name,
                found,
            } => (
                "mcp_gateway.save_server",
                json!({
                    "server": serde_json::from_str::<serde_json::Value>(server)
                        .unwrap_or_else(|_| json!({})),
                    "previous_name": previous_name,
                    "found": found.as_ref().map(|(harness, name)| {
                        json!({ "harness": harness, "name": name })
                    }),
                }),
            ),
            Self::ToolsRemove(name) => ("mcp_gateway.remove_server", json!({ "name": name })),
            Self::ToolsCheck(name) => ("mcp_gateway.check", json!({ "name": name })),
            Self::ToolsOperations(name) => (
                "mcp_gateway.operations",
                json!({ "server": name, "limit": 5 }),
            ),
            Self::ScheduleRuns(id) => ("schedules.get", json!({ "id": id, "run_limit": 50 })),
            Self::ScheduleCreate(draft) | Self::ScheduleDuplicate(draft) => (
                "schedules.create",
                serde_json::from_str(draft).unwrap_or_else(|_| json!({})),
            ),
            Self::ScheduleUpdate { id, draft } => (
                "schedules.update",
                json!({
                    "id": id,
                    "draft": serde_json::from_str::<serde_json::Value>(draft)
                        .unwrap_or_else(|_| json!({})),
                }),
            ),
            Self::SchedulePreview { timing, time_zone } => (
                "schedules.preview",
                json!({
                    "timing": serde_json::from_str::<serde_json::Value>(timing)
                        .unwrap_or_else(|_| json!({})),
                    "time_zone": time_zone,
                    "count": 5,
                }),
            ),
            Self::ScheduleRunNow(id) => ("schedules.run", json!({ "id": id })),
            Self::ScheduleDelete(id) => {
                ("schedules.delete", json!({ "id": id, "sessions": "keep" }))
            }
            Self::ScheduleApprove { id, content_hash } => (
                "schedules.approve",
                json!({ "id": id, "content_hash": content_hash }),
            ),
            Self::ScheduleAccounts => ("providers.accounts.list", json!({})),
            Self::ScheduleMarkSeen(id) => ("schedules.mark_seen", json!({ "id": id })),
            Self::StorageStats => ("storage.stats", json!({})),
            Self::StorageReclaim => ("storage.reclaim", json!({})),
            Self::StorageWorktrees => ("storage.worktrees", json!({})),
            Self::StorageWorktreesFree { paths, project_id } => {
                let mut params = json!({ "paths": paths });
                if let Some(project_id) = project_id {
                    params["project_id"] = json!(project_id);
                }
                ("storage.worktrees.free", params)
            }
            Self::WorktreeUsage(path) => ("cleanup.worktree.usage", json!({ "path": path })),
            Self::ComputerStatus => ("computer.status", json!({})),
            Self::Memory(call) => call.rpc(),
        }
    }

    /// Reads may drop silently offline (next open re-reads);
    /// mutations must settle named.
    pub fn is_mutation(&self) -> bool {
        if let Self::Memory(call) = self {
            return call.is_mutation();
        }
        !matches!(
            self,
            Self::Registry
                | Self::Devices
                | Self::Exposure
                | Self::ToolsGet
                | Self::ToolsFound
                | Self::ToolsOperations(_)
                | Self::ScheduleRuns(_)
                | Self::SchedulePreview { .. }
                | Self::ScheduleAccounts
                | Self::StorageStats
                | Self::StorageWorktrees
                | Self::WorktreeUsage(_)
                | Self::ComputerStatus
        )
    }
}

/// One `acp.registry.list` row (AcpRegistryAgent subset
/// the grid/list paints).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryAgent {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    /// Publisher line (authors without e-mail, v1
    /// `publisherName`); empty when unlisted.
    pub publisher: String,
    /// Installable here (`install` present); else the
    /// unavailable reason paints.
    pub installable: bool,
    pub unavailable_reason: String,
    pub looks_like: Option<String>,
}

/// Popular-first registry order (v1 `POPULAR_AGENTS` +
/// `registryOrder`): popular rank, then name; a search
/// matches name, id, description and publisher.
const POPULAR_AGENTS: [&str; 12] = [
    "gemini",
    "github-copilot-cli",
    "goose",
    "qwen-code",
    "cline",
    "opencode",
    "mistral-vibe",
    "kimi-code",
    "amp-acp",
    "auggie",
    "factory-droid",
    "junie",
];

fn registry_order(agents: &[RegistryAgent], query: &str) -> Vec<RegistryAgent> {
    let q = query.trim().to_lowercase();
    let rank = |a: &RegistryAgent| {
        POPULAR_AGENTS
            .iter()
            .position(|id| *id == a.id)
            .unwrap_or(POPULAR_AGENTS.len())
    };
    let mut rows: Vec<RegistryAgent> = agents
        .iter()
        .filter(|a| {
            q.is_empty()
                || format!("{} {} {} {}", a.name, a.id, a.description, a.publisher)
                    .to_lowercase()
                    .contains(&q)
        })
        .cloned()
        .collect();
    rows.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.name.cmp(&b.name)));
    rows
}

/// One paired device (`access.tokens.list` TokenInfo
/// subset; caption precomputed at fold time).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceRow {
    pub id: String,
    pub label: String,
    /// "Operator · used 2h ago · expires Dec 23".
    pub caption: String,
    pub role: String,
    pub revoked: bool,
}

/// `access.exposure.get` (v1 `Exposure`): how this machine
/// is reached, for the pair dialog's Connection group and
/// the paired-devices reach strip.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExposureInfo {
    pub tailscale: bool,
    pub tailscale_ip: Option<String>,
    pub installed: Option<bool>,
    pub running: Option<bool>,
    pub detail: Option<String>,
    pub dns_name: Option<String>,
    pub magic_dns: Option<bool>,
    pub https_certs: Option<bool>,
    pub mode: Option<String>,
    pub serve_url: Option<String>,
    pub serve_port: Option<u64>,
}

fn parse_exposure(v: &serde_json::Value) -> ExposureInfo {
    let text = |k: &str| {
        v.get(k)
            .and_then(serde_json::Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    };
    let flag = |k: &str| v.get(k).and_then(serde_json::Value::as_bool);
    ExposureInfo {
        tailscale: flag("tailscale").unwrap_or(false),
        tailscale_ip: text("tailscale_ip"),
        installed: flag("tailscale_installed"),
        running: flag("tailscale_running"),
        detail: text("tailscale_detail"),
        dns_name: text("tailscale_dns_name"),
        magic_dns: flag("magic_dns_enabled"),
        https_certs: flag("https_certs_enabled"),
        mode: text("tailscale_mode"),
        serve_url: text("tailscale_serve_url"),
        serve_port: v
            .get("tailscale_serve_port")
            .and_then(serde_json::Value::as_u64),
    }
}

/// One live pairing invitation (`access.pairing.create`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invitation {
    pub code: String,
    pub expires_at: String,
    pub endpoints: Vec<String>,
    pub expired: bool,
}

/// Pair-a-device dialog state (v1 environments/Dialogs
/// `DeviceAccess`): role/expiry form, then the invitation
/// (QR + code + address), over the paired-device list.
#[derive(Debug)]
pub struct PairDialog {
    /// Index into `PAIR_ROLES`; opens on Agent (v1).
    pub role: usize,
    pub allow_elevated: bool,
    /// Index into `PAIR_EXPIRY`; opens on Never.
    pub expiry: usize,
    pub invitation: Option<Invitation>,
    pub busy: bool,
    pub exposure_busy: bool,
    pub error: Option<String>,
    pub show_revoked: bool,
    pub zoom: bool,
    pub copied: bool,
}

impl Default for PairDialog {
    fn default() -> Self {
        Self {
            role: 1,
            allow_elevated: false,
            expiry: 0,
            invitation: None,
            busy: false,
            exposure_busy: false,
            error: None,
            show_revoked: false,
            zoom: false,
            copied: false,
        }
    }
}

/// v1 ROLES: wire word, label, hint.
const PAIR_ROLES: [(&str, &str, &str); 4] = [
    (
        "viewer",
        "Viewer",
        "Read-only: it can follow threads and machines but not change them.",
    ),
    (
        "agent",
        "Agent",
        "Runs threads and their tools and reviews changes. No terminal, accounts or network admin.",
    ),
    (
        "operator",
        "Operator",
        "Everything an agent can do, plus direct terminal access.",
    ),
    (
        "admin",
        "Admin",
        "Full control, including terminals, accounts and network administration.",
    ),
];

/// v1 EXPIRY: seconds (0 = never), label.
const PAIR_EXPIRY: [(u64, &str); 5] = [
    (0, "Never"),
    (3600, "In 1 hour"),
    (86400, "In 24 hours"),
    (604800, "In 7 days"),
    (2592000, "In 30 days"),
];

fn pair_elevated(role: usize) -> bool {
    role >= 2
}

fn device_caption(v: &serde_json::Value, now_secs: i64) -> String {
    let role = match v.get("role").and_then(serde_json::Value::as_str) {
        Some("viewer") => "Viewer",
        Some("agent") => "Agent",
        Some("operator") => "Operator",
        Some("admin") => "Admin",
        Some(other) => other,
        None => "",
    };
    let used = match v.get("last_used_at").and_then(serde_json::Value::as_str) {
        Some(at) => {
            let rel = crate::rest::relative_when(at, now_secs);
            if rel.is_empty() || rel == "now" {
                "used now".to_owned()
            } else {
                format!("used {rel} ago")
            }
        }
        None => "never used".to_owned(),
    };
    let expires = v
        .get("expires_at")
        .and_then(serde_json::Value::as_str)
        .and_then(|at| {
            // "2026-12-23T…" -> "expires Dec 23" (v1 locale
            // short date; month/day are in the wire string).
            let month: usize = at.get(5..7)?.parse().ok()?;
            let day: u32 = at.get(8..10)?.parse().ok()?;
            let name = [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ]
            .get(month.wrapping_sub(1))?;
            Some(format!("expires {name} {day}"))
        });
    [
        Some(role.to_owned()).filter(|r| !r.is_empty()),
        Some(used),
        expires,
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ")
}

fn parse_devices(result: &serde_json::Value, now_secs: i64) -> Vec<DeviceRow> {
    result
        .get("tokens")
        .and_then(serde_json::Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|r| r.get("label").and_then(serde_json::Value::as_str) != Some("bootstrap"))
                .map(|r| DeviceRow {
                    id: r
                        .get("id")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    label: r
                        .get("label")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    caption: device_caption(r, now_secs),
                    role: r
                        .get("role")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    revoked: r
                        .get("revoked")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn parse_registry(result: &serde_json::Value) -> Vec<RegistryAgent> {
    result
        .get("agents")
        .and_then(serde_json::Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|r| {
                    r.get("id")
                        .and_then(serde_json::Value::as_str)
                        .is_some_and(|id| !id.is_empty())
                })
                .map(|r| {
                    let get = |k: &str| {
                        r.get(k)
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or_default()
                            .to_owned()
                    };
                    let publisher = r
                        .get("authors")
                        .and_then(serde_json::Value::as_array)
                        .map(|authors| {
                            authors
                                .iter()
                                .filter_map(serde_json::Value::as_str)
                                .map(|a| a.split('<').next().unwrap_or_default().trim().to_owned())
                                .filter(|a| !a.is_empty() && !a.contains('@'))
                                .collect::<Vec<_>>()
                                .join(", ")
                        })
                        .unwrap_or_default();
                    RegistryAgent {
                        id: get("id"),
                        name: {
                            let name = get("name");
                            if name.is_empty() { get("id") } else { name }
                        },
                        version: get("version"),
                        description: get("description"),
                        publisher,
                        installable: r.get("install").is_some_and(|v| !v.is_null()),
                        unavailable_reason: get("unavailable_reason"),
                        looks_like: r
                            .get("looks_like")
                            .and_then(serde_json::Value::as_str)
                            .filter(|v| !v.is_empty())
                            .map(str::to_owned),
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

/// "Reaches Studio, Laptop and Mini" (v1 `reachText`).
fn reach_text(names: &[String]) -> String {
    match names.len() {
        0 => "this machine".to_owned(),
        1 => names[0].clone(),
        2 | 3 => format!(
            "{} and {}",
            names[..names.len() - 1].join(", "),
            names[names.len() - 1]
        ),
        n => format!("{} and {} other machines", names[0], n - 1),
    }
}

/// The schedule editor (v1 ScheduleEditor.tsx): the draft
/// being edited, the copy it was opened from (dirty check +
/// outside-change adoption), and the When preview. Text
/// fields live beside it in `Settings::schedule_edits`
/// (0 name, 1 prompt, 2 timing primary, 3 timing secondary)
/// so `text_input` can borrow them directly.
pub struct ScheduleEditor {
    /// Existing schedule id; `None` = creating.
    pub id: Option<String>,
    /// `ScheduleDraft` as JSON; structural picks edit it,
    /// text fields fold in at `editor_draft`.
    pub draft: serde_json::Value,
    /// Draft as opened/last saved; `None` while creating
    /// (always dirty, v1).
    pub saved: Option<serde_json::Value>,
    /// When choice: daily/weekdays/days/every_hours/
    /// after_finish/once/cron (v1 `Preset`); weekly presets
    /// stay what was picked.
    pub preset: String,
    pub more_open: bool,
    pub saving: bool,
    pub error: Option<String>,
    /// `schedules.preview` answer: next times + timing
    /// error; `None` until it lands (v1 paints no tiles).
    pub preview: Option<(Vec<String>, Option<String>)>,
    /// Delete confirm is showing (v1 delete dialog, keep
    /// sessions preselected).
    pub confirming_delete: bool,
    /// Kit TimePicker columns showing under the time
    /// field (v1 TimeHero popover; in-flow here, the
    /// popover seam is owed repo-wide).
    pub time_picker_open: bool,
}

/// Draft fields an update sends (v1 `draftOf`): everything
/// else on the stored schedule stays the daemon's.
const DRAFT_KEYS: [&str; 16] = [
    "name",
    "prompt",
    "pre_run_check",
    "script",
    "project_id",
    "provider",
    "model",
    "effort",
    "permission_mode",
    "machine",
    "timing",
    "time_zone",
    "thread_policy",
    "delivery",
    "missed",
    "enabled",
];

/// The editor draft of a stored schedule (v1 `draftOf`,
/// minus the cross-machine project/machine translation —
/// this build talks to the home daemon only).
pub fn draft_of(schedule: &serde_json::Value) -> serde_json::Value {
    let mut draft = serde_json::Map::new();
    for key in DRAFT_KEYS {
        if let Some(value) = schedule.get(key) {
            draft.insert(key.to_owned(), value.clone());
        }
    }
    draft
        .entry("delivery".to_owned())
        .or_insert_with(|| serde_json::json!("queue"));
    serde_json::Value::Object(draft)
}

/// The draft a duplicate creates (v1 `duplicateSchedule`,
/// schedules/store.ts): the stored schedule's draft
/// fields, renamed "{name} copy" and paused, so it never
/// runs twice by accident. Identity/run/repo marks ride
/// in `draft_of`'s exclusion, exactly as an update's
/// draft drops them; the project stays the schedule's
/// own (this build talks to the home daemon only, so
/// v1's cross-machine `listedProject` translation has
/// nothing to translate).
#[must_use]
pub fn duplicate_draft(schedule: &serde_json::Value) -> serde_json::Value {
    let mut draft = draft_of(schedule);
    let name = schedule
        .get("name")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    draft["name"] = serde_json::json!(format!("{name} copy"));
    draft["enabled"] = serde_json::json!(false);
    draft
}

/// How long until a run (v1 `countdown`, schedules/
/// format.ts): "in 5 min", "in 3 h 12 min", "in 14 h",
/// "in 3 days"; "now" within the minute. `None` when
/// the stamp does not parse (v1 paints no countdown
/// without a next run; an unparseable one is not a
/// next run this build can name).
#[must_use]
pub fn schedule_countdown(next: &str, now_unix: i64) -> Option<String> {
    let at = crate::rest::rfc3339_secs(next)?;
    // v1 rounds to the nearest minute.
    let minutes = (at - now_unix + 30).div_euclid(60);
    if minutes < 1 {
        return Some("now".to_owned());
    }
    if minutes < 60 {
        return Some(format!("in {minutes} min"));
    }
    let hours = minutes / 60;
    let rest = minutes % 60;
    if hours < 10 {
        return Some(if rest > 0 {
            format!("in {hours} h {rest} min")
        } else {
            format!("in {hours} h")
        });
    }
    if hours < 48 {
        return Some(format!("in {} h", (minutes + 30) / 60));
    }
    Some(format!("in {} days", (minutes + 720) / 1440))
}

/// v1 `presetOf`: weekly Mon-Fri reads weekdays.
pub fn preset_of(timing: &serde_json::Value) -> String {
    let kind = timing
        .get("kind")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("weekly");
    if kind == "weekly" {
        let mut days: Vec<u64> = timing
            .get("days")
            .and_then(serde_json::Value::as_array)
            .map(|days| days.iter().filter_map(serde_json::Value::as_u64).collect())
            .unwrap_or_default();
        days.sort_unstable();
        if days == [1, 2, 3, 4, 5] {
            return "weekdays".to_owned();
        }
        return "days".to_owned();
    }
    kind.to_owned()
}

/// "09:00" -> "9:00 AM" (v1 `clockLabel`, 12-hour form).
pub fn clock_label(time: &str) -> String {
    let mut parts = time.split(':');
    let hour: u32 = parts.next().and_then(|h| h.parse().ok()).unwrap_or(0);
    let minute = parts.next().unwrap_or("00");
    let suffix = if hour >= 12 { "PM" } else { "AM" };
    let hour12 = if hour.is_multiple_of(12) {
        12
    } else {
        hour % 12
    };
    format!("{hour12}:{minute} {suffix}")
}

/// v1 kit `parseTime`: "HH:MM" clamped to 00:00-23:59,
/// unreadable parts read 0.
#[must_use]
pub fn parse_time(value: &str) -> (u32, u32) {
    let mut parts = value.split(':');
    let clamp = |part: Option<&str>, max: i64| {
        part.and_then(|part| part.parse::<i64>().ok())
            .map_or(0, |n| n.clamp(0, max))
            .try_into()
            .unwrap_or(0)
    };
    (clamp(parts.next(), 23), clamp(parts.next(), 59))
}

/// Next Computer choice on a cycle press (v1
/// `MachinePicker` items in order): This computer, each
/// other member machine as `fixed {machine_id, name}`,
/// Any computer that's online, wrapping. With no other
/// machine it toggles home/any as before; a fixed pick
/// whose machine left the network cycles to any.
#[must_use]
pub fn next_schedule_machine(
    machine: &serde_json::Value,
    others: &[(String, String)],
) -> serde_json::Value {
    let kind = machine
        .get("kind")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("home");
    match kind {
        "home" => match others.first() {
            Some((id, name)) => {
                serde_json::json!({"kind": "fixed", "machine_id": id, "name": name})
            }
            None => serde_json::json!({"kind": "any"}),
        },
        "fixed" => {
            let current = machine
                .get("machine_id")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();
            match others.iter().position(|(id, _)| id == current) {
                Some(index) => match others.get(index + 1) {
                    Some((id, name)) => {
                        serde_json::json!({"kind": "fixed", "machine_id": id, "name": name})
                    }
                    None => serde_json::json!({"kind": "any"}),
                },
                None => serde_json::json!({"kind": "any"}),
            }
        }
        _ => serde_json::json!({"kind": "home"}),
    }
}

/// One account choice for the schedule editor's Agent
/// row (v1 `pickerTabs` account tab, narrowed to the
/// draft's agent): wire instance, painted name, and
/// whether picking it would open sign-in instead
/// (v1 `accountNeedsSignIn`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleAccount {
    pub instance: String,
    pub name: String,
    pub needs_sign_in: bool,
}

/// The draft agent's accounts in v1 `accountsOfKind`
/// order: the CLI account (`default`) first, then named
/// accounts in list order. No listed account still
/// offers the implicit CLI account (v1 `pickerTabs`
/// fallback entry, "CLI account").
#[must_use]
pub fn schedule_account_choices(
    accounts: &[crate::features::LimitAccount],
    kind: &str,
) -> Vec<ScheduleAccount> {
    let own: Vec<&crate::features::LimitAccount> =
        accounts.iter().filter(|a| a.kind == kind).collect();
    if own.is_empty() {
        return vec![ScheduleAccount {
            instance: "default".to_owned(),
            name: "CLI account".to_owned(),
            needs_sign_in: false,
        }];
    }
    let cli =
        |a: &crate::features::LimitAccount| a.instance.as_deref().is_none_or(|i| i == "default");
    own.iter()
        .filter(|a| cli(a))
        .chain(own.iter().filter(|a| !cli(a)))
        .map(|a| {
            let instance = a.instance.clone().unwrap_or_else(|| "default".to_owned());
            let name = if instance == "default" {
                "CLI account".to_owned()
            } else if a.name.trim().is_empty() {
                "Account unavailable".to_owned()
            } else {
                a.name.clone()
            };
            ScheduleAccount {
                needs_sign_in: instance != "default"
                    && crate::features::has_sign_in(kind)
                    && matches!(a.status.as_str(), "needs_sign_in" | "signed_out"),
                instance,
                name,
            }
        })
        .collect()
}

/// Next account on a cycle press: v1 picking a
/// needs-sign-in tab opens its sign-in sheet instead of
/// picking it (`selectAccountTab`), so the cycle skips
/// those; a current instance the list no longer names
/// (removed account) cycles to the first pickable one,
/// never silently staying on the stale instance. `None`
/// when nothing else is pickable.
#[must_use]
pub fn next_schedule_account(choices: &[ScheduleAccount], current: &str) -> Option<String> {
    let pickable: Vec<&ScheduleAccount> = choices.iter().filter(|c| !c.needs_sign_in).collect();
    if pickable.len() < 2 && pickable.iter().any(|c| c.instance == current) {
        return None;
    }
    match pickable.iter().position(|c| c.instance == current) {
        Some(index) => pickable
            .get((index + 1) % pickable.len())
            .map(|c| c.instance.clone()),
        None => pickable.first().map(|c| c.instance.clone()),
    }
}

const DAY_NAMES: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

fn timing_days(timing: &serde_json::Value) -> Vec<u64> {
    match timing.get("kind").and_then(serde_json::Value::as_str) {
        Some("daily") => (0..7).collect(),
        _ => {
            let mut days: Vec<u64> = timing
                .get("days")
                .and_then(serde_json::Value::as_array)
                .map(|days| days.iter().filter_map(serde_json::Value::as_u64).collect())
                .unwrap_or_default();
            days.sort_unstable();
            days.dedup();
            days
        }
    }
}

/// `text` cut at the last whole word that fits `max`
/// UTF-16 units, with "\u{2026}" (v1 schedules `fitWords`):
/// words end at spaces and at the hyphens of names like
/// "koko-website-redesign"; a separator never ends the
/// line, and a character at the cut goes whole or not
/// at all.
pub fn fit_words(text: &str, max: usize) -> String {
    if text.encode_utf16().count() <= max {
        return text.to_owned();
    }
    let room = crate::text::grapheme_prefix_within_units(text, max.saturating_sub(1).max(1));
    let end = room.rfind([' ', '-']).unwrap_or(0);
    let cut = if end > 0 { &room[..end] } else { room };
    format!(
        "{}\u{2026}",
        cut.trim_end_matches([' ', '\u{b7}', ',', '-'])
    )
}

/// v1 `timingShort`: the list's second line.
pub fn timing_short(timing: &serde_json::Value) -> String {
    let text = |key: &str| {
        timing
            .get(key)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
    };
    match text("kind") {
        "once" => format!("Once, {}", full_when(text("at"))),
        "every_hours" => {
            let hours = timing
                .get("hours")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(1);
            if hours == 1 {
                "Every hour".to_owned()
            } else {
                format!("Every {hours} hours")
            }
        }
        "after_finish" => {
            let minutes = timing
                .get("minutes")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(1);
            if minutes == 1 {
                "1 min after it finishes".to_owned()
            } else {
                format!("{minutes} min after it finishes")
            }
        }
        "daily" => format!("Every day at {}", clock_label(text("time"))),
        "weekly" => {
            let days = timing_days(timing);
            let at = clock_label(text("time"));
            if days.len() == 7 {
                format!("Every day at {at}")
            } else if days == [1, 2, 3, 4, 5] {
                format!("Weekdays at {at}")
            } else if days == [0, 6] {
                format!("Weekends at {at}")
            } else if days.len() == 1 {
                format!("{}s at {at}", DAY_NAMES[(days[0] % 7) as usize])
            } else {
                let short: Vec<&str> = days
                    .iter()
                    .map(|day| &DAY_NAMES[(day % 7) as usize][..3])
                    .collect();
                format!("{} at {at}", short.join(", "))
            }
        }
        _ => "Custom timing".to_owned(),
    }
}

/// v1 `timingPhrase` (summary detail), cron lines that do
/// not read as days+time keep their words.
pub fn timing_phrase(timing: &serde_json::Value) -> String {
    let text = |key: &str| {
        timing
            .get(key)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
    };
    match text("kind") {
        "once" => format!("once on {}", full_when(text("at"))),
        "every_hours" => {
            let hours = timing
                .get("hours")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(1);
            if hours == 1 {
                "every hour".to_owned()
            } else {
                format!("every {hours} hours")
            }
        }
        "after_finish" => {
            let minutes = timing
                .get("minutes")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(1);
            if minutes == 1 {
                "1 minute after each run finishes".to_owned()
            } else {
                format!("{minutes} minutes after each run finishes")
            }
        }
        "cron" => format!("on the cron line \u{201c}{}\u{201d}", text("expr").trim()),
        _ => {
            let days = timing_days(timing);
            let at = clock_label(text("time"));
            if days.len() == 7 {
                format!("every day at {at}")
            } else if days == [1, 2, 3, 4, 5] {
                format!("every weekday at {at}")
            } else if days == [0, 6] {
                format!("every weekend at {at}")
            } else if days.is_empty() {
                "on no days yet".to_owned()
            } else {
                let names: Vec<&str> = days
                    .iter()
                    .map(|day| DAY_NAMES[(day % 7) as usize])
                    .collect();
                format!("every {} at {at}", names.join(" and "))
            }
        }
    }
}

/// v1 `daysCaption` under the day pills.
pub fn days_caption(days: &[u64]) -> String {
    if days.is_empty() {
        return "Pick at least one day".to_owned();
    }
    if days.len() == 7 {
        return "Every day".to_owned();
    }
    if days == [1, 2, 3, 4, 5] {
        return "Every weekday".to_owned();
    }
    if days == [0, 6] {
        return "Every weekend".to_owned();
    }
    let names: Vec<String> = days
        .iter()
        .map(|day| format!("{}s", DAY_NAMES[(day % 7) as usize]))
        .collect();
    match names.len() {
        1 => names[0].clone(),
        2 => format!("{} and {}", names[0], names[1]),
        _ => format!(
            "{}, and {}",
            names[..names.len() - 1].join(", "),
            names[names.len() - 1]
        ),
    }
}

/// Editor timing text fields for a timing: primary +
/// secondary (once date + time; else time/cron/hours/
/// minutes + empty).
fn timing_fields(timing: &serde_json::Value) -> (String, String) {
    let text = |key: &str| {
        timing
            .get(key)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let num = |key: &str, fallback: u64| {
        timing
            .get(key)
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(fallback)
            .to_string()
    };
    match text("kind").as_str() {
        "once" => once_fields(&text("at")),
        "every_hours" => (num("hours", 1), String::new()),
        "after_finish" => (num("minutes", 30), String::new()),
        "cron" => (text("expr"), String::new()),
        _ => (text("time"), String::new()),
    }
}

/// v1 `localParts`: a once instant as the reader's
/// local date + HH:MM fields. Unparseable keeps the
/// empty date / 09:00 stand-ins.
fn once_fields(at: &str) -> (String, String) {
    let Some(secs) = crate::features::parse_iso_unix(at) else {
        return (String::new(), "09:00".to_owned());
    };
    let offset = rune::LocalTime::at(secs.saturating_mul(1000)).offset;
    once_fields_at(at, offset)
}

/// [`once_fields`] at a fixed offset east of UTC, for
/// pinned-zone tests.
fn once_fields_at(at: &str, offset: i32) -> (String, String) {
    let Some(secs) = crate::features::parse_iso_unix(at) else {
        return (String::new(), "09:00".to_owned());
    };
    let local = rune::LocalTime::at_offset(secs.saturating_mul(1000), offset);
    (
        format!("{:04}-{:02}-{:02}", local.year, local.month, local.day),
        format!("{:02}:{:02}", local.hour, local.minute),
    )
}

/// The once instant a typed local date + HH:MM names
/// (v1 `new Date(\`{date}T{time}:00\`).toISOString()`),
/// spelled as a UTC stamp; `None` when the fields do
/// not read as a date/time, so the caller keeps the
/// old timing as v1's invalid guard does. Overflow
/// rolls like JS `Date` (Feb 30 -> Mar 2, 24:00 ->
/// next midnight); a wall time inside a DST gap
/// resolves to the first instant at or past it.
fn once_instant(date: &str, time: &str) -> Option<String> {
    once_instant_at(date, time, |secs| {
        rune::LocalTime::at(secs.saturating_mul(1000)).offset
    })
}

/// [`once_instant`] with the zone offset supplied, for
/// pinned-zone tests.
fn once_instant_at(date: &str, time: &str, offset_at: impl Fn(i64) -> i32) -> Option<String> {
    let mut date_parts = date.trim().split('-');
    let (year, month, day) = (
        date_parts.next()?.parse::<i64>().ok()?,
        date_parts.next()?.parse::<i64>().ok()?,
        date_parts.next()?.parse::<i64>().ok()?,
    );
    if date_parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let (hour, minute) = time.trim().split_once(':')?;
    let (hour, minute) = (hour.parse::<i64>().ok()?, minute.parse::<i64>().ok()?);
    if !(0..=24).contains(&hour) || !(0..=59).contains(&minute) {
        return None;
    }
    // Days from civil (Howard Hinnant); overflow days
    // roll into the next month as JS `Date` rolls.
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let wall = days * 86_400 + hour * 3600 + minute * 60;
    let mut candidates = [wall; 3];
    let mut at = wall;
    for slot in &mut candidates {
        at = wall - i64::from(offset_at(at));
        *slot = at;
    }
    let at = candidates
        .into_iter()
        .filter(|&at| at + i64::from(offset_at(at)) >= wall)
        .min()
        .unwrap_or(wall);
    Some(crate::daemon::rfc3339_utc(at))
}

/// Folds the timing text fields back into a timing (the
/// structural parts — days, interval anchor — ride along).
fn timing_from_fields(
    preset: &str,
    timing: &serde_json::Value,
    primary: &str,
    secondary: &str,
) -> serde_json::Value {
    let mut timing = timing.clone();
    match preset {
        "once" => {
            // Date + time as typed are the reader's
            // local wall clock (v1 `new Date(...)`);
            // unreadable fields keep the old timing.
            if let Some(at) = once_instant(primary, secondary) {
                timing = serde_json::json!({"kind": "once", "at": at});
            }
        }
        "every_hours" => {
            let hours: u64 = primary.trim().parse().unwrap_or(1);
            let from = timing
                .get("from")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned();
            timing = serde_json::json!({"kind": "every_hours", "hours": hours, "from": from});
        }
        "after_finish" => {
            let minutes: u64 = primary.trim().parse().unwrap_or(30);
            timing = serde_json::json!({"kind": "after_finish", "minutes": minutes});
        }
        "cron" => {
            timing = serde_json::json!({"kind": "cron", "expr": primary.trim()});
        }
        _ => {
            if timing.get("kind").and_then(serde_json::Value::as_str) == Some("daily")
                || timing_days(&timing).len() == 7
            {
                timing = serde_json::json!({"kind": "daily", "time": primary.trim()});
            } else {
                let days = timing_days(&timing);
                timing =
                    serde_json::json!({"kind": "weekly", "days": days, "time": primary.trim()});
            }
        }
    }
    timing
}

/// Now (+ `days`) as an RFC 3339 UTC stamp, for interval
/// anchors and the once default (v1 `new Date()`).
fn now_stamp(days: i64) -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0))
        + days * 86_400;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Civil from days (Howard Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// Tomorrow at a carried HH:MM on the reader's clock
/// (v1 `timingFor` once arm), as a UTC stamp.
fn once_tomorrow(now: i64, time: &str) -> Option<String> {
    once_tomorrow_at(now, time, |secs| {
        rune::LocalTime::at(secs.saturating_mul(1000)).offset
    })
}

/// [`once_tomorrow`] with the zone offset supplied,
/// for pinned-zone tests.
fn once_tomorrow_at(now: i64, time: &str, offset_at: impl Fn(i64) -> i32) -> Option<String> {
    let tomorrow = now + 86_400;
    let local = rune::LocalTime::at_offset(tomorrow.saturating_mul(1000), offset_at(tomorrow));
    let date = format!("{:04}-{:02}-{:02}", local.year, local.month, local.day);
    once_instant_at(&date, time, offset_at)
}

/// v1 `timingFor`: the timing a When choice starts with,
/// carrying the time of day over.
fn timing_for(preset: &str, from: &serde_json::Value) -> serde_json::Value {
    let time = match from.get("kind").and_then(serde_json::Value::as_str) {
        Some("daily" | "weekly") => from
            .get("time")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("09:00")
            .to_owned(),
        // v1 `timeOf`: the once instant's local clock.
        Some("once") => from
            .get("at")
            .and_then(serde_json::Value::as_str)
            .map(|at| once_fields(at).1)
            .unwrap_or_else(|| "09:00".to_owned()),
        _ => "09:00".to_owned(),
    };
    match preset {
        "once" => {
            // v1: tomorrow's local date at the carried
            // clock (`new Date(now + 86400e3)` then
            // `setHours`), spelled as a UTC instant.
            let at =
                once_tomorrow(crate::daemon::now_unix(), &time).unwrap_or_else(|| now_stamp(1));
            serde_json::json!({"kind": "once", "at": at})
        }
        "every_hours" => {
            let hours = match from.get("kind").and_then(serde_json::Value::as_str) {
                Some("every_hours") => from
                    .get("hours")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(1),
                Some("after_finish") => (from
                    .get("minutes")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(60)
                    / 60)
                    .max(1),
                _ => 1,
            };
            serde_json::json!({"kind": "every_hours", "hours": hours, "from": now_stamp(0)})
        }
        "after_finish" => {
            let minutes = match from.get("kind").and_then(serde_json::Value::as_str) {
                Some("after_finish") => from
                    .get("minutes")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(30),
                Some("every_hours") => {
                    from.get("hours")
                        .and_then(serde_json::Value::as_u64)
                        .unwrap_or(1)
                        * 60
                }
                _ => 30,
            };
            serde_json::json!({"kind": "after_finish", "minutes": minutes})
        }
        "daily" => serde_json::json!({"kind": "daily", "time": time}),
        "weekdays" => {
            serde_json::json!({"kind": "weekly", "days": [1, 2, 3, 4, 5], "time": time})
        }
        "cron" => {
            if from.get("kind").and_then(serde_json::Value::as_str) == Some("cron") {
                return from.clone();
            }
            let mut parts = time.split(':');
            let hour: u32 = parts.next().and_then(|h| h.parse().ok()).unwrap_or(9);
            let minute: u32 = parts.next().and_then(|m| m.parse().ok()).unwrap_or(0);
            serde_json::json!({"kind": "cron", "expr": format!("{minute} {hour} * * 1-5")})
        }
        _ => {
            let days = if from.get("kind").and_then(serde_json::Value::as_str) == Some("weekly") {
                timing_days(from)
            } else {
                vec![1]
            };
            serde_json::json!({"kind": "weekly", "days": days, "time": time})
        }
    }
}

/// Theme studio sheet (v1 `ThemeStudioSheet`): edit/create
/// a custom theme with live window preview, or import a
/// share code / theme JSON. The draft colors live in
/// `draft`; the hex text fields override per-field when
/// they hold a valid `#rrggbb` (v1 ColorField commits on
/// valid hex, invalid text just marks the field).
pub struct ThemeSheet {
    /// Import body instead of the editor.
    pub import: bool,
    /// Creating from a preset (name gets " Custom", id is
    /// slugged from the name) vs editing a custom theme.
    pub is_new: bool,
    /// Name the sheet opened with (edit title / delete).
    pub initial_name: String,
    pub initial_id: String,
    /// Variant the stored custom theme lives under; the
    /// draft variant may flip in the sheet before delete.
    pub initial_variant: crate::theme::Variant,
    pub draft: crate::theme::ThemeDef,
    pub name: TextEdit,
    /// Six hex fields in v1 order (Background..Highlight).
    pub hex: Vec<TextEdit>,
    /// Expanded color field (quick swatches + HSL sliders).
    pub open_color: Option<usize>,
    pub error: Option<String>,
    pub import_text: TextEdit,
    pub import_name: TextEdit,
}

/// Create-from-preset vs edit-custom (clippy: no raw bool
/// params in this crate).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThemeSheetKind {
    Create,
    Edit,
}

impl ThemeSheet {
    fn edit(initial: crate::theme::ThemeDef, kind: ThemeSheetKind) -> Self {
        let is_new = kind == ThemeSheetKind::Create;
        let name = if is_new {
            format!("{} Custom", initial.name)
        } else {
            initial.name.clone()
        };
        let hex = initial
            .colors()
            .iter()
            .map(|rgb| TextEdit::new(crate::theme::hex_string(*rgb)))
            .collect();
        Self {
            import: false,
            is_new,
            initial_name: initial.name.clone(),
            initial_id: initial.id.clone(),
            initial_variant: initial.variant,
            draft: initial,
            name: TextEdit::new(&name),
            hex,
            open_color: None,
            error: None,
            import_text: TextEdit::default(),
            import_name: TextEdit::default(),
        }
    }

    fn import() -> Self {
        let mut sheet = Self::edit(
            crate::theme::ThemeDef::from(crate::theme::find(
                crate::theme::DEFAULT_ID,
                crate::theme::Variant::Dark,
            )),
            ThemeSheetKind::Create,
        );
        sheet.import = true;
        sheet
    }

    /// The draft as it would save/preview: name from the
    /// field (blank reads "Custom theme" in preview, v1),
    /// valid hex fields over the stored colors, id slugged
    /// from the name for a new theme.
    pub fn draft_def(&self) -> crate::theme::ThemeDef {
        let mut def = self.draft.clone();
        let name = self.name.text.trim();
        def.name = if name.is_empty() {
            "Custom theme".to_owned()
        } else {
            name.to_owned()
        };
        if self.is_new {
            def.id = crate::theme::slug(&def.name);
            def.custom_file = None;
        }
        for (index, field) in self.hex.iter().enumerate() {
            let text = field.text.trim();
            let with_hash = if text.starts_with('#') || text.is_empty() {
                text.to_owned()
            } else {
                format!("#{text}")
            };
            if let Some(rgb) = crate::theme::parse_hex6(&with_hash) {
                def.set_color(index, rgb);
            }
        }
        def.category = crate::theme::Category::Custom;
        def.builtin = false;
        def
    }

    /// Sets one draft color and its hex field together
    /// (swatch / HSL slider commits, v1 ColorField).
    pub fn set_color(&mut self, index: usize, rgb: u32) {
        self.draft.set_color(index, rgb);
        if let Some(field) = self.hex.get_mut(index) {
            *field = TextEdit::new(crate::theme::hex_string(rgb));
        }
    }
}

/// Settings + requests + schedules state. Field names track
/// the v1 daemon settings keys they patch.
/// A recorded chord held for confirmation: it
/// conflicts with another command (`replace`), a
/// built-in, or layout typing (v1 Keyboard
/// `Pending`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KbPending {
    /// Command being rebound.
    pub id: &'static str,
    /// The recorded chord.
    pub chord: crate::keybindings::Chord,
    /// Warning copy painted on the row.
    pub message: String,
    /// Conflicting command a replace unassigns.
    pub replace: Option<&'static str>,
}

pub struct Settings {
    pub open: bool,
    pub schedules_open: bool,
    pub requests_open: bool,
    pub tab: usize,
    pub query: TextEdit,
    // General
    pub default_provider: usize,
    pub default_permission: usize,
    /// Open General select popover (v1 kit Select,
    /// settings surface); `None` = closed. Session-only.
    pub select_menu: Option<SelectMenu>,
    /// Highlighted option in the open popover (v1
    /// `active`): opens on the selected option, arrows
    /// clamp at the ends, Enter/Space pick it.
    pub select_active: usize,
    /// Snapshot behind a dynamic select popover
    /// (Projects pane): (value, label) options, the
    /// selected index at open, the target project id
    /// for cleanup writes, and the trigger-centre
    /// offset from the pane anchor the pane computed
    /// (its row presence varies). Session-only.
    pub select_options: Vec<(String, String)>,
    pub select_selected: usize,
    pub select_target: String,
    pub select_center: f32,
    /// Trigger width + extra right inset beyond the
    /// row's 19 pad (r58: compact/centred triggers —
    /// compaction threshold, quiet hours — are not the
    /// 190 right-aligned shape), and the trigger key
    /// focus returns to on a keyboard close/pick (v1
    /// kit Select `focusTrigger`).
    pub select_width: f32,
    pub select_right: f32,
    pub select_trigger: String,
    pub worktrees_default: bool,
    pub fetch_base_branch: bool,
    pub automatic_worktree_cleanup: bool,
    pub generate_titles: bool,
    /// Daemon `title_provider` (v1 Title agent): `None`
    /// = the thread's own agent (wire null); a kind the
    /// seeded rail does not name is kept verbatim so the
    /// trigger paints it and a pick can still clear it.
    pub title_provider: Option<String>,
    /// Daemon `acp_idle_limit` (v1 Stop silent agents);
    /// absent/null/unknown reads `provider_default`
    /// (acpIdleLimit.ts `acpIdleLimit`).
    pub acp_idle_limit: String,
    /// Global notes home (v1 notes/home.ts): false =
    /// shared across environments, true = separate per
    /// environment; persisted in `notes-preferences.json`
    /// beside the device prefs, never the daemon doc.
    pub global_notes_separate: bool,
    /// Daemon `older_after` (v1 Auto-settle inactive
    /// threads); `None` = field absent from the settings
    /// document, so the row stays hidden exactly as v1
    /// (`s.older_after !== undefined`). Present-but-null
    /// reads as the daemon default `seven_days`.
    pub older_after: Option<String>,
    /// Daemon `archive_settled_after` (v1 Archive settled
    /// threads); same presence rule, default `never`.
    pub archive_settled_after: Option<String>,
    /// Daemon `thread_cleanup` map (v1 Settings >
    /// Projects, per-project settle cleanup), mirrored
    /// from the held document by `apply_doc` so the pane
    /// paints the daemon's values and seeded scenes paint
    /// the all-off defaults. Writes merge into this map
    /// and, live, into the held document for
    /// `settings.update` (see `set_thread_cleanup`).
    pub thread_cleanup: serde_json::Value,
    /// Projects pane selected project (v1 `projectId`
    /// state): daemon id live, project name for seeded
    /// rows whose id is empty; empty = first project.
    pub cleanup_project: String,
    /// Build-output folders field draft (v1 FolderRow
    /// local state, keyed by project there).
    pub cleanup_folders: TextEdit,
    /// Selection key `cleanup_folders` was seeded for;
    /// a mismatch re-seeds from the cleanup map.
    pub cleanup_folders_for: String,
    pub tell_agents_about_koko: bool,
    pub ask_before_close: bool,
    pub wrap_lines: bool,
    // Appearance
    pub theme: usize, // 0 Light, 1 Dark, 2 System
    /// Color themes (v1 theme studio): per-variant active
    /// ids, persisted in `theme-studio.json` live only.
    pub theme_studio: crate::theme::ThemeState,
    /// Window backdrops per variant (theme-studio.json
    /// `backgrounds`), loaded live only.
    pub backgrounds: crate::background::BackgroundState,
    /// Background image import path field (transient).
    pub background_image_path: TextEdit,
    /// Appearance sub-page (v1 APPEARANCE_PAGES): 0 All,
    /// 1 Theme (opens here), 2 Background, 3 Interface,
    /// 4 Workspace.
    pub appearance_page: usize,
    /// Color-theme picker filter: 0 All, 1 Koko, 2 Editor,
    /// 3 Minimal, 4 Custom.
    pub theme_category: usize,
    /// Picker variant being edited; `None` follows the
    /// current mode (v1 target state syncs to the variant).
    pub theme_target: Option<crate::theme::Variant>,
    /// Theme studio sheet; `None` = closed.
    pub theme_sheet: Option<ThemeSheet>,
    /// Window-material variant being edited; `None` follows
    /// the current mode.
    pub window_variant: Option<crate::theme::Variant>,
    /// Window material per variant, `[dark, light]` (v1
    /// `appearance.window`); loaded live from
    /// `appearance.json`, seeded scenes keep the solid
    /// reference state.
    pub window_material: [VariantMaterial; 2],
    /// Advanced disclosure per variant, `[dark, light]`
    /// (v1 `advancedOpen`, session-only).
    pub material_advanced_open: [bool; 2],
    pub icon_pack: usize,
    /// Animated icons (v1 `motion.iconAnimation` device
    /// pref, on unless literally false; the icon-motion
    /// paint itself is still owed, the choice persists).
    pub icon_animation: bool,
    /// Transcript density (v1 `transcript.density`):
    /// 0 all, 1 hide-successful, 2 hide-all, 3 minimal.
    /// The transcript filter consumer is still owed;
    /// the choice persists and paints in onboarding.
    pub transcript_density: usize,
    /// Default diff layout is side-by-side (v1
    /// `diff.settings.layout`); the dock store owns the
    /// whole object, this mirrors the layout for paint
    /// before the dock loads live.
    pub diff_layout_split: bool,
    pub mask_sensitive: bool,
    pub typeset_math: bool,
    pub autosave: bool,
    /// Autosave idle delay ms (v1
    /// `editor.autosaveDelayMs`, normalized 500..=10000).
    pub autosave_delay_ms: u32,
    pub composer_style: usize,
    /// Translucent composer (v1 `composer.translucent`
    /// pref, default on; row lives in Composer style).
    pub composer_translucent: bool,
    // Notifications
    pub notifications: bool,
    /// `notifications_needs_you_only` (#1480): skip
    /// finished turns, approvals/questions/failures alert.
    pub notifications_needs_you_only: bool,
    pub badge_count: bool,
    pub terminal_notifications: bool,
    /// Local pull-follow prefs (quiet hours + per-event
    /// switches + auto-follow, #1466); device-local file,
    /// loaded live in setup, defaults in seeded scenes.
    pub notify: crate::features::NotifyPrefs,
    /// Last notify-prefs save failure, named in the pane.
    pub notify_error: Option<String>,
    /// Send-test-notification failure line (v1 toast
    /// "Check notification access…"); `None` until a
    /// test post finds no OS backend.
    pub notification_test_error: Option<String>,
    // Agents
    pub auto_update_harnesses: bool,
    pub check_harness_versions: bool,
    pub ask_deadlines: bool,
    pub max_active_children: usize,
    // Background
    pub save_power_on_battery: bool,
    pub keep_awake_while_working: bool,
    /// Generic switch rows on the remaining panes, by table index.
    pub extra: Vec<bool>,
    // Machines (v1 settings/Machines.tsx "Your network")
    /// Sidebar machine filter (v1 nav `machineFilter`):
    /// `None` = all machines. Written by the sidebar menu
    /// (rest `machine_menu`); the lists fold through
    /// `State::thread_on_machine`/`project_on_machine` over
    /// the `crate::machines_rpc` filter core.
    pub machine_filter: Option<String>,
    /// `settings.network.keep_reachable` from the daemon
    /// document; `None` where the document does not report
    /// it (older daemon: the row stays hidden, v1
    /// `reachableRow` null).
    pub keep_reachable: Option<bool>,
    /// `settings.network.keep_network_data` (v1: on unless
    /// explicitly off); `None` where the document has no
    /// network section (the row stays hidden).
    pub keep_network_data: Option<bool>,
    /// `network.status.follow_updates` (v1 Machines >
    /// Updates "Keep all machines on the same version");
    /// `None` until a status answer is folded into this
    /// slot — the switch paints disabled meanwhile, as v1
    /// does while `following` is undefined. Seam owed in
    /// the status fold (docs/machines-rpc.md).
    pub follow_updates: Option<bool>,
    /// Background sync is Light (v1
    /// `koko.machines.backgroundSync`, per-device; Full is
    /// the default). The terminal-link gate it feeds is
    /// federation work, still owed.
    pub background_sync_light: bool,
    /// Balance new threads across machines (v1
    /// `koko.machines.balance` `enabled`, per-device
    /// opt-in). The balancing pick itself is federation
    /// work, still owed.
    pub balance_enabled: bool,
    /// Per-machine balancing weights (v1 balance `weights`;
    /// absent = Normal, Normal is never stored).
    pub balance_weights: Vec<(String, String)>,
    /// Storage > Terminal command history: the clear
    /// confirm is showing (v1 `confirming`).
    pub history_confirming: bool,
    /// A `terminals.history.clear` press is awaiting its
    /// settle (v1 `clearing` busy guard).
    pub history_clearing: bool,
    /// Last `storage.stats` answer; `None` = sizes not
    /// read yet (v1 loading "…" values).
    pub storage: Option<crate::storage_rpc::StorageStats>,
    /// The stats read refused (v1 error line under
    /// Reclaim space while no sizes are held).
    pub storage_error: bool,
    /// A `storage.reclaim` press is awaiting its settle
    /// (v1 `starting` busy guard).
    pub storage_starting: bool,
    /// `daemon.info` features carry `storage.worktrees.v1`
    /// (v1 a29d4c6 `supportsStorageWorktrees`); the
    /// Worktrees section paints only then.
    pub worktrees_supported: bool,
    /// Last `storage.worktrees` answer; `None` = not read
    /// yet (v1 loading line under the total row).
    pub worktrees: Option<Vec<crate::storage_rpc::Worktree>>,
    /// The worktrees read refused (v1 error line).
    pub worktrees_error: bool,
    /// Project filter; `None` = All projects (v1 `ALL`).
    pub wt_project: Option<String>,
    /// Show filter: 0 All, 1 Can be freed, 2 Kept.
    pub wt_show: usize,
    /// Free-up confirm dialog open (v1 `confirming`).
    pub wt_confirming: bool,
    /// A `storage.worktrees.free` press is awaiting its
    /// settle (v1 `freeing` busy guard).
    pub wt_freeing: bool,
    /// Last free-up outcome line (v1 `outcome`).
    pub wt_outcome: Option<String>,
    /// Free-up refusal kept in the dialog (v1 toasts;
    /// no toast surface here, as with history clear).
    pub wt_free_error: Option<String>,
    /// Path whose `cleanup.worktree.usage` measure is in
    /// flight; sizes fill one at a time (v1 effect).
    pub wt_measuring: Option<String>,
    /// Storage > Reset Koko dialog step (v1 FactoryReset).
    pub reset_step: ResetStep,
    /// Typed confirmation word (v1 `typed`).
    pub reset_typed: TextEdit,
    /// Busy phase label while the reset runs.
    pub reset_phase: Option<&'static str>,
    /// Reset failure kept in the dialog (v1 `error`).
    pub reset_error: Option<String>,
    /// Last `computer.status` answer; `None` = not read
    /// yet (v1 "Checking…" Driver row).
    pub computer: Option<crate::computer_rpc::ComputerStatus>,
    /// The status read refused with nothing held.
    pub computer_error: bool,
    /// Pals saved memories + Settings > Memory
    /// (v1 6b5042c; src/pals_memory.rs).
    pub memory: crate::pals_memory::MemoryState,
    /// `daemon.info` facts for About (v1 About.tsx
    /// Daemon/Protocol/Host/Data rows); empty/0 until
    /// info lands, painted "…" meanwhile.
    pub daemon_version: String,
    pub daemon_protocol: u64,
    pub daemon_host: String,
    pub daemon_data_dir: String,
    /// Agent-providers sub-page (v1 AGENT_PAGES): 0 Agents
    /// (opens here), 1 Models, 2 Behavior, 3 Coordinator,
    /// 4 Updates.
    pub agent_page: usize,
    /// Kind whose executable path the chevron revealed.
    pub expanded_path: Option<String>,
    /// `disabled_providers` from the daemon document;
    /// `None` until it lands (switches stay hidden, v1).
    pub disabled_providers: Option<Vec<String>>,
    /// Harness whose update check is in flight / its note.
    pub checking: Option<String>,
    pub check_note: Option<(String, String)>,
    /// `daemon.info` features carry `acp.agents.v1`;
    /// `None` until info lands (v1 paints nothing under
    /// Installed), `Some(false)` = the "More agents"
    /// update row, never a registry read.
    pub acp_supported: Option<bool>,
    /// `daemon.info.environment_id` (pairing invitation).
    pub environment_id: String,
    /// ACP registry catalog; `None` = not read yet.
    pub registry: Option<Vec<RegistryAgent>>,
    pub registry_error: Option<String>,
    pub registry_requested: bool,
    pub registry_query: TextEdit,
    pub registry_all: bool,
    /// Muse Code API-key draft (v1 ApiKeyRow local state;
    /// cleared on save, never painted unmasked).
    pub muse_key: TextEdit,
    /// OMP profile fields (v1 `ProfileField` local state,
    /// primary.tsx): `naming` shows the name field before
    /// a name is saved; the draft seeds from the stored
    /// value (`*_for` is the value it seeded from, v1's
    /// remount key). Default-profile and project-override
    /// fields keep separate state.
    pub omp_naming: bool,
    pub omp_name: TextEdit,
    pub omp_name_for: String,
    pub omp_project_naming: bool,
    pub omp_project_name: TextEdit,
    pub omp_project_name_for: String,
    /// Project-overrides disclosure + chosen project path
    /// (v1 `OmpProfiles` expanded/project; empty path =
    /// first project, v1's initial state).
    pub omp_overrides_open: bool,
    pub omp_project: String,
    /// Registry id awaiting install confirmation / in flight.
    pub install_confirm: Option<String>,
    pub installing: Option<String>,
    /// Registry ids installed this session (Added label
    /// until the re-read lands).
    pub added_agents: Vec<String>,
    // Compaction (Behavior page, settings.compaction)
    pub compaction_idle: String,
    pub compaction_tokens: Vec<(String, u64)>,
    pub compaction_background: Vec<String>,
    pub compaction_start: u64,
    pub compaction_details: bool,
    // Paired devices
    /// `access.tokens.list` rows; `None` = loading.
    pub devices: Option<Vec<DeviceRow>>,
    pub devices_error: Option<String>,
    pub devices_requested: bool,
    pub show_revoked: bool,
    /// `access.exposure.get` tailscale reach; `None` =
    /// unknown/unsupported (strip fact hidden, v1).
    pub exposure_tailscale: Option<bool>,
    /// Full exposure fact for the pair dialog; the strip
    /// reads `exposure_tailscale` alone.
    pub exposure: Option<ExposureInfo>,
    /// `access_write` scope from daemon.info (v1
    /// deviceAccess): gates dialog mutations.
    pub access_writes: bool,
    /// Pair-a-device dialog; `None` = closed.
    pub pair: Option<PairDialog>,
    /// Pair dialog address field (kept beside the dialog
    /// so text_input can borrow it directly).
    pub pair_address: TextEdit,
    /// Onboarding Connect live pairing link (v1
    /// ConnectScene `inviteText`); `None` until an
    /// invitation settles at a non-loopback address.
    pub onboard_invite: Option<String>,
    /// Onboarding invitation in flight (v1 `qrBusy`:
    /// spinner in the QR tile).
    pub onboard_invite_busy: bool,
    /// Onboarding invitation already attempted this flow
    /// (v1 effect runs once per mount).
    pub onboard_invite_tried: bool,
    // Tools (MCP gateway)
    pub tools: Option<McpView>,
    pub tools_error: Option<String>,
    pub tools_found: Option<Vec<McpFound>>,
    pub tools_found_error: Option<String>,
    pub tools_requested: bool,
    /// Busy key: "" / "gateway" / server name.
    pub tools_busy: String,
    pub tools_sheet: Option<ToolSheet>,
    pub tools_edits: Vec<TextEdit>,
    /// Tools page search (v1 43caa04 `query`): filters
    /// saved + found servers; Escape / the field x clear.
    pub tools_query: TextEdit,
    /// Poll deadlines (frame clock seconds) for the
    /// devices (5s) / exposure (10s) re-reads.
    pub devices_due: f64,
    pub exposure_due: f64,
    /// Media-rewrite re-read deadline (v1 Storage 4s
    /// interval while `media_rewrite.done` is false);
    /// 0 = disarmed, armed on first sight of a moving
    /// rewrite so tab entry does not double-read.
    pub storage_poll_due: f64,
    pub schedules: Vec<ScheduleRow>,
    pub open_schedule: Option<usize>,
    /// Past runs of the open schedule; `None` = loading
    /// (v1 `PastRuns` state).
    pub schedule_runs: Option<Vec<ScheduleRun>>,
    /// Older runs exist past the 50 shown (v1 945bf8c).
    pub schedule_runs_older: bool,
    /// Past-runs load failure line, when the ask refused.
    pub schedule_runs_error: Option<String>,
    /// Schedule id the runs above belong to / were asked
    /// for; stale answers for another schedule drop.
    pub schedule_runs_for: Option<String>,
    /// Open schedule editor / new-schedule form.
    pub schedule_editor: Option<ScheduleEditor>,
    /// Settled schedule toast waiting for the shell's
    /// notice pill (v1 `toast('Copy created, paused')`);
    /// drained by the SettingsCall fold in main.
    pub schedule_notice: Option<String>,
    /// Editor text fields: name, prompt, timing primary
    /// (time/cron/date/hours/minutes), timing secondary
    /// (once time).
    pub schedule_edits: Vec<TextEdit>,
    /// Home daemon time zone from `schedules.list`, for new
    /// schedules (v1 store `timeZone`).
    pub schedules_time_zone: String,
    /// Composer accounts as last read for the schedule
    /// editor (v1 composer store `accounts`); empty until
    /// `providers.accounts.list` lands, and a refused read
    /// keeps the held list (v1 `readAccounts` catch).
    pub schedule_accounts: Vec<crate::features::LimitAccount>,
    /// Suggested automations hidden by "Not now" for this
    /// run only (v1 store.ts `suggestionsHidden`).
    pub suggestions_hidden: bool,
    /// Suggested template ids dismissed for good (v1
    /// `dismissedSuggestions`, persisted beside the
    /// device prefs in `schedules-suggestions.json`).
    pub dismissed_suggestions: Vec<String>,
    /// Dismissals file, set live only; `None` in seeded
    /// scenes/tests, where dismissals stay in memory.
    pub suggestions_path: Option<std::path::PathBuf>,
    pub account_sel: usize,
    /// Account Projects checklist open (v1 ProjectsDialog);
    /// checked project paths are the dialog's local set
    /// until Save writes `project_accounts`.
    pub account_projects_open: bool,
    pub account_projects_checked: Vec<String>,
    /// Daemon `update_track` is `dev` (v1 About.tsx;
    /// absent/`stable` paints Stable).
    pub update_track_dev: bool,
    /// Device-local prefs file (`device-prefs.json`),
    /// set by `load_device_prefs` live only; `None` in
    /// seeded scenes/tests, where device-local switches
    /// record locally and write nothing.
    pub device_prefs_path: Option<std::path::PathBuf>,
    /// About > Release history expanded entry
    /// (v1 ReleaseHistorySection open state).
    pub release_open: Option<String>,
    /// Appearance file (`appearance.json`, v1
    /// settings/appearance.ts v3 shape), set by
    /// `load_appearance` live only; `None` in seeded
    /// scenes/tests, where theme picks write nothing.
    pub appearance_path: Option<std::path::PathBuf>,
    /// Rebindable shortcuts (v1 `koko.keybindings`
    /// in device-prefs.json; src/keybindings.rs).
    pub keybindings: crate::keybindings::Bindings,
    /// Interface size (v1 `shell/uiZoom.ts`, device
    /// pref `ui.zoom`): one of `UI_ZOOM_STEPS`,
    /// applied in the root view via `Cx::zoom`.
    pub ui_zoom: f32,
    /// Keyboard recorder target command id.
    pub kb_recording: Option<&'static str>,
    /// Recorded chord awaiting Replace/Use-anyway.
    pub kb_pending: Option<KbPending>,
    /// Recorder refusal copy for the recording row.
    pub kb_error: Option<String>,
    /// Last daemon `settings.get`/`settings.update` document;
    /// `None` in seeded scenes (patches record locally only).
    pub doc: Option<serde_json::Value>,
    /// Document the held doc was edited from (`base`).
    pub base_doc: Option<serde_json::Value>,
    /// Queued daemon writes for `poll` to drain.
    pub outbox: Vec<Out>,
    /// Daemon-shaped patch log: `key=value` per control change.
    pub patches: Vec<String>,
    pub requests: Vec<Request>,
    /// Typed answer on the front question/form card.
    pub request_custom: TextEdit,
    /// Approval id `request_custom` belongs to.
    pub request_custom_for: String,
    /// Kept question drafts (v1 questionDrafts store).
    pub question_drafts: Vec<QuestionDraft>,
    /// Drafts were loaded from disk (live only): only then
    /// do changes persist back.
    pub drafts_loaded: bool,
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
            select_menu: None,
            select_active: 0,
            select_options: Vec::new(),
            select_selected: 0,
            select_target: String::new(),
            select_center: 0.0,
            select_width: 190.0,
            select_right: 0.0,
            select_trigger: String::new(),
            worktrees_default: false,
            fetch_base_branch: true,
            automatic_worktree_cleanup: false,
            generate_titles: true,
            title_provider: None,
            acp_idle_limit: "provider_default".to_owned(),
            global_notes_separate: false,
            older_after: None,
            archive_settled_after: None,
            thread_cleanup: serde_json::json!({}),
            cleanup_project: String::new(),
            cleanup_folders: TextEdit::default(),
            cleanup_folders_for: String::new(),
            tell_agents_about_koko: true,
            ask_before_close: true,
            wrap_lines: true,
            theme: 2, // System, v1 default
            theme_studio: crate::theme::ThemeState::default(),
            backgrounds: crate::background::BackgroundState::default(),
            background_image_path: TextEdit::default(),
            appearance_page: 1,
            theme_category: 0,
            theme_target: None,
            theme_sheet: None,
            window_variant: None,
            window_material: [VariantMaterial::SEEDED; 2],
            material_advanced_open: [false; 2],
            icon_pack: 0,
            icon_animation: true,
            transcript_density: 0,
            diff_layout_split: false,
            mask_sensitive: false,
            typeset_math: true,
            autosave: false,
            autosave_delay_ms: crate::dock::AUTOSAVE_DEFAULT_MS,
            composer_style: 0,
            composer_translucent: true,
            notifications: false,
            notifications_needs_you_only: false,
            badge_count: true,
            terminal_notifications: true,
            notify: crate::features::NotifyPrefs::default(),
            notify_error: None,
            notification_test_error: None,
            auto_update_harnesses: false,
            check_harness_versions: true,
            ask_deadlines: true,
            max_active_children: 4,
            save_power_on_battery: false,
            keep_awake_while_working: true,
            extra: (0..24).map(|i| i != 9).collect(), // 9: daemon auto-update off
            machine_filter: None,
            keep_reachable: None,
            keep_network_data: None,
            follow_updates: None,
            background_sync_light: false,
            balance_enabled: false,
            balance_weights: Vec::new(),
            history_confirming: false,
            history_clearing: false,
            storage: None,
            memory: crate::pals_memory::MemoryState::default(),
            storage_error: false,
            storage_starting: false,
            worktrees_supported: false,
            worktrees: None,
            worktrees_error: false,
            wt_project: None,
            wt_show: 0,
            wt_confirming: false,
            wt_freeing: false,
            wt_outcome: None,
            wt_free_error: None,
            wt_measuring: None,
            reset_step: ResetStep::Closed,
            reset_typed: TextEdit::default(),
            reset_phase: None,
            reset_error: None,
            computer: None,
            computer_error: false,
            daemon_version: String::new(),
            daemon_protocol: 0,
            daemon_host: String::new(),
            daemon_data_dir: String::new(),
            agent_page: 0,
            expanded_path: None,
            disabled_providers: None,
            checking: None,
            check_note: None,
            acp_supported: None,
            environment_id: String::new(),
            registry: None,
            registry_error: None,
            registry_requested: false,
            registry_query: TextEdit::default(),
            registry_all: false,
            muse_key: TextEdit::default(),
            omp_naming: false,
            omp_name: TextEdit::default(),
            omp_name_for: String::new(),
            omp_project_naming: false,
            omp_project_name: TextEdit::default(),
            omp_project_name_for: String::new(),
            omp_overrides_open: false,
            omp_project: String::new(),
            install_confirm: None,
            installing: None,
            added_agents: Vec::new(),
            compaction_idle: "when_you_return".to_owned(),
            compaction_tokens: Vec::new(),
            compaction_background: Vec::new(),
            compaction_start: 75,
            compaction_details: false,
            devices: None,
            devices_error: None,
            devices_requested: false,
            show_revoked: false,
            exposure_tailscale: None,
            exposure: None,
            access_writes: false,
            pair: None,
            pair_address: TextEdit::default(),
            onboard_invite: None,
            onboard_invite_busy: false,
            onboard_invite_tried: false,
            tools: None,
            tools_error: None,
            tools_found: None,
            tools_found_error: None,
            tools_requested: false,
            tools_busy: String::new(),
            tools_sheet: None,
            tools_edits: Vec::new(),
            tools_query: TextEdit::default(),
            devices_due: 0.0,
            exposure_due: 0.0,
            storage_poll_due: 0.0,
            schedules: seed_schedules(),
            open_schedule: None,
            schedule_runs: None,
            schedule_runs_older: false,
            schedule_runs_error: None,
            schedule_runs_for: None,
            schedule_editor: None,
            schedule_notice: None,
            schedule_edits: vec![TextEdit::default(); 4],
            schedules_time_zone: String::new(),
            schedule_accounts: Vec::new(),
            suggestions_hidden: false,
            dismissed_suggestions: Vec::new(),
            suggestions_path: None,
            account_sel: 0,
            account_projects_open: false,
            account_projects_checked: Vec::new(),
            update_track_dev: false,
            device_prefs_path: None,
            keybindings: crate::keybindings::Bindings::default(),
            ui_zoom: 1.0,
            kb_recording: None,
            kb_pending: None,
            kb_error: None,
            release_open: None,
            appearance_path: None,
            doc: None,
            base_doc: None,
            outbox: Vec::new(),
            patches: Vec::new(),
            requests: Vec::new(),
            request_custom: TextEdit::default(),
            request_custom_for: String::new(),
            question_drafts: Vec::new(),
            drafts_loaded: false,
            answered: Vec::new(),
        }
    }
}

/// A declined question's typed answer on its way back to
/// the composer (v1 2919c24).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclinedReturn {
    pub key: String,
    pub thread_id: String,
    pub lines: Vec<String>,
    pub attachments: Vec<QuestionDraftAttachment>,
}

/// Which General select popover is open (v1 kit
/// Select on the settings surface). The remaining
/// cycle-on-press selects keep their press until
/// their popover lands the same way.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SelectMenu {
    /// New threads > Default agent.
    DefaultAgent,
    /// New threads > Default permissions.
    DefaultPermission,
    /// Threads > Auto-settle inactive threads.
    OlderAfter,
    /// Threads > Archive settled threads.
    ArchiveSettledAfter,
    /// Threads > Title agent.
    TitleAgent,
    /// Threads > Stop silent agents.
    AcpIdleLimit,
    /// Notes > Global notes.
    GlobalNotes,
    /// Projects > Project picker (dynamic options).
    ProjectPick,
    /// Projects > Auto-settle inactive threads.
    ProjectOlderAfter,
    /// Projects > Settle threads.
    ProjectSettleAfter,
    /// Models > OMP profiles > Default profile source.
    OmpProfile,
    /// Models > OMP profiles > Project picker.
    OmpProject,
    /// Models > OMP profiles > Project profile source.
    OmpProjectProfile,
    /// Behavior > Compaction > Compact idle threads.
    CompactionIdle,
    /// Behavior > Compaction > per-agent threshold
    /// (target = agent kind).
    CompactionThreshold,
    /// Behavior > Compaction > Start preparing at.
    CompactionStart,
    /// Notifications > Pull requests > Quiet from.
    QuietFrom,
    /// Notifications > Pull requests > Quiet until.
    QuietUntil,
    /// Accounts > Compact idle threads (target =
    /// agent kind).
    AccountIdle,
    /// Storage > Worktrees project filter.
    StorageProject,
    /// Behavior > Delegation > Active agents per
    /// thread (v1 NumberField 1..16; popover here
    /// instead of the old cycle press).
    MaxAgents,
}

impl SelectMenu {
    /// Option count behind the popover.
    fn len(self) -> usize {
        match self {
            Self::DefaultAgent => AGENTS.len(),
            Self::DefaultPermission => PERMISSION_LABELS.len(),
            Self::OlderAfter => OLDER_AFTER_CHOICES.len(),
            Self::ArchiveSettledAfter => ARCHIVE_SETTLED_AFTER_CHOICES.len(),
            Self::TitleAgent => AGENTS.len() + 1,
            Self::AcpIdleLimit => ACP_IDLE_LIMIT_CHOICES.len(),
            Self::GlobalNotes => 2,
            // Dynamic menus carry their options in
            // `Settings::select_options`; see
            // `select_len`.
            Self::ProjectPick
            | Self::ProjectOlderAfter
            | Self::ProjectSettleAfter
            | Self::OmpProfile
            | Self::OmpProject
            | Self::OmpProjectProfile
            | Self::CompactionIdle
            | Self::CompactionThreshold
            | Self::CompactionStart
            | Self::QuietFrom
            | Self::QuietUntil
            | Self::AccountIdle
            | Self::StorageProject
            | Self::MaxAgents => 0,
        }
    }

    pub(crate) fn dynamic(self) -> bool {
        matches!(
            self,
            Self::ProjectPick
                | Self::ProjectOlderAfter
                | Self::ProjectSettleAfter
                | Self::OmpProfile
                | Self::OmpProject
                | Self::OmpProjectProfile
                | Self::CompactionIdle
                | Self::CompactionThreshold
                | Self::CompactionStart
                | Self::QuietFrom
                | Self::QuietUntil
                | Self::AccountIdle
                | Self::StorageProject
                | Self::MaxAgents
        )
    }

    /// Trigger element key for a static menu (focus
    /// return); dynamic menus snapshot theirs at the
    /// press, since one variant serves many rows.
    fn trigger_key(self) -> &'static str {
        match self {
            Self::DefaultAgent => "settings-default-agent",
            Self::DefaultPermission => "settings-permissions",
            Self::OlderAfter => "settings-older-after",
            Self::ArchiveSettledAfter => "settings-archive-settled-after",
            Self::TitleAgent => "settings-title-agent",
            Self::AcpIdleLimit => "settings-acp-idle-limit",
            Self::GlobalNotes => "settings-global-notes",
            _ => "",
        }
    }
}

/// Index of a settle wire value in its choices; an
/// absent or unknown value paints the first choice,
/// as the settle row trigger already did.
fn settle_index(choices: &[(&str, &str)], current: Option<&str>) -> usize {
    current
        .and_then(|v| choices.iter().position(|(value, _)| *value == v))
        .unwrap_or(0)
}

impl Settings {
    pub fn tab_label(&self) -> &'static str {
        TABS[self.tab.min(TABS.len() - 1)].label
    }

    pub(crate) fn patch(&mut self, key: &str, value: &str) {
        self.patches.push(format!("{key}={value}"));
        if let Some(doc) = &mut self.doc {
            // Local/device rows have no daemon field:
            // queue a doc write only when the patch
            // actually changed the document.
            let before = doc.clone();
            apply_patch_to_doc(doc, key, value);
            if *doc != before {
                self.outbox.push(Out::SettingsDoc);
            }
        }
        // Device-local switches (v1 app.json / shell
        // persist, never daemon settings) write through
        // to `device-prefs.json` once loaded live.
        // Appearance (v1 setAppearance): theme choice
        // persists in the appearance file, never the
        // daemon doc; seeded scenes write nothing.
        if key == "appearance"
            && matches!(value, "light" | "dark" | "system")
            && let Some(path) = self.appearance_path.clone()
            && let Err(reason) = save_appearance(&path, value)
        {
            eprintln!("appearance not saved: {reason}");
        }
        if let Some((pref_key, pref_value)) = device_pref(key, value)
            && let Some(path) = self.device_prefs_path.clone()
            && let Err(reason) = save_device_pref(&path, pref_key, pref_value)
        {
            eprintln!("device preference {pref_key} not saved: {reason}");
        }
    }

    /// Trigger press (v1 Select onClick): opens the
    /// popover highlighting the selected option, or
    /// closes it when already open on this trigger.
    pub fn toggle_select_menu(&mut self, menu: SelectMenu) {
        if self.select_menu == Some(menu) {
            self.select_menu = None;
            return;
        }
        self.select_active = match menu {
            SelectMenu::DefaultAgent => self.default_provider,
            SelectMenu::DefaultPermission => self.default_permission,
            SelectMenu::OlderAfter => {
                settle_index(&OLDER_AFTER_CHOICES, self.older_after.as_deref())
            }
            SelectMenu::ArchiveSettledAfter => settle_index(
                &ARCHIVE_SETTLED_AFTER_CHOICES,
                self.archive_settled_after.as_deref(),
            ),
            SelectMenu::TitleAgent => self.title_agent_index(),
            SelectMenu::AcpIdleLimit => {
                settle_index(&ACP_IDLE_LIMIT_CHOICES, Some(&self.acp_idle_limit))
            }
            SelectMenu::GlobalNotes => usize::from(self.global_notes_separate),
            // Dynamic menus open through
            // `toggle_dynamic_select_menu` only.
            _ => self.select_selected,
        };
        self.select_trigger = menu.trigger_key().to_owned();
        self.select_menu = Some(menu);
    }

    /// Painted option labels behind the open popover,
    /// in order — the type-ahead seam (r57 dynamic,
    /// r58 static too): dynamic menus snapshot theirs,
    /// static menus read the same tables the view
    /// paints, so the two can never drift.
    pub fn select_labels(&self) -> Vec<String> {
        let Some(menu) = self.select_menu else {
            return Vec::new();
        };
        if menu.dynamic() {
            return self
                .select_options
                .iter()
                .map(|(_, label)| label.clone())
                .collect();
        }
        match menu {
            SelectMenu::DefaultAgent => AGENTS.iter().map(|a| (*a).to_owned()).collect(),
            SelectMenu::DefaultPermission => {
                PERMISSION_LABELS.iter().map(|a| (*a).to_owned()).collect()
            }
            SelectMenu::OlderAfter => OLDER_AFTER_CHOICES
                .iter()
                .map(|(_, l)| (*l).to_owned())
                .collect(),
            SelectMenu::ArchiveSettledAfter => ARCHIVE_SETTLED_AFTER_CHOICES
                .iter()
                .map(|(_, l)| (*l).to_owned())
                .collect(),
            SelectMenu::TitleAgent => std::iter::once("Thread's agent".to_owned())
                .chain(AGENTS.iter().map(|a| (*a).to_owned()))
                .collect(),
            SelectMenu::AcpIdleLimit => ACP_IDLE_LIMIT_CHOICES
                .iter()
                .map(|(_, l)| (*l).to_owned())
                .collect(),
            SelectMenu::GlobalNotes => vec![
                "Shared across environments".to_owned(),
                "Separate per environment".to_owned(),
            ],
            _ => Vec::new(),
        }
    }

    /// Option count behind the open popover.
    fn select_len(&self, menu: SelectMenu) -> usize {
        if menu.dynamic() {
            self.select_options.len()
        } else {
            menu.len()
        }
    }

    /// Trigger press for a dynamic select (Projects
    /// pane, v1 kit Select): snapshots the options,
    /// selected index, cleanup target and anchor
    /// offset, or closes when already open here.
    pub fn toggle_dynamic_select_menu(
        &mut self,
        menu: SelectMenu,
        options: Vec<(String, String)>,
        selected: usize,
        target: String,
        center: f32,
    ) {
        self.toggle_dynamic_select_menu_sized(
            menu, options, selected, target, center, 190.0, 0.0, "",
        );
    }

    /// Dynamic toggle for a trigger that is not the
    /// 190 right-aligned shape (r58): `width` is the
    /// trigger width (popup paints width + 20), `right`
    /// the extra inset of its right edge beyond the
    /// row's 19 pad, `trigger` its element key for
    /// focus return. Re-pressing the same trigger
    /// closes; a different row of the same menu (the
    /// per-agent compaction thresholds share one
    /// variant) reopens on that row instead.
    #[expect(
        clippy::too_many_arguments,
        reason = "the dynamic snapshot seam; a struct would only rename it"
    )]
    pub fn toggle_dynamic_select_menu_sized(
        &mut self,
        menu: SelectMenu,
        options: Vec<(String, String)>,
        selected: usize,
        target: String,
        center: f32,
        width: f32,
        right: f32,
        trigger: &str,
    ) {
        if self.select_menu == Some(menu) && self.select_trigger == trigger {
            self.select_menu = None;
            return;
        }
        self.select_selected = selected.min(options.len().saturating_sub(1));
        self.select_active = self.select_selected;
        self.select_options = options;
        self.select_target = target;
        self.select_center = center;
        self.select_width = width;
        self.select_right = right;
        self.select_trigger = trigger.to_owned();
        self.select_menu = Some(menu);
    }

    /// Highlight move (v1 `move`): clamps at both
    /// ends, never wraps. `step` is -1, +1, or the
    /// Home/End extremes passed as `isize::MIN/MAX`
    /// sentinels folded by the clamp.
    pub fn move_select_active(&mut self, step: isize) {
        let Some(menu) = self.select_menu else {
            return;
        };
        let last = self.select_len(menu).saturating_sub(1);
        self.select_active = self
            .select_active
            .saturating_add_signed(step.clamp(-64, 64))
            .min(last);
    }

    /// Option pick (v1 `pick`/`commit`): closes, and
    /// patches the daemon document only when the
    /// value actually changed.
    pub fn pick_select(&mut self, index: usize) {
        let Some(menu) = self.select_menu.take() else {
            return;
        };
        if index >= self.select_len(menu) {
            return;
        }
        match menu {
            SelectMenu::DefaultAgent if index != self.default_provider => {
                self.default_provider = index;
                self.patch("default_provider", AGENTS[index]);
            }
            SelectMenu::DefaultPermission if index != self.default_permission => {
                self.default_permission = index;
                self.patch("default_permission_mode", PERMISSION_LABELS[index]);
            }
            SelectMenu::OlderAfter
                if index != settle_index(&OLDER_AFTER_CHOICES, self.older_after.as_deref()) =>
            {
                let next = OLDER_AFTER_CHOICES[index].0;
                self.older_after = Some(next.to_owned());
                self.patch("older_after", next);
            }
            SelectMenu::ArchiveSettledAfter
                if index
                    != settle_index(
                        &ARCHIVE_SETTLED_AFTER_CHOICES,
                        self.archive_settled_after.as_deref(),
                    ) =>
            {
                let next = ARCHIVE_SETTLED_AFTER_CHOICES[index].0;
                self.archive_settled_after = Some(next.to_owned());
                self.patch("archive_settled_after", next);
            }
            SelectMenu::TitleAgent => {
                let next = (index > 0).then(|| AGENT_KINDS[index - 1].to_owned());
                if next != self.title_provider {
                    let wire = next.clone().unwrap_or_default();
                    self.title_provider = next;
                    self.patch("title_provider", &wire);
                }
            }
            SelectMenu::AcpIdleLimit
                if index != settle_index(&ACP_IDLE_LIMIT_CHOICES, Some(&self.acp_idle_limit)) =>
            {
                let next = ACP_IDLE_LIMIT_CHOICES[index].0;
                self.acp_idle_limit = next.to_owned();
                self.patch("acp_idle_limit", next);
            }
            SelectMenu::GlobalNotes if (index == 1) != self.global_notes_separate => {
                self.global_notes_separate = index == 1;
                self.patch(
                    "global_notes",
                    if self.global_notes_separate {
                        "separate"
                    } else {
                        "shared"
                    },
                );
                self.save_global_notes_home();
            }
            SelectMenu::ProjectPick => {
                let value = self.select_options[index].0.clone();
                if value != self.cleanup_project {
                    self.cleanup_project = value;
                    self.cleanup_folders_for = String::new();
                }
            }
            SelectMenu::ProjectOlderAfter if index != self.select_selected => {
                let pid = self.select_target.clone();
                // Index 0 is inherit: v1 deletes the key.
                let patch = if index == 0 {
                    serde_json::json!({ "older_after": null })
                } else {
                    serde_json::json!({ "older_after": self.select_options[index].0 })
                };
                self.set_thread_cleanup(&pid, &patch);
            }
            SelectMenu::ProjectSettleAfter if index != self.select_selected => {
                let pid = self.select_target.clone();
                let value = self.select_options[index].0.clone();
                self.set_thread_cleanup(&pid, &serde_json::json!({ "settle_after": value }));
            }
            SelectMenu::OmpProfile if index != self.select_selected => {
                self.pick_omp_profile(None, index);
            }
            SelectMenu::OmpProjectProfile if index != self.select_selected => {
                let path = self.select_target.clone();
                self.pick_omp_profile(Some(&path), index);
            }
            SelectMenu::OmpProject => {
                let value = self.select_options[index].0.clone();
                if value != self.omp_project {
                    self.omp_project = value;
                    // v1 ProfileField remounts per
                    // project: naming/draft reset.
                    self.omp_project_naming = false;
                    self.omp_project_name = TextEdit::default();
                    self.omp_project_name_for = String::new();
                }
            }
            SelectMenu::CompactionIdle if index != self.select_selected => {
                let next = self.select_options[index].0.clone();
                self.compaction_idle = next.clone();
                self.patch("compaction.idle", &next);
            }
            SelectMenu::CompactionThreshold if index != self.select_selected => {
                let kind = self.select_target.clone();
                let value = self.select_options[index].0.clone();
                self.compaction_tokens.retain(|(k, _)| k != &kind);
                if let Ok(n) = value.parse::<u64>() {
                    self.compaction_tokens.push((kind.clone(), n));
                }
                // Empty value = Default: the patch
                // clears the kind (apply_patch_to_doc).
                self.patch("compaction.auto_compact_tokens", &format!("{kind}={value}"));
            }
            SelectMenu::CompactionStart if index != self.select_selected => {
                if let Ok(next) = self.select_options[index].0.parse::<u64>() {
                    self.compaction_start = next;
                    self.patch("compaction.background_start_percent", &next.to_string());
                }
            }
            SelectMenu::QuietFrom | SelectMenu::QuietUntil if index != self.select_selected => {
                #[expect(clippy::cast_possible_truncation, reason = "hour index < 24")]
                let hour = index as u8;
                if menu == SelectMenu::QuietFrom {
                    self.notify.quiet.start = hour;
                } else {
                    self.notify.quiet.end = hour;
                }
                save_notify(self);
            }
            SelectMenu::AccountIdle if index != self.select_selected => {
                let kind = self.select_target.clone();
                let value = self.select_options[index].0.clone();
                // Empty value = Use default: deletes the
                // instance key (v1 setAccountIdleCompaction
                // null leg).
                self.account_set_idle(&kind, (!value.is_empty()).then_some(value.as_str()));
            }
            SelectMenu::MaxAgents if index != self.select_selected => {
                if let Ok(next) = self.select_options[index].0.parse::<usize>()
                    && (1..=16).contains(&next)
                {
                    self.max_active_children = next;
                    self.patch("max_active_children", &next.to_string());
                }
            }
            SelectMenu::StorageProject => {
                let value = self.select_options[index].0.clone();
                let next = (!value.is_empty()).then_some(value);
                // Value-compare, not index: a stored
                // project that left the list highlights
                // All projects, and picking it must clear.
                if next != self.wt_project {
                    self.wt_project = next;
                    self.wt_outcome = None;
                }
            }
            _ => {}
        }
    }

    /// Title-agent option index: 0 = Thread's agent,
    /// then the seeded rail; an unknown saved kind
    /// highlights 0 (its trigger still paints the kind).
    fn title_agent_index(&self) -> usize {
        self.title_provider
            .as_deref()
            .and_then(|kind| AGENT_KINDS.iter().position(|k| *k == kind))
            .map_or(0, |i| i + 1)
    }

    /// Persist the global-notes home (v1
    /// `setGlobalNotesHome`): `notes-preferences.json`
    /// `{globalHome}` beside the device prefs, temp +
    /// rename; seeded scenes (no path) write nothing.
    /// The shared-home notes routing across
    /// environments is owed with multi-environment
    /// support; this build has the one bundled daemon.
    fn save_global_notes_home(&self) {
        let Some(path) = self
            .device_prefs_path
            .as_ref()
            .and_then(|p| p.parent())
            .map(|root| root.join("notes-preferences.json"))
        else {
            return;
        };
        let value = if self.global_notes_separate {
            "separate"
        } else {
            "shared"
        };
        let doc = serde_json::json!({ "globalHome": value });
        let tmp = path.with_extension("json.tmp");
        let saved = path
            .parent()
            .map(std::fs::create_dir_all)
            .transpose()
            .and_then(|_| std::fs::write(&tmp, doc.to_string()))
            .and_then(|()| std::fs::rename(&tmp, &path));
        if let Err(reason) = saved {
            eprintln!("global notes home not saved: {reason}");
        }
    }

    /// Edit `providers[kind]` in the held document (v1
    /// `updateProviderSettings` / makeDefault legacy leg):
    /// siblings survive, an absent provider starts from
    /// v1's `{env: {}}`, and a real change queues the
    /// whole-document `settings.update`. No document
    /// (seeded) records the patch only.
    fn edit_provider(
        &mut self,
        kind: &str,
        patch: &str,
        edit: impl FnOnce(&mut serde_json::Map<String, serde_json::Value>),
    ) {
        self.patches.push(patch.to_owned());
        let Some(doc) = &mut self.doc else {
            return;
        };
        let before = doc.clone();
        if let Some(obj) = doc.as_object_mut() {
            let providers = obj
                .entry("providers".to_owned())
                .or_insert_with(|| serde_json::json!({}));
            if let Some(providers) = providers.as_object_mut() {
                let provider = providers
                    .entry(kind.to_owned())
                    .or_insert_with(|| serde_json::json!({"env": {}}));
                if let Some(provider) = provider.as_object_mut() {
                    edit(provider);
                }
            }
        }
        if *doc != before {
            self.outbox.push(Out::SettingsDoc);
        }
    }

    /// Make the terminal login the provider default (v1
    /// makeDefault: a terminal presence writes
    /// `default_account: null`). Already default is v1's
    /// no-op: there is always one default.
    pub(crate) fn account_make_default(&mut self, kind: &str) {
        if account_is_default(self.doc.as_ref(), kind) {
            return;
        }
        self.edit_provider(
            kind,
            &format!("account_default:{kind}=default"),
            |provider| {
                provider.insert("default_account".to_owned(), serde_json::Value::Null);
            },
        );
    }

    /// Save/remove a provider API key (v1 `ApiKeyRow`
    /// write via `updateProviderSettings`): the key is a
    /// variable of the provider's environment in the
    /// daemon document, which the daemon keeps in its
    /// secret store. Siblings survive; the patch record
    /// names only the variable, never the value. A blank
    /// save is v1's disabled button: nothing writes.
    pub(crate) fn set_provider_api_key(
        &mut self,
        kind: &str,
        variable: &str,
        value: Option<&str>,
    ) -> bool {
        // A blank save never reads as a remove.
        if value.is_some_and(|v| v.trim().is_empty()) {
            return false;
        }
        let value = value.map(str::trim).filter(|v| !v.is_empty());
        if value.is_none() && !provider_has_api_key(self.doc.as_ref(), kind, variable) {
            // Removing nothing (or saving blank) is no write;
            // seeded scenes have no document to judge, so a
            // remove there still records the intent below.
            if self.doc.is_some() {
                return false;
            }
        }
        let patch = format!(
            "provider_key:{kind}.{variable}={}",
            if value.is_some() { "saved" } else { "removed" }
        );
        let owned = value.map(str::to_owned);
        let variable = variable.to_owned();
        self.edit_provider(kind, &patch, move |provider| {
            let env = provider
                .entry("env".to_owned())
                .or_insert_with(|| serde_json::json!({}));
            if let Some(env) = env.as_object_mut() {
                match owned {
                    Some(key) => {
                        env.insert(variable, serde_json::Value::String(key));
                    }
                    None => {
                        env.remove(&variable);
                    }
                }
            }
        });
        true
    }

    /// Cycle the account's idle-compaction choice (kept
    /// for the seeded/unit path; the row opens the r59
    /// popover): Use default -> the three modes ->
    /// default, through the same set.
    #[cfg(test)]
    pub(crate) fn account_cycle_idle(&mut self, kind: &str) {
        let next = match account_idle(self.doc.as_ref(), kind).as_deref() {
            None => Some("when_you_return"),
            Some("when_you_return") => Some("before_cache_expires"),
            Some("before_cache_expires") => Some("never"),
            _ => None,
        };
        self.account_set_idle(kind, next);
    }

    /// Set the account's idle-compaction choice (v1
    /// AccountIdleCompactionSelect `onChange`): a mode
    /// writes `idle_compaction[instance]`, Use default
    /// (`None`) deletes the instance key (v1
    /// setAccountIdleCompaction null leg).
    pub(crate) fn account_set_idle(&mut self, kind: &str, next: Option<&str>) {
        self.edit_provider(
            kind,
            &format!("account_idle:{kind}={}", next.unwrap_or("default")),
            |provider| {
                let idle = provider
                    .entry("idle_compaction".to_owned())
                    .or_insert_with(|| serde_json::json!({}));
                if let Some(idle) = idle.as_object_mut() {
                    match next {
                        Some(mode) => {
                            idle.insert(
                                "default".to_owned(),
                                serde_json::Value::String(mode.to_owned()),
                            );
                        }
                        None => {
                            idle.remove("default");
                        }
                    }
                }
            },
        );
    }

    /// Save one OMP profile choice (v1 `OmpProfiles.save`,
    /// primary.tsx): the default profile is
    /// `providers.omp.env.OMP_PROFILE`, a project override
    /// is `providers.omp.project_profiles[path]`; an empty
    /// value deletes the key (inherit), never stores "".
    /// Siblings survive; v1's spread also materializes
    /// `project_profiles` on every save, mirrored here.
    /// The whole document queues as `settings.update`.
    pub(crate) fn save_omp_profile(&mut self, project: Option<&str>, value: &str) {
        let value = value.trim().to_owned();
        let project = project.map(str::to_owned);
        let patch = match &project {
            Some(path) => format!("omp_project_profile:{path}={value}"),
            None => format!("omp_profile={value}"),
        };
        self.edit_provider("omp", &patch, move |provider| {
            let profiles = provider
                .entry("project_profiles".to_owned())
                .or_insert_with(|| serde_json::json!({}));
            match &project {
                Some(path) => {
                    if let Some(profiles) = profiles.as_object_mut() {
                        if value.is_empty() {
                            profiles.remove(path);
                        } else {
                            profiles.insert(path.clone(), serde_json::Value::String(value.clone()));
                        }
                    }
                }
                None => {
                    let env = provider
                        .entry("env".to_owned())
                        .or_insert_with(|| serde_json::json!({}));
                    if let Some(env) = env.as_object_mut() {
                        if value.is_empty() {
                            env.remove("OMP_PROFILE");
                        } else {
                            env.insert(
                                "OMP_PROFILE".to_owned(),
                                serde_json::Value::String(value.clone()),
                            );
                        }
                    }
                }
            }
        });
    }

    /// Pick one OMP profile source (v1 `ProfileField`
    /// select `onChange`): 0 inherit, 1 OMP default,
    /// 2 named. Picking named only opens the name
    /// field (v1 `setNaming`, no save), seeded from
    /// the stored value like v1's draft; the other
    /// two close it and save at once ("" / "default").
    pub(crate) fn pick_omp_profile(&mut self, project: Option<&str>, mode: usize) {
        match mode {
            2 => {
                let seed = omp_profile(self.doc.as_ref(), project).unwrap_or_default();
                if project.is_some() {
                    self.omp_project_naming = true;
                    self.omp_project_name = TextEdit::new(&seed);
                    self.omp_project_name_for = seed;
                } else {
                    self.omp_naming = true;
                    self.omp_name = TextEdit::new(&seed);
                    self.omp_name_for = seed;
                }
            }
            _ => {
                if project.is_some() {
                    self.omp_project_naming = false;
                } else {
                    self.omp_naming = false;
                }
                self.save_omp_profile(project, if mode == 1 { "default" } else { "" });
            }
        }
    }

    /// Cycle one OMP profile source (kept for the
    /// seeded/unit path): inherit -> OMP default ->
    /// named -> inherit, through the same pick.
    #[cfg(test)]
    pub(crate) fn cycle_omp_profile(&mut self, project: Option<&str>) {
        let value = omp_profile(self.doc.as_ref(), project);
        let naming = if project.is_some() {
            self.omp_project_naming
        } else {
            self.omp_naming
        };
        let next = (omp_mode(value.as_deref(), naming.into()) + 1) % 3;
        self.pick_omp_profile(project, next);
    }

    /// Save the typed OMP profile name (v1 `ProfileField`
    /// onSubmit/onBlur): blank never saves; blur also
    /// skips an unchanged name, submit saves regardless.
    pub(crate) fn save_omp_name(&mut self, project: Option<&str>, blur: On) {
        let draft = if project.is_some() {
            self.omp_project_name.text.trim().to_owned()
        } else {
            self.omp_name.text.trim().to_owned()
        };
        if draft.is_empty() {
            return;
        }
        if blur == On::Yes && omp_profile(self.doc.as_ref(), project).as_deref() == Some(&draft) {
            return;
        }
        self.save_omp_profile(project, &draft);
    }

    /// Open the Projects checklist seeded from the stored
    /// `project_accounts` (v1 ProjectsDialog checked set).
    pub(crate) fn account_open_projects(&mut self, kind: &str) {
        self.account_projects_checked = account_project_paths(self.doc.as_ref(), kind);
        self.account_projects_open = true;
    }

    /// Save the Projects checklist (v1 save): checked
    /// paths point at this account, unchecked paths that
    /// pointed here are removed, other accounts' paths
    /// survive untouched.
    pub(crate) fn account_save_projects(&mut self, kind: &str, all_paths: &[String]) {
        let checked = self.account_projects_checked.clone();
        self.account_projects_open = false;
        self.edit_provider(
            kind,
            &format!("account_projects:{kind}={}", checked.len()),
            |provider| {
                let stored = provider
                    .entry("project_accounts".to_owned())
                    .or_insert_with(|| serde_json::json!({}));
                if let Some(stored) = stored.as_object_mut() {
                    for path in all_paths {
                        if checked.contains(path) {
                            stored.insert(
                                path.clone(),
                                serde_json::Value::String("default".to_owned()),
                            );
                        } else if stored.get(path).and_then(serde_json::Value::as_str)
                            == Some("default")
                        {
                            stored.remove(path);
                        }
                    }
                }
            },
        );
    }

    /// Loads the device-local switches from
    /// `device-prefs.json` beside `notify-prefs.json`
    /// (live only, from the shell setup; seeded scenes
    /// keep the v1 defaults). Keys are v1's exact
    /// app.json / shell-persist names.
    pub fn load_device_prefs(&mut self) {
        let path = crate::bundle::data_dir()
            .parent()
            .map(|root| root.join("device-prefs.json"));
        if let Some(path) = path {
            self.load_device_prefs_from(path);
        }
    }

    fn load_device_prefs_from(&mut self, path: std::path::PathBuf) {
        let text = std::fs::read_to_string(&path).ok();
        let doc = text
            .as_deref()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(t).ok())
            .filter(serde_json::Value::is_object);
        // v1 privacy/setting.ts: an existing but
        // unreadable prefs file keeps masking on rather
        // than flashing secrets; a missing file is the
        // plain defaults.
        if text.is_some() && doc.is_none() {
            self.mask_sensitive = true;
        }
        if let Some(doc) = &doc {
            let get = |key: &str| doc.get(key).and_then(serde_json::Value::as_bool);
            if let Some(v) = get("koko.askBeforeClose") {
                self.ask_before_close = v;
            }
            if let Some(v) = get("koko.files.wrap") {
                self.wrap_lines = v;
            }
            if let Some(v) = get("privacy.maskSensitive") {
                self.mask_sensitive = v;
            }
            if let Some(v) = get("markdown.math") {
                self.typeset_math = v;
            }
            // v1 dock/autosave.ts: only literal true is on.
            self.autosave = get("editor.autosave") == Some(true);
            self.autosave_delay_ms = crate::dock::normalize_autosave_delay(
                doc.get("editor.autosaveDelayMs")
                    .and_then(serde_json::Value::as_f64),
            );
            if let Some(v) = get("composer.translucent") {
                self.composer_translucent = v;
            }
            // v1 shell/osBadge.ts normalizeBadgeEnabled:
            // non-boolean reads as on.
            self.badge_count = get("badge.enabled").unwrap_or(true);
            self.keybindings = crate::keybindings::Bindings::from_json(doc.get("koko.keybindings"));
            self.ui_zoom = snap_ui_zoom(doc.get("ui.zoom").and_then(serde_json::Value::as_f64));
            // v1 composer/surface.ts `composer.shape`
            // (attached/flat/legacy; unknown reads
            // attached, the onboarding segmented shows
            // all three, Settings paints legacy as Flat).
            match doc
                .get("composer.shape")
                .and_then(serde_json::Value::as_str)
            {
                Some("flat") => self.composer_style = 1,
                Some("legacy") => self.composer_style = 2,
                Some("attached") => self.composer_style = 0,
                _ => {}
            }
            // v1 icons/iconSets.ts `koko.iconSet` (the
            // three packs this build paints; unknown or
            // downloadable ids read as the default set).
            match doc.get("koko.iconSet").and_then(serde_json::Value::as_str) {
                Some("kubai") => self.icon_pack = 1,
                Some("more") => self.icon_pack = 2,
                Some("anime") => self.icon_pack = 0,
                _ => {}
            }
            // v1 motion/iconMotion.ts: on unless the
            // saved choice is literally false.
            self.icon_animation = get("motion.iconAnimation") != Some(false);
            // v1 transcript/density.ts normalizeDensity.
            self.transcript_density = match doc
                .get("transcript.density")
                .and_then(serde_json::Value::as_str)
            {
                Some("hide-successful") => 1,
                Some("hide-all") => 2,
                Some("minimal") => 3,
                _ => 0,
            };
            // v1 dock/diffSettings.ts layout half; the
            // dock store normalizes the whole object.
            self.diff_layout_split = doc
                .get("diff.settings")
                .and_then(|v| v.get("layout"))
                .and_then(serde_json::Value::as_str)
                == Some("split");
            // v1 machines/backgroundSync.ts +
            // balancePrefs.ts: per-device, Full / balancing
            // off by default, unknown values read as such.
            self.background_sync_light =
                crate::machines_rpc::background_sync_light(doc.get("koko.machines.backgroundSync"));
            (self.balance_enabled, self.balance_weights) =
                crate::machines_rpc::parse_balance_prefs(doc.get("koko.machines.balance"));
        }
        // v1 notes/home.ts readHome: only literal
        // "separate" separates; anything else shared.
        if let Some(root) = path.parent() {
            let home = std::fs::read_to_string(root.join("notes-preferences.json"))
                .ok()
                .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
            self.global_notes_separate = home.as_ref().and_then(|doc| doc.get("globalHome"))
                == Some(&serde_json::json!("separate"));
        }
        self.device_prefs_path = Some(path);
    }

    /// Persist the shortcut bindings beside the
    /// other device prefs (v1 `koko.keybindings`);
    /// seeded scenes (no path) keep them in memory.
    pub fn save_keybindings(&mut self) {
        self.patches.push("keybindings=save".to_owned());
        if let Some(path) = self.device_prefs_path.clone()
            && let Err(reason) =
                save_device_pref(&path, "koko.keybindings", self.keybindings.to_json())
        {
            eprintln!("keybindings not saved: {reason}");
        }
    }

    /// Step the interface size (v1 `zoomIn` /
    /// `zoomOut` / `resetZoom`): `dir` +1/-1 walks
    /// `UI_ZOOM_STEPS`, 0 is actual size. At either
    /// end the size stands; the readout still answers
    /// (the caller paints it). Persists `ui.zoom`;
    /// seeded scenes (no path) keep it in memory.
    /// Display-fit clamping is owed: Rune exposes no
    /// display size here (v1 `stepFits`).
    pub fn step_ui_zoom(&mut self, dir: i32) -> f32 {
        let next = if dir == 0 {
            1.0
        } else if dir > 0 {
            UI_ZOOM_STEPS
                .iter()
                .copied()
                .find(|step| *step > self.ui_zoom + 1e-6)
                .unwrap_or(self.ui_zoom)
        } else {
            UI_ZOOM_STEPS
                .iter()
                .rev()
                .copied()
                .find(|step| *step < self.ui_zoom - 1e-6)
                .unwrap_or(self.ui_zoom)
        };
        if (next - self.ui_zoom).abs() > 1e-6 {
            self.ui_zoom = next;
            self.patches.push(format!("ui.zoom={next}"));
            if let Some(path) = self.device_prefs_path.clone()
                && let Err(reason) =
                    save_device_pref(&path, "ui.zoom", serde_json::json!(f64::from(next)))
            {
                eprintln!("ui zoom not saved: {reason}");
            }
        }
        self.ui_zoom
    }

    /// Background-sync pick (v1 `setBackgroundSyncMode`):
    /// same value is a no-op, else record + persist
    /// per-device; seeded scenes write nothing.
    pub fn set_background_sync_light(&mut self, light: On) {
        let light = light == On::Yes;
        if self.background_sync_light == light {
            return;
        }
        self.background_sync_light = light;
        self.patches.push(format!(
            "machines.background_sync={}",
            if light { "light" } else { "full" }
        ));
        if let Some(path) = self.device_prefs_path.clone()
            && let Err(reason) = save_device_pref(
                &path,
                "koko.machines.backgroundSync",
                serde_json::Value::String(if light { "light" } else { "full" }.to_owned()),
            )
        {
            eprintln!("background sync mode not saved: {reason}");
        }
    }

    /// Balancing on/off (v1 `setBalancingEnabled`): record
    /// + persist the whole prefs object per-device.
    pub fn set_balance_enabled(&mut self, enabled: On) {
        let enabled = enabled == On::Yes;
        self.balance_enabled = enabled;
        self.patches
            .push(format!("machines.balance_enabled={enabled}"));
        self.save_balance_prefs();
    }

    /// One machine's balancing weight (v1
    /// `setMachineWeight`): Normal drops the entry, any
    /// other known weight stores it; unknown weights and
    /// blank ids record nothing.
    pub fn set_machine_weight(&mut self, machine_id: &str, weight: &str) {
        if machine_id.trim().is_empty()
            || !crate::machines_rpc::MACHINE_WEIGHTS
                .iter()
                .any(|(wire, _)| *wire == weight)
        {
            return;
        }
        self.balance_weights.retain(|(id, _)| id != machine_id);
        if weight != "normal" {
            self.balance_weights
                .push((machine_id.to_owned(), weight.to_owned()));
        }
        self.patches
            .push(format!("machines.balance_weight.{machine_id}={weight}"));
        self.save_balance_prefs();
    }

    fn save_balance_prefs(&self) {
        if let Some(path) = self.device_prefs_path.clone()
            && let Err(reason) = save_device_pref(
                &path,
                "koko.machines.balance",
                crate::machines_rpc::balance_prefs_json(
                    self.balance_enabled.into(),
                    &self.balance_weights,
                ),
            )
        {
            eprintln!("balancing prefs not saved: {reason}");
        }
    }

    /// Loads the appearance choice from `appearance.json`
    /// beside `device-prefs.json` (live only) and returns
    /// the resolved mode: v1 `migrate` keeps only
    /// light/dark, anything else (missing/corrupt file
    /// included) is system, and system resolves through
    /// the launch-variant probe (v1 platform/
    /// launchVariant.ts). The live macOS poll that follows
    /// later OS switches is still owed.
    pub fn load_appearance(&mut self) -> Mode {
        let path = crate::bundle::data_dir()
            .parent()
            .map(|root| root.join("appearance.json"));
        match path {
            Some(path) => self.load_appearance_from(path),
            None => Mode::Light,
        }
    }

    fn load_appearance_from(&mut self, path: std::path::PathBuf) -> Mode {
        let doc = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
        self.theme = appearance_theme(doc.as_ref());
        self.window_material = migrate_window(doc.as_ref());
        self.appearance_path = Some(path);
        resolved_mode(self.theme, launch_mode())
    }

    /// One variant's window material, edited and saved
    /// (v1 `setWindowMaterial`): the edit normalizes
    /// through the v3 shape and the whole appearance
    /// file rewrites (`{version: 3, theme, window}`),
    /// siblings preserved. Seeded scenes (no path) edit
    /// in memory only. A failed write keeps the shown
    /// value and names itself on stderr, like the theme
    /// pick; v1 reverts and toasts, owed with the toast
    /// seam here.
    pub fn set_window_material(
        &mut self,
        variant: crate::theme::Variant,
        edit: impl Fn(&mut VariantMaterial),
    ) {
        let at = usize::from(!variant.is_dark());
        edit(&mut self.window_material[at]);
        self.window_material[at] =
            VariantMaterial::normalize(Some(&self.window_material[at].to_json()), None);
        let Some(path) = self.appearance_path.clone() else {
            return;
        };
        if let Err(reason) = save_window_material(&path, self.theme, self.window_material) {
            eprintln!("window material not saved: {reason}");
        }
    }

    /// Adopts a daemon settings document: known fields land
    /// in the pane controls, the document itself is kept as
    /// the `settings.update` base for later writes.
    pub fn apply_doc(&mut self, doc: serde_json::Value) {
        let get_bool = |key: &str| doc.get(key).and_then(serde_json::Value::as_bool);
        if let Some(v) = get_bool("worktrees_default") {
            self.worktrees_default = v;
        }
        if let Some(v) = get_bool("generate_titles") {
            self.generate_titles = v;
        }
        // Title agent / stop-silent (v1 primary.tsx
        // Threads): title_provider null/absent = the
        // thread's agent; acp_idle_limit absent reads
        // the daemon default.
        self.title_provider = doc
            .get("title_provider")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        self.acp_idle_limit = doc
            .get("acp_idle_limit")
            .and_then(serde_json::Value::as_str)
            .filter(|v| ACP_IDLE_LIMIT_CHOICES.iter().any(|(value, _)| value == v))
            .unwrap_or("provider_default")
            .to_owned();
        // Settle rows (v1 primary.tsx): painted only when
        // the daemon document carries the field; a null
        // value reads as the daemon default (older.ts
        // `olderAfter` / `archiveSettledAfter`).
        self.older_after = doc.get("older_after").map(|v| {
            v.as_str()
                .filter(|s| OLDER_AFTER_CHOICES.iter().any(|(value, _)| value == s))
                .unwrap_or("seven_days")
                .to_owned()
        });
        self.archive_settled_after = doc.get("archive_settled_after").map(|v| {
            v.as_str()
                .filter(|s| {
                    ARCHIVE_SETTLED_AFTER_CHOICES
                        .iter()
                        .any(|(value, _)| value == s)
                })
                .unwrap_or("never")
                .to_owned()
        });
        // Per-project settle cleanup (v1 Projects.tsx
        // reads `settings.thread_cleanup?.[project.id] ??
        // {}`): mirror the whole map, unknown project
        // entries and fields included, so a later write
        // never wipes a sibling.
        self.thread_cleanup = doc
            .get("thread_cleanup")
            .filter(|v| v.is_object())
            .cloned()
            .unwrap_or_else(|| serde_json::json!({}));
        if let Some(v) = get_bool("tell_agents_about_koko") {
            self.tell_agents_about_koko = v;
        }
        if let Some(v) = get_bool("notifications") {
            self.notifications = v;
        }
        if let Some(v) = get_bool("notifications_needs_you_only") {
            self.notifications_needs_you_only = v;
        }
        if let Some(v) = get_bool("terminal_notifications") {
            self.terminal_notifications = v;
        }
        if let Some(v) = get_bool("auto_update_harnesses") {
            self.auto_update_harnesses = v;
        }
        // Optional daemon booleans read with v1's absent
        // defaults (primary.tsx `?? true/false`), so an
        // older daemon paints the same switch v1 would.
        self.fetch_base_branch = get_bool("fetch_base_branch").unwrap_or(true);
        self.automatic_worktree_cleanup = get_bool("automatic_worktree_cleanup").unwrap_or(false);
        self.check_harness_versions = get_bool("check_harness_versions").unwrap_or(true);
        // Updates page extra row 9 is daemon
        // `auto_update_daemon` (v1 primary.tsx).
        if let Some(slot) = self.extra.get_mut(9) {
            *slot = get_bool("auto_update_daemon").unwrap_or(false);
        }
        self.update_track_dev =
            doc.get("update_track").and_then(serde_json::Value::as_str) == Some("dev");
        // `ask_deadlines` is an object; absent reads as
        // v1 ASK_DEADLINE_DEFAULTS (enabled, 15 min).
        self.ask_deadlines = doc
            .pointer("/ask_deadlines/enabled")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(true);
        if let Some(background) = doc.get("background").filter(|b| b.is_object()) {
            if let Some(v) = background
                .get("save_power_on_battery")
                .and_then(serde_json::Value::as_bool)
            {
                self.save_power_on_battery = v;
            }
            if let Some(v) = background
                .get("keep_awake_while_working")
                .and_then(serde_json::Value::as_bool)
            {
                self.keep_awake_while_working = v;
            }
        }
        if let Some(kind) = doc
            .get("default_provider")
            .and_then(serde_json::Value::as_str)
            && let Some(i) = AGENT_KINDS.iter().position(|k| *k == kind)
        {
            self.default_provider = i;
        }
        if let Some(mode) = doc
            .get("default_permission_mode")
            .and_then(serde_json::Value::as_str)
            && let Some(i) = PERMISSION_WIRE.iter().position(|m| *m == mode)
        {
            self.default_permission = i;
        }
        // Machines "Your network" rows (v1 Machines.tsx):
        // keep-reachable only where the daemon reports it,
        // keep-network-data on unless explicitly off, both
        // hidden without a network section.
        if let Some(network) = doc.get("network").filter(|n| n.is_object()) {
            self.keep_reachable = network
                .get("keep_reachable")
                .and_then(serde_json::Value::as_bool);
            self.keep_network_data =
                Some(network.get("keep_network_data") != Some(&serde_json::Value::Bool(false)));
        }
        if let Some(n) = doc
            .pointer("/orchestration/max_active_children")
            .and_then(serde_json::Value::as_u64)
        {
            self.max_active_children = usize::try_from(n).unwrap_or(4).clamp(1, 16);
        }
        if let Some(list) = doc
            .get("disabled_providers")
            .and_then(serde_json::Value::as_array)
        {
            self.disabled_providers = Some(
                list.iter()
                    .filter_map(serde_json::Value::as_str)
                    .map(str::to_owned)
                    .collect(),
            );
        } else if doc.is_object() {
            // No field = v1 `disabled_providers` undefined:
            // enable switches stay hidden (8e4c057 ref seed
            // has no field and no switches).
            self.disabled_providers = None;
        }
        if let Some(c) = doc.get("compaction").filter(|c| c.is_object()) {
            if let Some(idle) = c.get("idle").and_then(serde_json::Value::as_str) {
                self.compaction_idle = idle.to_owned();
            }
            if let Some(map) = c
                .get("auto_compact_tokens")
                .and_then(serde_json::Value::as_object)
            {
                self.compaction_tokens = map
                    .iter()
                    .filter_map(|(k, v)| v.as_u64().map(|n| (k.clone(), n)))
                    .collect();
            }
            if let Some(list) = c.get("background").and_then(serde_json::Value::as_array) {
                self.compaction_background = list
                    .iter()
                    .filter_map(serde_json::Value::as_str)
                    .map(str::to_owned)
                    .collect();
            }
            if let Some(n) = c
                .get("background_start_percent")
                .and_then(serde_json::Value::as_u64)
            {
                self.compaction_start = n.clamp(50, 95);
            }
        }
        self.base_doc = Some(doc.clone());
        self.doc = Some(doc);
    }

    /// Tracked-providers write (v1 `updateSettings({
    /// usage: { ...usage, untracked_providers } })`):
    /// whole-document update from the held doc, sibling
    /// usage keys kept. False when no document is held
    /// (v1 menu items disabled without settings).
    pub fn set_untracked_providers(&mut self, untracked: &[String]) -> bool {
        let Some(doc) = &mut self.doc else {
            return false;
        };
        if let Some(obj) = doc.as_object_mut() {
            let usage = obj
                .entry("usage".to_owned())
                .or_insert_with(|| serde_json::json!({}));
            if !usage.is_object() {
                *usage = serde_json::json!({});
            }
            if let Some(usage) = usage.as_object_mut() {
                usage.insert("untracked_providers".into(), serde_json::json!(untracked));
            }
        }
        self.outbox.push(Out::SettingsDoc);
        true
    }

    /// One project's settle cleanup (v1
    /// `settings.thread_cleanup?.[project.id] ?? {}`).
    pub fn cleanup_of(&self, project_id: &str) -> serde_json::Value {
        self.thread_cleanup
            .get(project_id)
            .filter(|v| v.is_object())
            .cloned()
            .unwrap_or_else(|| serde_json::json!({}))
    }

    /// Per-project cleanup write (v1 Projects.tsx
    /// `change` / `changeOlderAfter` ->
    /// `updateSettings({ thread_cleanup: { ...current,
    /// [project.id]: { ...current[project.id], ...patch
    /// } } })`): merge `patch` into the project's entry,
    /// a null patch value deletes its key (v1 inherit
    /// deletes `older_after`), sibling projects, fields
    /// and unknown keys survive. Live, the same merge
    /// lands in the held document and queues
    /// `settings.update`; seeded (no document, or a seed
    /// row's empty id) the mirror flips locally and
    /// records only, like every seeded switch. Returns
    /// whether a daemon write queued.
    pub fn set_thread_cleanup(&mut self, project_id: &str, patch: &serde_json::Value) -> bool {
        let Some(patch) = patch.as_object() else {
            return false;
        };
        for (key, value) in patch {
            self.patches
                .push(format!("thread_cleanup.{project_id}.{key}={value}"));
        }
        merge_cleanup(&mut self.thread_cleanup, project_id, patch);
        if project_id.is_empty() {
            return false;
        }
        let Some(doc) = &mut self.doc else {
            return false;
        };
        let before = doc.clone();
        if let Some(obj) = doc.as_object_mut() {
            let map = obj
                .entry("thread_cleanup".to_owned())
                .or_insert_with(|| serde_json::json!({}));
            if !map.is_object() {
                *map = serde_json::json!({});
            }
            merge_cleanup(map, project_id, patch);
        }
        if *doc == before {
            return false;
        }
        self.outbox.push(Out::SettingsDoc);
        true
    }

    /// Build-output folders save (v1 FolderRow `save`):
    /// parse the draft, an empty parse restores the
    /// current text and writes nothing, an unchanged
    /// list writes nothing, the default list writes
    /// `[]` (absent/empty = defaults on the wire).
    pub fn save_cleanup_folders(&mut self, project_id: &str) {
        let names = parse_folders(&self.cleanup_folders.text);
        let current = folder_text(&self.cleanup_of(project_id));
        if names.is_empty() {
            self.cleanup_folders = TextEdit::new(&current);
            return;
        }
        let text = names.join(", ");
        self.cleanup_folders = TextEdit::new(&text);
        if text == current {
            return;
        }
        let stored: Vec<String> = if names.join(",") == DEFAULT_BUILD_OUTPUT_FOLDERS.join(",") {
            Vec::new()
        } else {
            names
        };
        self.set_thread_cleanup(
            project_id,
            &serde_json::json!({ "build_output_folders": stored }),
        );
    }

    /// Queues one settings-pane call for `poll` to drain.
    pub fn queue_call(&mut self, call: Call) {
        self.outbox.push(Out::Call(call));
    }

    /// "Cancel turn" on the front request card: interrupt
    /// its thread (v1 `cancelTurn` -> `threads.interrupt
    /// {thread_id}`). The card itself clears when the
    /// daemon settles the turn. False with no front
    /// request or no thread on it (seeded rows), so
    /// nothing is faked.
    pub fn cancel_turn(&mut self) -> bool {
        let Some(thread_id) = self
            .requests
            .first()
            .map(|front| front.thread_id.clone())
            .filter(|id| !id.is_empty())
        else {
            return false;
        };
        self.patches.push("request_cancel=turn".to_owned());
        self.outbox.push(Out::Interrupt { thread_id });
        true
    }

    /// Loads dismissed suggested templates from
    /// `schedules-suggestions.json` beside
    /// `device-prefs.json` (live only; v1 store.ts
    /// `loadDismissed`, same `{dismissed: [ids]}` shape).
    pub fn load_suggestions(&mut self) {
        let path = crate::bundle::data_dir()
            .parent()
            .map(|root| root.join("schedules-suggestions.json"));
        if let Some(path) = path {
            self.load_suggestions_from(path);
        }
    }

    fn load_suggestions_from(&mut self, path: std::path::PathBuf) {
        let dismissed = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
            .and_then(|doc| doc.get("dismissed").and_then(|v| v.as_array().cloned()))
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| id.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        self.dismissed_suggestions = dismissed;
        self.suggestions_path = Some(path);
    }

    /// "Not now": hide Suggested until the app restarts
    /// (v1 `hideSuggestions`; deliberately not persisted).
    pub fn hide_suggestions(&mut self) {
        self.suggestions_hidden = true;
        self.patches.push("schedules_suggestions=hidden".to_owned());
    }

    /// Dismiss one suggested template for good (v1
    /// `dismissSuggestion`): deduped, persisted
    /// temp+rename when live, in memory when seeded.
    pub fn dismiss_suggestion(&mut self, id: &str) {
        if !self.dismissed_suggestions.iter().any(|held| held == id) {
            self.dismissed_suggestions.push(id.to_owned());
        }
        self.patches
            .push(format!("schedules_suggestion_dismissed={id}"));
        if let Some(path) = self.suggestions_path.clone() {
            let doc = serde_json::json!({ "dismissed": self.dismissed_suggestions });
            let saved = path
                .parent()
                .ok_or_else(|| "no app data directory".to_owned())
                .and_then(|root| std::fs::create_dir_all(root).map_err(|e| e.to_string()))
                .and_then(|()| {
                    let tmp = path.with_extension("json.tmp");
                    std::fs::write(&tmp, doc.to_string())
                        .and_then(|()| std::fs::rename(&tmp, &path))
                        .map_err(|e| e.to_string())
                });
            if let Err(reason) = saved {
                eprintln!("dismissed suggestions not saved: {reason}");
            }
        }
    }

    /// Suggested templates still on offer (v1
    /// `suggestedTemplates`): none while hidden, dismissed
    /// ids out, and a template with a like-named schedule
    /// (trimmed, case-insensitive) is no longer suggested.
    /// v1 also waits for the list to load; rune paints the
    /// seeded list, so there is no loading gate here.
    pub fn suggested_templates(&self) -> Vec<&'static Template> {
        if self.suggestions_hidden {
            return Vec::new();
        }
        TEMPLATES
            .iter()
            .filter(|template| {
                !self
                    .dismissed_suggestions
                    .iter()
                    .any(|id| id == template.id)
                    && !self
                        .schedules
                        .iter()
                        .any(|sched| sched.name.trim().eq_ignore_ascii_case(template.name))
            })
            .collect()
    }

    /// Seeds the editor text fields from its draft.
    fn seed_schedule_edits(&mut self) {
        let Some(editor) = &self.schedule_editor else {
            return;
        };
        let text = |value: Option<&serde_json::Value>| {
            value
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        let timing = editor.draft.get("timing").cloned().unwrap_or_default();
        let (primary, secondary) = timing_fields(&timing);
        self.schedule_edits = vec![
            TextEdit::new(text(editor.draft.get("name"))),
            TextEdit::new(text(editor.draft.get("prompt"))),
            TextEdit::new(&primary),
            TextEdit::new(&secondary),
        ];
    }

    /// Asks `schedules.preview` for the editor timing.
    fn queue_schedule_preview(&mut self) {
        let Some(draft) = self.editor_draft() else {
            return;
        };
        let timing = draft.get("timing").cloned().unwrap_or_default();
        let time_zone = draft
            .get("time_zone")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        if let Some(editor) = &mut self.schedule_editor {
            editor.preview = None;
        }
        self.queue_call(Call::SchedulePreview {
            timing: timing.to_string(),
            time_zone,
        });
    }

    /// Opens a schedule in the editor (v1 openSchedule +
    /// PastRuns load on open).
    pub fn open_schedule_editor(&mut self, index: usize) {
        let Some(row) = self.schedules.get(index) else {
            return;
        };
        let (id, raw) = (row.id.clone(), row.raw.clone());
        self.open_schedule = Some(index);
        let schedule: serde_json::Value =
            serde_json::from_str(&raw).unwrap_or_else(|_| serde_json::json!({}));
        let draft = draft_of(&schedule);
        let preset = preset_of(draft.get("timing").unwrap_or(&serde_json::Value::Null));
        self.schedule_editor = Some(ScheduleEditor {
            id: Some(id.clone()),
            saved: Some(draft.clone()),
            draft,
            preset,
            more_open: false,
            saving: false,
            error: None,
            preview: None,
            confirming_delete: false,
            time_picker_open: false,
        });
        self.seed_schedule_edits();
        let unseen = schedule
            .get("unseen_failed_runs")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0);
        if unseen > 0 {
            self.queue_call(Call::ScheduleMarkSeen(id.clone()));
        }
        if self.schedule_runs_for.as_deref() != Some(id.as_str()) {
            self.schedule_runs = None;
            self.schedule_runs_older = false;
            self.schedule_runs_error = None;
            self.schedule_runs_for = Some(id.clone());
            self.queue_call(Call::ScheduleRuns(id));
        }
        self.queue_call(Call::ScheduleAccounts);
        self.queue_schedule_preview();
    }

    /// Opens the new-schedule form (v1 `initial` draft:
    /// weekdays 9:00, first project, default agent,
    /// supervised, home machine, new thread each run).
    /// `prefill` is a starter template (name, prompt,
    /// timing), unsaved.
    pub fn new_schedule_editor(
        &mut self,
        project_id: &str,
        provider_kind: &str,
        prefill: Option<(&str, &str, serde_json::Value)>,
    ) {
        let (name, prompt, timing) = match prefill {
            Some((name, prompt, timing)) => (name.to_owned(), prompt.to_owned(), timing),
            None => (
                String::new(),
                String::new(),
                serde_json::json!({"kind": "weekly", "days": [1, 2, 3, 4, 5], "time": "09:00"}),
            ),
        };
        let preset = preset_of(&timing);
        self.open_schedule = None;
        self.schedule_editor = Some(ScheduleEditor {
            id: None,
            saved: None,
            draft: serde_json::json!({
                "name": name, "prompt": prompt, "project_id": project_id,
                "provider": {"kind": provider_kind, "instance": "default"},
                "model": null, "effort": null,
                "permission_mode": "supervised",
                "machine": {"kind": "home"}, "timing": timing,
                "time_zone": self.schedules_time_zone.clone(),
                "thread_policy": "new_each", "delivery": "queue",
                "missed": "skip", "enabled": true,
            }),
            preset,
            more_open: false,
            saving: false,
            error: None,
            preview: None,
            confirming_delete: false,
            time_picker_open: false,
        });
        self.seed_schedule_edits();
        self.queue_call(Call::ScheduleAccounts);
        self.queue_schedule_preview();
    }

    /// The draft as it would save: structural picks plus
    /// the text fields folded in (name newlines stripped,
    /// v1 name field; timing text parsed per preset).
    pub fn editor_draft(&self) -> Option<serde_json::Value> {
        let editor = self.schedule_editor.as_ref()?;
        let mut draft = editor.draft.clone();
        let edit = |slot: usize| {
            self.schedule_edits
                .get(slot)
                .map_or_else(String::new, |edit| edit.text.clone())
        };
        draft["name"] = serde_json::json!(edit(0).replace('\n', ""));
        draft["prompt"] = serde_json::json!(edit(1));
        draft["timing"] = timing_from_fields(
            &editor.preset,
            draft.get("timing").unwrap_or(&serde_json::Value::Null),
            &edit(2),
            &edit(3),
        );
        Some(draft)
    }

    /// v1 `dirty`: creating always, else draft != opened.
    pub fn editor_dirty(&self) -> bool {
        let Some(editor) = &self.schedule_editor else {
            return false;
        };
        match (&editor.saved, self.editor_draft()) {
            (Some(saved), Some(draft)) => *saved != draft,
            _ => true,
        }
    }

    /// Save pressed (v1 `save`): prompt/project validated
    /// in v1's words, then create or update. Offline, the
    /// mutation settles named in `poll`, never faked.
    pub fn save_schedule_editor(&mut self) {
        let Some(editor) = &self.schedule_editor else {
            return;
        };
        if editor.saving {
            return;
        }
        let Some(draft) = self.editor_draft() else {
            return;
        };
        let problem = if draft
            .get("prompt")
            .and_then(serde_json::Value::as_str)
            .is_none_or(|prompt| prompt.trim().is_empty())
            && draft
                .get("script")
                .and_then(serde_json::Value::as_str)
                .is_none_or(|script| script.trim().is_empty())
        {
            Some("Write what the agent should do each time.")
        } else if draft
            .get("project_id")
            .and_then(serde_json::Value::as_str)
            .is_none_or(str::is_empty)
        {
            Some("Choose a project for this schedule.")
        } else {
            None
        };
        if let Some(problem) = problem {
            if let Some(editor) = &mut self.schedule_editor {
                editor.error = Some(problem.to_owned());
            }
            return;
        }
        let id = editor.id.clone();
        if let Some(editor) = &mut self.schedule_editor {
            editor.saving = true;
            editor.error = None;
        }
        match id {
            Some(id) => self.queue_call(Call::ScheduleUpdate {
                id,
                draft: draft.to_string(),
            }),
            None => self.queue_call(Call::ScheduleCreate(draft.to_string())),
        }
    }

    /// Duplicate pressed (v1 More menu Duplicate): queue
    /// a paused copy of the stored schedule, from its
    /// saved row — unsaved editor edits are not the
    /// copy's (v1 duplicates the listed schedule). A row
    /// whose stored copy does not parse refuses named in
    /// the editor, never a guessed draft.
    pub fn duplicate_schedule(&mut self, id: &str) {
        let Some(row) = self.schedules.iter().find(|row| row.id == id) else {
            return;
        };
        let Ok(schedule) = serde_json::from_str::<serde_json::Value>(&row.raw) else {
            if let Some(editor) = &mut self.schedule_editor {
                editor.error = Some("Couldn't duplicate the schedule.".to_owned());
            }
            return;
        };
        let draft = duplicate_draft(&schedule);
        self.queue_call(Call::ScheduleDuplicate(draft.to_string()));
    }

    /// Discard changes (v1 revert): back to the opened copy.
    pub fn discard_schedule_editor(&mut self) {
        let Some(editor) = &mut self.schedule_editor else {
            return;
        };
        if let Some(saved) = editor.saved.clone() {
            editor.preset = preset_of(saved.get("timing").unwrap_or(&serde_json::Value::Null));
            editor.draft = saved;
            editor.error = None;
        }
        self.seed_schedule_edits();
        self.queue_schedule_preview();
    }

    /// When choice picked (v1 `choose` + `timingFor`):
    /// carries the time of day over; a new schedule's
    /// missed default follows the kind.
    pub fn choose_schedule_preset(&mut self, preset: &str) {
        let Some(draft) = self.editor_draft() else {
            return;
        };
        let timing = timing_for(
            preset,
            draft.get("timing").unwrap_or(&serde_json::Value::Null),
        );
        let creating = self
            .schedule_editor
            .as_ref()
            .is_some_and(|editor| editor.id.is_none());
        if let Some(editor) = &mut self.schedule_editor {
            editor.preset = preset.to_owned();
            editor.draft["timing"] = timing;
            editor.error = None;
            if creating {
                let kind = editor.draft["timing"]
                    .get("kind")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                editor.draft["missed"] = serde_json::json!(match kind.as_str() {
                    "daily" | "weekly" | "cron" => "skip",
                    _ => "run_once",
                });
            }
        }
        self.seed_schedule_edits();
        self.queue_schedule_preview();
    }

    /// Day pill tapped (v1 DayPills): seven days is daily.
    pub fn toggle_schedule_day(&mut self, day: u64) {
        let Some(draft) = self.editor_draft() else {
            return;
        };
        let timing = draft.get("timing").cloned().unwrap_or_default();
        let time = timing
            .get("time")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("09:00")
            .to_owned();
        let mut days: Vec<u64> = match timing.get("kind").and_then(serde_json::Value::as_str) {
            Some("daily") => (0..7).collect(),
            _ => timing
                .get("days")
                .and_then(serde_json::Value::as_array)
                .map(|days| days.iter().filter_map(serde_json::Value::as_u64).collect())
                .unwrap_or_default(),
        };
        if days.contains(&day) {
            days.retain(|d| *d != day);
        } else {
            days.push(day);
            days.sort_unstable();
        }
        if let Some(editor) = &mut self.schedule_editor {
            editor.draft["timing"] = if days.len() == 7 {
                serde_json::json!({"kind": "daily", "time": time})
            } else {
                serde_json::json!({"kind": "weekly", "days": days, "time": time})
            };
            editor.error = None;
        }
        self.queue_schedule_preview();
    }

    /// TimePicker pick (v1 kit TimePicker `onChange`
    /// "HH:MM"): writes the timing text slot (2 weekly/
    /// daily, 3 once) and re-asks the preview, as a day
    /// pill does. Locked schedules refuse in the view.
    pub fn pick_schedule_time(&mut self, slot: usize, hour: u32, minute: u32) {
        if slot >= self.schedule_edits.len() {
            self.schedule_edits.resize(slot + 1, TextEdit::default());
        }
        self.schedule_edits[slot] = TextEdit::new(format!("{hour:02}:{minute:02}"));
        if let Some(editor) = &mut self.schedule_editor {
            editor.error = None;
        }
        self.queue_schedule_preview();
    }

    /// Folds a fresh `schedules.list`: rows replace, the
    /// open editor adopts an outside save when it still
    /// shows the copy it was opened from (v1 effect), and
    /// PastRuns reloads when the open schedule's
    /// `last_run` changed (v1 PastRuns effect deps).
    pub fn apply_schedules_list(&mut self, rows: Vec<ScheduleRow>) {
        let open_id = self
            .schedule_editor
            .as_ref()
            .and_then(|editor| editor.id.clone());
        let before_key = open_id.as_ref().and_then(|id| {
            self.schedules
                .iter()
                .find(|row| &row.id == id)
                .map(|row| row.last_run_key.clone())
        });
        self.schedules = rows;
        let Some(id) = open_id else {
            return;
        };
        self.open_schedule = self.schedules.iter().position(|row| row.id == id);
        let Some(row) = self.schedules.iter().find(|row| row.id == id) else {
            return;
        };
        let (raw, key) = (row.raw.clone(), row.last_run_key.clone());
        if before_key.as_deref() != Some(key.as_str())
            && self.schedule_runs_for.as_deref() == Some(id.as_str())
        {
            self.queue_call(Call::ScheduleRuns(id.clone()));
        }
        let clean = !self.editor_dirty();
        if clean {
            let schedule: serde_json::Value =
                serde_json::from_str(&raw).unwrap_or_else(|_| serde_json::json!({}));
            let draft = draft_of(&schedule);
            if let Some(editor) = &mut self.schedule_editor {
                editor.preset = preset_of(draft.get("timing").unwrap_or(&serde_json::Value::Null));
                editor.saved = Some(draft.clone());
                editor.draft = draft;
            }
            self.seed_schedule_edits();
        } else if let Some(editor) = &mut self.schedule_editor {
            // Dirty form keeps the person's edits; the saved
            // copy moves so dirty still measures from the
            // daemon's latest (v1 `shown` ref).
            let schedule: serde_json::Value =
                serde_json::from_str(&raw).unwrap_or_else(|_| serde_json::json!({}));
            editor.saved = Some(draft_of(&schedule));
        }
    }

    /// Upserts one settled schedule (create/update/run
    /// answers carry the whole `Schedule`, v1 `putIn`).
    fn upsert_schedule(&mut self, schedule: &serde_json::Value) {
        let id = schedule
            .get("id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        if id.is_empty() {
            return;
        }
        let enabled = schedule
            .get("enabled")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false);
        let row = ScheduleRow {
            name: schedule
                .get("name")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            line: if enabled {
                timing_short(schedule.get("timing").unwrap_or(&serde_json::Value::Null))
            } else {
                "Paused".to_owned()
            },
            enabled,
            project_id: schedule
                .get("project_id")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            raw: schedule.to_string(),
            last_run_key: last_run_key(schedule),
            next_run_at: schedule
                .get("next_run_at")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            id: id.clone(),
        };
        match self.schedules.iter().position(|row| row.id == id) {
            Some(index) => self.schedules[index] = row,
            None => self.schedules.push(row),
        }
        self.open_schedule = self.schedules.iter().position(|row| row.id == id);
    }

    /// Opens the theme studio editor on a preset (Customize
    /// / Create, `is_new`) or a custom theme (Edit).
    pub fn open_theme_sheet(&mut self, initial: crate::theme::ThemeDef, kind: ThemeSheetKind) {
        self.theme_sheet = Some(ThemeSheet::edit(initial, kind));
    }

    pub fn open_theme_import(&mut self) {
        self.theme_sheet = Some(ThemeSheet::import());
    }

    /// Saves the studio draft (v1 `save`): blank name and
    /// file failures stay on the sheet; success closes it
    /// and returns the toast text.
    pub fn save_theme_sheet(&mut self) -> Option<String> {
        let sheet = self.theme_sheet.as_ref()?;
        if sheet.name.text.trim().is_empty() {
            if let Some(sheet) = &mut self.theme_sheet {
                sheet.error = Some("Give your theme a name first.".to_owned());
            }
            return None;
        }
        let draft = sheet.draft_def();
        match self.theme_studio.save_custom(&draft) {
            Ok(saved) => {
                self.theme_sheet = None;
                Some(format!("{} saved and applied.", saved.name))
            }
            Err(_) => {
                if let Some(sheet) = &mut self.theme_sheet {
                    sheet.error = Some("Could not save the theme file.".to_owned());
                }
                None
            }
        }
    }

    /// Deletes the custom theme being edited (v1 `remove`).
    pub fn delete_theme_sheet(&mut self) -> Option<String> {
        let sheet = self.theme_sheet.as_ref()?;
        let (id, variant, name) = (
            sheet.initial_id.clone(),
            sheet.initial_variant,
            sheet.initial_name.clone(),
        );
        self.theme_studio.delete_custom(&id, variant);
        self.theme_sheet = None;
        Some(format!("{name} deleted."))
    }

    /// Commits the import sheet (v1 `commit`): the parsed
    /// theme saves under the override name (or its own) and
    /// applies. Parse/save failures stay on the sheet.
    pub fn commit_theme_import(&mut self) -> Option<String> {
        let sheet = self.theme_sheet.as_ref()?;
        let parsed = match crate::theme::import_text_full(&sheet.import_text.text) {
            Ok(parsed) => parsed,
            Err(error) => {
                if let Some(sheet) = &mut self.theme_sheet {
                    sheet.error = Some(error);
                }
                return None;
            }
        };
        let background = parsed.background;
        let mut def = parsed.def;
        let override_name = sheet.import_name.text.trim();
        if !override_name.is_empty() {
            def.name = override_name.to_owned();
        }
        def.id = crate::theme::slug(&def.name);
        def.custom_file = None;
        match self.theme_studio.save_custom(&def) {
            Ok(saved) => {
                if let Some(background) = background {
                    *self.backgrounds.get_mut(saved.variant) = background;
                    self.backgrounds.save();
                }
                self.theme_sheet = None;
                Some(format!("{} imported and applied.", saved.name))
            }
            Err(_) => {
                if let Some(sheet) = &mut self.theme_sheet {
                    sheet.error = Some("Could not save the theme file.".to_owned());
                }
                None
            }
        }
    }

    /// Opens the pair dialog fresh (v1 mounts per open)
    /// and re-reads exposure + devices.
    pub fn open_pair(&mut self) {
        self.pair = Some(PairDialog::default());
        self.queue_call(Call::Exposure);
        self.queue_call(Call::Devices);
    }

    /// Creates an invitation from the dialog form; the
    /// elevated gate is the caller's (button disabled).
    pub fn create_invitation(&mut self) {
        let Some(pair) = &mut self.pair else {
            return;
        };
        if pair.busy {
            return;
        }
        pair.busy = true;
        pair.error = None;
        let role = PAIR_ROLES[pair.role.min(3)].0.to_owned();
        let allow_elevated = pair.allow_elevated && pair_elevated(pair.role);
        let secs = PAIR_EXPIRY[pair.expiry.min(4)].0;
        self.queue_call(Call::PairCreate {
            role,
            allow_elevated,
            expires_in_secs: (secs > 0).then_some(secs),
        });
    }

    /// Onboarding Connect entry (v1 ConnectScene effect):
    /// once per flow, read exposure and create the
    /// operator invitation in parallel; the queue drains
    /// in order, so the settle sees the exposure. Returns
    /// whether calls were queued (already tried = false).
    pub fn queue_onboarding_invitation(&mut self) -> bool {
        if self.onboard_invite_tried {
            return false;
        }
        self.onboard_invite_tried = true;
        self.onboard_invite_busy = true;
        self.queue_call(Call::Exposure);
        self.queue_call(Call::OnboardPairCreate);
        true
    }

    /// Flow restart (v1 remount): the next Connect entry
    /// mints a fresh invitation.
    pub fn reset_onboarding_invitation(&mut self) {
        self.onboard_invite = None;
        self.onboard_invite_busy = false;
        self.onboard_invite_tried = false;
    }

    /// Opens the Tools sheet for an entry, a found server
    /// (prefilled, saved switched off), or a new server.
    pub fn open_tool_sheet(&mut self, entry: Option<&McpEntry>, found: Option<&McpFound>) {
        let server = entry.map(|e| &e.server).or(found.map(|f| &f.server));
        let (form, edits) = match server {
            Some(server) => {
                let mut edits = vec![
                    TextEdit::new(&server.name),
                    TextEdit::new(&server.command),
                    TextEdit::new(server.args.join("\n")),
                    TextEdit::new(&server.cwd),
                    TextEdit::new(&server.url),
                ];
                let mut values = Vec::new();
                for (key, value, secret) in &server.values {
                    edits.push(TextEdit::new(key));
                    edits.push(TextEdit::new(if *secret {
                        ""
                    } else {
                        value.as_deref().unwrap_or_default()
                    }));
                    values.push((*secret, *secret));
                }
                (
                    ToolForm {
                        enabled: server.enabled,
                        kind: usize::from(server.kind == "http"),
                        values,
                        projects: server.projects.clone(),
                        harnesses: server.harnesses.clone(),
                        threads: server.threads.clone(),
                        process: match server.process.as_str() {
                            "shared" => 1,
                            "per_thread" => 2,
                            _ => 0,
                        },
                        keep_running: server.keep_running,
                    },
                    edits,
                )
            }
            None => (
                ToolForm {
                    enabled: true,
                    kind: 0,
                    values: Vec::new(),
                    projects: None,
                    harnesses: None,
                    threads: None,
                    process: 0,
                    keep_running: false,
                },
                vec![TextEdit::default(); 5],
            ),
        };
        self.tools_edits = edits;
        let entry_name = entry.map(|e| e.server.name.clone());
        if let Some(name) = &entry_name {
            self.queue_call(Call::ToolsOperations(name.clone()));
        }
        self.tools_sheet = Some(ToolSheet {
            entry_name,
            found: found.map(|f| (f.harness.clone(), f.name.clone())),
            form,
            problem: None,
            error: None,
            saving: false,
            confirming_remove: false,
            operations: None,
        });
    }

    /// Validates the sheet form (v1 serverFromForm) and
    /// queues the save; problems stay on the sheet.
    pub fn save_tool_sheet(&mut self) {
        let Some(sheet) = &self.tools_sheet else {
            return;
        };
        if sheet.saving {
            return;
        }
        let text = |slot: usize| {
            self.tools_edits
                .get(slot)
                .map_or_else(String::new, |edit| edit.text.clone())
        };
        let form = sheet.form.clone();
        let built = build_mcp_server(&form, &text);
        match built {
            Err(problem) => {
                if let Some(sheet) = &mut self.tools_sheet {
                    sheet.problem = Some(problem);
                }
            }
            Ok(mut server) => {
                let previous_name = sheet.entry_name.clone();
                let found = sheet.found.clone();
                if found.is_some() {
                    server["enabled"] = serde_json::json!(false);
                }
                if let Some(sheet) = &mut self.tools_sheet {
                    sheet.saving = true;
                    sheet.problem = None;
                    sheet.error = None;
                }
                self.queue_call(Call::ToolsSave {
                    server: server.to_string(),
                    previous_name,
                    found,
                });
            }
        }
    }

    /// Seeded Tools scene: gateway on, one running server,
    /// one missing its token, one found in Claude Code.
    pub fn seed_tools(&mut self) {
        let view = serde_json::json!({
            "enabled": true,
            "max_servers": 30,
            "servers": [
                {
                    "server": {
                        "name": "filesystem", "enabled": true,
                        "transport": {"kind": "stdio", "command": "npx",
                            "args": ["-y", "@modelcontextprotocol/server-filesystem", "/seed"]},
                        "scope": {}
                    },
                    "status": {"state": "connected",
                        "tools": ["read_file","write_file","list_directory","search_files","get_file_info","create_directory","move_file","edit_file","directory_tree","read_multiple_files","read_text_file","read_media_file","list_allowed_directories","search"],
                        "omitted_tools": []},
                    "per_thread": false
                },
                {
                    "server": {
                        "name": "github", "enabled": true,
                        "transport": {"kind": "http", "url": "https://api.githubcopilot.com/mcp/",
                            "headers": {"Authorization": {"secret": true}}},
                        "scope": {}
                    },
                    "status": {"state": "needs_sign_in",
                        "missing_secrets": ["Authorization"]},
                    "per_thread": false
                }
            ]
        });
        self.tools = Some(parse_mcp_view(&view));
        self.tools_found = Some(vec![McpFound {
            harness: "claude-code".to_owned(),
            name: "linear".to_owned(),
            server: parse_mcp_server(&serde_json::json!({
                "name": "linear", "enabled": true,
                "transport": {"kind": "http", "url": "https://mcp.linear.app/mcp"},
                "scope": {}
            })),
            added: false,
        }]);
        self.tools_requested = true;
    }

    /// Folds one settled settings-pane call. Errors land as
    /// named lines on their surface; nothing is faked.
    pub fn apply_call(&mut self, call: &Call, result: Result<serde_json::Value, String>) {
        match (call, result) {
            (Call::ScheduleRuns(id), Ok(value)) => {
                if self.schedule_runs_for.as_deref() == Some(id.as_str()) {
                    let (runs, older) = parse_schedule_runs(&value);
                    self.schedule_runs = Some(runs);
                    self.schedule_runs_older = older;
                    self.schedule_runs_error = None;
                    // v1 loadRuns putIn: the detail's schedule
                    // copy replaces the list row.
                    if let Some(schedule) = value.get("schedule") {
                        self.upsert_schedule(schedule);
                    }
                }
            }
            (Call::ScheduleRuns(id), Err(reason)) => {
                if self.schedule_runs_for.as_deref() == Some(id.as_str()) {
                    self.schedule_runs_error =
                        Some(format!("Couldn't load the past runs. {reason}"));
                    // Never show a stale hidden count under a
                    // failed reload (v1 fc0363e).
                    self.schedule_runs_older = false;
                }
            }
            (
                Call::ScheduleCreate(_) | Call::ScheduleDuplicate(_) | Call::ScheduleUpdate { .. },
                Ok(value),
            ) => {
                // v1 createSchedule/saveSchedule: the answer
                // joins the list and stays open, clean. A
                // duplicate's copy opens the same way
                // (createSchedule publishes it open) and
                // toasts "Copy created, paused".
                if matches!(call, Call::ScheduleDuplicate(_)) {
                    self.schedule_notice = Some("Copy created, paused".to_owned());
                }
                self.upsert_schedule(&value);
                let draft = draft_of(&value);
                if let Some(editor) = &mut self.schedule_editor {
                    editor.id = value
                        .get("id")
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_owned);
                    editor.saved = Some(draft.clone());
                    editor.draft = draft;
                    editor.saving = false;
                    editor.error = None;
                }
                self.seed_schedule_edits();
                if let Some(id) = self
                    .schedule_editor
                    .as_ref()
                    .and_then(|editor| editor.id.clone())
                    && self.schedule_runs_for.as_deref() != Some(id.as_str())
                {
                    self.schedule_runs = None;
                    self.schedule_runs_older = false;
                    self.schedule_runs_error = None;
                    self.schedule_runs_for = Some(id.clone());
                    self.queue_call(Call::ScheduleRuns(id));
                }
                self.queue_schedule_preview();
            }
            (Call::ScheduleCreate(_), Err(reason)) => {
                if let Some(editor) = &mut self.schedule_editor {
                    editor.saving = false;
                    editor.error = Some(format!("Couldn't create the schedule. {reason}"));
                }
            }
            (Call::ScheduleDuplicate(_), Err(reason)) => {
                // v1 toastProblem {action: 'duplicate the
                // schedule'}: named, the open schedule and
                // its edits untouched.
                if let Some(editor) = &mut self.schedule_editor {
                    editor.error = Some(format!("Couldn't duplicate the schedule. {reason}"));
                }
            }
            (Call::ScheduleUpdate { .. }, Err(reason)) => {
                if let Some(editor) = &mut self.schedule_editor {
                    editor.saving = false;
                    editor.error = Some(format!("Couldn't save the schedule. {reason}"));
                }
            }
            (Call::SchedulePreview { .. }, Ok(value)) => {
                let times = value
                    .get("times")
                    .and_then(serde_json::Value::as_array)
                    .map(|times| {
                        times
                            .iter()
                            .filter_map(serde_json::Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                let error = value
                    .get("error")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned);
                if let Some(editor) = &mut self.schedule_editor {
                    editor.preview = Some((times, error));
                }
            }
            // A preview refusal paints no tiles (v1 catch).
            (Call::SchedulePreview { .. }, Err(_)) => {
                if let Some(editor) = &mut self.schedule_editor {
                    editor.preview = None;
                }
            }
            (Call::ScheduleAccounts, Ok(value)) => {
                self.schedule_accounts = value
                    .get("accounts")
                    .and_then(serde_json::Value::as_array)
                    .map(|rows| {
                        rows.iter()
                            .filter_map(crate::features::parse_limit_account)
                            .collect()
                    })
                    .unwrap_or_default();
            }
            // A refused account read keeps the held list
            // (v1 `readAccounts(...).catch(() => {})`).
            (Call::ScheduleAccounts, Err(_)) => {}
            (Call::ScheduleRunNow(id), Ok(_)) => {
                // The run lands via schedules.changed ->
                // list -> last_run reload; ask now too so
                // PastRuns follows even without the notice.
                if self.schedule_runs_for.as_deref() == Some(id.as_str()) {
                    self.queue_call(Call::ScheduleRuns(id.clone()));
                }
            }
            (Call::ScheduleRunNow(_), Err(reason)) => {
                if let Some(editor) = &mut self.schedule_editor {
                    editor.error = Some(format!("Couldn't run the schedule. {reason}"));
                }
            }
            (Call::ScheduleDelete(id), Ok(_)) => {
                self.schedules.retain(|row| &row.id != id);
                self.open_schedule = None;
                self.schedule_editor = None;
                self.schedule_runs_for = None;
                self.schedule_runs = None;
            }
            (Call::ScheduleDelete(_), Err(reason)) => {
                if let Some(editor) = &mut self.schedule_editor {
                    editor.confirming_delete = false;
                    editor.error = Some(format!("Couldn't delete the schedule. {reason}"));
                }
            }
            (Call::ScheduleApprove { .. }, Ok(value)) => {
                self.upsert_schedule(&value);
            }
            (Call::ScheduleApprove { .. }, Err(reason)) => {
                if let Some(editor) = &mut self.schedule_editor {
                    editor.error = Some(format!("Couldn't approve the schedule. {reason}"));
                }
            }
            (Call::ScheduleMarkSeen(_), Ok(value)) => {
                self.upsert_schedule(&value);
            }
            // Best effort (v1): the count stays until the
            // next open.
            (Call::ScheduleMarkSeen(_), Err(_)) => {}
            (Call::Memory(call), result) => {
                let follow = self.memory.apply(call, result);
                for next in follow {
                    self.queue_call(Call::Memory(next));
                }
            }
            (Call::StorageStats, Ok(value)) => {
                self.storage = Some(crate::storage_rpc::StorageStats::parse(&value));
                self.storage_error = false;
            }
            (Call::StorageStats, Err(_)) => {
                // Held sizes stay painted (v1 keeps the
                // last stats); the error line only shows
                // while nothing was ever read.
                self.storage_error = true;
            }
            (Call::StorageReclaim, Ok(value)) => {
                self.storage_starting = false;
                if let Some(stats) = &mut self.storage {
                    stats.reclaim = crate::storage_rpc::Reclaim::parse(&value);
                }
                // v1 start() finally refreshes the sizes.
                self.queue_call(Call::StorageStats);
            }
            (Call::StorageReclaim, Err(_)) => {
                self.storage_starting = false;
                // v1 catch: the row paints failed, data
                // unchanged, Try again offered.
                if let Some(stats) = &mut self.storage {
                    stats.reclaim = crate::storage_rpc::Reclaim::Failed;
                }
                self.queue_call(Call::StorageStats);
            }
            (Call::StorageWorktrees, Ok(value)) => {
                self.worktrees = Some(crate::storage_rpc::Worktree::parse_list(&value));
                self.worktrees_error = false;
                self.queue_next_worktree_measure();
            }
            (Call::StorageWorktrees, Err(_)) => {
                self.worktrees_error = true;
            }
            (Call::WorktreeUsage(path), result) => {
                // A folder that vanished keeps "measuring"
                // off its row: size 0 paints blank (v1).
                let (total, build) = match &result {
                    Ok(value) => (
                        value
                            .get("total_bytes")
                            .and_then(serde_json::Value::as_u64)
                            .unwrap_or(0),
                        value
                            .get("build_output_bytes")
                            .and_then(serde_json::Value::as_u64),
                    ),
                    Err(_) => (0, Some(0)),
                };
                if let Some(rows) = &mut self.worktrees {
                    for row in rows.iter_mut().filter(|row| &row.path == path) {
                        if row.estimated_bytes.is_none() {
                            row.estimated_bytes = Some(total);
                            row.build_output_bytes = build;
                        }
                    }
                }
                if self.wt_measuring.as_deref() == Some(path.as_str()) {
                    self.wt_measuring = None;
                }
                self.queue_next_worktree_measure();
            }
            (Call::StorageWorktreesFree { .. }, Ok(value)) => {
                self.wt_freeing = false;
                self.wt_confirming = false;
                self.wt_free_error = None;
                self.wt_outcome = Some(crate::storage_rpc::free_up_outcome(&value));
                // v1 refresh() after a free-up.
                self.queue_call(Call::StorageWorktrees);
            }
            (Call::StorageWorktreesFree { .. }, Err(reason)) => {
                self.wt_freeing = false;
                self.wt_free_error = Some(reason);
            }
            (Call::ComputerStatus, Ok(value)) => {
                self.computer = Some(crate::computer_rpc::ComputerStatus::parse(&value));
                self.computer_error = false;
            }
            (Call::ComputerStatus, Err(_)) => {
                // Held status stays painted; the error
                // word only shows while nothing was read.
                self.computer_error = true;
            }
            (Call::Registry, Ok(value)) => {
                self.registry = Some(parse_registry(&value));
                self.registry_error = None;
            }
            (Call::Registry, Err(reason)) => {
                self.registry_error = Some(reason);
                self.registry_requested = false;
            }
            (Call::Install(id), Ok(_)) => {
                self.installing = None;
                self.install_confirm = None;
                if !self.added_agents.contains(id) {
                    self.added_agents.push(id.clone());
                }
                self.registry_requested = true;
                self.queue_call(Call::Registry);
            }
            (Call::Install(_), Err(reason)) => {
                self.installing = None;
                self.registry_error = Some(reason);
            }
            (Call::CheckHarness(kind), Ok(_)) => {
                self.checking = None;
                self.check_note = Some((kind.clone(), "Check started".to_owned()));
            }
            (Call::CheckHarness(kind), Err(reason)) => {
                self.checking = None;
                self.check_note = Some((kind.clone(), reason));
            }
            (Call::Devices, Ok(value)) => {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
                self.devices = Some(parse_devices(&value, now));
                self.devices_error = None;
            }
            (Call::Devices, Err(reason)) => {
                self.devices_error = Some(reason);
                self.devices_requested = false;
            }
            (Call::Exposure, Ok(value)) => {
                self.exposure_tailscale =
                    value.get("tailscale").and_then(serde_json::Value::as_bool);
                self.exposure = Some(parse_exposure(&value));
            }
            // Exposure is a strip fact: a daemon without it
            // just keeps the fact hidden (v1 swallows).
            (Call::Exposure, Err(_)) => {}
            (Call::Revoke(id), Ok(_)) => {
                if let Some(rows) = &mut self.devices {
                    for row in rows.iter_mut().filter(|r| &r.id == id) {
                        row.revoked = true;
                    }
                }
            }
            (Call::PairCreate { .. }, Ok(value)) => {
                let invitation = Invitation {
                    code: value
                        .get("code")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    expires_at: value
                        .get("expires_at")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    endpoints: value
                        .get("endpoints")
                        .and_then(serde_json::Value::as_array)
                        .map(|rows| {
                            rows.iter()
                                .filter_map(serde_json::Value::as_str)
                                .map(str::to_owned)
                                .collect()
                        })
                        .unwrap_or_default(),
                    expired: false,
                };
                let address = suggested_address(&invitation.endpoints, self.exposure.as_ref());
                self.pair_address = TextEdit::new(&address);
                if let Some(pair) = &mut self.pair {
                    pair.busy = false;
                    pair.error = None;
                    pair.copied = false;
                    pair.invitation = Some(invitation);
                }
            }
            (Call::PairCreate { .. }, Err(reason)) => {
                if let Some(pair) = &mut self.pair {
                    pair.busy = false;
                    pair.error = Some(format!("Couldn't create the invitation. {reason}"));
                }
            }
            (Call::OnboardPairCreate, Ok(value)) => {
                self.onboard_invite_busy = false;
                let endpoints: Vec<String> = value
                    .get("endpoints")
                    .and_then(serde_json::Value::as_array)
                    .map(|rows| {
                        rows.iter()
                            .filter_map(serde_json::Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                let address = suggested_address(&endpoints, self.exposure.as_ref());
                // v1: no address, a loopback address, or no
                // environment id paints the placeholder, no QR.
                self.onboard_invite = if address.is_empty() || is_loopback_address(&address) {
                    None
                } else {
                    pairing_link(
                        &address,
                        value
                            .get("code")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or_default(),
                        &self.environment_id,
                    )
                };
            }
            // v1 swallows the failure (`.catch(() => null)`):
            // placeholder stays, Pairing options is the route.
            (Call::OnboardPairCreate, Err(_)) => {
                self.onboard_invite_busy = false;
                self.onboard_invite = None;
            }
            (Call::ExposureSet { .. }, Ok(value)) => {
                self.exposure_tailscale =
                    value.get("tailscale").and_then(serde_json::Value::as_bool);
                self.exposure = Some(parse_exposure(&value));
                // A live invitation follows the new exposure:
                // fresh code at the reachable address (v1).
                let recreate = self
                    .pair
                    .as_ref()
                    .is_some_and(|pair| pair.invitation.is_some());
                if let Some(pair) = &mut self.pair {
                    pair.exposure_busy = false;
                }
                if recreate {
                    self.create_invitation();
                }
            }
            (Call::ExposureSet { .. }, Err(reason)) => {
                if let Some(pair) = &mut self.pair {
                    pair.exposure_busy = false;
                    pair.error = Some(format!(
                        "Couldn't change how this machine is reached. {reason}"
                    ));
                }
            }
            (Call::Restore(id), Ok(_)) => {
                if let Some(rows) = &mut self.devices {
                    for row in rows.iter_mut().filter(|r| &r.id == id) {
                        row.revoked = false;
                    }
                }
            }
            (Call::DeleteToken(id), Ok(_)) => {
                if let Some(rows) = &mut self.devices {
                    rows.retain(|r| &r.id != id);
                }
            }
            (Call::Restore(_) | Call::DeleteToken(_), Err(reason)) => {
                self.devices_error = Some(reason);
            }
            (Call::ToolsGet, Ok(value)) => {
                self.tools = Some(parse_mcp_view(&value));
                self.tools_error = None;
            }
            (Call::ToolsGet, Err(reason)) => {
                if self.tools.is_none() {
                    self.tools_error = Some(reason);
                }
                self.tools_requested = false;
            }
            (Call::ToolsFound, Ok(value)) => {
                self.tools_found = Some(
                    value
                        .get("servers")
                        .and_then(serde_json::Value::as_array)
                        .map(|rows| {
                            rows.iter()
                                .map(|row| McpFound {
                                    harness: row
                                        .get("harness")
                                        .and_then(serde_json::Value::as_str)
                                        .unwrap_or_default()
                                        .to_owned(),
                                    name: row
                                        .get("name")
                                        .and_then(serde_json::Value::as_str)
                                        .unwrap_or_default()
                                        .to_owned(),
                                    server: parse_mcp_server(
                                        row.get("server").unwrap_or(&serde_json::Value::Null),
                                    ),
                                    added: row
                                        .get("added")
                                        .and_then(serde_json::Value::as_bool)
                                        .unwrap_or(false),
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                );
                self.tools_found_error = None;
            }
            (Call::ToolsFound, Err(reason)) => {
                if self.tools_found.is_none() {
                    self.tools_found_error = Some(reason);
                }
            }
            (
                Call::ToolsSetEnabled(_) | Call::ToolsSave { .. } | Call::ToolsRemove(_),
                Ok(value),
            ) => {
                self.tools = Some(parse_mcp_view(&value));
                self.tools_error = None;
                self.tools_busy.clear();
                if self.tools_sheet.as_ref().is_some_and(|sheet| sheet.saving) {
                    self.tools_sheet = None;
                }
                self.queue_call(Call::ToolsFound);
            }
            (Call::ToolsCheck(_), Ok(_)) => {
                self.tools_busy.clear();
                self.queue_call(Call::ToolsGet);
                self.queue_call(Call::ToolsFound);
            }
            (
                Call::ToolsSetEnabled(_)
                | Call::ToolsSave { .. }
                | Call::ToolsRemove(_)
                | Call::ToolsCheck(_),
                Err(reason),
            ) => {
                self.tools_busy.clear();
                if let Some(sheet) = &mut self.tools_sheet
                    && sheet.saving
                {
                    sheet.saving = false;
                    sheet.error = Some(reason);
                } else {
                    self.tools_error = Some(reason);
                }
            }
            (Call::ToolsOperations(_), Ok(value)) => {
                if let Some(sheet) = &mut self.tools_sheet {
                    sheet.operations = Some(
                        value
                            .get("operations")
                            .and_then(serde_json::Value::as_array)
                            .map(|rows| {
                                rows.iter()
                                    .map(|row| {
                                        let (line, tone) = mcp_operation_line(
                                            row.get("tool")
                                                .and_then(serde_json::Value::as_str)
                                                .unwrap_or_default(),
                                            row.get("state")
                                                .and_then(serde_json::Value::as_str)
                                                .unwrap_or_default(),
                                            row.get("problem").and_then(serde_json::Value::as_str),
                                        );
                                        (line, tone.to_owned())
                                    })
                                    .collect()
                            })
                            .unwrap_or_default(),
                    );
                }
            }
            (Call::ToolsOperations(_), Err(_)) => {
                if let Some(sheet) = &mut self.tools_sheet {
                    sheet.operations = Some(Vec::new());
                }
            }
            (Call::RevokeAll, Ok(_)) => {
                if let Some(rows) = &mut self.devices {
                    for row in rows.iter_mut() {
                        row.revoked = true;
                    }
                }
            }
            (Call::Revoke(_) | Call::RevokeAll, Err(reason)) => {
                self.devices_error = Some(reason);
            }
        }
    }

    /// Re-read cadence while a pane is open (v1: devices
    /// 5s, exposure 10s; registry once on entry). Called
    /// from `poll` with the frame clock; only connected
    /// panes queue, seeded scenes never fetch.
    pub fn tick(&mut self, now: f64, connected: On) {
        // Factory reset run settles here: phase label for
        // the busy button, failure back to the type step
        // with the reason (v1 start().catch). Success
        // exits the process, so it never settles.
        if self.reset_step == ResetStep::Running {
            let (phase, error) = crate::bundle::reset_status();
            if let Some(error) = error {
                self.reset_step = ResetStep::Type;
                self.reset_phase = None;
                self.reset_error = Some(error);
            } else if let Some(phase) = phase {
                self.reset_phase = Some(phase.label());
            }
        }
        if connected == On::Yes && self.pair.is_some() {
            // Dialog list/exposure follow the page cadence;
            // the invitation code expires on wall time.
            if now >= self.devices_due {
                self.devices_due = now + 5.0;
                self.queue_call(Call::Devices);
            }
            if let Some(pair) = &mut self.pair
                && let Some(invitation) = &mut pair.invitation
                && !invitation.expired
            {
                let wall = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
                if let Some(at) = crate::rest::rfc3339_secs(&invitation.expires_at)
                    && wall >= at
                {
                    invitation.expired = true;
                    pair.zoom = false;
                }
            }
        }
        if connected == On::Yes {
            // Memory search/autosave timers run for the
            // Pal drawer too, not only the settings page.
            for call in self.memory.tick(now) {
                self.queue_call(Call::Memory(call));
            }
        }
        if !self.open || connected == On::No {
            return;
        }
        match TABS[self.tab.min(TABS.len() - 1)].id {
            "agents" if self.agent_page == 0 => {
                if self.acp_supported == Some(true)
                    && self.registry.is_none()
                    && !self.registry_requested
                {
                    self.registry_requested = true;
                    self.queue_call(Call::Registry);
                }
            }
            "memory" => {
                for call in self.memory.enter_settings() {
                    self.queue_call(Call::Memory(call));
                }
            }
            "tools" => {
                if !self.tools_requested {
                    self.tools_requested = true;
                    self.queue_call(Call::ToolsGet);
                    self.queue_call(Call::ToolsFound);
                }
            }
            "devices" => {
                if now >= self.devices_due {
                    self.devices_due = now + 5.0;
                    self.devices_requested = true;
                    self.queue_call(Call::Devices);
                }
                if now >= self.exposure_due {
                    self.exposure_due = now + 10.0;
                    self.queue_call(Call::Exposure);
                }
            }
            "storage" => {
                // v1 useStorageStats: while images are
                // still moving out of the database the
                // sizes re-read every 4s; the interval
                // dies with the page or the rewrite.
                let moving = self.storage.as_ref().is_some_and(|stats| !stats.media_done);
                if !moving {
                    self.storage_poll_due = 0.0;
                } else if self.storage_poll_due == 0.0 {
                    self.storage_poll_due = now + 4.0;
                } else if now >= self.storage_poll_due {
                    self.storage_poll_due = now + 4.0;
                    if !self
                        .outbox
                        .iter()
                        .any(|out| matches!(out, Out::Call(Call::StorageStats)))
                    {
                        self.queue_call(Call::StorageStats);
                    }
                }
            }
            _ => {
                self.storage_poll_due = 0.0;
            }
        }
    }

    /// Seeded providers scene data (settings-agents snap):
    /// installed rows with versions/paths, the registry
    /// catalog (37, v1 fixture count), switches live.
    /// Scene-only; live panes read the daemon.
    pub fn seed_agents(&mut self) {
        // Ref seed (8e4c057 fakedaemon): settings document
        // has no `disabled_providers` (no switches) and
        // `daemon.info.features` is [] (no ACP: the
        // "More agents" update row, no registry grid).
        self.disabled_providers = None;
        self.acp_supported = Some(false);
        self.compaction_background = vec!["claude-code".to_owned()];
        self.compaction_tokens = vec![("codex".to_owned(), 200_000)];
        let popular: [(&str, &str, &str, &str); 6] = [
            (
                "gemini",
                "Gemini CLI",
                "Google",
                "Google's open-source AI agent for the terminal.",
            ),
            (
                "github-copilot-cli",
                "GitHub Copilot CLI",
                "GitHub",
                "Copilot in your terminal, with your GitHub context.",
            ),
            (
                "goose",
                "Goose",
                "Block",
                "An open-source agent that runs tasks on your machine.",
            ),
            (
                "qwen-code",
                "Qwen Code",
                "Alibaba",
                "Qwen models for coding in the terminal.",
            ),
            (
                "cline",
                "Cline",
                "Cline",
                "An autonomous coding agent in your editor and terminal.",
            ),
            (
                "opencode",
                "OpenCode",
                "SST",
                "The open-source coding agent for the terminal.",
            ),
        ];
        let mut agents: Vec<RegistryAgent> = popular
            .iter()
            .map(|(id, name, publisher, desc)| RegistryAgent {
                id: (*id).to_owned(),
                name: (*name).to_owned(),
                version: "1.0.0".to_owned(),
                description: (*desc).to_owned(),
                publisher: (*publisher).to_owned(),
                installable: true,
                unavailable_reason: String::new(),
                looks_like: None,
            })
            .collect();
        for i in 7..=37 {
            agents.push(RegistryAgent {
                id: format!("agent-{i}"),
                name: format!("Agent {i}"),
                version: "1.0.0".to_owned(),
                description: "A coding agent from the registry.".to_owned(),
                publisher: String::new(),
                installable: true,
                unavailable_reason: String::new(),
                looks_like: None,
            });
        }
        self.registry = Some(agents);
        self.registry_requested = true;
    }

    /// Seeded paired-devices scene (settings-devices snap):
    /// two active devices, one revoked, Tailscale reach.
    pub fn seed_devices(&mut self) {
        self.devices = Some(vec![
            DeviceRow {
                id: "seed-phone".to_owned(),
                label: "Grope's iPhone".to_owned(),
                caption: "Operator · used 2h ago · expires Jan 22".to_owned(),
                role: "operator".to_owned(),
                revoked: false,
            },
            DeviceRow {
                id: "seed-tablet".to_owned(),
                label: "iPad".to_owned(),
                caption: "Viewer · used 3d ago".to_owned(),
                role: "viewer".to_owned(),
                revoked: false,
            },
            DeviceRow {
                id: "seed-old".to_owned(),
                label: "Old phone".to_owned(),
                caption: "Operator · never used".to_owned(),
                role: "operator".to_owned(),
                revoked: true,
            },
        ]);
        self.devices_requested = true;
        self.exposure_tailscale = Some(true);
        self.access_writes = true;
        self.exposure = Some(ExposureInfo {
            tailscale: true,
            tailscale_ip: Some("100.64.0.2".to_owned()),
            installed: Some(true),
            running: Some(true),
            dns_name: Some("studio.example.ts.net".to_owned()),
            magic_dns: Some(true),
            https_certs: Some(true),
            mode: Some("magic_dns_ws".to_owned()),
            ..ExposureInfo::default()
        });
    }

    /// Seeded pair-dialog scene: devices seed plus a live
    /// invitation at a Tailscale address (QR paints).
    pub fn seed_pair(&mut self) {
        self.seed_devices();
        self.environment_id = "seed-environment".to_owned();
        let mut pair = PairDialog::default();
        self.pair_address = TextEdit::new("https://studio.example.ts.net");
        pair.invitation = Some(Invitation {
            code: "123456".to_owned(),
            expires_at: "2027-01-22T14:32:00Z".to_owned(),
            endpoints: vec!["https://studio.example.ts.net".to_owned()],
            expired: false,
        });
        self.pair = Some(pair);
    }

    /// Keep the typed-answer field bound to the front
    /// request: a new front card starts from its prefill
    /// (or its kept draft's typed answer, v1 reopen).
    pub fn sync_request_custom(&mut self) {
        let Some(front) = self.requests.first() else {
            return;
        };
        if self.request_custom_for == front.id {
            return;
        }
        self.request_custom_for = front.id.clone();
        let kept = self
            .question_drafts
            .iter()
            .find(|draft| draft.key == front.id)
            .and_then(|draft| draft.answers.first())
            .map(|answer| answer.custom.clone())
            .filter(|custom| !custom.is_empty());
        self.request_custom = TextEdit::new(kept.as_deref().unwrap_or(&front.prefill));
    }

    /// Load kept question drafts from the app root (live
    /// startup; seeded scenes never load, so snaps and
    /// tests stay hermetic).
    pub fn load_question_drafts(&mut self) {
        self.drafts_loaded = true;
        let Some(path) = crate::bundle::data_dir()
            .parent()
            .map(|root| root.join("question-drafts.json"))
        else {
            return;
        };
        if let Some(value) = std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        {
            self.question_drafts = parse_question_drafts(&value);
        }
    }

    fn save_question_drafts(&self) {
        if !self.drafts_loaded {
            return;
        }
        let Some(root) = crate::bundle::data_dir()
            .parent()
            .map(std::path::Path::to_path_buf)
        else {
            return;
        };
        let saved = std::fs::create_dir_all(&root).and_then(|()| {
            std::fs::write(
                root.join("question-drafts.json"),
                question_drafts_json(&self.question_drafts).to_string(),
            )
        });
        if let Err(reason) = saved {
            eprintln!("question drafts not saved: {reason}");
        }
    }

    pub fn clear_question_draft(&mut self, key: &str) {
        self.question_drafts.retain(|draft| draft.key != key);
        self.save_question_drafts();
    }

    /// A declined draft no composer took back stays saved
    /// for the restore notice (v1
    /// `markQuestionDraftRestorePending`).
    pub fn mark_question_draft_restore_pending(&mut self, key: &str) {
        if let Some(draft) = self
            .question_drafts
            .iter_mut()
            .find(|draft| draft.key == key)
        {
            draft.restore_pending = true;
        }
        self.save_question_drafts();
    }

    /// Answer the front request with option `i`; the queue
    /// advances and the decision kind is recorded.
    /// Declining a question returns its typed answer (and
    /// any kept attachments) for the composer (v1
    /// 2919c24): secret answers never return, declining
    /// with nothing typed returns `None` and leaves the
    /// composer untouched.
    pub fn answer(&mut self, i: usize) -> Option<DeclinedReturn> {
        if self.requests.is_empty() {
            return None;
        }
        self.sync_request_custom();
        let front = self.requests.remove(0);
        let kind = front
            .options
            .get(i)
            .map_or("decline", |(_, kind)| kind.as_str())
            .to_owned();
        self.outbox.push(Out::Respond {
            id: front.id.clone(),
            decision: if kind == "decline" {
                "deny".to_owned()
            } else {
                kind.clone()
            },
        });
        self.answered.push(kind.clone());
        if self.requests.is_empty() {
            self.requests_open = false;
        }
        let typed = self.request_custom.text.trim().to_owned();
        let touched =
            front.custom && !front.secret && !typed.is_empty() && typed != front.prefill.trim();
        self.request_custom = TextEdit::default();
        self.request_custom_for = String::new();
        if kind != "decline" {
            self.clear_question_draft(&front.id);
            return None;
        }
        // Kept draft (reopened card / attachments) merges
        // with what was typed on this card.
        let mut draft = self
            .question_drafts
            .iter()
            .find(|draft| draft.key == front.id)
            .cloned()
            .unwrap_or_else(|| QuestionDraft {
                key: front.id.clone(),
                thread_id: front.thread_id.clone(),
                answers: Vec::new(),
                updated_at: 0,
                restore_pending: false,
            });
        if front.secret {
            draft.answers.clear();
        } else if touched {
            let title = if front.tool == "ui_input" || front.tool == "ui_editor" {
                if front.summary.is_empty() {
                    "Question".to_owned()
                } else {
                    front.summary.clone()
                }
            } else {
                front.title.clone()
            };
            let id = if front.tool == "ui_input" || front.tool == "ui_editor" {
                "form"
            } else {
                "0"
            };
            if let Some(answer) = draft.answers.first_mut() {
                answer.title = title;
                answer.custom = typed;
                answer.touched = true;
            } else {
                draft.answers.push(QuestionDraftAnswer {
                    id: id.to_owned(),
                    title,
                    selected: Vec::new(),
                    custom: typed,
                    attachments: Vec::new(),
                    touched: true,
                });
            }
        }
        draft.thread_id = front.thread_id.clone();
        draft.updated_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| i64::try_from(elapsed.as_millis()).unwrap_or(0));
        draft.restore_pending = false;
        let lines = draft_restore_lines(&draft);
        let attachments = draft_restore_attachments(&draft);
        if lines.is_empty() && attachments.is_empty() {
            self.clear_question_draft(&front.id);
            return None;
        }
        self.question_drafts.retain(|held| held.key != front.id);
        self.question_drafts.push(draft);
        self.save_question_drafts();
        Some(DeclinedReturn {
            key: front.id,
            thread_id: front.thread_id,
            lines,
            attachments,
        })
    }

    /// Tab indices matching the search query (label +
    /// keywords + description, plus the theme search
    /// entries landing on Appearance; the full v1 ranked
    /// section/control result list is still owed).
    pub fn visible_tabs(&self) -> Vec<usize> {
        let q = self.query.text.trim().to_lowercase();
        let hits = search_entries(&q);
        TABS.iter()
            .enumerate()
            .filter(|(i, tab)| {
                q.is_empty()
                    || tab.label.to_lowercase().contains(&q)
                    || tab.keywords.contains(&q)
                    || tab.desc.to_lowercase().contains(&q)
                    || hits.iter().any(|entry| entry.tab == *i)
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// Deep-link to a search entry/section id (v1
    /// `openSettings({ tab, section })`): opens Settings on
    /// the entry's tab (Appearance at the sub-page holding
    /// the target). Returns false for an unknown id.
    pub fn open_section(&mut self, id: &str) -> bool {
        let Some(entry) = SEARCH_ENTRIES
            .iter()
            .find(|entry| entry.id == id || entry.section == id)
        else {
            return false;
        };
        self.open = true;
        self.tab = entry.tab;
        if entry.tab == APPEARANCE_TAB {
            self.appearance_page = appearance_page_for(Some(entry.section));
        } else if entry.tab == AGENTS_TAB {
            self.agent_page = 0;
        }
        self.query = TextEdit::default();
        true
    }
}

/// One variant's window material (v1
/// `platform/translucency.ts` `VariantMaterial` at
/// `6b5042c`): persisted in `appearance.json` under
/// `window.dark` / `window.light`, never the daemon doc.
/// The native backdrop itself (macOS vibrancy / Windows
/// DWM mica-acrylic / blur radius) has no Rune substrate
/// yet, so the choice is stored and painted honestly
/// while the window stays solid on this system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VariantMaterial {
    pub translucent: bool,
    pub contrast_boost: u8,
    pub clear_backdrop: bool,
    pub sidebar_opacity: u8,
    pub content_opacity: u8,
    pub last_content_opacity: u8,
    pub blur: Option<u8>,
    pub surface_opacity: Option<u8>,
}

impl VariantMaterial {
    /// Seeded-scene state: the reference captures pin a
    /// solid window (`Contrast 0%` summary only).
    pub const SEEDED: Self = Self {
        translucent: false,
        contrast_boost: 0,
        clear_backdrop: false,
        sidebar_opacity: 80,
        content_opacity: 100,
        last_content_opacity: 90,
        blur: None,
        surface_opacity: None,
    };

    /// v1 `defaultVariantMaterial`: translucent
    /// sidebar-only on macOS/Windows (blur 64 on macOS,
    /// Auto/Mica on Windows), solid on Linux without a
    /// blur-capable compositor (the sharp defaults).
    fn platform_default() -> Self {
        if cfg!(target_os = "linux") {
            Self {
                translucent: false,
                sidebar_opacity: 97,
                last_content_opacity: 97,
                surface_opacity: Some(95),
                ..Self::SEEDED
            }
        } else {
            Self {
                translucent: true,
                blur: if cfg!(target_os = "macos") {
                    Some(64)
                } else {
                    None
                },
                ..Self::SEEDED
            }
        }
    }

    /// Content opacity 100 is the "Sidebar only" preset
    /// (v1 `isSidebarOnly`).
    pub fn sidebar_only(self) -> bool {
        self.content_opacity >= 100
    }

    /// v1 `normalizeVariantMaterial`: anything unusable
    /// falls back to the platform default, numbers clamp
    /// then round (`integerInRange`).
    fn normalize(
        value: Option<&serde_json::Value>,
        legacy_boost: Option<&serde_json::Value>,
    ) -> Self {
        let fallback = Self::platform_default();
        let get = |key: &str| value.and_then(|v| v.get(key));
        let ranged = |raw: Option<&serde_json::Value>, min: u8, max: u8, or: u8| {
            raw.and_then(serde_json::Value::as_f64)
                .filter(|n| n.is_finite())
                .map_or(or, |n| {
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "clamped to the u8 range first"
                    )]
                    let clamped = n.round().clamp(f64::from(min), f64::from(max)) as u8;
                    clamped
                })
        };
        Self {
            translucent: match get("material").and_then(serde_json::Value::as_str) {
                Some("solid") => false,
                Some("translucent") => true,
                _ => fallback.translucent,
            },
            contrast_boost: ranged(get("contrastBoost").or(legacy_boost), 0, 200, 0),
            clear_backdrop: get("clearBackdrop") == Some(&serde_json::json!(true)),
            sidebar_opacity: ranged(get("sidebarOpacity"), 0, 100, fallback.sidebar_opacity),
            content_opacity: ranged(get("contentOpacity"), 0, 100, fallback.content_opacity),
            // 100 would make the preset restore itself.
            last_content_opacity: match get("lastContentOpacity")
                .and_then(serde_json::Value::as_f64)
            {
                Some(n) if n.is_finite() && n < 99.5 => ranged(
                    get("lastContentOpacity"),
                    0,
                    99,
                    fallback.last_content_opacity,
                ),
                _ => fallback.last_content_opacity,
            },
            blur: match get("blur") {
                Some(serde_json::Value::Null) => None,
                Some(raw) if raw.as_f64().is_some_and(f64::is_finite) => {
                    Some(ranged(Some(raw), 1, 64, 1))
                }
                _ => fallback.blur,
            },
            surface_opacity: match get("surfaceOpacity") {
                Some(serde_json::Value::Null) => None,
                Some(raw) if raw.as_f64().is_some_and(f64::is_finite) => {
                    Some(ranged(Some(raw), 0, 100, 0))
                }
                _ => fallback.surface_opacity,
            },
        }
    }

    /// A saved v2 variant (`opacity`, `sidebarOnly`) as
    /// the v3 fields (v1 `migrateV2`).
    fn migrate_v2(value: Option<&serde_json::Value>) -> Self {
        let fallback = Self::platform_default();
        let opacity = value
            .and_then(|v| v.get("opacity"))
            .and_then(serde_json::Value::as_f64)
            .filter(|n| n.is_finite())
            .map_or(fallback.sidebar_opacity, |n| {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "clamped to the u8 range first"
                )]
                let clamped = n.round().clamp(15.0, 100.0) as u8;
                clamped
            });
        let sidebar_only = value
            .and_then(|v| v.get("sidebarOnly"))
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(true);
        let saved_opacity = value
            .and_then(|v| v.get("opacity"))
            .and_then(serde_json::Value::as_f64)
            .is_some_and(f64::is_finite);
        let mut doc = serde_json::json!({
            "sidebarOpacity": opacity,
            "contentOpacity": if sidebar_only { 100 } else { opacity },
            "lastContentOpacity": if !saved_opacity {
                fallback.last_content_opacity
            } else if opacity < 100 {
                opacity
            } else {
                90
            },
        });
        if let (Some(obj), Some(src)) = (doc.as_object_mut(), value) {
            for key in ["material", "blur"] {
                if let Some(raw) = src.get(key) {
                    obj.insert(key.to_owned(), raw.clone());
                }
            }
        }
        Self::normalize(Some(&doc), None)
    }

    fn to_json(self) -> serde_json::Value {
        serde_json::json!({
            "material": if self.translucent { "translucent" } else { "solid" },
            "contrastBoost": self.contrast_boost,
            "clearBackdrop": self.clear_backdrop,
            "sidebarOpacity": self.sidebar_opacity,
            "contentOpacity": self.content_opacity,
            "lastContentOpacity": self.last_content_opacity,
            "blur": self.blur,
            "surfaceOpacity": self.surface_opacity,
        })
    }

    /// The collapsed Advanced summary (v1
    /// `WindowMaterialSection`): contrast always, the
    /// opacity trio while translucent; the backdrop word
    /// only paints on vibrancy/DWM, which Rune lacks.
    fn summary(self, variant: crate::theme::Variant) -> String {
        let mut parts = vec![format!("Contrast {}%", self.contrast_boost)];
        if self.translucent {
            parts.push(format!("Sidebar {}%", self.sidebar_opacity));
            parts.push(format!("Content {}%", self.content_opacity));
            if !self.sidebar_only() {
                parts.push(format!(
                    "Surface {}%",
                    self.surface_opacity
                        .unwrap_or(if variant.is_dark() { 55 } else { 70 })
                ));
            }
        }
        parts.join(" · ")
    }

    /// v1 `advancedDefaults` + `isAdvancedDefault` (the
    /// Sidebar only preset aside): Reset is disabled at
    /// the defaults.
    fn advanced_default(self, variant: crate::theme::Variant) -> bool {
        let d = Self::platform_default();
        self.contrast_boost == 0
            && !self.clear_backdrop
            && self.sidebar_opacity == d.sidebar_opacity
            && self.blur == d.blur
            && (self.sidebar_only() || self.content_opacity == d.last_content_opacity)
            && (self.surface_opacity == d.surface_opacity
                || (d.surface_opacity.is_none()
                    && self.surface_opacity == Some(if variant.is_dark() { 55 } else { 70 })))
    }

    fn reset_advanced(&mut self) {
        let d = Self::platform_default();
        self.contrast_boost = 0;
        self.clear_backdrop = false;
        self.sidebar_opacity = d.sidebar_opacity;
        self.content_opacity = if self.sidebar_only() {
            100
        } else {
            d.last_content_opacity
        };
        self.last_content_opacity = d.last_content_opacity;
        self.blur = d.blur;
        self.surface_opacity = d.surface_opacity;
    }
}

/// v1 `migrateWindow`: the saved `window` map as
/// `[dark, light]`. v3 normalizes (an early shared
/// `contrastBoost` folds in), v2 migrates its single
/// opacity, the unversioned glass switch keeps
/// whole-window glass, anything else is the defaults.
fn migrate_window(doc: Option<&serde_json::Value>) -> [VariantMaterial; 2] {
    let window = doc.and_then(|d| d.get("window"));
    let variant = |name: &str| window.and_then(|w| w.get(name));
    match doc
        .and_then(|d| d.get("version"))
        .and_then(serde_json::Value::as_i64)
    {
        Some(3) => {
            let legacy = doc.and_then(|d| d.get("contrastBoost"));
            [
                VariantMaterial::normalize(variant("dark"), legacy),
                VariantMaterial::normalize(variant("light"), legacy),
            ]
        }
        Some(2) => [
            VariantMaterial::migrate_v2(variant("dark")),
            VariantMaterial::migrate_v2(variant("light")),
        ],
        None if doc.and_then(|d| d.get("translucent")) == Some(&serde_json::json!(true)) => {
            let glass = VariantMaterial {
                translucent: true,
                sidebar_opacity: 90,
                content_opacity: 90,
                last_content_opacity: 90,
                blur: Some(64),
                ..VariantMaterial::platform_default()
            };
            [glass; 2]
        }
        _ => [VariantMaterial::platform_default(); 2],
    }
}

/// v1 settings/appearance.ts `migrate`: only an explicit
/// light/dark survives; missing, corrupt, or unknown reads
/// as system (2), the fresh-install default.
fn appearance_theme(doc: Option<&serde_json::Value>) -> usize {
    match doc
        .and_then(|d| d.get("theme"))
        .and_then(serde_json::Value::as_str)
    {
        Some("light") => 0,
        Some("dark") => 1,
        _ => 2,
    }
}

/// v1 `resolvedAppearance`: light/dark as picked, system
/// through the launch variant.
pub(crate) fn appearance_mode(theme: usize) -> Mode {
    resolved_mode(theme, launch_mode())
}

fn resolved_mode(theme: usize, launch: Mode) -> Mode {
    if theme == 1 || (theme == 2 && launch == Mode::Dark) {
        Mode::Dark
    } else {
        Mode::Light
    }
}

/// v1 platform/launchVariant.ts: `KOKO_APPEARANCE` forces;
/// macOS reads AppleInterfaceStyle, other Unix reads the
/// GNOME color-scheme, everything else (Windows included,
/// where v1's gsettings spawn simply fails) launches
/// light. The live macOS poll is still owed.
fn launch_mode() -> Mode {
    match std::env::var("KOKO_APPEARANCE").as_deref() {
        Ok("dark") => return Mode::Dark,
        Ok("light") => return Mode::Light,
        _ => {}
    }
    if launch_dark() {
        Mode::Dark
    } else {
        Mode::Light
    }
}

fn launch_dark() -> bool {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("defaults")
            .args(["read", "-g", "AppleInterfaceStyle"])
            .output()
            .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).trim() == "Dark")
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "color-scheme"])
            .output()
            .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains("'prefer-dark'"))
    }
    #[cfg(not(unix))]
    {
        false
    }
}

/// Writes the theme choice into the appearance file,
/// preserving siblings (v1 spreads the stored prefs, so a
/// `window` material section survives a theme pick) and
/// stamping the v3 schema; temp file + rename like
/// `save_device_pref`.
fn save_appearance(path: &std::path::Path, theme: &str) -> Result<(), String> {
    let mut doc = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .filter(serde_json::Value::is_object)
        .unwrap_or_else(|| serde_json::json!({}));
    if let Some(obj) = doc.as_object_mut() {
        obj.insert("version".to_owned(), serde_json::json!(3));
        obj.insert(
            "theme".to_owned(),
            serde_json::Value::String(theme.to_owned()),
        );
    }
    let root = path.parent().ok_or("no app data directory")?;
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, doc.to_string()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

/// Writes the window material into the appearance file
/// (v1 `apply` with persist): version 3, the held theme
/// choice, both variants; sibling keys survive. Temp
/// file + rename like `save_appearance`.
fn save_window_material(
    path: &std::path::Path,
    theme: usize,
    window: [VariantMaterial; 2],
) -> Result<(), String> {
    let mut doc = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .filter(serde_json::Value::is_object)
        .unwrap_or_else(|| serde_json::json!({}));
    if let Some(obj) = doc.as_object_mut() {
        obj.insert("version".to_owned(), serde_json::json!(3));
        obj.insert(
            "theme".to_owned(),
            serde_json::Value::String(["light", "dark", "system"][theme.min(2)].to_owned()),
        );
        // Merge into the stored variants instead of
        // replacing them: unknown keys a newer v1 wrote
        // inside `window.dark` / `window.light` (and
        // beside them) survive a material save here,
        // the same sibling rule as the top level.
        let mut stored = obj
            .get("window")
            .and_then(serde_json::Value::as_object)
            .cloned()
            .unwrap_or_default();
        for (name, variant) in [("dark", window[0]), ("light", window[1])] {
            let mut merged = stored
                .get(name)
                .and_then(serde_json::Value::as_object)
                .cloned()
                .unwrap_or_default();
            if let Some(fields) = variant.to_json().as_object() {
                for (key, value) in fields {
                    merged.insert(key.clone(), value.clone());
                }
            }
            stored.insert(name.to_owned(), serde_json::Value::Object(merged));
        }
        obj.insert("window".to_owned(), serde_json::Value::Object(stored));
    }
    let root = path.parent().ok_or("no app data directory")?;
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, doc.to_string()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

/// Device-local switch keys and their v1 preference names
/// (04b022b): `platform/prefs.ts` app.json keys, plus the
/// two shell-persist keys (`koko.askBeforeClose`,
/// `koko.files.wrap`). These never enter daemon settings;
/// `patch` writes them to `device-prefs.json` instead.
/// `None` = not a device-local switch.
fn device_pref(key: &str, value: &str) -> Option<(&'static str, serde_json::Value)> {
    let boolean = serde_json::Value::Bool(value == "true");
    Some(match key {
        "ask_before_close" => ("koko.askBeforeClose", boolean),
        "wrap_lines" => ("koko.files.wrap", boolean),
        "mask_sensitive" => ("privacy.maskSensitive", boolean),
        "typeset_math" => ("markdown.math", boolean),
        "autosave" => ("editor.autosave", boolean),
        "autosave_delay" => (
            "editor.autosaveDelayMs",
            serde_json::json!(crate::dock::normalize_autosave_delay(
                value.parse::<f64>().ok()
            )),
        ),
        "composer_translucent" => ("composer.translucent", boolean),
        "badge_count" => ("badge.enabled", boolean),
        "composer_style" => (
            "composer.shape",
            serde_json::Value::String(value.to_owned()),
        ),
        "icon_set" => ("koko.iconSet", serde_json::Value::String(value.to_owned())),
        "icon_animation" => ("motion.iconAnimation", boolean),
        "transcript_density" => (
            "transcript.density",
            serde_json::Value::String(value.to_owned()),
        ),
        _ => return None,
    })
}

/// Writes one device preference, preserving sibling keys;
/// temp file + rename so a crash mid-write keeps the old
/// file (v1 platform/prefs.ts `writePref`).
fn save_device_pref(
    path: &std::path::Path,
    key: &str,
    value: serde_json::Value,
) -> Result<(), String> {
    let mut doc = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .filter(serde_json::Value::is_object)
        .unwrap_or_else(|| serde_json::json!({}));
    if let Some(obj) = doc.as_object_mut() {
        obj.insert(key.to_owned(), value);
    }
    let root = path.parent().ok_or("no app data directory")?;
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, doc.to_string()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

/// v1 `ACP_IDLE_LIMIT_CHOICES` (koko-client
/// acpIdleLimit.ts), menu order: wire value + label.
const ACP_IDLE_LIMIT_CHOICES: [(&str, &str); 9] = [
    ("provider_default", "Agent default"),
    ("five_minutes", "5 minutes"),
    ("ten_minutes", "10 minutes"),
    ("fifteen_minutes", "15 minutes"),
    ("twenty_minutes", "20 minutes"),
    ("thirty_minutes", "30 minutes"),
    ("sixty_minutes", "60 minutes"),
    ("two_hours", "2 hours"),
    ("off", "Off"),
];

/// v1 `acpIdleLimitHint`: Off states the hang risk.
fn acp_idle_hint(value: &str) -> &'static str {
    if value == "off" {
        "Off: an agent that stops responding can hold its turn, and the messages queued behind it, until you stop it yourself."
    } else {
        "An agent that makes no progress for this long has its turn failed as stopped responding, so queued messages can run. Waiting on you or on a running tool never counts. Applies to new turns."
    }
}

/// Stop-silent row pitch (17+15 pad, 21 title, 4
/// gap, 22.4/line, 1 divider): the normal hint
/// wraps three lines at the 451 desc width, the
/// Off hint two. Frame-tested against the popover
/// anchor below (CI measured both one line high
/// on the first guesses).
fn acp_row_pitch(value: &str) -> f32 {
    if value == "off" { 102.8 } else { 125.2 }
}

/// v1 `OLDER_AFTER_CHOICES` (koko-client older.ts), menu
/// order: wire value + label.
const OLDER_AFTER_CHOICES: [(&str, &str); 7] = [
    ("never", "Never"),
    ("thirty_minutes", "30 minutes"),
    ("two_hours", "2 hours"),
    ("one_day", "1 day"),
    ("three_days", "3 days"),
    ("seven_days", "7 days"),
    ("thirty_days", "30 days"),
];

/// v1 `SETTLE_CHOICES` (settings/Projects.tsx): when a
/// project's thread settles on idle, wire + label.
const SETTLE_AFTER_CHOICES: [(&str, &str); 4] = [
    ("never", "Only when archived"),
    ("thirty_minutes", "After 30 minutes idle"),
    ("two_hours", "After 2 hours idle"),
    ("one_day", "After a day idle"),
];

/// v1 `DEFAULT_BUILD_OUTPUT_FOLDERS` (koko-client
/// types.ts): cleaned when a project names none.
const DEFAULT_BUILD_OUTPUT_FOLDERS: [&str; 11] = [
    "target",
    "node_modules",
    ".next",
    ".nuxt",
    ".svelte-kit",
    ".turbo",
    ".parcel-cache",
    "dist",
    "build",
    "DerivedData",
    ".build",
];

/// Merge one cleanup patch into a `thread_cleanup` map
/// (v1 spread merge); a null value deletes its key.
fn merge_cleanup(
    map: &mut serde_json::Value,
    project_id: &str,
    patch: &serde_json::Map<String, serde_json::Value>,
) {
    if !map.is_object() {
        *map = serde_json::json!({});
    }
    let Some(map) = map.as_object_mut() else {
        return;
    };
    let entry = map
        .entry(project_id.to_owned())
        .or_insert_with(|| serde_json::json!({}));
    if !entry.is_object() {
        *entry = serde_json::json!({});
    }
    if let Some(entry) = entry.as_object_mut() {
        for (key, value) in patch {
            if value.is_null() {
                entry.remove(key);
            } else {
                entry.insert(key.clone(), value.clone());
            }
        }
    }
}

/// v1 `parseFolders` (Projects.tsx): comma/space
/// separated names, `.`/`..`/`.git` and anything with a
/// path separator dropped, deduped in order.
fn parse_folders(text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for name in text.split(|c: char| c.is_whitespace() || c == ',') {
        let name = name.trim();
        if name.is_empty()
            || matches!(name, "." | ".." | ".git")
            || name.contains(['\\', '/'])
            || names.iter().any(|held| held == name)
        {
            continue;
        }
        names.push(name.to_owned());
    }
    names
}

/// v1 `folderText` (Projects.tsx): the project's folder
/// list as typed text, defaults when none named.
fn folder_text(cleanup: &serde_json::Value) -> String {
    let named: Vec<&str> = cleanup
        .get("build_output_folders")
        .and_then(serde_json::Value::as_array)
        .map(|list| list.iter().filter_map(serde_json::Value::as_str).collect())
        .unwrap_or_default();
    if named.is_empty() {
        DEFAULT_BUILD_OUTPUT_FOLDERS.join(", ")
    } else {
        named.join(", ")
    }
}

/// v1 `ARCHIVE_SETTLED_AFTER_CHOICES` (older.ts).
const ARCHIVE_SETTLED_AFTER_CHOICES: [(&str, &str); 4] = [
    ("never", "Never"),
    ("seven_days", "After 7 days settled"),
    ("thirty_days", "After 30 days settled"),
    ("ninety_days", "After 90 days settled"),
];

/// Writes one recorded patch into the settings document at
/// its v1 field. Keys with no daemon field (appearance,
/// icon pack, device-local switches, local rows) stay out
/// of the document: device-local ones persist through
/// `device_pref`, the rest are local records only.
fn apply_patch_to_doc(doc: &mut serde_json::Value, key: &str, value: &str) {
    let Some(obj) = doc.as_object_mut() else {
        return;
    };
    let boolean = |v: &str| serde_json::Value::Bool(v == "true");
    match key {
        "worktrees_default"
        | "fetch_base_branch"
        | "automatic_worktree_cleanup"
        | "generate_titles"
        | "tell_agents_about_koko"
        | "notifications"
        | "notifications_needs_you_only"
        | "terminal_notifications"
        | "auto_update_harnesses"
        | "check_harness_versions" => {
            obj.insert(key.to_owned(), boolean(value));
        }
        // Updates extra row 9 (v1 primary.tsx
        // `auto_update_daemon`, top-level daemon bool).
        "extra_9" => {
            obj.insert("auto_update_daemon".to_owned(), boolean(value));
        }
        "update_track" if matches!(value, "stable" | "dev") => {
            obj.insert(key.to_owned(), serde_json::Value::String(value.to_owned()));
        }
        // Settle selects (v1 updateSettings({older_after})
        // / {archive_settled_after}): top-level wire value,
        // only a known choice writes.
        "older_after" if OLDER_AFTER_CHOICES.iter().any(|(v, _)| *v == value) => {
            obj.insert(key.to_owned(), serde_json::Value::String(value.to_owned()));
        }
        "archive_settled_after"
            if ARCHIVE_SETTLED_AFTER_CHOICES
                .iter()
                .any(|(v, _)| *v == value) =>
        {
            obj.insert(key.to_owned(), serde_json::Value::String(value.to_owned()));
        }
        // Title agent (v1 updateSettings({title_provider})):
        // empty = Thread's agent writes wire null, a known
        // kind writes itself; anything else writes nothing.
        "title_provider" if value.is_empty() => {
            obj.insert(key.to_owned(), serde_json::Value::Null);
        }
        "title_provider" if AGENT_KINDS.contains(&value) => {
            obj.insert(key.to_owned(), serde_json::Value::String(value.to_owned()));
        }
        "acp_idle_limit" if ACP_IDLE_LIMIT_CHOICES.iter().any(|(v, _)| *v == value) => {
            obj.insert(key.to_owned(), serde_json::Value::String(value.to_owned()));
        }
        "ask_deadlines" => {
            // v1 updateSettings({ask_deadlines:
            // {...(ask_deadlines ?? ASK_DEADLINE_DEFAULTS),
            // enabled}}): max_seconds sibling kept, absent
            // object starts from the defaults (900s).
            let deadlines = obj
                .entry("ask_deadlines".to_owned())
                .or_insert_with(|| serde_json::json!({"enabled": true, "max_seconds": 900}));
            if let Some(d) = deadlines.as_object_mut() {
                d.insert("enabled".to_owned(), boolean(value));
            }
        }
        "save_power_on_battery" | "keep_awake_while_working" => {
            // v1 secondary.tsx update({background:
            // {...background, ...patch}}): nested, siblings
            // kept. No background object = older daemon
            // without the section; write nothing rather
            // than inventing a partial one.
            if let Some(background) = obj
                .get_mut("background")
                .and_then(serde_json::Value::as_object_mut)
            {
                background.insert(key.to_owned(), boolean(value));
            }
        }
        "default_provider" => {
            if let Some(i) = AGENTS.iter().position(|a| *a == value) {
                obj.insert(
                    key.to_owned(),
                    serde_json::Value::String(AGENT_KINDS[i].to_owned()),
                );
            }
        }
        "default_permission_mode" => {
            if let Some(i) = PERMISSION_LABELS.iter().position(|m| *m == value) {
                obj.insert(
                    key.to_owned(),
                    serde_json::Value::String(PERMISSION_WIRE[i].to_owned()),
                );
            }
        }
        "network.keep_network_data" => {
            // v1 updateSettings({network: {...network,
            // keep_network_data}}): nested, siblings kept.
            if let Some(network) = obj
                .get_mut("network")
                .and_then(serde_json::Value::as_object_mut)
            {
                network.insert("keep_network_data".to_owned(), boolean(value));
            }
        }
        "max_active_children" => {
            if let Ok(n) = value.parse::<u64>()
                && let Some(orch) = obj
                    .get_mut("orchestration")
                    .and_then(serde_json::Value::as_object_mut)
            {
                orch.insert(key.to_owned(), serde_json::Value::from(n));
            }
        }
        "disabled_providers" => {
            let list: Vec<serde_json::Value> = value
                .split(',')
                .filter(|k| !k.is_empty())
                .map(|k| serde_json::Value::String(k.to_owned()))
                .collect();
            obj.insert(key.to_owned(), serde_json::Value::Array(list));
        }
        "compaction.idle"
        | "compaction.background"
        | "compaction.background_start_percent"
        | "compaction.auto_compact_tokens" => {
            let compaction = obj
                .entry("compaction".to_owned())
                .or_insert_with(|| serde_json::json!({ "idle": "when_you_return" }));
            if let Some(c) = compaction.as_object_mut() {
                match key {
                    "compaction.idle" => {
                        c.insert(
                            "idle".to_owned(),
                            serde_json::Value::String(value.to_owned()),
                        );
                    }
                    "compaction.background" => {
                        let list: Vec<serde_json::Value> = value
                            .split(',')
                            .filter(|k| !k.is_empty())
                            .map(|k| serde_json::Value::String(k.to_owned()))
                            .collect();
                        c.insert("background".to_owned(), serde_json::Value::Array(list));
                    }
                    "compaction.background_start_percent" => {
                        if let Ok(n) = value.parse::<u64>() {
                            c.insert(
                                "background_start_percent".to_owned(),
                                serde_json::Value::from(n),
                            );
                        }
                    }
                    _ => {
                        // value is "kind=tokens" or "kind=".
                        if let Some((kind, tokens)) = value.split_once('=') {
                            let map = c
                                .entry("auto_compact_tokens".to_owned())
                                .or_insert_with(|| serde_json::json!({}));
                            if let Some(map) = map.as_object_mut() {
                                if let Ok(n) = tokens.parse::<u64>() {
                                    map.insert(kind.to_owned(), serde_json::Value::from(n));
                                } else {
                                    map.remove(kind);
                                }
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

/// v1 PERMISSION_LABEL / PERMISSION_HINT (shared/lib/format).
const PERMISSION_LABELS: [&str; 4] = ["Supervised", "Accept edits", "Auto", "Full access"];
const PERMISSION_HINTS: [&str; 4] = [
    "Asks before every edit, command, and network call.",
    "Edits files freely. Asks before commands and network calls.",
    "The agent decides and only asks when unsure.",
    "Never asks. Use in a sandbox or a worktree.",
];

/// v1 settings card fill: ink wash over content (measured
/// 235,234,228 light, 32,32,32 dark), not the white popover
/// card (`t.card` is 32,32,31).
fn card_fill(t: Tokens) -> Color {
    t.settings_card
}

fn accent(t: Tokens) -> Color {
    t.accent()
}

fn accent_fg(t: Tokens) -> Color {
    t.accent_fg()
}

/// v1 kit Switch: 32x20, 16 thumb (dark on lime), travel 12.
/// Switch position (clippy: no raw bool params in this crate).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum On {
    Yes,
    No,
}

impl From<bool> for On {
    fn from(on: bool) -> Self {
        if on { Self::Yes } else { Self::No }
    }
}

pub(crate) fn switch(key: &str, on: On, t: Tokens, on_press: impl Fn(&mut State) + 'static) -> El {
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
        // Centred rows paint the pill 1px below the
        // 04b022b ref line (general y568 vs 567).
        .mt(-1.0)
        .size(32.0, 20.0)
        .radius(10.0)
        .fill(track)
        .hover(track)
        .on_press(on_press)
        .child(
            el().size(16.0, 16.0)
                .radius(8.0)
                .fill(if on { t.on_accent() } else { Color::WHITE })
                .border(0.5, Color::BLACK.alpha(0.12))
                .shadow(1.0, 2.0, Color::BLACK.alpha(0.18))
                .absolute(if on { 14.0 } else { 2.0 }, 2.0),
        )
}

/// Select trigger (v1 SelectTrigger): control fill, 14 label,
/// 12 chevron at 50%. Settings triggers open the kit Select
/// popover (`select_menu_view`); the remaining cycle-on-press
/// callers are the schedule editor and pairing expiry.
pub(crate) fn select(
    key: &str,
    value: &str,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    select_mark(key, value, None, t, on_press)
}

/// Select with a leading provider mark (v1 default-agent
/// trigger carries the agent glyph).
fn select_mark(
    key: &str,
    value: &str,
    mark: Option<(&'static Icon, Color)>,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let mut trigger = row()
        .key(key.to_owned())
        .role("button")
        .label(value.to_owned())
        // v1 SelectTrigger is in the tab order; focus
        // returns here when its popover closes by key.
        .focusable(true)
        .h(28.0)
        .items_center()
        .gap(6.0)
        .pl(12.0)
        .pr(10.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.075 } else { 0.05 }))
        .hover(t.wash(0.08))
        .on_press(on_press);
    if let Some((glyph, color)) = mark {
        trigger = trigger.child(icon(glyph, 14.0).color(color));
    }
    trigger
        .child(label(value, 13.0, 400.0, t.text).truncate().grow(1.0))
        .child(icon(&CHEV_D, 12.0).color(t.dim(0.5)))
}

/// v1 `Intl.NumberFormat()` grouping for the Storage
/// history counts ("1,234 of 5,000 kept").
fn format_count(n: u32) -> String {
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

/// Storage > Terminal command history description (v1
/// Storage.tsx `CommandHistory`): the kept-count line once
/// `terminals.history.list` has answered, the plain line
/// while it has not.
fn history_desc(total: Option<(u32, u32)>) -> String {
    match total {
        Some((total, cap)) => format!(
            "{} of {} kept on this computer. Commands run in Koko terminals, with their exit status; secret-looking commands are masked in lists.",
            format_count(total),
            format_count(cap),
        ),
        None => {
            "Commands run in Koko terminals, with their exit status. They stay on this computer."
                .to_owned()
        }
    }
}

/// Whether the clear press is still awaiting its settle:
/// busy from the press until the fold reports zero kept or
/// a named failure (v1 `clearing`, cleared in `finally`).
fn history_clear_busy(clearing: On, total: Option<(u32, u32)>, failed: On) -> bool {
    clearing == On::Yes && failed == On::No && total.is_none_or(|(total, _)| total > 0)
}

impl Settings {
    /// "Clear all" pressed: true when the caller should
    /// queue `terminals.history.clear` (v1 guard: no client
    /// or already clearing = no call).
    fn press_clear_history(&mut self, connected: On) -> bool {
        if connected == On::No || self.history_clearing {
            return false;
        }
        self.history_clearing = true;
        true
    }

    /// "Reclaim space" pressed: true when the caller
    /// should queue `storage.reclaim` (v1 guard: no
    /// client or already starting = no call).
    fn press_reclaim(&mut self, connected: On) -> bool {
        if connected == On::No || self.storage_starting {
            return false;
        }
        self.storage_starting = true;
        true
    }

    /// Safe rows in the current project view: what
    /// free-up would remove (v1 `safeWorktrees` over
    /// `inProject`; the show filter does not narrow it).
    pub fn wt_safe_rows(&self) -> Vec<&crate::storage_rpc::Worktree> {
        self.worktrees
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter(|row| {
                self.wt_project
                    .as_deref()
                    .is_none_or(|project| row.project_id == project)
                    && row.health == crate::storage_rpc::WorktreeHealth::Safe
            })
            .collect()
    }

    /// Scope name for the total row / confirm body
    /// (v1 `scopeName`).
    pub fn wt_scope_name(&self) -> String {
        match &self.wt_project {
            None => "all projects".to_owned(),
            Some(project) => self
                .worktrees
                .as_deref()
                .unwrap_or_default()
                .iter()
                .find(|row| &row.project_id == project)
                .map_or_else(|| "this project".to_owned(), |row| row.project_name.clone()),
        }
    }

    /// Confirm-dialog "Free up" pressed: true when the
    /// caller should queue the free call (v1 guard: no
    /// client, already freeing, or nothing safe = no
    /// call). Paths/project snapshot the current view.
    fn press_free_worktrees(&mut self, connected: On) -> bool {
        if connected == On::No || self.wt_freeing {
            return false;
        }
        let paths: Vec<String> = self
            .wt_safe_rows()
            .iter()
            .map(|row| row.path.clone())
            .collect();
        if paths.is_empty() {
            return false;
        }
        self.wt_freeing = true;
        self.wt_free_error = None;
        self.queue_call(Call::StorageWorktreesFree {
            paths,
            project_id: self.wt_project.clone(),
        });
        true
    }

    /// Fill in sizes for rows the daemon hasn't measured
    /// yet, one at a time (v1 measuring effect; missing
    /// folders are never measured).
    fn queue_next_worktree_measure(&mut self) {
        if self.wt_measuring.is_some() {
            return;
        }
        let next = self
            .worktrees
            .as_deref()
            .unwrap_or_default()
            .iter()
            .find(|row| {
                row.estimated_bytes.is_none()
                    && row.health != crate::storage_rpc::WorktreeHealth::Missing
            });
        if let Some(row) = next {
            let path = row.path.clone();
            self.wt_measuring = Some(path.clone());
            self.queue_call(Call::WorktreeUsage(path));
        }
    }

    /// `storage.reclaim.progress` push (v1
    /// `useStorageStats` notification leg): merge the
    /// status into the held sizes so the meter moves
    /// live, and re-read the sizes once it stops
    /// running (done/failed/idle) so freed space and
    /// the row's next state paint from the daemon.
    /// No sizes held: nothing to merge into, the
    /// terminal refresh still queues (v1 refreshes
    /// unconditionally on a non-running state).
    pub fn apply_reclaim_progress(&mut self, reclaim: crate::storage_rpc::Reclaim) {
        let running = matches!(reclaim, crate::storage_rpc::Reclaim::Running { .. });
        if let Some(stats) = &mut self.storage {
            stats.reclaim = reclaim;
        }
        if !running
            && !self
                .outbox
                .iter()
                .any(|out| matches!(out, Out::Call(Call::StorageStats)))
        {
            self.queue_call(Call::StorageStats);
        }
    }
}

/// Destructive button (v1 kit Button `destructive`: red
/// tint fill, red 600 label; busy drops to the disabled
/// paint and never reacts).
fn destructive_button(
    key: &str,
    text: &str,
    busy: On,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let busy = busy == On::Yes;
    let (fill, fg) = if busy {
        (t.wash(0.035), t.dim(0.45))
    } else if t.dark {
        (hue(0x00FF_5C54).alpha(0.18), hue(0x00FF_8A83))
    } else {
        (hue(0x00E0_2E2A).alpha(0.10), hue(0x00C4_2520))
    };
    let mut el = row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .px(12.0)
        .radius(8.0)
        .fill(fill)
        .child(label(text, 13.0, 600.0, fg));
    if !busy {
        el = el
            .hover(if t.dark {
                hue(0x00FF_5C54).alpha(0.25)
            } else {
                hue(0x00E0_2E2A).alpha(0.15)
            })
            .on_press(on_press);
    }
    el
}

/// Ghost button (v1 kit Button `ghost`: no fill until
/// hover, secondary label).
fn ghost_button(key: &str, text: &str, t: Tokens, on_press: impl Fn(&mut State) + 'static) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .px(12.0)
        .radius(8.0)
        .hover(t.wash(0.06))
        .on_press(on_press)
        .child(label(text, 13.0, 500.0, t.dim(0.68)))
}

/// Disabled secondary button (v1 kit Button `disabled`:
/// disabled fill + tertiary label, never reacts).
fn disabled_button(key: &str, text: &str, t: Tokens) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .px(12.0)
        .radius(8.0)
        .fill(t.wash(0.035))
        .child(label(text, 13.0, 500.0, t.dim(0.45)))
}

/// Small secondary button (v1 kit Button sm, secondary fill).
pub(crate) fn button(
    key: &str,
    text: &str,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .px(12.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.075 } else { 0.05 }))
        .hover(t.wash(0.09))
        .on_press(on_press)
        .child(label(text, 13.0, 500.0, t.text))
}

/// One settings row: title 14/500 + description 14 secondary
/// (max 451, wraps), control trailing. Pad 18/16, gap 20.
pub(crate) fn setting_row(title: &str, desc: &str, control: El, t: Tokens) -> El {
    let mut text_col = col().grow(1.0).shrink().gap(4.0);
    if !title.is_empty() {
        text_col = text_col.child(
            label(title, 14.0, 500.0, t.text)
                .font(font(14.0, 500.0).lh(21.0))
                .wrap(),
        );
    }
    if !desc.is_empty() {
        text_col = text_col.child(
            label(desc, 14.0, 400.0, t.dim(0.57))
                .font(font(14.0, 400.0).lh(22.4))
                .wrap()
                .w(451.0)
                .shrink(),
        );
    }
    // Pad 17/15, not 16/16: v1's border box insets the
    // row text 1px below Rune's border-over-edge paint
    // (62b5248 refs, general + appearance), while the
    // row height — and so divider pitch — stays put.
    // pr 19 (04b022b): controls land on the ref right
    // edge x1110 (general triggers/switches); pr 17
    // painted the whole control column 2px right.
    row()
        .items_center()
        .gap(20.0)
        .pl(19.0)
        .pr(19.0)
        .pt(17.0)
        .pb(15.0)
        .child(text_col)
        .child(control)
}

/// Title-only row at the accounts detail pitch (45 in the
/// 49fe014 refs: dividers y313/358/403/448, label x737,
/// control right edge x1093), tighter than `setting_row`.
/// Fixed height so switch/button/select rows share the
/// pitch instead of sizing to their control.
fn compact_row(title: &str, control: El, t: Tokens) -> El {
    row()
        .items_center()
        .gap(20.0)
        .h(45.0)
        .pl(16.0)
        .pr(12.0)
        .child(
            label(title, 14.0, 500.0, t.text)
                .font(font(14.0, 500.0).lh(21.0))
                .grow(1.0),
        )
        .child(control)
}

/// Titled card of rows; divider between rows (v1 draws the
/// card per row, same paint).
pub(crate) fn section(title: &str, rows: Vec<El>, t: Tokens) -> El {
    section_trailing(title, None, rows, t)
}

/// General-pane section: its 79.4px setting rows paint the
/// divider 1px above the 49fe014 ref line (288/368) at
/// exact text pitch, so the divider shifts down 1px
/// without moving flow. Taller appearance/agent rows
/// already paint on the ref line and keep `section`.
fn section_general(title: &str, rows: Vec<El>, t: Tokens) -> El {
    section_inner(title, None, rows, t, true)
}

fn section_trailing(title: &str, trailing: Option<El>, rows: Vec<El>, t: Tokens) -> El {
    section_inner(title, trailing, rows, t, false)
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "one paint-mode flag for the general pane; an enum would only rename it"
)]
fn section_inner(
    title: &str,
    trailing: Option<El>,
    rows: Vec<El>,
    t: Tokens,
    shift_divider: bool,
) -> El {
    // Hairline ink measured off the 62b5248 refs: 219 on
    // the 235 card light, 50 on 32 dark.
    let hairline = t.wash(if t.dark { 0.082 } else { 0.072 });
    let mut card = col()
        .radius(12.0)
        .fill(card_fill(t))
        .border(1.0, hairline)
        .clip_rounded(12.0);
    if shift_divider {
        // Card bottom border also paints 1px above the ref
        // line (447/740/807 vs 448/741/808); 1px card pad
        // moves it down, section pad below compensates so
        // following sections keep their flow position.
        card = card.pb(1.0);
    }
    for (i, row_el) in rows.into_iter().enumerate() {
        if i > 0 {
            // v1 draws the card per row: the divider is the
            // next row's full-width top border, not an inset rule.
            card = card.child(el().h(1.0).mt(1.0).mb(-1.0).fill(hairline));
        }
        card = card.child(row_el);
    }
    // v1 Section header: min-height 24 + margin-bottom 12
    // (Rune `h` is the border box, padding included).
    let mut header = row()
        .h(36.0)
        .pb(10.0)
        .items_center()
        .child(label(title, 14.0, 600.0, t.text).pl(2.0).grow(1.0));
    if let Some(trailing) = trailing {
        header = header.child(trailing);
    }
    col()
        .pb(if shift_divider { 29.0 } else { 30.0 })
        .child(header)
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
        "composer_translucent" => st.composer_translucent,
        "notifications" => st.notifications,
        "notifications_needs_you_only" => st.notifications_needs_you_only,
        "badge_count" => st.badge_count,
        "terminal_notifications" => st.terminal_notifications,
        "auto_update_harnesses" => st.auto_update_harnesses,
        "check_harness_versions" => st.check_harness_versions,
        "ask_deadlines" => st.ask_deadlines,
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
        "composer_translucent" => flip(&mut st.composer_translucent),
        "notifications" => flip(&mut st.notifications),
        "notifications_needs_you_only" => flip(&mut st.notifications_needs_you_only),
        "badge_count" => flip(&mut st.badge_count),
        "terminal_notifications" => flip(&mut st.terminal_notifications),
        "auto_update_harnesses" => flip(&mut st.auto_update_harnesses),
        "check_harness_versions" => flip(&mut st.check_harness_versions),
        "ask_deadlines" => flip(&mut st.ask_deadlines),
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

/// Generic switch row. Only index 9 has a v1 daemon
/// field (`auto_update_daemon`, wired in
/// `apply_patch_to_doc`/`apply_doc`). The rest have no
/// v1 switch at 04b022b — Offer connectors / Copy
/// missing skills / Review before installing are
/// list-pane actions there, Ask before using an app
/// is the `computer_use.foreground` select — so they
/// flip locally and record only, never faked into an
/// invented field (docs/settings-persist.md).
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

/// Nav glyph ink: 8e4c057 refs paint the settings nav
/// glyphs muted, not in icon-pack colour.
fn tab_hue(_id: &str, t: Tokens) -> Color {
    t.dim(0.75)
}

/// Settings nav column (256, panel fill).
fn nav(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    // 257 wide (62b5248 ref): no divider column, the
    // content fill starts at x309 and the nav pill/search
    // run 1px wider than the workspace sidebar's.
    let col_ = col()
        .key("settings-nav")
        .w(257.0)
        .h_full()
        .pl(7.0)
        .pr(6.0)
        .pt(8.0)
        .pb(12.0)
        .fill(t.sidebar)
        .corners([12.0, 0.0, 0.0, 12.0])
        .border_sides([0.6, 0.0, 0.6, 0.6], t.page_edge())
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
                .child(icon(&ARROW_L, 17.0).color(t.dim(0.75)))
                .child(label("Back to workspace", 14.0, 400.0, t.text)),
        )
        .child(
            row()
                .key("settings-search")
                .h(28.0)
                .items_center()
                .gap(6.0)
                .pl(8.0)
                .mt(9.0)
                .mb(8.0)
                .radius(8.0)
                .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
                .child(
                    el().size(14.0, 14.0)
                        .center()
                        .child(icon(&SEARCH, 16.0).color(t.dim(0.62))),
                )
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
    // Screen-reader line for the search (v1
    // `settingsSpoken.ts`): a query speaks its count or
    // the empty line word for word; browsing is silent.
    let spoken = crate::spoken::settings_spoken(crate::spoken::SettingsSearch {
        query: &st.query.text,
        results: visible.len(),
        empty_text: &format!(
            "No settings match \u{201c}{}\u{201d}.",
            st.query.text.trim()
        ),
    });
    let mut list = col().key("settings-tabs").shrink().min_h(0.0);
    let mut last_group = "";
    for i in visible {
        let tab = &TABS[i];
        if st.query.text.trim().is_empty() && tab.group != last_group {
            last_group = tab.group;
            list = list.child(
                label(tab.group, 14.0, 500.0, t.dim(0.57))
                    .pl(8.0)
                    .pt(if i == 0 { 4.0 } else { 16.0 })
                    .h(if i == 0 { 33.0 } else { 45.0 }),
            );
        }
        let selected = i == st.tab;
        // Picking Appearance from a search lands on the
        // sub-page holding the best-matching entry (v1
        // search result -> appearancePageFor).
        let deep_id = {
            let q = st.query.text.trim().to_lowercase();
            search_entries(&q)
                .into_iter()
                .find(|entry| entry.tab == i)
                .map(|entry| entry.id)
        };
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
                // Selected pill measured 223 light / 38 dark
                // over the 231/30 nav: wash 0.037, not a
                // stronger dark-only fill.
                .fill(if selected {
                    t.wash(0.037)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.037))
                .on_press(move |s: &mut State| {
                    s.settings.tab = i;
                    s.settings.select_menu = None;
                    s.settings.memory.scope_menu_open = false;
                    if let Some(id) = deep_id {
                        s.settings.open_section(id);
                    }
                    s.settings.query = TextEdit::default();
                    if i == ACCOUNTS_TAB {
                        // Setup offers read each machine's
                        // accounts on entry (live only in
                        // effect: one machine reads nothing).
                        s.features.read_account_offers();
                    }
                    if i == MACHINES_TAB {
                        // v1 machines-tab fetch on entry
                        // (status + outbox list).
                        s.rest
                            .queue_machine(crate::machines_rpc::MachineAction::Refresh);
                        s.rest
                            .queue_machine(crate::machines_rpc::MachineAction::OutboxList);
                    }
                    if i == STORAGE_TAB {
                        // v1 Storage mounts CommandHistory:
                        // fresh confirm state + the kept-count
                        // ask (unscoped; the panel re-asks its
                        // own scope when it opens).
                        s.settings.history_confirming = false;
                        s.settings.history_clearing = false;
                        let asked = s
                            .rest
                            .term
                            .outbox
                            .iter()
                            .any(|out| matches!(out, crate::terminal::Out::History { .. }));
                        if s.client.is_some() && !asked {
                            s.rest.term.outbox.push(crate::terminal::Out::History {
                                thread_id: None,
                                query: None,
                                failures_only: false,
                            });
                        }
                        // v1 Storage mounts useStorageStats:
                        // fresh sizes on every entry (the
                        // reclaim row follows the answer).
                        let stats_asked = s
                            .settings
                            .outbox
                            .iter()
                            .any(|out| matches!(out, Out::Call(Call::StorageStats)));
                        if s.client.is_some() && !stats_asked {
                            s.settings.queue_call(Call::StorageStats);
                        }
                        // v1 StorageWorktrees mounts beside
                        // the sizes when the daemon lists
                        // the feature: fresh list on entry.
                        let wt_asked = s
                            .settings
                            .outbox
                            .iter()
                            .any(|out| matches!(out, Out::Call(Call::StorageWorktrees)));
                        if s.client.is_some() && s.settings.worktrees_supported && !wt_asked {
                            s.settings.queue_call(Call::StorageWorktrees);
                        }
                    }
                    if i == COMPUTER_TAB {
                        // v1 Computer.tsx polls computer.status
                        // on mount; fresh read on every entry
                        // (no idle poll once ready here).
                        let asked = s
                            .settings
                            .outbox
                            .iter()
                            .any(|out| matches!(out, Out::Call(Call::ComputerStatus)));
                        if s.client.is_some() && !asked {
                            s.settings.queue_call(Call::ComputerStatus);
                        }
                    }
                })
                .child(
                    el().size(16.0, 16.0)
                        .center()
                        .child(icon(tab.glyph, 16.0).color(tab_hue(tab.id, t))),
                )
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
    col_
        // Announcer (v1 role status, aria-live polite);
        // zero-size so nav geometry is the refs' exactly,
        // same seam as the palette announcer in rest.rs.
        .child(
            el().key("settings-announcer")
                .role("status")
                .live_region(LiveRegion::Polite)
                .label(spoken)
                .size(0.0, 0.0),
        )
        .child(list.scroll(ScrollSpec::default()).shrink().min_h(0.0))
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

/// One settle select row (v1 primary.tsx Threads): the
/// press opens the kit Select popover (r52, same seam
/// as Default agent/permissions); a pick patches the
/// daemon document at the wire field, so the write
/// rides `settings.update` through the settings outbox.
fn settle_row(
    title: &str,
    desc: &str,
    key: &'static str,
    choices: &'static [(&'static str, &'static str)],
    current: &str,
    t: Tokens,
) -> El {
    let idx = choices
        .iter()
        .position(|(value, _)| *value == current)
        .unwrap_or(0);
    setting_row(
        title,
        desc,
        select(
            match key {
                "older_after" => "settings-older-after",
                _ => "settings-archive-settled-after",
            },
            choices[idx].1,
            t,
            move |s: &mut State| {
                s.settings.toggle_select_menu(match key {
                    "older_after" => SelectMenu::OlderAfter,
                    _ => SelectMenu::ArchiveSettledAfter,
                });
            },
        )
        .w(190.0),
        t,
    )
}

fn general_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    let mut sections = vec![
        // First section sits 1px taller in the refs:
        // Worktrees header/card and Threads header all
        // paint 1px below the unadjusted flow.
        col().pb(1.0).child(section_general(
            "New threads",
            vec![
                setting_row(
                    "Default agent",
                    "Used when you start a thread from a project.",
                    select_mark(
                        "settings-default-agent",
                        AGENTS[st.default_provider],
                        Some((&MARK_CLAUDE, hue(0x00D9_7757))),
                        t,
                        |s: &mut State| {
                            s.settings.toggle_select_menu(SelectMenu::DefaultAgent);
                        },
                    )
                    .w(144.0),
                    t,
                ),
                setting_row(
                    "Default permissions",
                    PERMISSION_HINTS[st.default_permission],
                    select(
                        "settings-permissions",
                        PERMISSION_LABELS[st.default_permission],
                        t,
                        |s: &mut State| {
                            s.settings
                                .toggle_select_menu(SelectMenu::DefaultPermission);
                        },
                    )
                    .w(144.0),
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
        )),
        section_general(
            "Worktrees",
            vec![
                // Card top paints 1px lower in the refs
                // (section shift above); first row gives
                // the pixel back so divider/bottom stay.
                switch_row(
                    "Fetch the base branch for new worktrees",
                    "A new worktree starts from the newest remote commit when the local base branch is only behind it. A slow or unreachable remote never blocks a chat.",
                    "fetch_base_branch",
                    st,
                    t,
                )
                .mb(-1.0),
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
        section_general(
            "Threads",
            {
                // v1 order: titles, title agent, (helper
                // health owed), stop silent, auto-settle,
                // archive settled, tell agents, ask.
                // Settle rows paint only when the daemon
                // document carries the field (v1
                // `!== undefined`), so seeded scenes and
                // older daemons paint as before.
                let mut rows = vec![switch_row(
                    "Generate thread titles",
                    "Names the thread from its first message using the agent.",
                    "generate_titles",
                    st,
                    t,
                )];
                rows.push(setting_row(
                    "Title agent",
                    "Generates thread titles and recaps first; the thread's own agent covers when it cannot.",
                    select(
                        "settings-title-agent",
                        match st.title_provider.as_deref() {
                            None => "Thread's agent",
                            Some(kind) => AGENT_KINDS
                                .iter()
                                .position(|k| *k == kind)
                                .map_or(kind, |i| AGENTS[i]),
                        },
                        t,
                        |s: &mut State| {
                            s.settings.toggle_select_menu(SelectMenu::TitleAgent);
                        },
                    )
                    .w(190.0),
                    t,
                ));
                rows.push(setting_row(
                    "Stop silent agents",
                    acp_idle_hint(&st.acp_idle_limit),
                    select(
                        "settings-acp-idle-limit",
                        ACP_IDLE_LIMIT_CHOICES[settle_index(
                            &ACP_IDLE_LIMIT_CHOICES,
                            Some(&st.acp_idle_limit),
                        )]
                        .1,
                        t,
                        |s: &mut State| {
                            s.settings.toggle_select_menu(SelectMenu::AcpIdleLimit);
                        },
                    )
                    .w(190.0),
                    t,
                ));
                if let Some(current) = &st.older_after {
                    rows.push(settle_row(
                        "Auto-settle inactive threads",
                        "Threads without a new turn settle into the Settled group. Pinned, working, waiting and unread threads stay active.",
                        "older_after",
                        &OLDER_AFTER_CHOICES,
                        current,
                        t,
                    ));
                }
                if let Some(current) = &st.archive_settled_after {
                    rows.push(settle_row(
                        "Archive settled threads",
                        "Settled threads archive after this long. Snoozed, failed and schedule threads stay settled. Archived threads can be brought back.",
                        "archive_settled_after",
                        &ARCHIVE_SETTLED_AFTER_CHOICES,
                        current,
                        t,
                    ));
                }
                rows.push(switch_row(
                    "Tell agents about Koko",
                    "Adds a short guide to new agent sessions: how to show images, link notes and tasks, and reach other threads.",
                    "tell_agents_about_koko",
                    st,
                    t,
                ));
                rows.push(switch_row(
                    "Ask before closing while threads work",
                    "Agents keep going after the window closes. The prompt lists them and offers to stop them.",
                    "ask_before_close",
                    st,
                    t,
                ));
                rows
            },
            t,
        ),
        section_general(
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
        // v1 Notes section after Files (primary.tsx);
        // Source control / Preview folders still owed.
        section_general(
            "Notes",
            vec![setting_row(
                "Global notes",
                &format!(
                    "Notes that belong to no project. Shared keeps one set {} for every environment window. Switching never moves or deletes a note.",
                    on_this_computer()
                ),
                select(
                    "settings-global-notes",
                    if st.global_notes_separate {
                        "Separate per environment"
                    } else {
                        "Shared across environments"
                    },
                    t,
                    |s: &mut State| {
                        s.settings.toggle_select_menu(SelectMenu::GlobalNotes);
                    },
                )
                .w(224.0),
                t,
            )],
            t,
        ),
    ];
    // Select popover floats over the pane (zero-height
    // anchor right after its own section, offset back
    // up to the trigger) so it paints above the cards
    // below and never pushes flow, like the memory
    // scope menu.
    if let Some((at, menu)) = select_menu_view(st, t) {
        sections.insert(at, menu);
    }
    sections
}

/// General select popover (v1 kit Select, settings
/// surface at 7d6028d): radius 10, 1px border,
/// popover fill, no body padding, 21px rows with
/// 10px sides and a 12px check on the selected row;
/// width is the trigger + 20 (144 New threads, 190
/// settle rows), item-aligned so the selected row
/// sits over the trigger. Trigger geometry: 680
/// column, row pr 19.
fn select_menu_view(st: &Settings, t: Tokens) -> Option<(usize, El)> {
    let menu = st.select_menu?;
    // (options, selected, trigger width, insert index,
    // trigger-centre offset from the anchor). New
    // threads anchors after its section (index 1) with
    // the r48 pane-relative centres folded in below;
    // Threads anchors after its section (index 3) and
    // offsets up over the rows below the trigger:
    // 101.8 two-line-desc rows (archive/tell/ask),
    // half the trigger row, card pad 1, section pad
    // 29, 1px dividers. Frame-tested alignment.
    let (options, selected, width, at, center): (Vec<String>, usize, f32, usize, f32) = match menu {
        SelectMenu::DefaultAgent => (
            AGENTS.iter().map(|a| (*a).to_owned()).collect(),
            st.default_provider,
            144.0,
            1,
            75.7,
        ),
        SelectMenu::DefaultPermission => (
            PERMISSION_LABELS.iter().map(|a| (*a).to_owned()).collect(),
            st.default_permission,
            144.0,
            1,
            155.1,
        ),
        SelectMenu::OlderAfter => (
            OLDER_AFTER_CHOICES
                .iter()
                .map(|(_, l)| (*l).to_owned())
                .collect(),
            settle_index(&OLDER_AFTER_CHOICES, st.older_after.as_deref()),
            190.0,
            3,
            // Anchor-relative: -(half row + rows below
            // + pads); archive row only when present.
            -(50.9
                + if st.archive_settled_after.is_some() {
                    102.8
                } else {
                    0.0
                }
                + 102.8 * 2.0
                + 30.0),
        ),
        SelectMenu::ArchiveSettledAfter => (
            ARCHIVE_SETTLED_AFTER_CHOICES
                .iter()
                .map(|(_, l)| (*l).to_owned())
                .collect(),
            settle_index(
                &ARCHIVE_SETTLED_AFTER_CHOICES,
                st.archive_settled_after.as_deref(),
            ),
            190.0,
            3,
            -(50.9 + 102.8 * 2.0 + 30.0),
        ),
        // Title agent / stop-silent sit above the
        // settle rows: rows below add the stop-silent
        // pitch (title only), present settle rows, and
        // tell/ask. Global notes anchors after its own
        // section (index 5), nothing below it.
        SelectMenu::TitleAgent => (
            std::iter::once("Thread's agent".to_owned())
                .chain(AGENTS.iter().map(|a| (*a).to_owned()))
                .collect(),
            st.title_agent_index(),
            190.0,
            3,
            -(50.9
                + acp_row_pitch(&st.acp_idle_limit)
                + if st.older_after.is_some() { 102.8 } else { 0.0 }
                + if st.archive_settled_after.is_some() {
                    102.8
                } else {
                    0.0
                }
                + 102.8 * 2.0
                + 30.0),
        ),
        SelectMenu::AcpIdleLimit => (
            ACP_IDLE_LIMIT_CHOICES
                .iter()
                .map(|(_, l)| (*l).to_owned())
                .collect(),
            settle_index(&ACP_IDLE_LIMIT_CHOICES, Some(&st.acp_idle_limit)),
            190.0,
            3,
            -((acp_row_pitch(&st.acp_idle_limit) - 1.0) / 2.0
                + if st.older_after.is_some() { 102.8 } else { 0.0 }
                + if st.archive_settled_after.is_some() {
                    102.8
                } else {
                    0.0
                }
                + 102.8 * 2.0
                + 30.0),
        ),
        SelectMenu::GlobalNotes => (
            vec![
                "Shared across environments".to_owned(),
                "Separate per environment".to_owned(),
            ],
            usize::from(st.global_notes_separate),
            224.0,
            5,
            -(62.1 + 30.0),
        ),
        // Projects / OMP panes: options/selected/
        // anchor were snapshotted at the trigger press
        // (row presence varies); anchor after the first
        // section, 190 trigger like the settle rows.
        _ => (
            st.select_options
                .iter()
                .map(|(_, label)| label.clone())
                .collect(),
            st.select_selected,
            st.select_width,
            // Anchor section index per pane: General/
            // Projects/OMP after the first section,
            // Behavior after Compaction (Delegation,
            // Compaction), Notifications after Pull
            // requests (Agent activity, Terminal, Pull
            // requests). Panes clamp to their length.
            match menu {
                SelectMenu::CompactionIdle
                | SelectMenu::CompactionThreshold
                | SelectMenu::CompactionStart => 2,
                SelectMenu::QuietFrom | SelectMenu::QuietUntil => 3,
                // Accounts anchors after the master-detail
                // card; Storage after the Worktrees
                // section (Storage sizes, Worktrees).
                SelectMenu::AccountIdle | SelectMenu::MaxAgents => 1,
                SelectMenu::StorageProject => 2,
                _ => 1,
            },
            st.select_center,
        ),
    };
    let mut popup = col()
        .key("settings-select-menu")
        .w(width + 20.0)
        .radius(10.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.08))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    for (i, option) in options.iter().enumerate() {
        let checked = i == selected;
        let active = i == st.select_active;
        popup = popup.child(
            row()
                .key(format!("settings-select-option-{i}"))
                .role("menuitem")
                .label(option.clone())
                .a11y_selected(checked)
                .h(21.0)
                .items_center()
                .gap(12.0)
                .px(10.0)
                .radius(10.0)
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
                        s.settings.select_active = i;
                    }
                })
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    s.settings.select_active = i;
                    pick_select_in(s, i);
                    // Mouse pick returns focus to the
                    // trigger too (v1 kit Select
                    // `focusTrigger` on commit), not
                    // only the keyboard pick in rest.rs.
                    let trigger = s.settings.select_trigger.clone();
                    if !trigger.is_empty() {
                        tx.focus(trigger, true);
                    }
                })
                .child(if checked {
                    icon(&CHECK, 12.0).color(t.text)
                } else {
                    el().size(12.0, 12.0)
                })
                .child(label(option, 14.0, 400.0, t.text).truncate()),
        );
    }
    // Item-aligned top. New threads: pane-relative
    // centre clamped to the pane top, anchor after
    // the first section (wrapper pad 1 + header 36 +
    // three 79.4 rows + card pad 1 + section pad
    // 29). Threads: centre is already anchor-relative
    // and far below the pane top, no clamp.
    #[expect(clippy::cast_precision_loss, reason = "option index is small")]
    let top = center - (selected as f32 * 21.0 + 10.5);
    let y = if matches!(
        menu,
        SelectMenu::DefaultAgent | SelectMenu::DefaultPermission
    ) {
        top.max(0.0) - (1.0 + 36.0 + 79.4 * 3.0 + 1.0 + 29.0)
    } else {
        top
    };
    // Outside-press scrim (v1 Select
    // onMouseDownOutside, the memory-scope pattern):
    // any press off the popup — trigger included,
    // which toggles shut anyway — closes without
    // picking; option rows paint above it.
    let right = if menu.dynamic() { st.select_right } else { 0.0 };
    Some((
        at,
        // Keyed: inserting this anchor ahead of the
        // unkeyed sections below must not reassign
        // their retained identity (stale popup layout
        // from the previous menu otherwise).
        el().key("settings-select-anchor")
            .h(0.0)
            .child(
                el().key("settings-select-scrim")
                    .size(4000.0, 4000.0)
                    .on_press(|s: &mut State, tx: &mut rune::Tx| {
                        s.settings.select_menu = None;
                        // Outside press closes without
                        // picking and focus returns to
                        // the trigger (the scrim swallows
                        // the press, so nothing else can
                        // take focus from it).
                        let trigger = s.settings.select_trigger.clone();
                        if !trigger.is_empty() {
                            tx.focus(trigger, true);
                        }
                    })
                    .absolute(-2000.0, -2000.0),
            )
            .child(popup.absolute(680.0 - 19.0 - right - (width + 20.0) + 1.0, y)),
    ))
}

/// Document-level outside press for the select
/// popover (v1 kit Select `onMouseDownOutside`): the
/// in-pane scrim in `select_menu_view` is clipped to
/// the settings scroll pane, so a press on the
/// titlebar/sidebar never lands on it. This
/// full-window scrim sits under the root card (the
/// popup rows and in-pane scrim stay above it, so
/// picks and in-pane outside presses are unchanged)
/// and catches presses on empty chrome outside the
/// pane. Same lesson as the memory-scope root
/// overlay.
pub fn select_outside_scrim(s: &State) -> Option<El> {
    s.settings.select_menu?;
    Some(
        el().key("settings-select-outside-scrim")
            .size(4000.0, 4000.0)
            .on_press(|s: &mut State, tx: &mut rune::Tx| {
                s.settings.select_menu = None;
                let trigger = s.settings.select_trigger.clone();
                if !trigger.is_empty() {
                    tx.focus(trigger, true);
                }
            })
            .absolute(0.0, 0.0),
    )
}

/// Option pick with the State-level side effect a
/// quiet-hours pick carries (v1 `setQuietHours`:
/// the pull-follow due set clears, as the old cycle
/// press did). Every other pick is Settings-only.
pub(crate) fn pick_select_in(s: &mut State, index: usize) {
    let before = (s.settings.notify.quiet.start, s.settings.notify.quiet.end);
    s.settings.pick_select(index);
    if (s.settings.notify.quiet.start, s.settings.notify.quiet.end) != before {
        s.features.follow.quiet_changed();
    }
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
    segmented_sized(key, options, selected, t, pick, (13.0, 12.5, 28.0))
}

/// Theme-studio variant toggles (Dark/Light theme, picker
/// Dark/Light) are the compact segmented in v1: 24 high,
/// 9px option padding, 12px labels (measured vs 8b581ff
/// refs; the kit segmented above is wider/taller here).
fn segmented_compact(
    key: &str,
    options: &[&'static str],
    selected: usize,
    t: Tokens,
    pick: fn(&mut State, usize),
) -> El {
    segmented_sized(key, options, selected, t, pick, (9.0, 12.0, 24.0))
}

fn segmented_sized(
    key: &str,
    options: &[&'static str],
    selected: usize,
    t: Tokens,
    pick: fn(&mut State, usize),
    (pad_x, font, height): (f32, f32, f32),
) -> El {
    let mut track = row()
        .key(key.to_owned())
        .h(height)
        .items_center()
        .padding(2.0)
        .gap(2.0)
        .radius(height / 2.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.05 }));
    for (i, name) in options.iter().enumerate() {
        let on = i == selected;
        track = track.child(
            row()
                .key(format!("{key}-{i}"))
                .role("button")
                .label((*name).to_owned())
                .a11y_selected(on)
                .h(height - 4.0)
                .items_center()
                .px(pad_x)
                .radius(height / 2.0 - 2.0)
                .fill(if on {
                    accent(t).alpha(if t.dark { 0.16 } else { 0.12 })
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| pick(s, i))
                .child(label(
                    name,
                    font,
                    500.0,
                    if on { accent_fg(t) } else { t.dim(0.68) },
                )),
        );
    }
    track
}

/// Appearance sub-pages (v1 `APPEARANCE_PAGES` segmented
/// under the heading; Theme opens first).
fn appearance_pages(s: &State, t: Tokens) -> El {
    const PAGES: [&str; 5] = ["All", "Theme", "Background", "Interface", "Workspace"];
    let mut track = row()
        .key("appearance-page")
        .h(28.0)
        .items_center()
        .padding(2.0)
        .gap(2.0)
        .radius(9.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.05 }));
    for (i, name) in PAGES.iter().enumerate() {
        let on = i == s.settings.appearance_page;
        track = track.child(
            row()
                .key(format!("appearance-page-{i}"))
                .role("button")
                .label((*name).to_owned())
                .a11y_selected(on)
                .h(24.0)
                .grow(1.0)
                .center()
                .radius(7.0)
                .fill(if on {
                    accent(t).alpha(if t.dark { 0.18 } else { 0.12 })
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.04))
                .on_press(move |s: &mut State| s.settings.appearance_page = i)
                .child(label(
                    name,
                    13.0,
                    500.0,
                    if on { accent_fg(t) } else { t.dim(0.68) },
                )),
        );
    }
    track
}

/// Color theme picker (v1 `ThemePicker`): category filter,
/// Dark/Light target, active bar with Customize/Edit, Copy
/// code and Delete, preset + custom grid with swatch
/// previews, Import/Create in the section header.
fn theme_picker(s: &State, t: Tokens) -> El {
    use crate::theme::{Category, Variant};
    let st = &s.settings;
    let target = st.theme_target.unwrap_or(if t.dark {
        Variant::Dark
    } else {
        Variant::Light
    });
    let all = st.theme_studio.list(target);
    let active = st.theme_studio.active(target);
    let categories: [(&str, Option<Category>); 5] = [
        ("All", None),
        ("Koko", Some(Category::Signature)),
        ("Editor", Some(Category::Editor)),
        ("Minimal", Some(Category::Minimal)),
        ("Custom", Some(Category::Custom)),
    ];
    let mut pills = row().gap(6.0).items_center();
    for (i, (name, cat)) in categories.iter().enumerate() {
        let count = match cat {
            None => all.len(),
            Some(cat) => all.iter().filter(|d| d.category == *cat).count(),
        };
        let on = i == st.theme_category;
        pills = pills.child(
            row()
                .key(format!("theme-category-{}", name.to_lowercase()))
                .role("button")
                .label(format!("{name} ({count})"))
                .a11y_selected(on)
                .h(26.0)
                .items_center()
                .px(11.5)
                .radius(999.0)
                .fill(if on {
                    accent(t).alpha(if t.dark { 0.16 } else { 0.11 })
                } else {
                    t.wash(0.05)
                })
                .border(
                    1.0,
                    if on {
                        accent(t).alpha(0.4)
                    } else {
                        Color::TRANSPARENT
                    },
                )
                .hover(t.wash(0.08))
                .on_press(move |s: &mut State| s.settings.theme_category = i)
                .child(label(
                    &format!("{name} ({count})"),
                    12.0,
                    if on { 600.0 } else { 500.0 },
                    if on { accent_fg(t) } else { t.dim(0.68) },
                )),
        );
    }
    let filter = categories[st.theme_category.min(4)].1;
    let filtered: Vec<crate::theme::ThemeDef> = all
        .iter()
        .filter(|d| filter.is_none_or(|cat| d.category == cat))
        .cloned()
        .collect();
    let dot = |rgb: u32, size: f32| el().size(size, size).radius(size / 2.0).fill(hue(rgb));
    // Active bar: seed dots, name, description, then
    // Customize/Edit + Copy code (+ Delete for custom).
    let edit_def = active.clone();
    let edit_kind = if active.builtin {
        ThemeSheetKind::Create
    } else {
        ThemeSheetKind::Edit
    };
    let copy_def = active.clone();
    // Active-bar actions are 12px/7px-pad in v1, smaller
    // than the shared ghost button (measured vs refs).
    let bar_btn =
        |key: &str, text: &'static str, color: Color, on_press: Box<dyn Fn(&mut State)>| -> El {
            row()
                .key(key.to_owned())
                .role("button")
                .label(text.to_owned())
                .h(28.0)
                .items_center()
                .px(7.0)
                .radius(7.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| on_press(s))
                .child(label(text, 12.0, 500.0, color))
        };
    let mut active_bar = row()
        .h(36.0)
        .items_center()
        .gap(8.0)
        .pl(12.0)
        .pr(8.0)
        .radius(9.0)
        .fill(t.wash(0.03))
        .border(1.0, t.border_light())
        .child(
            row()
                .gap(4.0)
                .items_center()
                .child(dot(active.surface, 9.0).border(1.0, t.wash(0.24)))
                .child(dot(active.accent, 9.0))
                .child(dot(active.skill, 9.0)),
        )
        .child(label(&active.name, 12.0, 600.0, t.text))
        .child(
            label(
                active.description.as_deref().unwrap_or(if active.builtin {
                    "Built-in preset"
                } else {
                    "Custom theme"
                }),
                12.0,
                400.0,
                t.dim(0.62),
            )
            .grow(1.0)
            .shrink()
            .truncate(),
        )
        .child(bar_btn(
            &format!("theme-customize-{}", active.id),
            if active.builtin { "Customize" } else { "Edit" },
            t.dim(0.8),
            Box::new(move |s: &mut State| {
                s.settings.open_theme_sheet(edit_def.clone(), edit_kind);
            }),
        ))
        .child(bar_btn(
            &format!("theme-copy-{}", active.id),
            "Copy code",
            t.dim(0.8),
            Box::new(move |s: &mut State| {
                let bg = s.settings.backgrounds.get(copy_def.variant).clone();
                s.rest.notice = Some(
                    match crate::copy_file::write_clipboard_text(
                        &copy_def.share_string_with(Some(&bg)),
                    ) {
                        Ok(()) => format!("{} code copied.", copy_def.name),
                        Err(_) => "Could not copy the theme code.".to_owned(),
                    },
                );
            }),
        ));
    if !active.builtin {
        let (id, variant, name) = (active.id.clone(), active.variant, active.name.clone());
        active_bar = active_bar.child(bar_btn(
            &format!("theme-delete-{}", active.id),
            "Delete",
            t.red,
            Box::new(move |s: &mut State| {
                s.settings.theme_studio.delete_custom(&id, variant);
                s.rest.notice = Some(format!("{name} deleted."));
            }),
        ));
    }
    let card = |def: crate::theme::ThemeDef| {
        let selected = def.id == active.id && def.builtin == active.builtin;
        let sidebar = crate::theme::mix(
            def.surface,
            if def.variant.is_dark() {
                0xFF_FFFF
            } else {
                0x00_0000
            },
            0.06,
        );
        let bar =
            |w: f32, h: f32, rgb: u32, a: f32| el().w(w).h(h).radius(2.0).fill(hue(rgb).alpha(a));
        let preview = row()
            .h(44.0)
            .radius(6.0)
            .clip_rounded(6.0)
            .fill(hue(def.surface))
            .border(1.0, hue(crate::theme::mix(def.surface, def.ink, 0.16)))
            .child(
                col()
                    .w(57.0)
                    .padding(7.0)
                    .gap(4.0)
                    .fill(hue(sidebar))
                    .child(bar(32.0, 4.0, def.accent, 1.0))
                    .child(bar(38.0, 3.0, def.ink, 0.35))
                    .child(bar(27.0, 3.0, def.ink, 0.2)),
            )
            .child(
                col()
                    .grow(1.0)
                    .padding(7.0)
                    .gap(3.0)
                    .child(bar(80.0, 4.0, def.ink, 0.85))
                    .child(bar(106.0, 3.0, def.ink, 0.35))
                    .child(el().grow(1.0))
                    .child(
                        row()
                            .gap(4.0)
                            .items_center()
                            .child(dot(def.accent, 10.0))
                            .child(dot(def.diff_added, 8.0))
                            .child(dot(def.diff_removed, 8.0))
                            .child(dot(def.skill, 8.0)),
                    ),
            );
        let mut name_row = row().items_center().gap(6.0).child(
            label(
                &def.name,
                12.0,
                if selected { 600.0 } else { 500.0 },
                if selected { accent_fg(t) } else { t.text },
            )
            .grow(1.0)
            .shrink()
            .truncate(),
        );
        if selected {
            name_row = name_row.child(el().size(7.0, 7.0).radius(4.0).fill(accent(t)));
        }
        let (variant, id) = (def.variant, def.id.clone());
        col()
            .key(format!(
                "theme-card-{}-{}-{}",
                if def.variant.is_dark() {
                    "dark"
                } else {
                    "light"
                },
                if def.builtin { "b" } else { "c" },
                def.id
            ))
            .role("button")
            .label(format!(
                "{} {} theme",
                def.name,
                if def.variant.is_dark() {
                    "dark"
                } else {
                    "light"
                }
            ))
            .a11y_selected(selected)
            .grow(1.0)
            .gap(10.0)
            .padding(9.0)
            .radius(10.0)
            .fill(if selected {
                accent(t).alpha(if t.dark { 0.06 } else { 0.04 })
            } else {
                t.wash(0.02)
            })
            .border(
                if selected { 1.5 } else { 1.0 },
                if selected { accent(t) } else { t.wash(0.10) },
            )
            .hover(t.wash(0.05))
            .on_press(move |s: &mut State| {
                s.settings.theme_studio.select(variant, &id);
            })
            .child(preview)
            .child(name_row)
    };
    let mut body = col()
        .gap(12.0)
        .pb(30.0)
        .child(
            row()
                .items_center()
                .gap(10.0)
                .child(pills)
                .child(el().grow(1.0))
                .child(
                    segmented_compact(
                        "theme-picker-variant",
                        &["Dark", "Light"],
                        usize::from(!target.is_dark()),
                        t,
                        |s, i| {
                            s.settings.theme_target = Some(if i == 0 {
                                crate::theme::Variant::Dark
                            } else {
                                crate::theme::Variant::Light
                            });
                        },
                    )
                    .mt(-2.0),
                ),
        )
        .child(active_bar);
    if filtered.is_empty() {
        body = body.child(
            label(
                "No custom themes for this mode yet. Create one or import a theme file.",
                13.0,
                400.0,
                t.dim(0.62),
            )
            .py(12.0),
        );
    } else {
        for (row_idx, chunk) in filtered.chunks(3).enumerate() {
            // Grid rows sit 10 apart in v1; the section
            // gap above the first row is 12.
            let mut grid_row = row().gap(10.0).mt(if row_idx > 0 { -2.0 } else { 0.0 });
            for def in chunk {
                grid_row = grid_row.child(card(def.clone()));
            }
            for _ in chunk.len()..3 {
                grid_row = grid_row.child(el().grow(1.0));
            }
            body = body.child(grid_row);
        }
    }
    if let Some(error) = &st.theme_studio.error {
        body = body.child(label(
            &format!("Couldn't save the theme choice. {error}"),
            12.0,
            400.0,
            t.red,
        ));
    }
    // Section header with Import / Create icon buttons
    // (v1 SectionHeading accessory).
    let create_def = active.clone();
    let header_btn = |key: &str, name: &str, glyph: &'static Icon, secondary: bool| {
        el().key(key.to_owned())
            .role("button")
            .label(name.to_owned())
            .size(28.0, 28.0)
            .radius(8.0)
            .center()
            .fill(if secondary {
                t.wash(if t.dark { 0.075 } else { 0.05 })
            } else {
                Color::TRANSPARENT
            })
            .hover(t.wash(0.08))
            .child(icon(glyph, 15.0).color(t.dim(0.8)))
    };
    col()
        .child(
            row()
                .items_center()
                .pl(2.0)
                .pb(12.0)
                .h(36.0)
                .child(label("Color theme", 14.0, 600.0, t.text).grow(1.0))
                .child(
                    header_btn("theme-open-import", "Import theme", &UPLOAD, false)
                        .on_press(|s: &mut State| s.settings.open_theme_import()),
                )
                .child(
                    header_btn("theme-open-create", "Create theme", &PLUS, true).on_press(
                        move |s: &mut State| {
                            s.settings
                                .open_theme_sheet(create_def.clone(), ThemeSheetKind::Create);
                        },
                    ),
                ),
        )
        .child(body)
}

/// Background page (v1 `BackgroundSettings.tsx`): per-variant
/// backdrop kind/scope, gradient presets, live presets,
/// image import/saved list, opacity/scrim/blur steppers.
/// File picking has no Rune dialog at the pin, so image
/// import takes a path field and copies into app storage
/// under the v1 limits.
fn background_page(s: &State, t: Tokens) -> Vec<El> {
    use crate::background::{Kind, Scope};
    use crate::theme::Variant;
    let st = &s.settings;
    let target = st.theme_target.unwrap_or(if t.dark {
        Variant::Dark
    } else {
        Variant::Light
    });
    let bg = st.backgrounds.get(target).clone();
    let kind_idx = match bg.kind {
        Kind::None => 0,
        Kind::Gradient => 1,
        Kind::Image => 2,
        Kind::Live => 3,
    };
    let scope_idx = match bg.scope {
        Scope::Sidebar => 0,
        Scope::Window => 1,
        Scope::Draft => 2,
    };
    let stepper = |key: &'static str,
                   title: &'static str,
                   desc: &'static str,
                   value: u32,
                   step: i64,
                   apply: fn(&mut crate::background::Config, i64)| {
        let btn = |label_text: &'static str, delta: i64| {
            row()
                .key(format!("{key}-{}", if delta < 0 { "down" } else { "up" }))
                .role("button")
                .label(format!("{title} {label_text}"))
                .size(28.0, 28.0)
                .center()
                .radius(7.0)
                .fill(t.wash(0.05))
                .hover(t.wash(0.09))
                .on_press(move |s: &mut State| {
                    let target = s.settings.theme_target.unwrap_or(if s.mode == Mode::Dark {
                        Variant::Dark
                    } else {
                        Variant::Light
                    });
                    apply(s.settings.backgrounds.get_mut(target), delta);
                    s.settings.backgrounds.save();
                })
                .child(label(label_text, 14.0, 500.0, t.text))
        };
        setting_row(
            title,
            desc,
            row()
                .gap(8.0)
                .items_center()
                .child(btn("-", -step))
                .child(
                    label(&format!("{value}"), 13.0, 600.0, t.text)
                        .w(36.0)
                        .center(),
                )
                .child(btn("+", step)),
            t,
        )
    };
    let mut rows = vec![
        setting_row(
            "Backdrop",
            "Paint a gradient, image, or live backdrop behind the window.",
            segmented(
                "settings-background-kind",
                &["None", "Gradient", "Image", "Live"],
                kind_idx,
                t,
                |s, i| {
                    let target = s.settings.theme_target.unwrap_or(if s.mode == Mode::Dark {
                        Variant::Dark
                    } else {
                        Variant::Light
                    });
                    s.settings.backgrounds.get_mut(target).kind = match i {
                        1 => Kind::Gradient,
                        2 => Kind::Image,
                        3 => Kind::Live,
                        _ => Kind::None,
                    };
                    s.settings.backgrounds.save();
                },
            ),
            t,
        ),
        setting_row(
            "Show in",
            "Where the backdrop paints.",
            segmented(
                "settings-background-scope",
                &["Sidebar", "Whole window", "New chat"],
                scope_idx,
                t,
                |s, i| {
                    let target = s.settings.theme_target.unwrap_or(if s.mode == Mode::Dark {
                        Variant::Dark
                    } else {
                        Variant::Light
                    });
                    s.settings.backgrounds.get_mut(target).scope = match i {
                        0 => Scope::Sidebar,
                        2 => Scope::Draft,
                        _ => Scope::Window,
                    };
                    s.settings.backgrounds.save();
                },
            ),
            t,
        ),
    ];
    if bg.kind == Kind::Gradient {
        let mut presets = row().gap(8.0);
        for (id, name, angle, stops) in crate::background::gradient_presets(target) {
            let on = bg.gradient_id == id;
            let mut swatch = row().h(36.0).radius(8.0).clip_rounded(8.0);
            for stop in stops {
                swatch = swatch.child(el().grow(1.0).h(36.0).fill(hue(stop)));
            }
            presets = presets.child(
                col()
                    .key(format!("background-gradient-{id}"))
                    .role("button")
                    .label(name.to_owned())
                    .a11y_selected(on)
                    .grow(1.0)
                    .gap(6.0)
                    .padding(8.0)
                    .radius(10.0)
                    .fill(t.wash(if on { 0.06 } else { 0.03 }))
                    .border(
                        1.0,
                        if on {
                            accent(t).alpha(0.55)
                        } else {
                            t.wash(0.09)
                        },
                    )
                    .hover(t.wash(0.06))
                    .on_press(move |s: &mut State| {
                        let target = s.settings.theme_target.unwrap_or(if s.mode == Mode::Dark {
                            Variant::Dark
                        } else {
                            Variant::Light
                        });
                        let config = s.settings.backgrounds.get_mut(target);
                        config.gradient_id = id.to_owned();
                        config.gradient_label = name.to_owned();
                        config.angle = angle;
                        config.stops = stops.to_vec();
                        s.settings.backgrounds.save();
                    })
                    .child(swatch)
                    .child(label(name, 12.0, 500.0, t.text)),
            );
        }
        rows.push(setting_row(
            "Gradient",
            "Curated gradient presets.",
            presets.grow(1.0),
            t,
        ));
        rows.push(stepper(
            "settings-background-angle",
            "Angle",
            "Gradient angle in degrees.",
            bg.angle,
            15,
            |c, d| c.angle = u32::try_from((i64::from(c.angle) + d).rem_euclid(361)).unwrap_or(0),
        ));
    }
    if bg.kind == Kind::Live {
        let mut presets = col().gap(6.0).grow(1.0);
        for (id, name, desc) in crate::background::LIVE_PRESETS {
            let on = bg.live_preset == *id;
            presets = presets.child(
                row()
                    .key(format!("background-live-{id}"))
                    .role("button")
                    .label((*name).to_owned())
                    .a11y_selected(on)
                    .items_center()
                    .gap(10.0)
                    .px(12.0)
                    .py(8.0)
                    .radius(9.0)
                    .fill(t.wash(if on { 0.06 } else { 0.03 }))
                    .border(
                        1.0,
                        if on {
                            accent(t).alpha(0.55)
                        } else {
                            t.wash(0.09)
                        },
                    )
                    .hover(t.wash(0.06))
                    .on_press(move |s: &mut State| {
                        let target = s.settings.theme_target.unwrap_or(if s.mode == Mode::Dark {
                            Variant::Dark
                        } else {
                            Variant::Light
                        });
                        s.settings.backgrounds.get_mut(target).live_preset = (*id).to_owned();
                        s.settings.backgrounds.save();
                    })
                    .child(
                        col()
                            .grow(1.0)
                            .gap(2.0)
                            .child(label(name, 13.0, 500.0, t.text))
                            .child(label(desc, 12.0, 400.0, t.dim(0.6))),
                    ),
            );
        }
        rows.push(setting_row(
            "Live preset",
            "Procedural animated backdrop.",
            presets,
            t,
        ));
        rows.push(stepper(
            "settings-background-speed",
            "Motion speed",
            "Percent speed multiplier (25 to 200).",
            bg.live_speed,
            25,
            |c, d| {
                c.live_speed =
                    u32::try_from((i64::from(c.live_speed) + d).clamp(25, 200)).unwrap_or(0)
            },
        ));
        rows.push(stepper(
            "settings-background-intensity",
            "Intensity",
            "Percent color intensity (10 to 100).",
            bg.live_intensity,
            5,
            |c, d| {
                c.live_intensity =
                    u32::try_from((i64::from(c.live_intensity) + d).clamp(10, 100)).unwrap_or(0)
            },
        ));
        rows.push(setting_row(
            "React to agents",
            "Subtle ambient motion while agents run.",
            switch(
                "settings-background-reactive",
                bg.live_reactive.into(),
                t,
                move |s: &mut State| {
                    let target = s.settings.theme_target.unwrap_or(if s.mode == Mode::Dark {
                        Variant::Dark
                    } else {
                        Variant::Light
                    });
                    let config = s.settings.backgrounds.get_mut(target);
                    config.live_reactive = !config.live_reactive;
                    s.settings.backgrounds.save();
                },
            ),
            t,
        ));
        rows.push(setting_row(
            "Pause in background",
            "Pause animation while the window is unfocused.",
            switch(
                "settings-background-pause",
                bg.live_pause_unfocused.into(),
                t,
                move |s: &mut State| {
                    let target = s.settings.theme_target.unwrap_or(if s.mode == Mode::Dark {
                        Variant::Dark
                    } else {
                        Variant::Light
                    });
                    let config = s.settings.backgrounds.get_mut(target);
                    config.live_pause_unfocused = !config.live_pause_unfocused;
                    s.settings.backgrounds.save();
                },
            ),
            t,
        ));
    }
    if bg.kind == Kind::Image {
        let saved = crate::background::saved_images();
        let mut list = col().gap(6.0).grow(1.0);
        if saved.is_empty() {
            list = list.child(label(
                "No saved images yet. Import one below (PNG, JPG, WebP, BMP, or SVG, up to 25 MB).",
                12.5,
                400.0,
                t.dim(0.62),
            ).wrap());
        }
        for (path, name) in saved {
            let on = bg.image_path.as_deref() == Some(path.as_str());
            let pick_path = path.clone();
            let pick_name = name.clone();
            let delete_path = path;
            list = list.child(
                row()
                    .items_center()
                    .gap(8.0)
                    .child(
                        row()
                            .key(format!("background-image-{name}"))
                            .role("button")
                            .label(name.clone())
                            .a11y_selected(on)
                            .grow(1.0)
                            .items_center()
                            .px(12.0)
                            .py(8.0)
                            .radius(9.0)
                            .fill(t.wash(if on { 0.06 } else { 0.03 }))
                            .border(
                                1.0,
                                if on {
                                    accent(t).alpha(0.55)
                                } else {
                                    t.wash(0.09)
                                },
                            )
                            .on_press(move |s: &mut State| {
                                let target =
                                    s.settings.theme_target.unwrap_or(if s.mode == Mode::Dark {
                                        Variant::Dark
                                    } else {
                                        Variant::Light
                                    });
                                let config = s.settings.backgrounds.get_mut(target);
                                config.image_path = Some(pick_path.clone());
                                config.image_label = pick_name.clone();
                                s.settings.backgrounds.save();
                            })
                            .child(label(&name, 13.0, 500.0, t.text)),
                    )
                    .child(button(
                        &format!("background-image-delete-{name}"),
                        "Delete",
                        t,
                        move |s: &mut State| {
                            drop(std::fs::remove_file(&delete_path));
                            let target =
                                s.settings.theme_target.unwrap_or(if s.mode == Mode::Dark {
                                    Variant::Dark
                                } else {
                                    Variant::Light
                                });
                            let config = s.settings.backgrounds.get_mut(target);
                            if config.image_path.as_deref() == Some(delete_path.as_str()) {
                                config.kind = Kind::None;
                                config.image_path = None;
                            }
                            s.settings.backgrounds.save();
                        },
                    )),
            );
        }
        rows.push(setting_row(
            "Saved images",
            "Copied into this app's storage.",
            list,
            t,
        ));
        rows.push(setting_row(
            "Import image",
            "Paste a path; the file is copied under the 25 MB / 100 MB limits.",
            row()
                .gap(8.0)
                .items_center()
                .child(
                    text_input(&st.background_image_path, font(13.0, 400.0))
                        .key("settings-background-image-path")
                        .label("Background image path")
                        .color(t.text)
                        .placeholder("/path/to/image.png".to_owned(), t.dim(0.5))
                        .on_edit(|s: &mut State| &mut s.settings.background_image_path)
                        .w(260.0),
                )
                .child(button(
                    "settings-background-image-import",
                    "Import",
                    t,
                    |s: &mut State| {
                        let source =
                            std::path::PathBuf::from(s.settings.background_image_path.text.trim());
                        match crate::background::import_image(&source) {
                            Ok((path, name)) => {
                                let target =
                                    s.settings.theme_target.unwrap_or(if s.mode == Mode::Dark {
                                        Variant::Dark
                                    } else {
                                        Variant::Light
                                    });
                                let config = s.settings.backgrounds.get_mut(target);
                                config.kind = Kind::Image;
                                config.image_path = Some(path);
                                config.image_label = name;
                                s.settings.backgrounds.save();
                                s.settings.background_image_path = TextEdit::default();
                            }
                            Err(error) => s.settings.backgrounds.error = Some(error),
                        }
                    },
                )),
            t,
        ));
        let fit_idx = match bg.image_fit.as_str() {
            "contain" => 1,
            "fill" => 2,
            _ => 0,
        };
        rows.push(setting_row(
            "Fit",
            "How the image fills the backdrop.",
            segmented(
                "settings-background-fit",
                &["Cover", "Contain", "Stretch"],
                fit_idx,
                t,
                |s, i| {
                    let target = s.settings.theme_target.unwrap_or(if s.mode == Mode::Dark {
                        Variant::Dark
                    } else {
                        Variant::Light
                    });
                    s.settings.backgrounds.get_mut(target).image_fit =
                        ["cover", "contain", "fill"][i].to_owned();
                    s.settings.backgrounds.save();
                },
            ),
            t,
        ));
    }
    if bg.kind != Kind::None {
        rows.push(stepper(
            "settings-background-opacity",
            "Opacity",
            "Visual strength of the backdrop layer (0 to 100).",
            bg.opacity,
            5,
            |c, d| c.opacity = u32::try_from((i64::from(c.opacity) + d).clamp(0, 100)).unwrap_or(0),
        ));
        rows.push(stepper(
            "settings-background-scrim",
            "Readability tint",
            "Tint painted over the backdrop (0 to 95). Low values can hurt contrast.",
            bg.scrim,
            2,
            |c, d| c.scrim = u32::try_from((i64::from(c.scrim) + d).clamp(0, 95)).unwrap_or(0),
        ));
        rows.push(stepper(
            "settings-background-blur",
            "Blur",
            "Backdrop blur radius in pixels (0 to 40).",
            bg.blur,
            2,
            |c, d| c.blur = u32::try_from((i64::from(c.blur) + d).clamp(0, 40)).unwrap_or(0),
        ));
    }
    if bg.kind != Kind::None {
        rows.push(setting_row(
            "Match theme to background",
            "Extract a custom theme from the backdrop colors and apply it.",
            button(
                "settings-background-match-theme",
                "Match theme",
                t,
                |s: &mut State| {
                    let target = s.settings.theme_target.unwrap_or(if s.mode == Mode::Dark {
                        Variant::Dark
                    } else {
                        Variant::Light
                    });
                    let config = s.settings.backgrounds.get(target).clone();
                    let active_name = s.settings.theme_studio.active(target).name;
                    let stops: Vec<u32> = match config.kind {
                        Kind::Gradient => config.stops,
                        Kind::Live => {
                            let def = s.settings.theme_studio.active(target);
                            crate::background::frame(
                                &config,
                                target,
                                def.surface,
                                def.accent,
                                def.skill,
                                1.5,
                                0.0,
                                16,
                                9,
                            )
                        }
                        Kind::Image => config
                            .image_path
                            .as_deref()
                            .and_then(|path| {
                                let lower = path.to_lowercase();
                                if lower.ends_with(".svg") {
                                    std::fs::read_to_string(path)
                                        .ok()
                                        .map(|svg| crate::theme::svg_color_stops(&svg))
                                } else if lower.ends_with(".png") {
                                    std::fs::read(path)
                                        .ok()
                                        .and_then(|bytes| crate::theme::png_color_stops(&bytes))
                                } else {
                                    None
                                }
                            })
                            .unwrap_or_default(),
                        Kind::None => Vec::new(),
                    };
                    if stops.is_empty() {
                        s.settings.backgrounds.error = Some(
                            "Could not extract colors from this image format. Try a PNG or SVG image."
                                .to_owned(),
                        );
                        return;
                    }
                    let name = format!("{active_name} Match");
                    let mut def = crate::theme::extract_from_stops(&stops, target, &name);
                    def.id = crate::theme::slug(&format!(
                        "{name}-{}",
                        if target.is_dark() { "dark" } else { "light" }
                    ));
                    match s.settings.theme_studio.save_custom(&def) {
                        Ok(_) => s.settings.backgrounds.error = None,
                        Err(error) => s.settings.backgrounds.error = Some(error),
                    }
                },
            ),
            t,
        ));
    }
    if let Some(error) = &st.backgrounds.error {
        rows.push(setting_row("", error, el().size(0.0, 0.0), t));
    }
    vec![section("Background", rows, t)]
}

/// v1 `settings/ComposerStyle.tsx`: three shape preview
/// cards (Attached/Flat/Legacy) over the translucent
/// row's own card. The old 2-way segmented painted a
/// saved Legacy as Flat and could never pick it; the
/// shape itself paints in the composer since r49, so
/// the pick now takes effect from Settings too.
/// Preview geometry is v1's thumbnail: editor bar 30
/// high radius 9 (attached square bottom-right, flat
/// bordered, legacy one radius-12 card), footer 26,
/// send disc in the editor row except legacy, where
/// add/send/lock sit in the footer.
fn composer_style_section(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    let fill = if t.dark {
        hue(0x0041_4142)
    } else {
        Color::WHITE
    };
    let send = || {
        row()
            .size(18.0, 18.0)
            .radius(9.0)
            .center()
            .child(icon(&ARROW_UP, 11.0).color(t.on_accent()))
            .fill(t.accent())
    };
    let bar = |w: f32, a: f32| el().w(w).h(4.0).radius(2.0).fill(t.wash(a));
    let preview = |shape: usize| {
        let attached = shape == 0;
        let legacy = shape == 2;
        let mut editor = row()
            .h(30.0)
            .items_center()
            .gap(7.0)
            .pl(7.0)
            .pr(6.0)
            .corners([9.0, 9.0, if attached { 0.0 } else { 9.0 }, 9.0])
            .fill(fill);
        if shape == 1 {
            editor = editor.border(1.0, t.wash(0.10));
        }
        if !legacy {
            editor = editor.child(icon(&PLUS, 13.0).color(t.dim(0.62)));
        }
        editor = editor
            .child(
                row()
                    .grow(1.0)
                    .items_center()
                    .gap(4.0)
                    .child(bar(64.0, 0.32))
                    .child(bar(28.0, 0.19)),
            )
            .child(if legacy { el().size(0.0, 0.0) } else { send() });
        let mut footer_left = row().items_center().gap(5.0).pl(6.0).grow(1.0);
        if legacy {
            footer_left = footer_left.child(icon(&PLUS, 11.0).color(t.dim(0.62)));
        }
        footer_left = footer_left.child(el().size(8.0, 8.0).radius(2.0).fill(t.wash(0.30)));
        if legacy {
            footer_left = footer_left.child(icon(&LOCK, 11.0).color(t.dim(0.62)));
        }
        let mut footer_right = row()
            .h(26.0)
            .items_center()
            .gap(6.0)
            .pl(8.0)
            .pr(6.0)
            .corners([0.0, 0.0, 9.0, 9.0]);
        if attached {
            footer_right = footer_right.fill(fill);
        }
        footer_right = footer_right.child(el().size(8.0, 8.0).radius(4.0).border(1.5, t.dim(0.5)));
        if !legacy {
            footer_right = footer_right.child(icon(&LOCK, 11.0).color(t.dim(0.62)));
        }
        footer_right = footer_right.child(bar(28.0, 0.40));
        if legacy {
            footer_right = footer_right.child(send());
        }
        let body = col().w_full().child(editor).child(
            row()
                .items_center()
                .mt(if legacy { 8.0 } else { 0.0 })
                .child(footer_left)
                .child(footer_right),
        );
        if legacy {
            col()
                .w_full()
                .radius(12.0)
                .padding(3.0)
                .fill(fill)
                .child(body)
        } else {
            body
        }
    };
    let mut cards = row().gap(12.0).pb(12.0);
    for (i, name) in ["Attached", "Flat", "Legacy"].iter().enumerate() {
        let on = i == st.composer_style.min(2);
        let radio = if on {
            row()
                .size(16.0, 16.0)
                .radius(8.0)
                .center()
                .fill(t.accent())
                .child(icon(&CHECK, 10.0).color(t.on_accent()))
        } else {
            el().size(16.0, 16.0).radius(8.0).border(1.0, t.wash(0.26))
        };
        let mut name_row = row().items_center().gap(6.0).child(label(
            name,
            13.0,
            if on { 600.0 } else { 500.0 },
            t.text,
        ));
        if i == 0 {
            name_row = name_row.child(label("Default", 12.0, 400.0, t.dim(0.62)));
        }
        cards = cards.child(
            col()
                .key(format!(
                    "settings-composer-{}",
                    ["attached", "flat", "legacy"][i]
                ))
                .role("button")
                .label(format!(
                    "{name} composer{}",
                    if i == 0 { ", default" } else { "" }
                ))
                .a11y_selected(on)
                .grow(1.0)
                .padding(14.0)
                .radius(14.0)
                .fill(t.wash(if on { 0.06 } else { 0.035 }))
                .border(1.0, t.wash(if on { 0.55 } else { 0.08 }))
                .hover(t.wash(0.06))
                .on_press(move |s: &mut State| {
                    s.settings.composer_style = i;
                    s.settings
                        .patch("composer_style", ["attached", "flat", "legacy"][i]);
                })
                .child(
                    col()
                        .h(96.0)
                        .pb(8.0)
                        .items_center()
                        .child(el().grow(1.0))
                        .child(preview(i))
                        .child(el().grow(1.0)),
                )
                .child(name_row.child(el().grow(1.0)).child(radio)),
        );
    }
    // Heading + cards, then the translucent row in its
    // own card (v1 PageBlock; section() would wrap the
    // cards in the card too).
    col()
        .pb(30.0)
        .child(
            row()
                .h(36.0)
                .pb(10.0)
                .items_center()
                .child(label("Composer style", 14.0, 600.0, t.text).pl(2.0)),
        )
        .child(cards)
        .child(
            col()
                .radius(12.0)
                .fill(card_fill(t))
                .border(1.0, t.wash(if t.dark { 0.082 } else { 0.072 }))
                .clip_rounded(12.0)
                .child(switch_row(
                    "Translucent composer",
                    "Blur messages as they scroll behind the input and controls. Follows your system accessibility settings.",
                    "composer_translucent",
                    st,
                    t,
                )),
        )
}

fn appearance_pane(s: &State, t: Tokens) -> Vec<El> {
    use crate::theme::Variant;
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
                        .child(icon(&GEAR, 18.0).color(hue(0x004B_A8F5)))
                        .child(icon(&BELL, 18.0).color(hue(0x00FF_C740)))
                        .child(icon(&FOLDER, 18.0).color(hue(0x00FF_C740)))
                        .child(icon(&SHIELD, 18.0).color(hue(0x005F_CF8C))),
                )
                .child(label(name, 14.0, 500.0, t.text))
                .child(label(note, 12.5, 400.0, t.dim(0.58))),
        );
    }
    // Theme preview cards (v1 Appearance.tsx at 8b581ff):
    // 64 high, radius 10, painted from the resolved
    // per-variant theme seeds; System is a hard light/dark
    // split at ~28%.
    let light_def = st.theme_studio.active(Variant::Light);
    let dark_def = st.theme_studio.active(Variant::Dark);
    let preview = |i: usize| {
        let def = if i == 1 { &dark_def } else { &light_def };
        let sidebar = crate::theme::mix(
            def.surface,
            if def.variant.is_dark() {
                0xFF_FFFF
            } else {
                0x00_0000
            },
            0.06,
        );
        let bar =
            |w: f32, h: f32, rgb: u32, a: f32| el().w(w).h(h).radius(2.0).fill(hue(rgb).alpha(a));
        let bar_ink = if i == 2 { dark_def.ink } else { def.ink };
        let mut card = row()
            .grow(1.0)
            .h(64.0)
            .radius(10.0)
            .clip_rounded(10.0)
            .fill(hue(def.surface));
        if i == 2 {
            // Hard split at ~28% of the card, slanted 4px
            // over its height in v1 (top edge right of the
            // bottom edge); a slightly rotated oversized
            // overlay, clipped by the card.
            card = card.child(
                el().w(217.0 - 58.0)
                    .h(72.0)
                    .fill(hue(dark_def.surface))
                    .rotate(0.062)
                    .absolute(62.0, -4.0),
            );
        }
        card.child(
            col()
                .w(61.0)
                .padding(9.0)
                .gap(6.0)
                .fill(if i == 2 {
                    Color::TRANSPARENT
                } else {
                    hue(sidebar)
                })
                .child(bar(31.0, 4.0, def.accent, 1.0))
                .child(bar(38.0, 3.0, def.ink, 0.3))
                .child(bar(28.0, 3.0, def.ink, 0.2)),
        )
        .child(
            col()
                .grow(1.0)
                .padding(9.0)
                .pb(11.0)
                .pl(if i == 2 { 15.0 } else { 9.0 })
                .gap(5.0)
                .child(bar(75.0, 4.0, bar_ink, 0.65))
                .child(bar(112.0, 3.0, bar_ink, 0.28))
                .child(el().grow(1.0))
                .child(
                    row()
                        .items_center()
                        .gap(6.0)
                        .child(
                            el().grow(1.0)
                                .h(14.0)
                                .radius(4.0)
                                .border(1.0, hue(bar_ink).alpha(0.16)),
                        )
                        .child(el().size(9.0, 9.0).radius(5.0).fill(hue(if i == 2 {
                            dark_def.accent
                        } else {
                            def.accent
                        }))),
                ),
        )
    };
    let mut theme_cards = row().gap(12.0);
    for (i, name) in ["Light", "Dark", "System"].iter().enumerate() {
        let on = i == st.theme;
        let card = preview(i).border(
            if on { 1.5 } else { 1.0 },
            if on { accent(t) } else { t.wash(0.10) },
        );
        let mut theme_col = col()
            .key(format!("settings-theme-{i}"))
            .role("button")
            .label((*name).to_owned())
            .a11y_selected(on)
            .grow(1.0)
            .on_press(move |s: &mut State| {
                s.settings.theme = i;
                s.mode = appearance_mode(i);
                s.settings
                    .patch("appearance", ["light", "dark", "system"][i]);
            })
            .child(card)
            .child(
                row()
                    .items_center()
                    .gap(6.0)
                    .pt(8.0)
                    .child(
                        icon(
                            match i {
                                1 => &MOON,
                                2 => &DEVICES,
                                _ => &SUN,
                            },
                            14.0,
                        )
                        .color(if on { accent_fg(t) } else { t.text }),
                    )
                    .child(label(
                        name,
                        12.0,
                        if on { 600.0 } else { 500.0 },
                        if on { accent_fg(t) } else { t.text },
                    )),
            );
        if on {
            // Selected ring: 2px accent at 28% outside the
            // border (v1 boxShadow spread).
            theme_col = theme_col.child(
                el().w(221.0)
                    .h(68.0)
                    .radius(12.0)
                    .border(2.0, accent(t).alpha(0.28))
                    .absolute(-2.0, -2.0),
            );
        }
        theme_cards = theme_cards.child(theme_col);
    }
    let theme_section = col()
        .pb(19.0)
        .child(label("Theme", 14.0, 600.0, t.text).pl(2.0).pb(12.0).h(32.0))
        .child(theme_cards)
        .child(
            label(
                "System follows your device’s light and dark appearance.",
                12.0,
                400.0,
                t.dim(0.62),
            )
            .pt(16.0),
        );
    // Window material: one section, Dark/Light variant
    // toggle in the header (v1 WindowMaterialSection).
    let window_variant = st.window_variant.unwrap_or(if t.dark {
        Variant::Dark
    } else {
        Variant::Light
    });
    let window_active = window_variant.is_dark() == t.dark;
    let mat_dark = window_variant.is_dark();
    let mat = st.window_material[usize::from(!mat_dark)];
    let advanced_open = st.material_advanced_open[usize::from(!mat_dark)];
    let mut window_rows = vec![
        setting_row(
            "Window",
            "Translucent turns the sidebar, menus and composer to glass. On this system the window itself stays solid.",
            segmented(
                "settings-window-material",
                &["Solid", "Translucent"],
                usize::from(mat.translucent),
                t,
                |s, i| {
                    let variant = s.settings.window_variant.unwrap_or(
                        if s.mode == Mode::Dark {
                            Variant::Dark
                        } else {
                            Variant::Light
                        },
                    );
                    s.settings
                        .set_window_material(variant, |m| m.translucent = i == 1);
                },
            ),
            t,
        )
        .mb(-1.0),
    ];
    if mat.translucent {
        // v1 Sidebar only switch: content opacity 100,
        // the remembered content opacity restored on off
        // (`resolveMaterialPatch`).
        window_rows.push(setting_row(
            "Sidebar only",
            "Keep the conversation, settings and controls solid.",
            switch(
                "settings-sidebar-only",
                mat.sidebar_only().into(),
                t,
                move |s: &mut State| {
                    s.settings.set_window_material(window_variant, |m| {
                        if m.sidebar_only() {
                            m.content_opacity = m.last_content_opacity.min(99);
                        } else {
                            m.last_content_opacity = m.content_opacity;
                            m.content_opacity = 100;
                        }
                    });
                },
            ),
            t,
        ));
    }
    let mut advanced_row = row()
        .key("settings-advanced")
        .role("button")
        .label("Advanced")
        .a11y_selected(advanced_open)
        .items_center()
        .gap(8.0)
        .px(18.0)
        .py(14.0)
        .mb(1.0)
        .hover(t.wash(0.04))
        .on_press(move |s: &mut State| {
            let at = usize::from(!mat_dark);
            s.settings.material_advanced_open[at] = !s.settings.material_advanced_open[at];
        })
        .child(icon(if advanced_open { &CHEV_D } else { &CHEV_R }, 12.0).color(t.dim(0.62)))
        .child(label("Advanced", 14.0, 500.0, t.text).grow(1.0));
    if !advanced_open {
        advanced_row = advanced_row.child(label(
            &mat.summary(window_variant),
            13.0,
            400.0,
            t.dim(0.62),
        ));
    }
    window_rows.push(advanced_row);
    if advanced_open {
        // v1 Advanced rows: Contrast always, the opacity
        // sliders while translucent. Sliders save on drag
        // (v1 previews, commits on release; same end
        // state). Backdrop/Blur rows are platform-gated
        // in v1 (DWM/vibrancy) and owed with the native
        // material substrate.
        let contrast_reset = if mat.contrast_boost == 0 {
            disabled_button("settings-contrast-reset", "Reset", t)
        } else {
            ghost_button(
                "settings-contrast-reset",
                "Reset",
                t,
                move |s: &mut State| {
                    s.settings
                        .set_window_material(window_variant, |m| m.contrast_boost = 0);
                },
            )
        };
        window_rows.push(setting_row(
            "Contrast",
            "Above 100%, hints, icons and dividers get stronger.",
            row()
                .items_center()
                .gap(8.0)
                .child(contrast_reset)
                .child(theme_slider(
                    "settings-contrast",
                    "Contrast",
                    f32::from(mat.contrast_boost),
                    200.0,
                    format!("{}%", mat.contrast_boost),
                    t,
                    move |s: &mut State, value: f32| {
                        s.settings.set_window_material(window_variant, |m| {
                            m.contrast_boost = slider_u8(value);
                        });
                    },
                )),
            t,
        ));
        if mat.translucent {
            window_rows.push(setting_row(
                "Sidebar opacity",
                "At 0%, the sidebar and window frame have no tint.",
                theme_slider(
                    "settings-sidebar-opacity",
                    "Sidebar opacity",
                    f32::from(mat.sidebar_opacity),
                    100.0,
                    format!("{}%", mat.sidebar_opacity),
                    t,
                    move |s: &mut State, value: f32| {
                        s.settings.set_window_material(window_variant, |m| {
                            m.sidebar_opacity = slider_u8(value);
                        });
                    },
                ),
                t,
            ));
            window_rows.push(setting_row(
                "Content opacity",
                "At 100%, the conversation and settings are solid.",
                theme_slider(
                    "settings-content-opacity",
                    "Content opacity",
                    f32::from(mat.content_opacity),
                    100.0,
                    format!("{}%", mat.content_opacity),
                    t,
                    move |s: &mut State, value: f32| {
                        s.settings.set_window_material(window_variant, |m| {
                            m.content_opacity = slider_u8(value);
                            // A content opacity below 100 is
                            // the one Sidebar only restores.
                            if m.content_opacity < 100 {
                                m.last_content_opacity = m.content_opacity;
                            }
                        });
                    },
                ),
                t,
            ));
            let surface = mat
                .surface_opacity
                .unwrap_or(if mat_dark { 55 } else { 70 });
            window_rows.push(setting_row(
                "Surface opacity",
                if mat.sidebar_only() {
                    "Set Content opacity below 100% to enable this."
                } else {
                    "Adjust the tint on the composer, menus and cards."
                },
                theme_slider(
                    "settings-surface-opacity",
                    "Surface opacity",
                    f32::from(surface),
                    100.0,
                    format!("{surface}%"),
                    t,
                    move |s: &mut State, value: f32| {
                        // Disabled while Sidebar only (v1):
                        // the thumb holds, nothing saves.
                        if s.settings.window_material[usize::from(!mat_dark)].sidebar_only() {
                            return;
                        }
                        s.settings.set_window_material(window_variant, |m| {
                            m.surface_opacity = Some(slider_u8(value));
                        });
                    },
                ),
                t,
            ));
            window_rows.push(row().justify_end().px(18.0).py(12.0).child(
                if mat.advanced_default(window_variant) {
                    disabled_button("settings-material-reset", "Reset to defaults", t)
                } else {
                    ghost_button(
                        "settings-material-reset",
                        "Reset to defaults",
                        t,
                        move |s: &mut State| {
                            s.settings
                                .set_window_material(window_variant, |m| m.reset_advanced());
                        },
                    )
                },
            ));
        }
    }
    let use_name = if window_variant.is_dark() {
        "dark"
    } else {
        "light"
    };
    let mut window_trailing = row().items_center().gap(10.0).child(segmented_compact(
        "settings-window-variant",
        &["Dark theme", "Light theme"],
        usize::from(!window_variant.is_dark()),
        t,
        |s, i| {
            s.settings.window_variant = Some(if i == 0 {
                crate::theme::Variant::Dark
            } else {
                crate::theme::Variant::Light
            });
        },
    ));
    if window_active {
        window_trailing = window_trailing.child(el().grow(1.0)).child(label(
            "In use now",
            12.0,
            400.0,
            t.dim(0.62),
        ));
    } else {
        window_trailing = window_trailing.child(el().grow(1.0)).child(
            row()
                .key(format!("settings-use-{use_name}"))
                .role("button")
                .label(format!("Use {use_name} theme"))
                .h(24.0)
                .items_center()
                .px(9.0)
                .radius(8.0)
                .fill(t.wash(if t.dark { 0.075 } else { 0.05 }))
                .hover(t.wash(0.09))
                .on_press(move |s: &mut State| {
                    s.mode = if use_name == "dark" {
                        Mode::Dark
                    } else {
                        Mode::Light
                    };
                    s.settings.theme = if use_name == "dark" { 1 } else { 0 };
                    s.settings.patch("appearance", use_name);
                })
                .child(label(&format!("Use {use_name} theme"), 12.5, 500.0, t.text)),
        );
    }
    // v1 WindowMaterialSection header: variant toggle
    // left, "In use now"/Use button right, no heading text.
    let window_section = {
        let hairline = t.wash(if t.dark { 0.082 } else { 0.072 });
        let mut card = col()
            .radius(12.0)
            .fill(card_fill(t))
            .border(1.0, hairline)
            .clip_rounded(12.0);
        for (i, row_el) in window_rows.into_iter().enumerate() {
            if i > 0 {
                card = card.child(el().h(1.0).mt(1.0).mb(-1.0).fill(hairline));
            }
            card = card.child(row_el);
        }
        col()
            .pb(30.0)
            .child(
                row()
                    .h(40.0)
                    .pb(9.0)
                    .items_center()
                    .child(window_trailing.grow(1.0)),
            )
            .child(card)
    };
    let theme_page = vec![theme_section, window_section, theme_picker(s, t)];
    let background_page = background_page(s, t);
    let interface_page = vec![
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
    ];
    let workspace_page = vec![
        composer_style_section(s, t),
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
            "Editor",
            vec![
                switch_row(
                    "Autosave",
                    "Save a file after you stop typing, on this device. A file that changed on disk is never overwritten.",
                    "autosave",
                    st,
                    t,
                ),
                setting_row(
                    "Delay",
                    "How long typing must pause before autosave writes.",
                    theme_slider(
                        "settings-autosave-delay",
                        "Autosave delay",
                        // theme_slider is 0-based; offset
                        // by the v1 minimum.
                        autosave_slider_value(st.autosave_delay_ms),
                        autosave_slider_value(crate::dock::AUTOSAVE_MAX_MS),
                        autosave_delay_label(st.autosave_delay_ms),
                        t,
                        move |s: &mut State, value: f32| {
                            // v1 disables the slider while
                            // autosave is off.
                            if !s.settings.autosave {
                                return;
                            }
                            let ms = crate::dock::normalize_autosave_delay(Some(
                                f64::from(value) + f64::from(crate::dock::AUTOSAVE_MIN_MS),
                            ));
                            if ms != s.settings.autosave_delay_ms {
                                s.settings.autosave_delay_ms = ms;
                                s.settings.patch("autosave_delay", &ms.to_string());
                            }
                        },
                    ),
                    t,
                ),
            ],
            t,
        ),
    ];
    match st.appearance_page {
        0 => [theme_page, background_page, interface_page, workspace_page].concat(),
        2 => background_page,
        3 => interface_page,
        4 => workspace_page,
        _ => theme_page,
    }
}

fn notifications_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    // Pull requests (#1466): local prefs, saved on every
    // change; a failed save names itself under the section.
    let quiet = st.notify.quiet;
    let mut pull_rows = vec![
        setting_row(
            "Follow new pull requests",
            "Pull requests opened from a thread are followed.",
            switch(
                "settings-auto-follow-pulls",
                st.notify.auto_follow.into(),
                t,
                |s: &mut State| {
                    s.settings.notify.auto_follow = !s.settings.notify.auto_follow;
                    save_notify(&mut s.settings);
                },
            ),
            t,
        ),
        setting_row(
            "Quiet hours",
            if quiet.enabled && quiet.start == quiet.end {
                "Pick different start and end hours."
            } else {
                "Followed pull request notices wait until quiet hours end."
            },
            switch(
                "settings-pull-quiet-hours",
                quiet.enabled.into(),
                t,
                |s: &mut State| {
                    s.settings.notify.quiet.enabled = !s.settings.notify.quiet.enabled;
                    s.features.follow.quiet_changed();
                    save_notify(&mut s.settings);
                },
            ),
            t,
        ),
    ];
    if quiet.enabled {
        // v1 Notifications.tsx: compact Selects over
        // HOUR_OPTIONS (00:00..23:00); the popover
        // anchors after the Pull requests section.
        let (from_center, until_center) = quiet_select_centers(if st.notify_error.is_some() {
            1.0 + 76.8
        } else {
            0.0
        });
        for (title, key, menu, hour, center) in [
            (
                "Quiet from",
                "settings-pull-quiet-from",
                SelectMenu::QuietFrom,
                quiet.start,
                from_center,
            ),
            (
                "Quiet until",
                "settings-pull-quiet-until",
                SelectMenu::QuietUntil,
                quiet.end,
                until_center,
            ),
        ] {
            pull_rows.push(setting_row(
                title,
                "",
                select(key, &format!("{hour:02}:00"), t, move |s: &mut State| {
                    let options = (0..24)
                        .map(|h| (h.to_string(), format!("{h:02}:00")))
                        .collect();
                    s.settings.toggle_dynamic_select_menu_sized(
                        menu,
                        options,
                        usize::from(hour.min(23)),
                        String::new(),
                        center,
                        96.0,
                        0.0,
                        key,
                    );
                })
                .w(96.0),
                t,
            ));
        }
    }
    for (i, (kind, title)) in crate::features::FOLLOW_KINDS.iter().enumerate() {
        pull_rows.push(setting_row(
            title,
            "",
            switch(
                &format!("settings-pull-notice-{kind}"),
                st.notify.events[i].into(),
                t,
                move |s: &mut State| {
                    s.settings.notify.events[i] = !s.settings.notify.events[i];
                    save_notify(&mut s.settings);
                },
            ),
            t,
        ));
    }
    if let Some(error) = &st.notify_error {
        pull_rows.push(setting_row(
            "",
            &format!("Couldn't save notification preferences. {error}"),
            el().size(0.0, 0.0),
            t,
        ));
    }
    let mut sections = vec![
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
                    "Only when a thread needs you",
                    "Skip finished turns. Approvals, questions, and failures still alert.",
                    "notifications_needs_you_only",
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
        section("Pull requests", pull_rows, t),
        section(
            "System notifications",
            {
                let mut rows = vec![setting_row(
                    "Notification access",
                    "Koko can ask the system for permission to notify you.",
                    button(
                        "settings-notification-access",
                        "Send test notification",
                        t,
                        |s: &mut State| {
                            // v1 test(): request permission,
                            // post the ready toast; a refused
                            // post is named, never faked.
                            s.settings.notification_test_error = if crate::notify::post_test() {
                                None
                            } else {
                                Some(
                                    "Check notification access in system settings and try again."
                                        .to_owned(),
                                )
                            };
                        },
                    ),
                    t,
                )];
                if let Some(error) = &st.notification_test_error {
                    rows.push(setting_row("", error, el().size(0.0, 0.0), t));
                }
                rows
            },
            t,
        ),
    ];
    if let Some((at, menu)) = select_menu_view(st, t) {
        sections.insert(at.min(sections.len()), menu);
    }
    sections
}

/// Popover trigger centres for the quiet-hours
/// selects, as offsets up from the zero-height anchor
/// after the Pull requests section: title-only rows
/// pitch 60 (quiet) / 54 (event switches, divider
/// included), section pad 30. Frame-tested.
pub(crate) fn quiet_select_centers(error_block: f32) -> (f32, f32) {
    let events = 7.0 * 54.0;
    let until = -(30.0 + events + error_block + 30.0);
    let from = until - 61.0;
    (from, until)
}

/// Persists local notify prefs; failure is named in the
/// pane, never silently dropped.
fn save_notify(st: &mut Settings) {
    st.notify_error = st.notify.save().err();
}

/// Interface-size steps (v1 `UI_ZOOM_STEPS`).
pub const UI_ZOOM_STEPS: [f32; 8] = [0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0];

/// The step nearest a saved value (v1 `snapToStep`):
/// junk, missing and non-finite read as 100%.
pub fn snap_ui_zoom(value: Option<f64>) -> f32 {
    let zoom = value.filter(|v| v.is_finite()).unwrap_or(1.0) as f32;
    UI_ZOOM_STEPS.iter().copied().fold(1.0_f32, |best, step| {
        if (step - zoom).abs() < (best - zoom).abs() {
            step
        } else {
            best
        }
    })
}

fn keyboard_pane(s: &State, t: Tokens) -> Vec<El> {
    // v1 fcd3d08 Keyboard.tsx, bindable table
    // (src/keybindings.rs): every row records,
    // unassigns and resets; a conflicting or
    // built-in chord holds for Replace/Use anyway.
    // The recorder capture lives in rest::key.
    let st = &s.settings;
    let chip = |text: String| {
        row()
            .h(24.0)
            .items_center()
            .px(8.0)
            .radius(6.0)
            .fill(t.wash(0.05))
            .border(1.0, t.wash(0.12))
            .child(label(&text, 12.0, 500.0, t.dim(0.75)))
    };
    let mut rows: Vec<El> = Vec::new();
    if !st.keybindings.dropped.is_empty() {
        rows.push(setting_row(
            "Some saved shortcuts were skipped",
            &format!(
                "These config entries could not be read, so their defaults are in use: {}. Fix them in the config file, then restart Koko.",
                st.keybindings.dropped.join(", ")
            ),
            ghost_button("keyboard-dismiss-dropped", "Dismiss", t, |s: &mut State| {
                s.settings.keybindings.dropped.clear();
            }),
            t,
        ));
    }
    rows.push(setting_row(
        "",
        "Select Record, then press a chord. Escape cancels; Backspace unassigns. A modifier is required except for function keys.",
        el().size(0.0, 0.0),
        t,
    ));
    for command in crate::keybindings::COMMANDS {
        let chord = st.keybindings.chord(command);
        let recording = st.kb_recording == Some(command.id);
        let pending = st.kb_pending.as_ref().filter(|p| p.id == command.id);
        let status = if recording {
            st.kb_error
                .clone()
                .unwrap_or_else(|| "Press a shortcut…".to_owned())
        } else if let Some(pending) = pending {
            pending.message.clone()
        } else if st.keybindings.customized(command.id) {
            format!("{} · Custom", command.context)
        } else if chord.is_some() {
            format!("{} · Default", command.context)
        } else {
            command.context.to_owned()
        };
        let id = command.id;
        let mut controls = row().items_center().gap(6.0);
        if let Some(chord) = &chord {
            controls = controls.child(chip(chord.label()));
        } else {
            controls = controls.child(ghost_button(
                &format!("keyboard-unassigned-{id}"),
                "Unassigned",
                t,
                move |s: &mut State| {
                    s.settings.kb_pending = None;
                    s.settings.kb_error = None;
                    s.settings.kb_recording = Some(id);
                },
            ));
        }
        if let Some(pending) = pending {
            let replace = pending.replace.is_some();
            controls = controls
                .child(primary_btn(
                    &format!("keyboard-confirm-{id}"),
                    if replace { "Replace" } else { "Use anyway" },
                    t,
                    move |s: &mut State| {
                        if let Some(pending) = s.settings.kb_pending.take() {
                            if pending.replace.is_some() {
                                s.settings.keybindings.move_to(pending.id, pending.chord);
                            } else {
                                s.settings.keybindings.set(pending.id, Some(pending.chord));
                            }
                            s.settings.save_keybindings();
                        }
                    },
                ))
                .child(ghost_button(
                    &format!("keyboard-cancel-{id}"),
                    "Cancel",
                    t,
                    |s: &mut State| s.settings.kb_pending = None,
                ));
        } else {
            controls = controls.child(if recording {
                primary_btn(
                    &format!("keyboard-record-{id}"),
                    "Listening…",
                    t,
                    |s: &mut State| {
                        s.settings.kb_recording = None;
                        s.settings.kb_error = None;
                    },
                )
            } else {
                ghost_button(
                    &format!("keyboard-record-{id}"),
                    "Record",
                    t,
                    move |s: &mut State| {
                        s.settings.kb_pending = None;
                        s.settings.kb_error = None;
                        s.settings.kb_recording = Some(id);
                    },
                )
            });
            if chord.is_some() {
                controls = controls.child(ghost_button(
                    &format!("keyboard-unassign-{id}"),
                    "Unassign",
                    t,
                    move |s: &mut State| {
                        s.settings.kb_pending = None;
                        s.settings.kb_recording = None;
                        s.settings.keybindings.set(id, None);
                        s.settings.save_keybindings();
                    },
                ));
            }
            if st.keybindings.customized(id) {
                controls = controls.child(ghost_button(
                    &format!("keyboard-reset-{id}"),
                    "Reset",
                    t,
                    move |s: &mut State| {
                        s.settings.kb_pending = None;
                        s.settings.kb_recording = None;
                        s.settings.keybindings.reset(id);
                        s.settings.save_keybindings();
                    },
                ));
            }
        }
        rows.push(setting_row(command.label, &status, controls, t));
    }
    // Rows outside this lane's table stay listed
    // fixed, as before; their rebind rows ride
    // their own slices.
    let fixed: [(&str, &str); 6] = [
        ("Open settings", "Ctrl ,"),
        ("Toggle sidebar", "Ctrl B"),
        ("Next tab", "Ctrl Tab"),
        ("Previous tab", "Ctrl Shift Tab"),
        ("Quote selection", "Ctrl Shift Q"),
        ("Save selection to notes", "Ctrl Shift S"),
    ];
    let fixed_rows: Vec<El> = fixed
        .iter()
        .map(|(name, chord)| setting_row(name, "", chip((*chord).to_owned()), t))
        .collect();
    let reset_all = if st.keybindings.any_custom() {
        Some(ghost_button(
            "keyboard-reset-all",
            "Reset all",
            t,
            |s: &mut State| {
                s.settings.kb_pending = None;
                s.settings.kb_recording = None;
                s.settings.kb_error = None;
                s.settings.keybindings.reset_all();
                s.settings.save_keybindings();
            },
        ))
    } else {
        None
    };
    vec![
        section_trailing("Shortcuts", reset_all, rows, t),
        section(
            "Built-in shortcuts",
            {
                let mut rows = vec![setting_row(
                    "",
                    "These chords are fixed for now. A custom binding above shadows one while its command's surface is showing; the last matching rule wins.",
                    el().size(0.0, 0.0),
                    t,
                )];
                rows.extend(fixed_rows);
                rows
            },
            t,
        ),
    ]
}

static REFRESH: Icon = glyph(
    "refresh",
    r#"<path d="M20 12a8 8 0 1 1-2.3-5.6M20 3.5v4h-4" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);

// Schedule template marks (49fe014 refs): warning
// triangle, decreasing list lines, refresh.
static WARN_TRI: Icon = glyph(
    "warn-triangle",
    r#"<path d="M12 4.5 20.5 19.5h-17Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/>"#,
);
static LIST_LINES: Icon = glyph(
    "list-lines",
    r#"<path d="M4 7h16M6.5 12h11M9 17h6" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
);
static X_CLOSE: Icon = glyph(
    "x-close",
    r#"<path d="M6 6l12 12M18 6L6 18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
);

/// Primary button (v1 kit Button primary: ink fill, sm).
fn primary_btn(key: &str, text: &str, t: Tokens, on_press: impl Fn(&mut State) + 'static) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .gap(5.0)
        .px(12.0)
        .radius(8.0)
        .fill(t.text)
        .hover(t.dim(0.85))
        .on_press(on_press)
        .child(label(text, 13.0, 500.0, t.content))
}

/// Primary button with a leading glyph (v1 kit Button
/// primary + icon).
fn primary_btn_icon(
    key: &str,
    text: &str,
    glyph: &'static Icon,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .gap(5.0)
        .px(12.0)
        .radius(8.0)
        .fill(t.text)
        .hover(t.dim(0.85))
        .on_press(on_press)
        .child(icon(glyph, 13.0).color(t.content))
        .child(label(text, 13.0, 500.0, t.content))
}

/// Ghost button (v1 kit Button ghost sm; danger = red).
fn ghost_btn(
    key: &str,
    text: &str,
    color: Color,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .px(10.0)
        .radius(7.0)
        .hover(t.wash(0.05))
        .on_press(on_press)
        .child(label(text, 13.0, 500.0, color))
}

/// Provider brand marks (v1 `providerMarks.ts` vectors at
/// 8e4c057, fill retinted to currentColor): claude/openai/
/// cursor/grok/pi. omp/antigravity/opencode are colour
/// rasters in v1; drawn shapes below approximate them.
static MARK_CLAUDE: Icon = Icon {
    name: "claude",
    view: 257.0,
    body: "<path fill=\"currentColor\" d=\"m50.23 170.32 50.36-28.26.843-2.46-.843-1.36h-2.46l-8.43-.518-28.77-.778-24.95-1.04-24.18-1.3-6.09-1.3L0 125.8l.583-3.76 5.12-3.43 7.32.648 16.2 1.1 24.3 1.69 17.63 1.04 26.12 2.72h4.15l.583-1.69-1.43-1.04-1.1-1.04-25.15-17.05-27.22-18.02-14.26-10.37-7.71-5.25-3.89-4.92-1.69-10.76 7-7.71 9.4.649 2.4.648 9.53 7.32 20.35 15.75L94.82 91.9l3.89 3.24 1.55-1.1.195-.777-1.75-2.92-14.45-26.12-15.43-26.57-6.87-11.02-1.81-6.61c-.648-2.72-1.1-4.99-1.1-7.78l7.97-10.82L71.42 0 82.05 1.43l4.47 3.89 6.61 15.1 10.69 23.79 16.59 32.34 4.86 9.59 2.59 8.88.973 2.72h1.69v-1.56l1.36-18.21 2.53-22.36 2.46-28.78.843-8.1 4.02-9.72 7.97-5.25 6.22 2.98 5.12 7.32-.713 4.73-3.05 19.77-5.96 30.98-3.89 20.74h2.27l2.59-2.59 10.5-13.93 17.63-22.04 7.78-8.75 9.07-9.66 5.83-4.6h11.02l8.1 12.05-3.63 12.44-11.34 14.39-9.4 12.18-13.48 18.15-8.43 14.52.778 1.17 2.01-.194 30.46-6.48 16.46-2.98 19.64-3.37 8.88 4.15.971 4.21-3.5 8.62-21 5.18-24.63 4.93-36.68 8.69-.454.32.519.65 16.53 1.55 7.07.389h17.3l32.21 2.4 8.43 5.57 5.05 6.8-.843 5.18-12.96 6.61-17.5-4.15-40.83-9.72-14-3.5h-1.94v1.17l11.67 11.41 21.39 19.31 26.77 24.89 1.36 6.16-3.43 4.86-3.63-.518-23.53-17.69-9.07-7.97-20.55-17.3h-1.36v1.81l4.73 6.93 25.02 37.59 1.3 11.54-1.81 3.76-6.48 2.27-7.13-1.3-14.65-20.54-15.1-23.14-12.19-20.74-1.49.84-7.19 77.45-3.37 3.95-7.78 2.98-6.48-4.92-3.44-7.97 3.44-15.75 4.15-20.54 3.37-16.33 3.05-20.29 1.81-6.74-.13-.454-1.49.19-15.29 21-23.27 31.43-18.41 19.7-4.41 1.75-7.65-3.95.713-7.06 4.28-6.29 25.47-32.41 15.36-20.09 9.92-11.6-.065-1.69h-.583L44.07 198.12l-12.05 1.55-5.18-4.86.65-7.97 2.46-2.59 20.35-14-.64.06Z\"/>",
};
static MARK_CODEX: Icon = Icon {
    name: "openai",
    view: 24.0,
    body: "<path fill=\"currentColor\" d=\"M22.2819 9.8211a5.9847 5.9847 0 0 0-.5157-4.9108 6.0462 6.0462 0 0 0-6.5098-2.9A6.0651 6.0651 0 0 0 4.9807 4.1818a5.9847 5.9847 0 0 0-3.9977 2.9 6.0462 6.0462 0 0 0 .7427 7.0966 5.98 5.98 0 0 0 .511 4.9107 6.051 6.051 0 0 0 6.5146 2.9001A5.9847 5.9847 0 0 0 13.2599 24a6.0557 6.0557 0 0 0 5.7718-4.2058 5.9894 5.9894 0 0 0 3.9977-2.9001 6.0557 6.0557 0 0 0-.7475-7.0729zm-9.022 12.6081a4.4755 4.4755 0 0 1-2.8764-1.0408l.1419-.0804 4.7783-2.7582a.7948.7948 0 0 0 .3927-.6813v-6.7369l2.02 1.1686a.071.071 0 0 1 .038.052v5.5826a4.504 4.504 0 0 1-4.4945 4.4944zm-9.6607-4.1254a4.4708 4.4708 0 0 1-.5346-3.0137l.142.0852 4.783 2.7582a.7712.7712 0 0 0 .7806 0l5.8428-3.3685v2.3324a.0804.0804 0 0 1-.0332.0615L9.74 19.9502a4.4992 4.4992 0 0 1-6.1408-1.6464zM2.3408 7.8956a4.485 4.485 0 0 1 2.3655-1.9728V11.6a.7664.7664 0 0 0 .3879.6765l5.8144 3.3543-2.0201 1.1685a.0757.0757 0 0 1-.071 0l-4.8303-2.7865A4.504 4.504 0 0 1 2.3408 7.872zm16.5963 3.8558L13.1038 8.364 15.1192 7.2a.0757.0757 0 0 1 .071 0l4.8303 2.7913a4.4944 4.4944 0 0 1-.6765 8.1042v-5.6772a.79.79 0 0 0-.407-.667zm2.0107-3.0231l-.142-.0852-4.7735-2.7818a.7759.7759 0 0 0-.7854 0L9.409 9.2297V6.8974a.0662.0662 0 0 1 .0284-.0615l4.8303-2.7866a4.4992 4.4992 0 0 1 6.6802 4.66zM8.3065 12.863l-2.02-1.1638a.0804.0804 0 0 1-.038-.0567V6.0742a4.4992 4.4992 0 0 1 7.3757-3.4537l-.142.0805L8.704 5.459a.7948.7948 0 0 0-.3927.6813zm1.0976-2.3654l2.602-1.4998 2.6069 1.4998v2.9994l-2.5974 1.4997-2.6067-1.4997Z\"/>",
};
static MARK_CURSOR: Icon = Icon {
    name: "cursor",
    view: 532.09,
    body: "<path d=\"M457.43,125.94L244.42,2.96c-6.84-3.95-15.28-3.95-22.12,0L9.3,125.94c-5.75,3.32-9.3,9.46-9.3,16.11v247.99c0,6.65,3.55,12.79,9.3,16.11l213.01,122.98c6.84,3.95,15.28,3.95,22.12,0l213.01-122.98c5.75-3.32,9.3-9.46,9.3-16.11v-247.99c0-6.65-3.55-12.79-9.3-16.11h-.01ZM444.05,151.99l-205.63,356.16c-1.39,2.4-5.06,1.42-5.06-1.36v-233.21c0-4.66-2.49-8.97-6.53-11.31L24.87,145.67c-2.4-1.39-1.42-5.06,1.36-5.06h411.26c5.84,0,9.49,6.33,6.57,11.39h-.01Z\"></path>",
};
static MARK_GROK: Icon = Icon {
    name: "grok",
    view: 1024.0,
    body: "<path fill=\"currentColor\" d=\"M395.48 633.83 735.91 381.11c16.69-12.39 40.54-7.56 48.5 11.69 41.85 101.49 23.16 223.46-60.12 307.2-83.27 83.74-199.14 102.11-305.04 60.28l-115.69 53.87C469.49 928.2 670.99 900 796.9 773.28c99.88-100.44 130.81-237.34 101.88-360.81l.262.26C857.11 231.37 909.36 158.87 1016.4 10.63 1018.93 7.12 1021.47 3.6 1024 0L883.14 141.65v-.439L395.39 633.92\"></path><path fill=\"currentColor\" d=\"M325.23 695.25C206.13 580.84 226.66 403.78 328.29 301.67c75.15-75.57 198.26-106.41 305.74-61.07l115.43-53.6c-20.8-15.11-47.45-31.37-78.03-42.79-138.23-57.21-303.73-28.73-416.1 84.18C147.23 337.08 113.24 504.21 171.61 646.83c43.6 106.59-27.87 181.99-99.87 258.08C46.22 931.89 20.62 958.87 0 987.43l325.14-292.09\"></path>",
};
static MARK_PI: Icon = Icon {
    name: "pi",
    view: 800.0,
    body: "<path fill=\"currentColor\" fill-rule=\"evenodd\" d=\"M165.29 165.29H517.36V400H400V517.36H282.65V634.72H165.29V165.29ZM282.65 282.65V400H400V282.65H282.65Z\" clip-rule=\"evenodd\"></path><path fill=\"currentColor\" d=\"M517.36 400H634.72V634.72H517.36V400Z\"></path>",
};
/// Antigravity approximation of the v1 colour raster
/// (04b022b picker ref): blue rainbow arc, crest
/// green/yellow/orange, no A-frame crossbar.
static MARK_ANTIGRAVITY: Icon = Icon {
    name: "antigravity",
    view: 24.0,
    body: "<path d=\"M3.5 19.5A9.5 9.5 0 0 1 20.5 19.5\" fill=\"none\" stroke=\"#4285f4\" stroke-width=\"2.7\" stroke-linecap=\"round\"/><path d=\"M7.2 13.2A6.4 6.4 0 0 1 16.8 13.2\" fill=\"none\" stroke=\"#34a853\" stroke-width=\"2.4\" stroke-linecap=\"round\"/><path d=\"M9.3 11.2A3.9 3.9 0 0 1 14.7 11.2\" fill=\"none\" stroke=\"#f29900\" stroke-width=\"2.3\" stroke-linecap=\"round\"/>",
};

/// Muse approximation of the v1 colour raster
/// (7d6028d muse.svg): Meta blue loop, no gradient.
static MARK_MUSE: Icon = Icon {
    name: "muse",
    view: 24.0,
    body: "<path d=\"M3.2 15.6c-1.5-2.4-.6-6.4 2-8.4 3.4-2.6 6.8.6 9.6 4.6 1.9 2.7 3.6 4.4 5.4 3.4 1.6-.9 1.6-4.4.4-6.8M3.4 8.2c2-2.6 5.2-2.8 8-.4 2.4 2 4.4 5.4 6.8 7 1.5 1 3.2.8 4.2-.8\" fill=\"none\" stroke=\"#0082fb\" stroke-width=\"2.2\" stroke-linecap=\"round\"/>",
};

/// Bot fallback mark (v1 ProviderMark unknown kind).
static MARK_BOT: Icon = Icon {
    name: "bot",
    view: 24.0,
    body: "<path d=\"M12 3v3M5 10a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2Z\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.9\" stroke-linejoin=\"round\"/><circle cx=\"9\" cy=\"13.5\" r=\"1.2\" fill=\"currentColor\"/><circle cx=\"15\" cy=\"13.5\" r=\"1.2\" fill=\"currentColor\"/>",
};

/// Provider mark at `size` px (v1 `ProviderMark`):
/// real brand paths/raster approximations, Claude in
/// #D97757, bot for a kind with no mark.
pub(crate) fn provider_mark(kind: &str, size: f32, t: Tokens) -> El {
    mark_inner(kind, size, t).unwrap_or_else(|| icon(&MARK_BOT, size).color(t.dim(0.62)))
}

/// Brand mark alone at `glyph` px, when the kind has one
/// (accounts headers paint it without the tile).
fn mark_inner(kind: &str, glyph: f32, t: Tokens) -> Option<El> {
    let mark: Option<(&'static Icon, Color)> = match kind {
        "claude-code" | "claudeAgent" => Some((&MARK_CLAUDE, hue(0x00D9_7757))),
        "codex" => Some((&MARK_CODEX, t.text)),
        "cursor" => Some((&MARK_CURSOR, t.text)),
        "grok-build" | "grok" => Some((&MARK_GROK, t.text)),
        "pi" => Some((&MARK_PI, t.text)),
        _ => None,
    };
    let drawn = matches!(kind, "opencode" | "omp" | "antigravity" | "muse");
    if mark.is_none() && !drawn {
        return None;
    }
    Some(if let Some((mark, color)) = mark {
        icon(mark, glyph).color(color)
    } else if kind == "opencode" {
        // Narrow frame (49fe014 agents ref: 16x20 at
        // glyph 22, white top strip over grey lower
        // centre), ink flips with theme.
        el().size(glyph * 0.73, glyph * 0.91)
            .fill(if t.dark {
                hue(0x00DE_DEDE)
            } else {
                hue(0x0021_2121)
            })
            .child(
                el().size(glyph * 0.36, glyph * 0.55)
                    .fill(if t.dark {
                        hue(0x0043_4343)
                    } else {
                        hue(0x00BC_BCBC)
                    })
                    .absolute(glyph * 0.185, glyph * 0.18)
                    .child(el().size(glyph * 0.36, glyph * 0.18).fill(if t.dark {
                        hue(0x0030_3030)
                    } else {
                        hue(0x00FA_FAFA)
                    })),
            )
    } else if kind == "omp" {
        // Ref π is a blocky magenta-to-violet gradient
        // glyph (04b022b picker: ink 10x9 at glyph 14),
        // not a serif letterform.
        let u = glyph / 14.0;
        el().size(glyph, glyph)
            .child(
                el().size(5.0 * u, 2.6 * u)
                    .fill(hue(0x00E8_4FD0))
                    .absolute(2.0 * u, 2.5 * u),
            )
            .child(
                el().size(5.0 * u, 2.6 * u)
                    .fill(hue(0x009B_62F2))
                    .absolute(7.0 * u, 2.5 * u),
            )
            .child(
                el().size(2.8 * u, 6.0 * u)
                    .fill(hue(0x00C0_4DE0))
                    .absolute(3.0 * u, 5.1 * u),
            )
            .child(
                el().size(2.8 * u, 6.0 * u)
                    .fill(hue(0x0066_6CF0))
                    .absolute(8.2 * u, 5.1 * u),
            )
    } else if kind == "muse" {
        icon(&MARK_MUSE, glyph).color(hue(0x0000_82FB))
    } else {
        // Antigravity: blue rainbow arc (see glyph).
        icon(&MARK_ANTIGRAVITY, glyph).color(hue(0x0042_85F4))
    })
}

/// Agent tile (v1 kit AgentTile): app-icon tile, radius
/// 26%, white/dark gradient approximated flat, hairline
/// edge, brand mark at 56% for known kinds; unknown kinds
/// keep the initial on a wash (registry agents).
fn agent_tile(name: &str, kind: &str, size: f32, t: Tokens) -> El {
    if mark_inner(kind, 1.0, t).is_none() {
        let hue = match kind {
            "gemini" => hue(0x004B_A8F5),
            "github-copilot-cli" => t.text,
            "goose" => hue(0x00FF_C740),
            "qwen-code" => hue(0x009B_7EDE),
            "cline" => hue(0x005F_CF8C),
            _ => t.dim(0.75),
        };
        let initial = name.chars().next().unwrap_or('A').to_string();
        return el()
            .size(size, size)
            .radius(size * 0.26)
            .center()
            .fill(t.wash(if t.dark { 0.07 } else { 0.055 }))
            .child(label(&initial, size * 0.42, 600.0, hue));
    }
    let inner = mark_inner(kind, size * 0.56, t).unwrap_or_else(|| el().size(0.0, 0.0));
    el().size(size, size)
        .radius(size * 0.26)
        .center()
        .fill(if t.dark {
            hue(0x0030_3030)
        } else {
            hue(0x00F8_F8F9)
        })
        .border(1.0, t.wash(if t.dark { 0.10 } else { 0.09 }))
        .shadow(
            1.0,
            2.0,
            Color::BLACK.alpha(if t.dark { 0.35 } else { 0.08 }),
        )
        .child(inner)
}

/// The agents to list (v1 `selectableProviders` +
/// primary.tsx): Cursor became Grok Build — its own
/// entry only where it is still needed (Cursor working
/// and no Grok Build yet); ACP agents list under
/// "More agents", never here.
pub(crate) fn listed_providers(
    catalog: &[crate::daemon::ProviderRow],
) -> Vec<&crate::daemon::ProviderRow> {
    let grok = catalog.iter().find(|p| p.kind == "grok-build");
    catalog
        .iter()
        .filter(|p| p.kind != "acp")
        .filter(|p| match grok {
            None => true,
            Some(grok) => p.kind != "cursor" || (p.available && !grok.available),
        })
        .collect()
}

/// Installed agents (v1 InstalledAgents): version beside
/// the name, status line, aligned check action + enable
/// switch, chevron reveals the executable path. Rows are
/// the live `providers.list` catalog; empty = honest
/// no-information row, never seeded claims.
fn installed_section(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    if s.catalog.is_empty() {
        return section(
            "Installed agents",
            vec![setting_row(
                "No agent information available",
                "Check the connection to this machine.",
                el().size(0.0, 0.0),
                t,
            )],
            t,
        );
    }
    let listed = listed_providers(&s.catalog);
    let mut rows = Vec::new();
    let last = listed.len().saturating_sub(1);
    for (idx, provider) in listed.into_iter().enumerate() {
        let kind = provider.kind.clone();
        let enabled = st
            .disabled_providers
            .as_ref()
            .map(|disabled| !disabled.contains(&kind));
        let custom_binary = st
            .doc
            .as_ref()
            .and_then(|doc| doc.pointer(&format!("/providers/{kind}/binary")))
            .is_some_and(|v| !v.is_null());
        let checking = st.checking.as_deref() == Some(kind.as_str());
        let note = st
            .check_note
            .as_ref()
            .filter(|(k, _)| k == &kind)
            .map(|(_, text)| text.clone());
        let status = if enabled == Some(false) {
            "Disabled for new work".to_owned()
        } else if !provider.available {
            provider
                .unavailable_reason
                .clone()
                .unwrap_or_else(|| "Not installed".to_owned())
        } else if checking {
            "Checking for updates…".to_owned()
        } else if let Some(note) = note {
            note
        } else {
            "Available".to_owned()
        };
        let expanded = st.expanded_path.as_deref() == Some(kind.as_str());
        let mut head = row().items_center().gap(8.0);
        // Chevron slot is fixed so tiles align whether or
        // not the daemon reported a path (v1 width 24).
        let mut chevron_slot = el().w(24.0).center();
        if provider.binary_path.is_some() {
            let kind2 = kind.clone();
            chevron_slot = chevron_slot.child(
                el().key(format!("agent-path-{kind}"))
                    .role("button")
                    .label(format!(
                        "{} {} executable path",
                        if expanded { "Hide" } else { "Show" },
                        provider.display_name
                    ))
                    .size(24.0, 24.0)
                    .radius(6.0)
                    .center()
                    .hover(t.wash(0.05))
                    .on_press(move |s: &mut State| {
                        s.settings.expanded_path =
                            if expanded { None } else { Some(kind2.clone()) };
                    })
                    .child(icon(if expanded { &CHEV_D } else { &CHEV_R }, 13.0).color(t.dim(0.62))),
            );
        }
        head = head.child(chevron_slot).child(
            agent_tile(&provider.display_name, &kind, 36.0, t).opacity(
                if provider.available && enabled != Some(false) {
                    1.0
                } else {
                    0.55
                },
            ),
        );
        let mut name_row =
            row()
                .items_center()
                .gap(8.0)
                .child(label(&provider.display_name, 14.0, 500.0, t.text));
        if let Some(version) = &provider.version {
            name_row = name_row.child(label(version, 12.0, 400.0, t.dim(0.62)).truncate());
        }
        head = head.child(
            col().grow(1.0).shrink().child(name_row).child(
                label(&status, 13.0, 400.0, t.dim(0.62))
                    .font(font(13.0, 400.0).lh(19.0))
                    .truncate(),
            ),
        );
        // v1 renders only the controls that apply: check
        // (not Cursor/custom/unavailable/disabled), then
        // the enable switch when the document reports it.
        // No reserved slots — the ref check sits at the
        // card's right padding with no switch beside it.
        if enabled != Some(false) && provider.available && kind != "cursor" && !custom_binary {
            let kind2 = kind.clone();
            head = head.child(
                el().key(format!("agent-check-{kind}"))
                    .role("button")
                    .label(format!("Check {} for updates", provider.display_name))
                    .size(28.0, 28.0)
                    .radius(7.0)
                    .center()
                    .hover(t.wash(0.05))
                    .on_press(move |s: &mut State| {
                        if s.settings.checking.is_none() {
                            s.settings.checking = Some(kind2.clone());
                            s.settings.check_note = None;
                            s.settings.queue_call(Call::CheckHarness(kind2.clone()));
                        }
                    })
                    .child(icon(&REFRESH, 15.0).color(t.dim(0.7))),
            );
        }
        if let Some(on) = enabled {
            let kind2 = kind.clone();
            head = head.child(switch(
                &format!("settings-agent-enabled-{kind}"),
                on.into(),
                t,
                move |s: &mut State| {
                    if let Some(disabled) = &mut s.settings.disabled_providers {
                        if disabled.contains(&kind2) {
                            disabled.retain(|k| k != &kind2);
                        } else {
                            disabled.push(kind2.clone());
                        }
                        let value = disabled.join(",");
                        s.settings.patch("disabled_providers", &value);
                    }
                },
            ));
        }
        // Divider pitch is 65 in the 49fe014 refs;
        // py14 drifted +0.5/row (dividers +1..+4 by
        // Grok Build). pb13.5 keeps first-row text put.
        let mut row_el = col()
            .pl(8.0)
            .pr(18.0)
            .pt(14.0)
            // Last row carries 2px more below the text:
            // card bottom and the registry section paint
            // 2px below the divider pitch in the refs.
            .pb(if idx == last { 15.5 } else { 13.5 })
            .gap(8.0)
            .child(head);
        if expanded && let Some(path) = &provider.binary_path {
            row_el = row_el.child(
                label(path, 12.0, 400.0, t.dim(0.62))
                    .ml(76.0)
                    .font(font(12.0, 400.0).lh(18.0).mono())
                    .truncate(),
            );
        }
        rows.push(row_el);
    }
    section("Installed agents", rows, t)
}

/// Registry search field (v1 SearchField, width 200).
fn registry_search(s: &State, t: Tokens) -> El {
    row()
        .key("acp-registry-search")
        .w(200.0)
        .h(28.0)
        .items_center()
        .gap(6.0)
        .pl(8.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
        .child(icon(&SEARCH, 14.0).color(t.dim(0.62)))
        .child(
            text_input(&s.settings.registry_query, font(13.5, 400.0))
                .key("acp-registry-search-input")
                .label("Search agents")
                .color(t.text)
                .placeholder("Search agents".to_owned(), t.dim(0.5))
                .on_edit(|s: &mut State| &mut s.settings.registry_query)
                .grow(1.0)
                .shrink(),
        )
}

fn install_action(agent: &RegistryAgent, s: &State, t: Tokens) -> El {
    let st = &s.settings;
    if st.added_agents.contains(&agent.id) {
        return label("Added", 13.0, 400.0, t.dim(0.62));
    }
    if !agent.installable {
        return el().size(0.0, 0.0);
    }
    let id = agent.id.clone();
    let busy = st.installing.as_deref() == Some(agent.id.as_str());
    primary_btn(
        &format!("acp-install-{}", agent.id),
        if busy { "Installing…" } else { "Install" },
        t,
        move |s: &mut State| {
            if s.settings.installing.is_none() {
                s.settings.install_confirm = Some(id.clone());
            }
        },
    )
}

fn registry_lines(agent: &RegistryAgent, size: f32, t: Tokens) -> El {
    let compact = size < 13.0;
    let mut col_ = col().gap(2.0).shrink();
    if !agent.description.is_empty() {
        let desc = if compact && agent.description.chars().count() > 64 {
            let cut: String = agent.description.chars().take(64).collect();
            format!("{}…", cut.trim_end())
        } else {
            agent.description.clone()
        };
        col_ = col_.child(
            label(&desc, if compact { 12.0 } else { 13.0 }, 400.0, t.dim(0.62))
                .font(
                    font(if compact { 12.0 } else { 13.0 }, 400.0).lh(if compact {
                        16.0
                    } else {
                        19.5
                    }),
                )
                .wrap(),
        );
    }
    if let Some(looks) = &agent.looks_like {
        col_ = col_.child(
            label(
                &format!("Not {looks}: only its name is similar. Check who publishes it."),
                12.0,
                400.0,
                hue(0x00B4_5309),
            )
            .wrap(),
        );
    }
    if !agent.installable && !agent.unavailable_reason.is_empty() {
        col_ = col_.child(label(&agent.unavailable_reason, 12.0, 400.0, t.dim(0.45)).wrap());
    }
    col_
}

/// "More agents" (v1 Registry): six popular in a
/// 3-column card grid, search + Show all switch to the
/// full list. Catalog is the daemon's `acp.registry.list`;
/// an older daemon gets v1's update row, a failure its
/// named line with Try again.
fn registry_section(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    // v1 AcpAgents: nothing until daemon.info lands;
    // without the ACP feature, the update row under
    // "More agents" (the 8e4c057 ref shape).
    match st.acp_supported {
        None => return Vec::new(),
        Some(false) => {
            return vec![section(
                "More agents",
                vec![setting_row(
                    "Update Koko on this machine to add more agents",
                    "It runs an older Koko that can't install or run them.",
                    el().size(0.0, 0.0),
                    t,
                )],
                t,
            )];
        }
        Some(true) => {}
    }
    let Some(agents) = &st.registry else {
        if let Some(error) = &st.registry_error {
            let unsupported = error.to_lowercase().contains("method")
                || error.to_lowercase().contains("not found")
                || error.to_lowercase().contains("unknown");
            if unsupported {
                return vec![section(
                    "More agents",
                    vec![setting_row(
                        "Update Koko on this machine to add more agents",
                        "It runs an older Koko that can't install or run them.",
                        el().size(0.0, 0.0),
                        t,
                    )],
                    t,
                )];
            }
            return vec![section(
                "More agents",
                vec![setting_row(
                    "Couldn't load the agents you can add",
                    error,
                    button("acp-registry-retry", "Try again", t, |s: &mut State| {
                        s.settings.registry_error = None;
                        s.settings.registry_requested = true;
                        s.settings.queue_call(Call::Registry);
                    }),
                    t,
                )],
                t,
            )];
        }
        return vec![section(
            "More agents",
            vec![setting_row("Loading agents…", "", el().size(0.0, 0.0), t)],
            t,
        )];
    };
    let query = st.registry_query.text.clone();
    let searching = !query.trim().is_empty();
    let ordered: Vec<RegistryAgent> = registry_order(agents, &query)
        .into_iter()
        .filter(|a| searching || !st.added_agents.contains(&a.id))
        .collect();
    let heading = if searching {
        format!("Results ({})", ordered.len())
    } else {
        "More agents".to_owned()
    };
    let confirm = st.install_confirm.as_ref().and_then(|id| {
        agents.iter().find(|a| &a.id == id).map(|agent| {
            let id = agent.id.clone();
            section(
                "Install agent",
                vec![setting_row(
                    &agent.name,
                    "Installs on this computer. Updates only when you choose.",
                    row()
                        .items_center()
                        .gap(8.0)
                        .child(ghost_btn(
                            "acp-install-cancel",
                            "Cancel",
                            t.dim(0.8),
                            t,
                            |s: &mut State| {
                                s.settings.install_confirm = None;
                            },
                        ))
                        .child(primary_btn(
                            "acp-install-go",
                            "Install",
                            t,
                            move |s: &mut State| {
                                s.settings.installing = Some(id.clone());
                                s.settings.queue_call(Call::Install(id.clone()));
                            },
                        )),
                    t,
                )],
                t,
            )
        })
    });
    if st.registry_all || searching {
        let mut rows = Vec::new();
        if ordered.is_empty() {
            rows.push(setting_row(
                &if searching {
                    format!("No agents match “{}”.", query.trim())
                } else {
                    "No agents run on this computer yet".to_owned()
                },
                "",
                el().size(0.0, 0.0),
                t,
            ));
        }
        for agent in &ordered {
            let mut text_col = col()
                .grow(1.0)
                .shrink()
                .gap(1.0)
                .child(label(&agent.name, 14.0, 500.0, t.text).truncate());
            if !agent.publisher.is_empty() {
                text_col = text_col.child(label(&agent.publisher, 12.0, 400.0, t.dim(0.45)));
            }
            text_col = text_col.child(registry_lines(agent, 13.0, t));
            rows.push(
                row()
                    .items_center()
                    .gap(12.0)
                    .px(18.0)
                    .py(12.0)
                    .child(agent_tile(&agent.name, &agent.id, 36.0, t))
                    .child(text_col)
                    .child(install_action(agent, s, t)),
            );
        }
        if st.registry_all && !searching {
            rows.push(row().px(8.0).py(6.0).child(ghost_btn(
                "acp-registry-fewer",
                "Show popular agents",
                t.dim(0.8),
                t,
                |s: &mut State| s.settings.registry_all = false,
            )));
        }
        let mut out = vec![section_trailing(
            &heading,
            (!ordered.is_empty() || searching).then(|| registry_search(s, t)),
            rows,
            t,
        )];
        if let Some(confirm) = confirm {
            out.push(confirm);
        }
        return out;
    }
    // Popular grid: heading + search, 3-col cards, footer.
    let mut out = Vec::new();
    let mut heading_row = row()
        .h(36.0)
        .pb(12.0)
        .items_center()
        .child(label(&heading, 14.0, 600.0, t.text).pl(2.0).grow(1.0));
    if !ordered.is_empty() {
        heading_row = heading_row.child(registry_search(s, t));
    }
    out.push(heading_row);
    let shown = &ordered[..ordered.len().min(6)];
    if shown.is_empty() {
        out.push(
            col()
                .radius(13.0)
                .fill(card_fill(t))
                .border(1.0, t.wash(0.09))
                .padding(18.0)
                .mb(30.0)
                .child(label(
                    "No agents run on this computer yet",
                    14.0,
                    400.0,
                    t.dim(0.62),
                )),
        );
    }
    for chunk in shown.chunks(3) {
        let mut row_el = row().gap(10.0).pb(10.0);
        for agent in chunk {
            let mut card = col()
                .grow(1.0)
                .shrink()
                .radius(13.0)
                .fill(card_fill(t))
                .border(1.0, t.wash(0.09))
                .padding(13.0)
                .child(
                    row()
                        .items_center()
                        .child(agent_tile(&agent.name, &agent.id, 44.0, t))
                        .child(el().grow(1.0))
                        .child(install_action(agent, s, t)),
                )
                .child(
                    label(&agent.name, 14.0, 600.0, t.text)
                        .pt(10.0)
                        .font(font(14.0, 600.0).lh(20.0))
                        .truncate(),
                );
            if !agent.publisher.is_empty() {
                card = card.child(label(&agent.publisher, 12.0, 400.0, t.dim(0.45)).truncate());
            }
            card = card.child(
                col()
                    .pt(5.0)
                    .min_h(37.0)
                    .child(registry_lines(agent, 12.0, t)),
            );
            row_el = row_el.child(card);
        }
        for _ in chunk.len()..3 {
            row_el = row_el.child(el().grow(1.0));
        }
        out.push(row_el);
    }
    let mut footer = row().items_center().pb(30.0);
    if ordered.len() > 6 {
        footer = footer.child(ghost_btn(
            "acp-registry-all",
            &format!("Show all {} agents", ordered.len()),
            t.dim(0.8),
            t,
            |s: &mut State| s.settings.registry_all = true,
        ));
    }
    out.push(footer);
    if let Some(confirm) = confirm {
        out.push(confirm);
    }
    out
}

/// Compaction idle choices (v1 Compaction.tsx
/// IDLE_COMPACTION_OPTIONS): wire, label, description.
const COMPACTION_IDLE: [(&str, &str, &str); 3] = [
    (
        "when_you_return",
        "When you return",
        "When you come back to a long thread after its cache expired, the agent offers to compact it first.",
    ),
    (
        "before_cache_expires",
        "Before the cache expires",
        "Threads over 200K tokens are compacted about 2 minutes before their prompt cache expires, while the history is still cached.",
    ),
    (
        "never",
        "Never",
        "Long idle threads are left as they are; the next message pays to re-read them.",
    ),
];
/// Auto-compact threshold choices (v1
/// AUTO_COMPACT_CHOICES); `None` paints Default.
const COMPACTION_CHOICES: [Option<u64>; 9] = [
    None,
    Some(100_000),
    Some(150_000),
    Some(200_000),
    Some(300_000),
    Some(400_000),
    Some(500_000),
    Some(750_000),
    Some(1_000_000),
];
/// Background-start choices (v1
/// BACKGROUND_START_CHOICES), percent.
const COMPACTION_STARTS: [u64; 8] = [50, 60, 70, 75, 80, 85, 90, 95];

/// Whether the compaction start row paints (any
/// background agent on).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StartBlock {
    Shown,
    Hidden,
}

/// Popover trigger centres for the Compaction
/// selects, as offsets up from the zero-height anchor
/// after the section: (idle, threshold row `i`,
/// start). Row pitches: idle 101.8 (124.2 while the
/// three-line cache-expiry description paints),
/// column header 36.8, agent rows 46, footer 62
/// (+65 with details open), start row 101.8, 1px
/// dividers, section pad 30. Frame-tested.
pub(crate) fn compaction_select_centers(
    idle_idx: usize,
    agents: usize,
    details_block: f32,
    start_block_on: StartBlock,
) -> (f32, impl Fn(usize) -> f32, f32) {
    #[expect(clippy::cast_precision_loss, reason = "agent count is small")]
    let agents_f = agents as f32;
    let idle_row = if idle_idx == 1 { 124.2 } else { 101.8 };
    let start_block = if start_block_on == StartBlock::Shown && agents > 0 {
        1.0 + 101.8
    } else {
        0.0
    };
    let footer_block = if agents > 0 {
        1.0 + 62.0 + details_block
    } else {
        0.0
    };
    let start = -(30.0 + 50.9);
    let threshold = move |i: usize| {
        #[expect(clippy::cast_precision_loss, reason = "agent count is small")]
        let below = (agents - 1 - i.min(agents - 1)) as f32;
        -(30.0 + start_block + footer_block + below * 47.0 + 23.0)
    };
    let agent_block = if agents > 0 {
        agents_f * 46.0 + (agents_f - 1.0)
    } else {
        0.0
    };
    let header_block = if agents > 0 { 1.0 + 36.8 } else { 0.0 };
    let idle = -(30.0 + start_block + footer_block + agent_block + header_block + idle_row / 2.0);
    (idle, threshold, start)
}

/// Compaction (v1 CompactionSection): idle choice, then
/// one aligned row per available agent — auto-compact
/// threshold select + background switch — token-cost
/// footer with the "How it works" disclosure.
fn compaction_section(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    const AUTO: [&str; 4] = ["claude-code", "codex", "opencode", "omp"];
    const BACKGROUND: [&str; 5] = ["claude-code", "codex", "opencode", "pi", "omp"];
    let idle_idx = COMPACTION_IDLE
        .iter()
        .position(|(v, _, _)| *v == st.compaction_idle)
        .unwrap_or(0);
    let agents: Vec<&crate::daemon::ProviderRow> = s
        .catalog
        .iter()
        .filter(|p| {
            p.available
                && (AUTO.contains(&p.kind.as_str()) || BACKGROUND.contains(&p.kind.as_str()))
        })
        .collect();
    // v1 Compaction.tsx: idle is a plain Select,
    // threshold/start are compact; all three open
    // popovers (r58) instead of cycling on press.
    let (idle_center, threshold_center, start_center) = compaction_select_centers(
        idle_idx,
        agents.len(),
        if st.compaction_details { 65.0 } else { 0.0 },
        if st.compaction_background.is_empty() {
            StartBlock::Hidden
        } else {
            StartBlock::Shown
        },
    );
    let mut rows = vec![setting_row(
        "Compact idle threads",
        COMPACTION_IDLE[idle_idx].2,
        select(
            "settings-idle-compaction",
            COMPACTION_IDLE[idle_idx].1,
            t,
            move |s: &mut State| {
                let options = COMPACTION_IDLE
                    .iter()
                    .map(|(v, l, _)| ((*v).to_owned(), (*l).to_owned()))
                    .collect();
                s.settings.toggle_dynamic_select_menu_sized(
                    SelectMenu::CompactionIdle,
                    options,
                    idle_idx,
                    String::new(),
                    idle_center,
                    190.0,
                    0.0,
                    "settings-idle-compaction",
                );
            },
        )
        .w(190.0),
        t,
    )];
    if !agents.is_empty() {
        rows.push(
            row()
                .items_center()
                .px(18.0)
                .py(10.0)
                .child(label("Agent", 12.0, 500.0, t.dim(0.62)).grow(1.0))
                .child(el().w(140.0).center().child(label(
                    "Auto-compact at",
                    12.0,
                    500.0,
                    t.dim(0.62),
                )))
                .child(el().w(116.0).center().child(label(
                    "Background (Labs)",
                    12.0,
                    500.0,
                    t.dim(0.62),
                ))),
        );
    }
    for (row_idx, provider) in agents.iter().enumerate() {
        let kind = provider.kind.clone();
        let tokens = st
            .compaction_tokens
            .iter()
            .find(|(k, _)| k == &kind)
            .map(|(_, n)| *n);
        let limit = if AUTO.contains(&kind.as_str()) {
            let label_text = tokens.map_or_else(
                || "Default".to_owned(),
                |n| {
                    if n >= 1_000_000 {
                        "1M".to_owned()
                    } else {
                        format!("{}K", n / 1000)
                    }
                },
            );
            let kind2 = kind.clone();
            let selected = COMPACTION_CHOICES
                .iter()
                .position(|c| *c == tokens)
                .unwrap_or(0);
            let center = threshold_center(row_idx);
            let trigger = format!("settings-auto-compact-{kind}");
            let trigger2 = trigger.clone();
            select(&trigger2, &label_text, t, move |s: &mut State| {
                let options = COMPACTION_CHOICES
                    .iter()
                    .map(|choice| {
                        (
                            choice.map_or_else(String::new, |n| n.to_string()),
                            choice.map_or_else(
                                || "Default".to_owned(),
                                |n| {
                                    if n >= 1_000_000 {
                                        "1M".to_owned()
                                    } else {
                                        format!("{}K", n / 1000)
                                    }
                                },
                            ),
                        )
                    })
                    .collect();
                s.settings.toggle_dynamic_select_menu_sized(
                    SelectMenu::CompactionThreshold,
                    options,
                    selected,
                    kind2.clone(),
                    center,
                    // Compact trigger centred in the
                    // 140 column, left of the 116
                    // background column: right inset
                    // 18 + 116 + 22 - 19.
                    96.0,
                    137.0,
                    &trigger,
                );
            })
            .w(96.0)
        } else {
            label("Agent default", 13.0, 400.0, t.dim(0.45))
        };
        let background = if BACKGROUND.contains(&kind.as_str()) {
            let on = st.compaction_background.contains(&kind);
            let kind2 = kind.clone();
            switch(
                &format!("settings-background-compaction-{kind}"),
                on.into(),
                t,
                move |s: &mut State| {
                    if s.settings.compaction_background.contains(&kind2) {
                        s.settings.compaction_background.retain(|k| k != &kind2);
                    } else {
                        s.settings.compaction_background.push(kind2.clone());
                    }
                    let value = s.settings.compaction_background.join(",");
                    s.settings.patch("compaction.background", &value);
                },
            )
        } else {
            el().size(0.0, 0.0)
        };
        rows.push(
            row()
                .items_center()
                .h(46.0)
                .px(18.0)
                .child(
                    row()
                        .items_center()
                        .gap(8.0)
                        .grow(1.0)
                        .shrink()
                        .child(agent_tile(&provider.display_name, &kind, 16.0, t))
                        .child(label(&provider.display_name, 14.0, 500.0, t.text).truncate()),
                )
                .child(el().w(140.0).center().child(limit))
                .child(el().w(116.0).center().child(background)),
        );
    }
    if !agents.is_empty() {
        let mut footer = col().gap(8.0).px(18.0).py(12.0).child(
            row()
                .items_center()
                .gap(12.0)
                .child(
                    label(
                        "Background compaction uses extra tokens to summarize while you work. Changes apply when the agent next starts.",
                        13.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .font(font(13.0, 400.0).lh(19.0))
                    .wrap()
                    .grow(1.0)
                    .shrink(),
                )
                .child(ghost_btn(
                    "settings-compaction-details",
                    if st.compaction_details {
                        "Hide details"
                    } else {
                        "How it works"
                    },
                    t.dim(0.8),
                    t,
                    |s: &mut State| {
                        s.settings.compaction_details = !s.settings.compaction_details;
                    },
                )),
        );
        if st.compaction_details {
            footer = footer.child(
                label(
                    "Default uses the agent’s own token limit. Koko discards a prepared copy if the thread changes. Codex and OpenCode 2.3.1 or later write their own summaries. Custom Codex providers and proxies need remote compaction v2.",
                    13.0,
                    400.0,
                    t.dim(0.62),
                )
                .font(font(13.0, 400.0).lh(19.0))
                .wrap(),
            );
        }
        rows.push(footer);
        if !st.compaction_background.is_empty() {
            let selected = COMPACTION_STARTS
                .iter()
                .position(|n| *n == st.compaction_start)
                .unwrap_or(3);
            rows.push(setting_row(
                "Start preparing at",
                "Start the background summary at this percentage of the auto-compact limit.",
                select(
                    "settings-background-compaction-start",
                    &format!("{}%", st.compaction_start),
                    t,
                    move |s: &mut State| {
                        let options = COMPACTION_STARTS
                            .iter()
                            .map(|n| (n.to_string(), format!("{n}%")))
                            .collect();
                        s.settings.toggle_dynamic_select_menu_sized(
                            SelectMenu::CompactionStart,
                            options,
                            selected,
                            String::new(),
                            start_center,
                            96.0,
                            0.0,
                            "settings-background-compaction-start",
                        );
                    },
                )
                .w(96.0),
                t,
            ));
        }
    }
    section("Compaction", rows, t)
}

/// Muse Code (v1 Muse.tsx at 7d6028d): shown only
/// while the catalog reports Muse available; the row is
/// v1 `ApiKeyRow` for `META_API_KEY` — secure field +
/// Save key while none is saved, Remove key while one
/// is, copy verbatim. Save trims, clears the draft, and
/// writes `providers.muse.env.META_API_KEY` through the
/// held document (daemon secret store); Enter saves too.
fn muse_section(s: &State, t: Tokens) -> Option<El> {
    let st = &s.settings;
    if !s.catalog.iter().any(|p| p.kind == "muse" && p.available) {
        return None;
    }
    let has_key = provider_has_api_key(st.doc.as_ref(), "muse", "META_API_KEY");
    let control = if has_key {
        button("muse-key-remove", "Remove key", t, |s: &mut State| {
            s.settings
                .set_provider_api_key("muse", "META_API_KEY", None);
        })
    } else {
        let can_save = !st.muse_key.text.trim().is_empty();
        let save = row()
            .key("muse-key-save")
            .role("button")
            .label("Save key")
            .h(28.0)
            .items_center()
            .px(12.0)
            .radius(8.0)
            .fill(if can_save { t.text } else { t.wash(0.12) })
            .hover(t.dim(0.85))
            .on_press(|s: &mut State| {
                let key = s.settings.muse_key.text.clone();
                if s.settings
                    .set_provider_api_key("muse", "META_API_KEY", Some(&key))
                {
                    s.settings.muse_key = TextEdit::default();
                }
            })
            .child(label(
                "Save key",
                13.0,
                500.0,
                if can_save { t.content } else { t.dim(0.45) },
            ));
        row()
            .items_center()
            .gap(8.0)
            .child(
                row()
                    .w(200.0)
                    .h(32.0)
                    .items_center()
                    .px(10.0)
                    .radius(8.0)
                    .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
                    .border(1.0, t.wash(0.09))
                    .child(
                        text_input(&st.muse_key, font(13.0, 400.0))
                            .secure()
                            .single_line()
                            .key("muse-key")
                            .label("Meta API key")
                            .color(t.text)
                            .on_edit(|s: &mut State| &mut s.settings.muse_key)
                            .on_submit(|s: &mut State, _: &mut rune::Tx| {
                                let key = s.settings.muse_key.text.clone();
                                if s.settings.set_provider_api_key(
                                    "muse",
                                    "META_API_KEY",
                                    Some(&key),
                                ) {
                                    s.settings.muse_key = TextEdit::default();
                                }
                            })
                            .grow(1.0)
                            .shrink(),
                    ),
            )
            .child(save)
    };
    Some(section(
        "Muse Code",
        vec![setting_row(
            "Use a Meta API key",
            if has_key {
                "A key is saved on this machine. Muse Code uses it instead of your Meta sign-in, and Meta bills the key."
            } else {
                "Bills the key instead of your Meta plan. It stays on this machine."
            },
            control,
            t,
        )],
        t,
    ))
}

/// One OMP profile field (v1 `ProfileField`): source
/// select popover (inherit / OMP default / Named
/// profile) over a name field shown while naming or
/// while a name is stored. Enter saves, blur saves a
/// changed name; blank never saves. `project` is the
/// override path, `None` the default profile;
/// `center` is the pane-computed popover anchor.
fn omp_profile_field(
    s: &State,
    project: Option<&str>,
    inherit: &str,
    center: f32,
    t: Tokens,
) -> El {
    let st = &s.settings;
    let value = omp_profile(st.doc.as_ref(), project);
    let naming = if project.is_some() {
        st.omp_project_naming
    } else {
        st.omp_naming
    };
    let mode = omp_mode(value.as_deref(), naming.into());
    let label_text = [inherit, "OMP default", "Named profile"][mode];
    let key = if project.is_some() {
        "settings-omp-project-profile"
    } else {
        "settings-omp-profile"
    };
    let menu = if project.is_some() {
        SelectMenu::OmpProjectProfile
    } else {
        SelectMenu::OmpProfile
    };
    let target = project.unwrap_or_default().to_owned();
    let inherit = inherit.to_owned();
    let mut field = col().gap(6.0).child(
        select(key, label_text, t, move |s: &mut State| {
            let options = vec![
                ("inherit".to_owned(), inherit.clone()),
                ("default".to_owned(), "OMP default".to_owned()),
                ("named".to_owned(), "Named profile".to_owned()),
            ];
            s.settings.toggle_dynamic_select_menu_sized(
                menu,
                options,
                mode,
                target.clone(),
                center,
                190.0,
                0.0,
                key,
            );
        })
        .w(190.0),
    );
    if mode == 2 {
        let stored = value.unwrap_or_default();
        let edit_project = project.map(str::to_owned);
        let submit_project = project.map(str::to_owned);
        let blur_project = project.map(str::to_owned);
        let draft = if project.is_some() {
            &st.omp_project_name
        } else {
            &st.omp_name
        };
        // Paint the stored name until the draft seeds
        // from it (first edit), like v1's remount key.
        let seeded = if project.is_some() {
            st.omp_project_name_for == stored
        } else {
            st.omp_name_for == stored
        };
        let shown = if seeded {
            draft.clone()
        } else {
            TextEdit::new(&stored)
        };
        field = field.child(
            row()
                .w(190.0)
                .h(32.0)
                .items_center()
                .px(10.0)
                .radius(8.0)
                .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
                .border(1.0, t.wash(0.09))
                .child(
                    text_input(&shown, font(13.0, 400.0))
                        .single_line()
                        .key(if project.is_some() {
                            "omp-project-profile-name"
                        } else {
                            "omp-profile-name"
                        })
                        .label("Profile name")
                        .placeholder("Profile name".to_owned(), t.dim(0.5))
                        .color(t.text)
                        .on_edit(move |s: &mut State| {
                            // Seed from the stored value on
                            // first edit (v1 remount key).
                            let stored =
                                omp_profile(s.settings.doc.as_ref(), edit_project.as_deref())
                                    .unwrap_or_default();
                            if edit_project.is_some() {
                                if s.settings.omp_project_name_for != stored {
                                    s.settings.omp_project_name = TextEdit::new(&stored);
                                    s.settings.omp_project_name_for = stored;
                                }
                                &mut s.settings.omp_project_name
                            } else {
                                if s.settings.omp_name_for != stored {
                                    s.settings.omp_name = TextEdit::new(&stored);
                                    s.settings.omp_name_for = stored;
                                }
                                &mut s.settings.omp_name
                            }
                        })
                        .on_submit(move |s: &mut State, _: &mut rune::Tx| {
                            s.settings.save_omp_name(submit_project.as_deref(), On::No);
                        })
                        .on_focus_change(move |s: &mut State, focused, _: &mut rune::Tx| {
                            if !focused {
                                s.settings.save_omp_name(blur_project.as_deref(), On::Yes);
                            }
                        })
                        .grow(1.0)
                        .shrink(),
                ),
        );
    }
    field
}

/// Popover trigger centres for the OMP pane, as
/// offsets up from the zero-height anchor after the
/// section: (default profile, project, project
/// profile). Row pitches: setting row 79.4 (98 with
/// the name field: 28 select + 6 gap + 32 field over
/// the 47.4 text block, 32 pads), disclosure 56,
/// project row 96 (134 named: 28 picker + 8 gap +
/// profile field), 1px dividers, section pad 30.
/// Frame-tested alignment.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1 OmpProfiles row-presence flags"
)]
pub(crate) fn omp_select_centers(
    has_projects: bool,
    overrides_open: bool,
    default_named: bool,
    project_named: bool,
) -> (f32, f32, f32) {
    let default_row = if default_named { 98.0 } else { 79.4 };
    // Trigger centre from its row top: centred while
    // unnamed, 17 pad + half the 28 trigger once the
    // name field stretches the control column.
    let default_at = if default_named { 31.0 } else { 39.7 };
    let project_row = if project_named { 134.0 } else { 96.0 };
    let below_default = if has_projects {
        1.0 + 56.0
            + if overrides_open {
                1.0 + project_row
            } else {
                0.0
            }
    } else {
        0.0
    };
    let default_center = -(30.0 + 1.0 + below_default + (default_row - default_at));
    // Project picker trigger sits 31 below its row
    // top; the profile trigger 36 further (28 + 8).
    let project_center = -(30.0 + 1.0 + (project_row - 31.0));
    let profile_center = -(30.0 + 1.0 + (project_row - 67.0));
    (default_center, project_center, profile_center)
}

/// Models page OMP section (v1 `OmpProfiles`,
/// primary.tsx): default profile row, plus the
/// Project overrides disclosure when projects exist.
/// Overrides key by project path, so pathless seed rows
/// offer none. Copy verbatim.
fn omp_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    let projects: Vec<(String, String)> = s
        .projects
        .iter()
        .filter(|p| !p.path.is_empty())
        .map(|p| (p.path.clone(), p.name.clone()))
        .collect();
    let at = projects
        .iter()
        .position(|(path, _)| *path == st.omp_project)
        .unwrap_or(0);
    let default_named = omp_mode(
        omp_profile(st.doc.as_ref(), None).as_deref(),
        st.omp_naming.into(),
    ) == 2;
    let project_named = projects.get(at).is_some_and(|(path, _)| {
        omp_mode(
            omp_profile(st.doc.as_ref(), Some(path)).as_deref(),
            st.omp_project_naming.into(),
        ) == 2
    });
    let (default_center, project_center, profile_center) = omp_select_centers(
        !projects.is_empty(),
        st.omp_overrides_open,
        default_named,
        project_named,
    );
    let mut rows = vec![setting_row(
        "Default profile",
        "New chats use this profile. Existing chats keep theirs.",
        omp_profile_field(s, None, "Use environment", default_center, t),
        t,
    )];
    if !projects.is_empty() {
        let open = st.omp_overrides_open;
        rows.push(
            row()
                .key("omp-project-overrides")
                .role("button")
                .label("Project overrides")
                .a11y_selected(open)
                .items_center()
                .padding(18.0)
                .hover(t.wash(0.04))
                .on_press(|s: &mut State| {
                    s.settings.omp_overrides_open = !s.settings.omp_overrides_open;
                    s.settings.select_menu = None;
                })
                .child(label("Project overrides", 14.0, 400.0, t.text).grow(1.0))
                .child(icon(if open { &CHEV_D } else { &CHEV_R }, 14.0).color(t.dim(0.62))),
        );
        if open {
            let (path, name) = projects[at].clone();
            let options = projects;
            let control = col()
                .gap(8.0)
                .child(
                    select("settings-omp-project", &name, t, move |s: &mut State| {
                        s.settings.toggle_dynamic_select_menu_sized(
                            SelectMenu::OmpProject,
                            options.clone(),
                            at,
                            String::new(),
                            project_center,
                            190.0,
                            0.0,
                            "settings-omp-project",
                        );
                    })
                    .w(190.0),
                )
                .child(omp_profile_field(
                    s,
                    Some(&path),
                    "Use default above",
                    profile_center,
                    t,
                ));
            rows.push(setting_row(
                "Project",
                "Also applies to this project\u{2019}s worktrees.",
                control,
                t,
            ));
        }
    }
    let mut sections = vec![section("OMP profiles", rows, t)];
    // Select popover floats over the pane (zero-height
    // anchor after the section), like Projects.
    if let Some((at, menu)) = select_menu_view(st, t) {
        sections.insert(at.min(sections.len()), menu);
    }
    sections
}

fn agents_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    match st.agent_page {
        // Models: OMP profiles (image/audio support owed).
        1 => omp_pane(s, t),
        // Behavior: delegation + compaction + questions.
        2 => {
            let mut sections = vec![
                section(
                    "Delegation",
                    vec![setting_row(
                        "Active agents per thread",
                        "At this limit, the thread waits for an agent to finish before delegating again.",
                        select(
                            "settings-max-agents",
                            &format!("{} agents", st.max_active_children),
                            t,
                            move |s: &mut State| {
                                // v1 NumberField min 1 max
                                // 16; the popover lists the
                                // range instead of cycling
                                // 1..16 one press at a time.
                                // Anchor after Delegation
                                // (index 1): centre is half
                                // the two-line-desc row plus
                                // the 30 section pad above
                                // the anchor, as compaction
                                // start computes it.
                                let options = (1..=16_u32)
                                    .map(|n| (n.to_string(), format!("{n} agents")))
                                    .collect();
                                let selected = s.settings.max_active_children.clamp(1, 16) - 1;
                                s.settings.toggle_dynamic_select_menu_sized(
                                    SelectMenu::MaxAgents,
                                    options,
                                    selected,
                                    String::new(),
                                    -(30.0 + 50.9),
                                    96.0,
                                    0.0,
                                    "settings-max-agents",
                                );
                            },
                        )
                        .w(96.0),
                        t,
                    )],
                    t,
                ),
                compaction_section(s, t),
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
            ];
            if let Some((at, menu)) = select_menu_view(st, t) {
                sections.insert(at.min(sections.len()), menu);
            }
            sections
        }
        // Coordinator defaults are not ported yet; say so
        // rather than painting controls that do nothing.
        3 => vec![section(
            "Coordinator",
            vec![setting_row(
                "Coordinator defaults",
                "Not ported yet. Coordinator settings still live in Koko v1.",
                el().size(0.0, 0.0),
                t,
            )],
            t,
        )],
        // Updates: the pre-redesign section, now its page.
        4 => vec![section(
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
                setting_row(
                    "",
                    "Uses each CLI's updater or its existing Homebrew package. Custom binaries and version-managed installations stay under your control.",
                    el().size(0.0, 0.0),
                    t,
                ),
                extra_row(
                    9,
                    "Update the daemon automatically",
                    "Check the release feed daily on this machine. Install and restart when nothing is running.",
                    st,
                    t,
                ),
                setting_row(
                    "kokod",
                    "Bundled with the app and updated with it.",
                    label(
                        if st.daemon_version.is_empty() {
                            "…"
                        } else {
                            &st.daemon_version
                        },
                        13.0,
                        400.0,
                        t.dim(0.62),
                    ),
                    t,
                ),
            ],
            t,
        )],
        // Agents (opens here): installed first, then the
        // registry grid.
        _ => {
            let mut out = vec![installed_section(s, t)];
            out.extend(registry_section(s, t));
            if let Some(muse) = muse_section(s, t) {
                out.push(muse);
            }
            out
        }
    }
}

/// Paired devices (v1 PairedDevices): pair card with the
/// page's one primary action, reach strip, your-devices
/// list with revoke, revoked disclosure, and the
/// empty/loading/offline states.
fn devices_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    let connected = matches!(s.conn, crate::daemon::Conn::Connected);
    // Reach strip: this machine first, then the rest.
    let mut machines: Vec<&crate::rest::Machine> =
        s.rest.machines.iter().filter(|m| m.local).collect();
    machines.extend(s.rest.machines.iter().filter(|m| !m.local));
    let names: Vec<String> = if machines.is_empty() {
        vec!["This computer".to_owned()]
    } else {
        machines.iter().map(|m| m.name.clone()).collect()
    };
    let mut dots = row().items_center().gap(3.0).px(2.0);
    for i in 0u8..5 {
        dots = dots.child(
            el().size(2.0, 2.0)
                .radius(1.0)
                .fill(t.wash(0.18 + f32::from(i) * 0.07)),
        );
    }
    let mut badges = row().items_center().gap(3.0);
    for machine in machines.iter().take(4) {
        badges = badges.child(agent_tile(&machine.name, "", 18.0, t));
    }
    let mut strip = row()
        .items_center()
        .gap(16.0)
        .px(22.0)
        .py(13.0)
        .fill(t.wash(if t.dark { 0.018 } else { 0.012 }))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .grow(1.0)
                .shrink()
                .child(icon(&PHONE, 15.0).color(t.dim(0.62)))
                .child(dots)
                .child(badges)
                .child(
                    label(
                        &format!("Reaches {}", reach_text(&names)),
                        13.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .truncate()
                    .shrink(),
                ),
        );
    if let Some(anywhere) = st.exposure_tailscale {
        strip = strip.child(
            row()
                .items_center()
                .gap(7.0)
                .child(el().size(7.0, 7.0).radius(4.0).fill(if anywhere {
                    hue(0x0022_C55E)
                } else {
                    hue(0x00D9_7706)
                }))
                .child(label(
                    if anywhere {
                        "From anywhere, over Tailscale"
                    } else {
                        "Only on this network"
                    },
                    13.0,
                    400.0,
                    t.dim(0.62),
                )),
        );
    }
    let pair_rows = vec![
        row()
            .items_center()
            .gap(24.0)
            .padding(22.0)
            .child(
                col()
                    .gap(6.0)
                    .grow(1.0)
                    .shrink()
                    .child(label("Bring your workspace to your phone", 16.0, 600.0, t.text))
                    .child(
                        label(
                            "Scan a one-time code with the Koko app. You choose what the phone can do, and you can revoke it here at any time.",
                            14.0,
                            400.0,
                            t.dim(0.62),
                        )
                        .font(font(14.0, 400.0).lh(21.7))
                        .wrap()
                        .w(460.0)
                        .shrink(),
                    ),
            )
            .child(
                row()
                    .key("paired-devices-open")
                    .role("button")
                    .label("Pair a device")
                    .h(32.0)
                    .items_center()
                    .gap(6.0)
                    .px(14.0)
                    .radius(8.0)
                    .fill(if connected { t.text } else { t.wash(0.12) })
                    .hover(t.dim(0.85))
                    .on_press(|s: &mut State| {
                        if matches!(s.conn, crate::daemon::Conn::Connected) {
                            s.settings.open_pair();
                        }
                    })
                    .child(icon(&PLUS, 13.0).color(t.content))
                    .child(label("Pair a device", 13.5, 500.0, t.content)),
            ),
        el().h(1.0).fill(t.wash(0.09)),
        strip,
    ];
    let pair_card = section("Pair a device", pair_rows, t);
    // Your devices.
    if !connected && st.devices.is_none() {
        return vec![
            pair_card,
            section(
                "Your devices",
                vec![setting_row(
                    "Not connected",
                    "Connect to this machine to see and manage the devices paired with it.",
                    el().size(0.0, 0.0),
                    t,
                )],
                t,
            ),
        ];
    }
    let devices = st.devices.as_deref().unwrap_or(&[]);
    let active: Vec<&DeviceRow> = devices.iter().filter(|d| !d.revoked).collect();
    let revoked: Vec<&DeviceRow> = devices.iter().filter(|d| d.revoked).collect();
    let mut rows = Vec::new();
    if active.is_empty() {
        rows.push(
            row()
                .items_center()
                .gap(12.0)
                .px(18.0)
                .py(14.0)
                .child(
                    el().size(32.0, 32.0)
                        .radius(9.0)
                        .center()
                        .fill(t.wash(if t.dark { 0.06 } else { 0.05 }))
                        .child(icon(&PHONE, 16.0).color(t.dim(0.62))),
                )
                .child(
                    col()
                        .gap(1.0)
                        .child(label(
                            if st.devices.is_some() {
                                "No devices yet"
                            } else {
                                "Loading…"
                            },
                            14.0,
                            500.0,
                            t.text,
                        ))
                        .child(if st.devices.is_some() {
                            label("Devices you pair show up here.", 13.0, 400.0, t.dim(0.62))
                        } else {
                            el().size(0.0, 0.0)
                        }),
                ),
        );
    }
    for device in &active {
        let id = device.id.clone();
        rows.push(
            row()
                .items_center()
                .gap(12.0)
                .px(18.0)
                .py(14.0)
                .child(
                    el().size(32.0, 32.0)
                        .radius(9.0)
                        .center()
                        .fill(t.wash(if t.dark { 0.06 } else { 0.05 }))
                        .child(icon(&PHONE, 16.0).color(t.dim(0.62))),
                )
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(1.0)
                        .child(label(&device.label, 14.0, 500.0, t.text).truncate())
                        .child(label(&device.caption, 13.0, 400.0, t.dim(0.62)).truncate()),
                )
                .child(ghost_btn(
                    &format!("revoke-{}", device.id),
                    "Revoke",
                    t.red,
                    t,
                    move |s: &mut State| {
                        s.settings.queue_call(Call::Revoke(id.clone()));
                    },
                )),
        );
    }
    if !revoked.is_empty() {
        let mut block = col().gap(6.0).px(18.0).py(14.0).child(
            row()
                .key("paired-devices-revoked")
                .role("button")
                .label(format!("{} revoked", revoked.len()))
                .items_center()
                .gap(6.0)
                .on_press(|s: &mut State| {
                    s.settings.show_revoked = !s.settings.show_revoked;
                })
                .child(
                    icon(if st.show_revoked { &CHEV_D } else { &CHEV_R }, 12.0).color(t.dim(0.62)),
                )
                .child(label(
                    &format!("{} revoked", revoked.len()),
                    13.0,
                    500.0,
                    t.dim(0.62),
                )),
        );
        if st.show_revoked {
            let mut list = col().gap(2.0).pl(16.0);
            for device in &revoked {
                let role = match device.role.as_str() {
                    "viewer" => "Viewer",
                    "agent" => "Agent",
                    "operator" => "Operator",
                    "admin" => "Admin",
                    other => other,
                };
                list = list.child(label(
                    &if role.is_empty() {
                        device.label.clone()
                    } else {
                        format!("{} · {role}", device.label)
                    },
                    13.0,
                    400.0,
                    t.dim(0.45),
                ));
            }
            block = block.child(list);
        }
        rows.push(block);
    }
    if let Some(error) = &st.devices_error {
        rows.push(
            label(
                &format!("Couldn't list the paired devices. {error}"),
                13.0,
                400.0,
                t.red,
            )
            .px(18.0)
            .py(14.0)
            .wrap(),
        );
    }
    let title = if active.is_empty() {
        "Your devices".to_owned()
    } else {
        format!("Your devices · {}", active.len())
    };
    let accessory = if active.len() > 1 {
        Some(ghost_btn(
            "revoke-all",
            "Revoke all",
            t.red,
            t,
            |s: &mut State| {
                s.settings.queue_call(Call::RevokeAll);
            },
        ))
    } else {
        None
    };
    vec![pair_card, section_trailing(&title, accessory, rows, t)]
}

/// `providers[kind]` off the held document, when present.
fn provider_doc<'a>(
    doc: Option<&'a serde_json::Value>,
    kind: &str,
) -> Option<&'a serde_json::Value> {
    doc.and_then(|doc| doc.pointer(&format!("/providers/{kind}")))
}

/// One stored OMP profile (v1 `OmpProfiles` reads):
/// `providers.omp.env.OMP_PROFILE` for the default,
/// `providers.omp.project_profiles[path]` for a project
/// override. Absent/blank reads as inherit (`None`).
fn omp_profile(doc: Option<&serde_json::Value>, project: Option<&str>) -> Option<String> {
    let omp = provider_doc(doc, "omp")?;
    let value = match project {
        Some(path) => omp.get("project_profiles")?.get(path)?,
        None => omp.get("env")?.get("OMP_PROFILE")?,
    };
    value
        .as_str()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_owned)
}

/// OMP profile source mode (v1 `ProfileField` select
/// value): 0 inherit, 1 OMP default, 2 named. Naming
/// (field opened, nothing saved yet) or a stored name
/// other than "default" reads named.
fn omp_mode(value: Option<&str>, naming: On) -> usize {
    if naming == On::Yes || value.is_some_and(|v| v != "default") {
        2
    } else if value == Some("default") {
        1
    } else {
        0
    }
}

/// Whether a provider API key is saved (v1 ApiKeyRow
/// `hasKey`: `settings.providers[kind].env[variable]`).
fn provider_has_api_key(doc: Option<&serde_json::Value>, kind: &str, variable: &str) -> bool {
    provider_doc(doc, kind)
        .and_then(|p| p.get("env"))
        .and_then(|env| env.get(variable))
        .is_some_and(|v| v.as_str().is_some_and(|key| !key.is_empty()))
}

/// The terminal login is the provider default when
/// `default_account` is absent, null, or the default
/// instance itself (v1 unified `isDefault` legacy leg).
fn account_is_default(doc: Option<&serde_json::Value>, kind: &str) -> bool {
    match provider_doc(doc, kind).and_then(|p| p.get("default_account")) {
        None | Some(serde_json::Value::Null) => true,
        Some(value) => value.as_str() == Some("default"),
    }
}

/// The account's own idle-compaction mode, when a known
/// one is stored (v1 `idle_compaction[instance]`).
fn account_idle(doc: Option<&serde_json::Value>, kind: &str) -> Option<String> {
    provider_doc(doc, kind)
        .and_then(|p| p.pointer("/idle_compaction/default"))
        .and_then(serde_json::Value::as_str)
        .filter(|mode| matches!(*mode, "when_you_return" | "before_cache_expires" | "never"))
        .map(str::to_owned)
}

/// Project paths stored against this account (v1
/// `project_accounts[path] === instance`).
fn account_project_paths(doc: Option<&serde_json::Value>, kind: &str) -> Vec<String> {
    provider_doc(doc, kind)
        .and_then(|p| p.get("project_accounts"))
        .and_then(serde_json::Value::as_object)
        .map(|stored| {
            stored
                .iter()
                .filter(|(_, instance)| instance.as_str() == Some("default"))
                .map(|(path, _)| path.clone())
                .collect()
        })
        .unwrap_or_default()
}

/// v1 IDLE_COMPACTION_OPTIONS label for a stored mode.
fn account_idle_label(mode: Option<&str>) -> &'static str {
    match mode {
        Some("when_you_return") => "When you return",
        Some("before_cache_expires") => "Before the cache expires",
        Some("never") => "Never",
        _ => "Use default",
    }
}

fn accounts_pane(s: &State, t: Tokens) -> Vec<El> {
    // Master-detail (v1 Accounts.tsx): provider groups left,
    // selected account right. Seed: Codex Plus + Claude Max
    // terminal logins signed in, Cursor/Antigravity not.
    let st = &s.settings;
    let groups: [(&str, &str, &str, bool); 4] = [
        ("Codex", "Terminal login", "Plus", true),
        ("Claude Code", "Terminal login", "Max", true),
        ("Cursor", "Not signed in", "Not signed in", false),
        ("Antigravity", "Not signed in", "Not signed in", false),
    ];
    let sel = st.account_sel.min(3);
    // Provider brand marks (62b5248 ref), not placeholders.
    let kinds = ["codex", "claude-code", "cursor", "antigravity"];
    // Left geometry off the 49fe014 refs: selected row
    // x458-690 (7px pane pad), tile/name x465/502, group
    // pitch 79 (provider ink y156/235/313/393).
    let mut left = col().w(248.0).px(7.0).pt(11.0).pb(7.0);
    for (i, (provider, name, plan, _)) in groups.iter().enumerate() {
        let on = i == sel;
        left = left
            .child(
                row()
                    .items_center()
                    .gap(6.0)
                    .px(7.0)
                    .pt(if i == 0 { 2.0 } else { 13.0 })
                    .pb(2.0)
                    .child(mark_inner(kinds[i], 13.0, t).unwrap_or_else(|| el().size(13.0, 13.0)))
                    .child(
                        label(provider, 13.0, 600.0, t.dim(0.62)).font(font(13.0, 600.0).lh(18.0)),
                    ),
            )
            .child(
                row()
                    .key(format!("account-row-{i}"))
                    .role("button")
                    .label((*name).to_owned())
                    .a11y_selected(on)
                    .items_center()
                    .gap(6.0)
                    .px(7.0)
                    .py(6.0)
                    .radius(8.0)
                    .fill(if on {
                        accent(t).alpha(0.12)
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(t.wash(0.04))
                    .on_press(move |s: &mut State| {
                        s.settings.account_sel = i;
                    })
                    .child(
                        el().size(32.0, 32.0)
                            .radius(8.0)
                            .center()
                            .fill(t.wash(0.06))
                            .child(
                                mark_inner(kinds[i], 18.0, t)
                                    .unwrap_or_else(|| el().size(18.0, 18.0)),
                            ),
                    )
                    .child(
                        col()
                            .gap(1.0)
                            .child(label(name, 14.0, 500.0, t.text))
                            .child(label(plan, 12.5, 400.0, t.dim(0.62))),
                    ),
            );
    }
    let (provider, name, plan, signed_in) = groups[sel];
    // Right geometry off the refs: header tile y162-201
    // x722, inner cards x721-1106, Machines row y247-290,
    // settings card y313-448.
    let mut right = col().grow(1.0).px(22.0).pt(20.0).pb(24.0).gap(24.0);
    right = right.child(
        row()
            .items_center()
            .ml(1.0)
            .gap(12.0)
            .child(
                el().size(40.0, 40.0)
                    .radius(10.0)
                    .center()
                    .fill(t.wash(0.06))
                    .child(
                        mark_inner(kinds[sel], 22.0, t).unwrap_or_else(|| el().size(22.0, 22.0)),
                    ),
            )
            .child(
                col()
                    .gap(1.0)
                    .child(label(name, 17.0, 600.0, t.text))
                    .child(label(plan, 13.0, 400.0, t.dim(0.62))),
            ),
    );
    if signed_in {
        right =
            right
                .child(
                    col()
                        .gap(6.0)
                        .child(label("Machines", 13.0, 600.0, t.dim(0.62)).ml(3.0))
                        .child(
                            row()
                                .items_center()
                                .gap(8.0)
                                .h(44.0)
                                .pl(16.0)
                                .pr(14.0)
                                .radius(10.0)
                                .border(1.0, t.wash(0.09))
                                .child(label("This computer", 13.5, 500.0, t.text))
                                .child(label("This computer", 13.0, 400.0, t.dim(0.45)).grow(1.0))
                                .child(el().size(7.0, 7.0).radius(4.0).fill(hue(0x0022_C55E)))
                                .child(label("Signed in", 13.0, 400.0, t.dim(0.62)))
                                .child(icon(&DOTS_S, 14.0).color(t.dim(0.55))),
                        ),
                )
                .child(
                    col()
                        .mt(-2.0)
                        // Card bottom border paints 1px above
                        // the ref line (447 vs 448).
                        .pb(1.0)
                        .radius(12.0)
                        .border(1.0, t.wash(0.09))
                        .clip_rounded(12.0)
                        .child(compact_row(
                            &format!("Default for {provider}"),
                            switch(
                                "account-default",
                                account_is_default(st.doc.as_ref(), kinds[sel]).into(),
                                t,
                                move |s: &mut State| {
                                    // v1: turning on makes it the
                                    // default; turning the default
                                    // off does nothing.
                                    s.settings.account_make_default(kinds[sel]);
                                },
                            ),
                            t,
                        ))
                        .child(el().h(1.0).mb(-1.0).fill(t.wash(0.07)))
                        .child(compact_row(
                            "Projects",
                            button("account-projects", "Choose…", t, move |s: &mut State| {
                                s.settings.account_open_projects(kinds[sel]);
                            }),
                            t,
                        ))
                        .child(el().h(1.0).mb(-1.0).fill(t.wash(0.07)))
                        .child(compact_row(
                            "Compact idle threads",
                            select(
                                "account-compact",
                                account_idle_label(
                                    account_idle(st.doc.as_ref(), kinds[sel]).as_deref(),
                                ),
                                t,
                                move |s: &mut State| {
                                    // v1 AccountIdleCompactionSelect:
                                    // Use default + the three modes;
                                    // popover (r59), no cycle.
                                    let current = account_idle(s.settings.doc.as_ref(), kinds[sel]);
                                    let selected = current
                                        .as_deref()
                                        .and_then(|mode| {
                                            COMPACTION_IDLE.iter().position(|(v, _, _)| *v == mode)
                                        })
                                        .map_or(0, |i| i + 1);
                                    let options =
                                        std::iter::once((String::new(), "Use default".to_owned()))
                                            .chain(COMPACTION_IDLE.iter().map(|(v, l, _)| {
                                                ((*v).to_owned(), (*l).to_owned())
                                            }))
                                            .collect();
                                    s.settings.toggle_dynamic_select_menu_sized(
                                        SelectMenu::AccountIdle,
                                        options,
                                        selected,
                                        kinds[sel].to_owned(),
                                        // Anchor after the 420
                                        // master-detail card; idle
                                        // row centre 284.5 from its
                                        // top (settings card
                                        // y313-448, idle row third
                                        // at 45 pitch, refs).
                                        -135.5,
                                        190.0,
                                        // Trigger right inset 35
                                        // (card border + right px
                                        // 22 + row pr 12) vs the
                                        // seam's 19: extra 16.
                                        16.0,
                                        "account-compact",
                                    );
                                },
                            )
                            .w(190.0),
                            t,
                        )),
                );
    } else {
        let kind = kinds[sel].to_owned();
        right = right
            .child(label(
                "Sign in to use this agent on this machine.",
                14.0,
                400.0,
                t.dim(0.62),
            ))
            .child(
                row()
                    .key("account-sign-in")
                    .role("button")
                    .label("Sign in")
                    .h(30.0)
                    .items_center()
                    .px(12.0)
                    .radius(8.0)
                    .fill(t.text)
                    .hover(t.wash(0.09))
                    .on_press(move |s: &mut State| {
                        // The agent's own login on this
                        // computer (v1 Accounts ownLogin).
                        s.features
                            .open_account_sheet(Some(kind.clone()), None, true, None);
                    })
                    .child(label("Sign in", 13.0, 500.0, t.content)),
            );
    }
    let mut panes = vec![
        row()
            .radius(12.0)
            // v1 card is 420 tall in the refs (141..560)
            // with empty space under the last group.
            .min_h(420.0)
            .fill(card_fill(t))
            .border(1.0, t.wash(0.09))
            .clip_rounded(12.0)
            .child(left)
            .child(el().w(1.0).fill(t.wash(0.09)))
            .child(right),
    ];
    if st.account_projects_open && signed_in {
        panes.push(account_projects_dialog(s, kinds[sel], name, t));
    }
    // Setup offers (v1 `new_machine` offer card, listed
    // on the Accounts page): live multi-machine only, so
    // the seeded pane is unchanged. Accept runs the
    // queue (borrow first, then sign-ins) through
    // `open_account_queue`.
    if s.rest.machines_live {
        let offers = crate::features::account_offers(&s.features.account_machines);
        if !offers.is_empty() {
            let rows: Vec<El> = offers
                .into_iter()
                .map(|offer| {
                    let detail = offer
                        .items
                        .iter()
                        .map(|item| {
                            let agent = crate::features::provider_name(&item.kind);
                            match &item.lender {
                                Some((lender, _)) => {
                                    format!("{agent} uses {lender}\u{2019}s sign-in")
                                }
                                None => format!("{agent} signs in"),
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(" \u{00b7} ");
                    let items = offer.items.clone();
                    setting_row(
                        &format!("Use your accounts on {}?", offer.machine),
                        &detail,
                        button(
                            &format!("account-offer-{}", offer.machine_id),
                            "Set up",
                            t,
                            move |s: &mut State| {
                                s.features.open_account_queue(items.clone());
                            },
                        ),
                        t,
                    )
                })
                .collect();
            panes.push(section("Set up on your machines", rows, t));
        }
    }
    if let Some(sharing) = shared_sign_ins_section(s, t) {
        panes.push(sharing);
    }
    // Select popover floats over the pane (zero-height
    // anchor after the master-detail card, r59).
    if let Some((at, menu)) = select_menu_view(st, t) {
        panes.insert(at.min(panes.len()), menu);
    }
    panes
}

/// Shared sign-ins (v1 `SharedSignIns`): choose which
/// machine lends its sign-ins, per lendable agent on
/// per-kind daemons, else one choice for every agent.
/// Live multi-machine only; the seeded pane is
/// unchanged. Choice buttons stand in for v1's Select
/// popover (named deviation); stop-sharing asks first
/// inline (v1 confirm dialog words).
fn shared_sign_ins_section(s: &State, t: Tokens) -> Option<El> {
    use crate::features::{LENDABLE_KINDS, LOGIN_BROKER_PER_KIND_FEATURE, LOGIN_SHARING_FEATURE};
    let machines = &s.features.account_machines;
    if !s.rest.machines_live || machines.len() < 2 {
        return None;
    }
    if !s
        .features
        .local_features
        .iter()
        .any(|f| f == LOGIN_SHARING_FEATURE)
    {
        return None;
    }
    let per_kind = s
        .features
        .local_features
        .iter()
        .any(|f| f == LOGIN_BROKER_PER_KIND_FEATURE);
    // Only the agents someone has: an account, or the
    // agent installed on a machine (v1 `used`).
    let used = |kind: &str| {
        machines.iter().any(|m| {
            m.accounts.iter().any(|a| a.kind == kind)
                || m.providers
                    .as_ref()
                    .is_some_and(|ps| ps.iter().any(|(k, available)| k == kind && *available))
        })
    };
    let kinds: Vec<Option<&str>> = if per_kind {
        LENDABLE_KINDS
            .iter()
            .filter(|kind| used(kind))
            .map(|kind| Some(*kind))
            .collect()
    } else {
        vec![None]
    };
    if kinds.is_empty() {
        return None;
    }
    let broker = s.features.broker.as_ref();
    // Candidates: the daemon's lender list, else online
    // machines (v1 falls back to online + sharing
    // feature; remote features are unread here, so the
    // daemon's refusal names itself on settle).
    let candidates: Vec<(String, String, bool, Option<String>)> =
        match broker.and_then(|b| b.options.clone()) {
            Some(options) => options
                .into_iter()
                .map(|o| (o.machine_id, o.name, o.can_share, o.reason))
                .collect(),
            None => machines
                .iter()
                .filter(|m| m.online && !m.paused)
                .map(|m| (m.id.clone(), m.name.clone(), true, None))
                .collect(),
        };
    let claude_used = used("claude-code");
    let mut rows: Vec<El> = Vec::new();
    rows.push(setting_row(
        "",
        if claude_used {
            "A machine without its own sign-in uses the one you choose. Claude Code is never shared: sign in to it on each machine."
        } else {
            "A machine without its own sign-in uses the one you choose."
        },
        el(),
        t,
    ));
    if let Some(error) = &s.features.sharing_error {
        rows.push(setting_row("", error, el(), t));
    }
    for kind in kinds {
        let lender = broker.and_then(|b| match kind {
            Some(kind) => b.lender_of(kind).cloned(),
            None => b.sharing.clone(),
        });
        let title = match kind {
            Some(kind) => crate::features::provider_name(kind).to_owned(),
            None => "All agents".to_owned(),
        };
        let id = kind.unwrap_or("all");
        let confirm = s.features.sharing_stop_confirm.as_ref() == Some(&kind.map(str::to_owned));
        let mut controls = col().gap(6.0);
        if confirm {
            let lender_name = lender
                .as_ref()
                .map(|l| l.machine.clone())
                .unwrap_or_default();
            let provider = kind.map(str::to_owned);
            let stop_name = lender_name.clone();
            controls = controls
                .child(label(
                    &match kind {
                        Some(kind) => format!(
                            "Stop sharing {} sign-ins?",
                            crate::features::provider_name(kind)
                        ),
                        None => format!("Stop sharing {lender_name}\u{2019}s sign-ins?"),
                    },
                    13.0,
                    500.0,
                    t.text,
                ))
                .child(label(
                    "Machines that use them ask you to sign in when their current sign-in ends.",
                    12.0,
                    400.0,
                    t.dim(0.62),
                ))
                .child(
                    row()
                        .gap(8.0)
                        .child(button(
                            &format!("sharing-stop-{id}"),
                            "Stop sharing",
                            t,
                            move |s: &mut State| {
                                s.features.share_sign_ins(
                                    None,
                                    stop_name.clone(),
                                    provider.clone(),
                                );
                            },
                        ))
                        .child(ghost_button(
                            &format!("sharing-keep-{id}"),
                            "Keep sharing",
                            t,
                            |s: &mut State| s.features.cancel_stop_sharing(),
                        )),
                );
        } else {
            // Each machine signs in (stop, with confirm
            // while a lender is set).
            let each_current = lender.is_none();
            let provider = kind.map(str::to_owned);
            controls = controls.child(if each_current || s.features.broker_busy {
                disabled_button(&format!("sharing-{id}-each"), "Each machine signs in", t)
            } else {
                button(
                    &format!("sharing-{id}-each"),
                    "Each machine signs in",
                    t,
                    move |s: &mut State| s.features.request_stop_sharing(provider.clone()),
                )
            });
            let mut options = candidates.clone();
            if let Some(lender) = &lender
                && !options
                    .iter()
                    .any(|(mid, _, _, _)| mid == &lender.machine_id)
            {
                options.push((
                    lender.machine_id.clone(),
                    lender.machine.clone(),
                    true,
                    None,
                ));
            }
            for (machine_id, name, can_share, _reason) in options {
                let current = lender.as_ref().is_some_and(|l| l.machine_id == machine_id);
                let label_text = format!("From {name}");
                controls = controls.child(
                    if current || s.features.broker_busy || (!can_share && !current) {
                        disabled_button(&format!("sharing-{id}-{machine_id}"), &label_text, t)
                    } else {
                        let provider = kind.map(str::to_owned);
                        button(
                            &format!("sharing-{id}-{machine_id}"),
                            &label_text,
                            t,
                            move |s: &mut State| {
                                s.features.share_sign_ins(
                                    Some(machine_id.clone()),
                                    name.clone(),
                                    provider.clone(),
                                );
                            },
                        )
                    },
                );
            }
        }
        let desc = match &lender {
            Some(lender) if !lender.usable => lender
                .reason
                .clone()
                .unwrap_or_else(|| format!("From {}", lender.machine)),
            Some(lender) => format!("From {}", lender.machine),
            None => "Each machine signs in".to_owned(),
        };
        rows.push(setting_row(&title, &desc, controls, t));
    }
    Some(section("Shared sign-ins", rows, t))
}

/// The Projects checklist (v1 ProjectsDialog): local
/// projects sorted by name, checked = uses this account
/// instead of the default; Save writes `project_accounts`,
/// Cancel drops the local set. In-flow card (house shape).
fn account_projects_dialog(s: &State, kind: &'static str, name: &str, t: Tokens) -> El {
    let st = &s.settings;
    let mut projects: Vec<(String, String, String)> = s
        .projects
        .iter()
        .filter(|project| !project.path.is_empty())
        .map(|project| {
            (
                project.id.clone(),
                project.name.clone(),
                project.path.clone(),
            )
        })
        .collect();
    projects.sort_by(|a, b| a.1.cmp(&b.1));
    let all_paths: Vec<String> = projects.iter().map(|(_, _, path)| path.clone()).collect();
    let mut card = col()
        .key("account-projects-dialog")
        .radius(12.0)
        .fill(card_fill(t))
        .border(1.0, t.wash(0.09))
        .clip_rounded(12.0)
        .px(18.0)
        .py(16.0)
        .gap(10.0)
        .child(label(
            &format!("Use {name} for projects"),
            15.0,
            600.0,
            t.text,
        ))
        .child(
            label(
                &format!(
                    "These projects use {name} instead of the default. Their worktrees do too."
                ),
                13.0,
                400.0,
                t.dim(0.62),
            )
            .wrap(),
        );
    if projects.is_empty() {
        card = card.child(label(
            "No projects yet. Add a project from the sidebar.",
            14.0,
            400.0,
            t.dim(0.62),
        ));
    }
    for (id, project_name, path) in projects {
        let checked = st.account_projects_checked.contains(&path);
        let toggle_path = path.clone();
        card = card.child(
            row()
                .key(format!("account-project-{id}"))
                .role("checkbox")
                .label(project_name.clone())
                .a11y_selected(checked)
                .items_center()
                .gap(10.0)
                .px(8.0)
                .py(6.0)
                .radius(8.0)
                .hover(t.wash(0.04))
                .on_press(move |s: &mut State| {
                    let checked = &mut s.settings.account_projects_checked;
                    if let Some(index) = checked.iter().position(|p| *p == toggle_path) {
                        checked.remove(index);
                    } else {
                        checked.push(toggle_path.clone());
                    }
                })
                .child(
                    el().size(16.0, 16.0)
                        .radius(4.0)
                        .center()
                        .fill(if checked {
                            accent(t)
                        } else {
                            Color::TRANSPARENT
                        })
                        .border(1.0, t.wash(0.25))
                        .child(if checked {
                            icon(&CHECK, 11.0).color(t.on_accent())
                        } else {
                            el().size(11.0, 11.0)
                        }),
                )
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .child(label(&project_name, 14.0, 500.0, t.text).truncate())
                        .child(label(&path, 13.0, 400.0, t.dim(0.62)).truncate()),
                ),
        );
    }
    card.child(
        row()
            .items_center()
            .gap(8.0)
            .child(el().grow(1.0))
            .child(button(
                "account-projects-cancel",
                "Cancel",
                t,
                |s: &mut State| {
                    s.settings.account_projects_open = false;
                },
            ))
            .child(button(
                "account-projects-save",
                "Save",
                t,
                move |s: &mut State| {
                    s.settings.account_save_projects(kind, &all_paths);
                },
            )),
    )
}

/// The daemon document's `computer_use` section (v1
/// `ComputerUseSettings`), defaults when absent: off,
/// ask before cursor, no allowed apps, OS driver.
pub struct ComputerUse {
    pub enabled: bool,
    pub foreground: String,
    pub always_allowed_apps: Vec<String>,
    pub driver: Option<String>,
}

/// Read `computer_use` off the held settings document.
pub fn computer_use(s: &State) -> ComputerUse {
    computer_use_doc(s.settings.doc.as_ref())
}

/// Read `computer_use` off one settings document.
pub fn computer_use_doc(doc: Option<&serde_json::Value>) -> ComputerUse {
    let section = doc.and_then(|doc| doc.get("computer_use"));
    let text = |key: &str| {
        section
            .and_then(|section| section.get(key))
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    };
    ComputerUse {
        enabled: section
            .and_then(|section| section.get("enabled"))
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
        foreground: text("foreground").unwrap_or_else(|| "ask".into()),
        always_allowed_apps: section
            .and_then(|section| section.get("always_allowed_apps"))
            .and_then(serde_json::Value::as_array)
            .map(|apps| {
                apps.iter()
                    .filter_map(serde_json::Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
        driver: text("driver"),
    }
}

/// v1 Pal detail `updateComputer`: merge the patch into
/// `computer_use` (siblings kept, `foreground` defaults
/// to ask) and queue the whole-document write. False
/// with no document held (offline/seeded): nothing is
/// faked, the caller names the refusal.
fn patch_computer(s: &mut State, patch: serde_json::Value) -> bool {
    let Some(doc) = &mut s.settings.doc else {
        return false;
    };
    let Some(obj) = doc.as_object_mut() else {
        return false;
    };
    let section = obj
        .entry("computer_use".to_owned())
        .or_insert_with(|| serde_json::json!({"enabled": false, "foreground": "ask"}));
    let Some(section) = section.as_object_mut() else {
        return false;
    };
    section
        .entry("foreground".to_owned())
        .or_insert_with(|| serde_json::Value::String("ask".into()));
    if let Some(patch) = patch.as_object() {
        for (key, value) in patch {
            section.insert(key.clone(), value.clone());
        }
    }
    s.settings.outbox.push(Out::SettingsDoc);
    true
}

/// Computer-use enable flip (Pal detail Device tab).
pub fn patch_computer_enabled(s: &mut State, enabled: On) -> bool {
    patch_computer(s, serde_json::json!({"enabled": enabled == On::Yes}))
}

/// Drop one always-allowed app (Pal detail Device tab).
pub fn patch_computer_allowed(s: &mut State, app: &str) -> bool {
    let apps: Vec<String> = computer_use(s)
        .always_allowed_apps
        .into_iter()
        .filter(|held| held != app)
        .collect();
    patch_computer(s, serde_json::json!({"always_allowed_apps": apps}))
}

/// Computer > Allowed apps value: the daemon document's
/// `computer_use.always_allowed_apps` count live (v1
/// Computer.tsx allowed list); seeded scenes keep the
/// reference "None yet".
fn allowed_apps_value(st: &Settings) -> String {
    let Some(doc) = &st.doc else {
        return "None yet".to_owned();
    };
    match doc
        .pointer("/computer_use/always_allowed_apps")
        .and_then(serde_json::Value::as_array)
    {
        Some(apps) if !apps.is_empty() => {
            if apps.len() == 1 {
                "1 app".to_owned()
            } else {
                format!("{} apps", apps.len())
            }
        }
        _ => "None yet".to_owned(),
    }
}

/// About rows (v1 About.tsx): app version (this build),
/// update track, daemon facts from `daemon.info`
/// (Daemon/Protocol/Host/Data, "…" until info lands),
/// Setup Again. Protocol/Host/Data paint only once info
/// has landed, so seeded scenes keep their shape.
fn about_rows(st: &Settings, t: Tokens) -> Vec<El> {
    let mut rows = vec![
        value_row(
            "Koko",
            "App version and update status.",
            crate::whats_new::APP_VERSION,
            t,
        ),
        value_row(
            "Daemon",
            "Bundled with the app and updated with it.",
            if st.daemon_version.is_empty() {
                "…"
            } else {
                &st.daemon_version
            },
            t,
        ),
    ];
    if st.daemon_protocol > 0 {
        rows.push(value_row(
            "Protocol",
            "Wire protocol the daemon speaks.",
            &st.daemon_protocol.to_string(),
            t,
        ));
        if !st.daemon_host.is_empty() {
            rows.push(value_row("Host", "This computer.", &st.daemon_host, t));
        }
        if !st.daemon_data_dir.is_empty() {
            rows.push(value_row(
                "Data",
                "Where the daemon keeps its data.",
                &st.daemon_data_dir,
                t,
            ));
        }
    }
    rows.push(setting_row(
        "Update track",
        "Dev gets new features first and may have rough edges. Stable gets them once they have settled.",
        select(
            "settings-update-track",
            if st.update_track_dev { "Dev" } else { "Stable" },
            t,
            |s: &mut State| {
                s.settings.update_track_dev = !s.settings.update_track_dev;
                let track = if s.settings.update_track_dev {
                    "dev"
                } else {
                    "stable"
                };
                s.settings.patch("update_track", track);
            },
        ),
        t,
    ));
    // v1 About.tsx setup-again (04b022b): closes
    // settings, restarts the flow at hero, saved data
    // intact.
    rows.push(setting_row(
        "Setup Again",
        "Run Koko’s setup flow again. Your projects, chats, and settings stay intact.",
        button("about-setup-again", "Setup Again", t, |s: &mut State| {
            crate::onboarding::reopen(s);
        }),
        t,
    ));
    rows
}

/// Computer use > Setup rows: seeded scenes keep the v1
/// reference seed ("Ready"); live, the Driver row paints
/// the real `computer.status` answer (asked on tab
/// entry) and each failing doctor check gets its own
/// row (v1 CheckRow/problem rows), instead of the old
/// permanent live "Checking…".
fn computer_setup_rows(st: &Settings, live: On, t: Tokens) -> Vec<El> {
    if live == On::No {
        return vec![value_row(
            "Driver",
            "Accessibility and screen recording for agent control.",
            "Ready",
            t,
        )];
    }
    let read = match (&st.computer, st.computer_error) {
        (Some(status), _) => crate::computer_rpc::StatusRead::Held(status),
        (None, true) => crate::computer_rpc::StatusRead::Failed,
        (None, false) => crate::computer_rpc::StatusRead::Checking,
    };
    let (value, desc) = crate::computer_rpc::driver_row(read);
    let mut rows = vec![value_row("Driver", &desc, &value, t)];
    if let Some(status) = &st.computer {
        for check in status.problems() {
            let desc = match &check.fix {
                Some(fix) if !check.message.is_empty() => {
                    format!("{} {fix}", check.message)
                }
                Some(fix) => fix.clone(),
                None => check.message.clone(),
            };
            rows.push(value_row(
                &crate::computer_rpc::check_title(&check.name),
                &desc,
                "Not ready",
                t,
            ));
        }
    }
    rows
}

/// Settings > Projects (v1 settings/Projects.tsx):
/// per-project settle cleanup over the daemon
/// `thread_cleanup` map. Every control writes through
/// `set_thread_cleanup` (`settings.update` live); the
/// auto-settle row paints only when the daemon document
/// carries the global `older_after` (v1
/// `settings.older_after !== undefined`). All three
/// selects are kit Select popovers (r55, same seam as
/// General): press opens highlighting the saved choice,
/// pick writes change-only, re-press/Escape close. The
/// Worktrees list (`cleanup.worktrees` + usage/clean)
/// is still owed; its section keeps the unknown-size
/// row rather than inventing sizes.
fn projects_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    // Selection identity: daemon id live, name for seed
    // rows (empty id); unknown/empty selects the first
    // project, as v1's `projects[0]` fallback.
    let key_of = |p: &crate::Project| {
        if p.id.is_empty() {
            p.name.clone()
        } else {
            p.id.clone()
        }
    };
    let Some(project) = s
        .projects
        .iter()
        .find(|p| key_of(p) == st.cleanup_project)
        .or_else(|| s.projects.first())
    else {
        return vec![section(
            "Projects",
            vec![setting_row(
                "No projects yet",
                "Add a project from the sidebar, then choose what happens when its threads settle.",
                el(),
                t,
            )],
            t,
        )];
    };
    let pid = project.id.clone();
    let sel_key = key_of(project);
    let cleanup = st.cleanup_of(&pid);
    let flag = |key: &str| {
        cleanup
            .get(key)
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false)
    };
    // Popover anchor: zero-height after this section,
    // centre offset up over the rows below each
    // trigger (pitches: project 60, two-line-desc
    // rows 101.8 + 1 divider, one-line switch 79.4,
    // folders 121.4, section pad 30). Frame-tested.
    let below_settle = 30.0 + 121.4 + 102.8 + 102.8 + 80.4;
    let settle_center = -(below_settle + 1.0 + 50.9);
    let older_center = settle_center - 102.8;
    let project_center =
        -(below_settle + 102.8 + if st.older_after.is_some() { 102.8 } else { 0.0 } + 30.0);
    let mut rows: Vec<El> = Vec::new();
    if s.projects.len() > 1 {
        let options: Vec<(String, String)> = s
            .projects
            .iter()
            .map(|p| (key_of(p), p.name.clone()))
            .collect();
        let at = options
            .iter()
            .position(|(key, _)| *key == sel_key)
            .unwrap_or(0);
        rows.push(setting_row(
            "Project",
            "",
            select("projects-select", &project.name, t, move |s: &mut State| {
                s.settings.toggle_dynamic_select_menu_sized(
                    SelectMenu::ProjectPick,
                    options.clone(),
                    at,
                    String::new(),
                    project_center,
                    190.0,
                    0.0,
                    "projects-select",
                );
            })
            .w(190.0),
            t,
        ));
    }
    if st.older_after.is_some() {
        // inherit + OLDER_AFTER_CHOICES, v1 order.
        let current = cleanup
            .get("older_after")
            .and_then(serde_json::Value::as_str)
            .filter(|v| OLDER_AFTER_CHOICES.iter().any(|(value, _)| value == v))
            .unwrap_or("inherit");
        let label = if current == "inherit" {
            "Use the general setting"
        } else {
            OLDER_AFTER_CHOICES
                .iter()
                .find(|(value, _)| *value == current)
                .map_or("Use the general setting", |(_, label)| label)
        };
        let pid = pid.clone();
        let selected = if current == "inherit" {
            0
        } else {
            OLDER_AFTER_CHOICES
                .iter()
                .position(|(value, _)| *value == current)
                .map_or(0, |i| i + 1)
        };
        rows.push(setting_row(
            "Auto-settle inactive threads",
            "Threads in this project with no new turn settle into the Settled group. Pinned, working, waiting and unread threads stay active.",
            select("projects-older-after", label, t, move |s: &mut State| {
                let options = std::iter::once((
                    "inherit".to_owned(),
                    "Use the general setting".to_owned(),
                ))
                .chain(
                    OLDER_AFTER_CHOICES
                        .iter()
                        .map(|(value, label)| ((*value).to_owned(), (*label).to_owned())),
                )
                .collect();
                s.settings.toggle_dynamic_select_menu_sized(
                    SelectMenu::ProjectOlderAfter,
                    options,
                    selected,
                    pid.clone(),
                    older_center,
                    190.0,
                    0.0,
                    "projects-older-after",
                );
            })
            .w(190.0),
            t,
        ));
    }
    {
        let current = cleanup
            .get("settle_after")
            .and_then(serde_json::Value::as_str)
            .filter(|v| SETTLE_AFTER_CHOICES.iter().any(|(value, _)| value == v))
            .unwrap_or("never");
        let label = SETTLE_AFTER_CHOICES
            .iter()
            .find(|(value, _)| *value == current)
            .map_or(SETTLE_AFTER_CHOICES[0].1, |(_, label)| label);
        let pid = pid.clone();
        let selected = SETTLE_AFTER_CHOICES
            .iter()
            .position(|(value, _)| *value == current)
            .unwrap_or(0);
        rows.push(setting_row(
            "Settle threads",
            "A thread settles when you archive it, or after it sits idle this long. Finishing a turn never settles it.",
            select("projects-settle-after", label, t, move |s: &mut State| {
                let options = SETTLE_AFTER_CHOICES
                    .iter()
                    .map(|(value, label)| ((*value).to_owned(), (*label).to_owned()))
                    .collect();
                s.settings.toggle_dynamic_select_menu_sized(
                    SelectMenu::ProjectSettleAfter,
                    options,
                    selected,
                    pid.clone(),
                    settle_center,
                    190.0,
                    0.0,
                    "projects-settle-after",
                );
            })
            .w(190.0),
            t,
        ));
    }
    for (title, desc, key, test_id) in [
        (
            "Stop what a thread started when it settles",
            "Dev servers and other processes its agent or terminals left running.",
            "stop_on_settle",
            "projects-stop-on-settle",
        ),
        (
            "Clean build output when it settles",
            "Removes the build folders below from the thread\u{2019}s worktree. Source, tracked files and files in use stay.",
            "clean_on_settle",
            "projects-clean-on-settle",
        ),
        (
            "Clean build output when archiving",
            "Removes the build folders below from the thread\u{2019}s worktree. Source, tracked files and files in use stay.",
            "clean_on_archive",
            "projects-clean-on-archive",
        ),
    ] {
        let pid = pid.clone();
        rows.push(setting_row(
            title,
            desc,
            switch(test_id, flag(key).into(), t, move |s: &mut State| {
                let on = s
                    .settings
                    .cleanup_of(&pid)
                    .get(key)
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false);
                s.settings
                    .set_thread_cleanup(&pid, &serde_json::json!({ key: !on }));
            }),
            t,
        ));
    }
    // Build output folders (v1 FolderRow): full-width
    // field under the description; Enter and blur save
    // (v1 onSubmit/onBlur).
    let draft = if st.cleanup_folders_for == sel_key {
        st.cleanup_folders.clone()
    } else {
        TextEdit::new(folder_text(&cleanup))
    };
    let edit_key = sel_key.clone();
    let edit_pid = pid.clone();
    let submit_key = sel_key.clone();
    let submit_pid = pid.clone();
    let blur_key = sel_key;
    let blur_pid = pid;
    rows.push(
        col()
            .pl(19.0)
            .pr(19.0)
            .pt(17.0)
            .pb(15.0)
            .gap(4.0)
            .child(
                label("Build output folders", 14.0, 500.0, t.text).font(font(14.0, 500.0).lh(21.0)),
            )
            .child(
                label(
                    "Only folders git ignores are removed.",
                    14.0,
                    400.0,
                    t.dim(0.57),
                )
                .font(font(14.0, 400.0).lh(22.4)),
            )
            .child(
                row()
                    .mt(6.0)
                    .h(32.0)
                    .items_center()
                    .px(10.0)
                    .radius(8.0)
                    .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
                    .border(1.0, t.wash(0.09))
                    .child(
                        text_input(&draft, font(13.0, 400.0))
                            .key("projects-folders")
                            .label("Build output folders")
                            .color(t.text)
                            .single_line()
                            .on_edit(move |s: &mut State| {
                                if s.settings.cleanup_folders_for != edit_key {
                                    let text = folder_text(&s.settings.cleanup_of(&edit_pid));
                                    s.settings.cleanup_folders = TextEdit::new(&text);
                                    s.settings.cleanup_folders_for = edit_key.clone();
                                }
                                &mut s.settings.cleanup_folders
                            })
                            .on_submit(move |s: &mut State, _: &mut rune::Tx| {
                                if s.settings.cleanup_folders_for == submit_key {
                                    s.settings.save_cleanup_folders(&submit_pid);
                                }
                            })
                            .on_focus_change(move |s: &mut State, focused, _: &mut rune::Tx| {
                                // Blur saves too (v1 onBlur).
                                if !focused && s.settings.cleanup_folders_for == blur_key {
                                    s.settings.save_cleanup_folders(&blur_pid);
                                }
                            })
                            .grow(1.0)
                            .shrink(),
                    ),
            ),
    );
    let mut sections = vec![
        section("When a thread settles", rows, t),
        section(
            "Worktrees",
            vec![value_row(
                "Worktree disk space",
                "Across every project on this machine.",
                "\u{2014}",
                t,
            )],
            t,
        ),
    ];
    // Select popover floats over the pane (zero-height
    // anchor after its section), like General.
    if let Some((at, menu)) = select_menu_view(st, t) {
        sections.insert(at.min(sections.len()), menu);
    }
    sections
}

fn generic_pane(s: &State, t: Tokens, id: &str) -> Vec<El> {
    let st = &s.settings;
    // Live = a daemon settings document is held. The
    // seeded scenes paint the v1 reference seed; live,
    // rows with no daemon read yet paint the honest
    // unknown (v1 loading "…"/"Checking…") instead of a
    // hardcoded claim (docs/storage-r29.md).
    let live = st.doc.is_some();
    let claim = |seeded: &'static str| if live { "…" } else { seeded };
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
                value_row(
                    "GitHub",
                    if live {
                        "This computer"
                    } else {
                        "Connected · This computer"
                    },
                    claim("Connected"),
                    t,
                ),
                value_row(
                    "Linear",
                    if live { "…" } else { "Not connected" },
                    claim("Connect"),
                    t,
                ),
            ],
            t,
        )],
        "skills" => vec![section(
            "Skills",
            vec![
                value_row(
                    "ohmyrust",
                    if live {
                        "This computer"
                    } else {
                        "This computer · in sync"
                    },
                    claim("Synced"),
                    t,
                ),
                value_row(
                    "ponytail",
                    if live {
                        "This computer"
                    } else {
                        "This computer · in sync"
                    },
                    claim("Synced"),
                    t,
                ),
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
                    claim("2 sources"),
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
                        &allowed_apps_value(st),
                        t,
                    ),
                ],
                t,
            ),
            section("Setup", computer_setup_rows(st, live.into(), t), t),
        ],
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
        // Storage paints from `storage_pane` (pane dispatch).
        "storage" => Vec::new(),
        _ => vec![
            // About
            section("About", about_rows(st, t), t),
            section(
                "Release history",
                crate::whats_new::history_rows(st.release_open.as_deref(), t),
                t,
            ),
            section(
                "Command line",
                vec![value_row(
                    "Terminal command",
                    "The koko command in your terminal.",
                    // No cli-status seam in this build yet
                    // (v1 platform/cli.ts); say so live
                    // instead of claiming Installed.
                    if live {
                        "Not available in this build."
                    } else {
                        "Installed"
                    },
                    t,
                )],
                t,
            ),
        ],
    }
}

/// Settings > Storage (v1 settings/Storage.tsx): sizes
/// from `storage.stats` (asked on tab entry; "…" +
/// "Reading sizes…" until it answers, the v1 error line
/// when it refuses), the Reclaim row per v1
/// `reclaimView` with `storage.reclaim` behind the
/// button, then Terminal command history, wired for real: entering the
/// tab asks `terminals.history.list` for the kept count,
/// "Clear history" (disabled at zero/unanswered) swaps to
/// the destructive "Clear all" + ghost "Keep" confirm,
/// and Clear all queues `terminals.history.clear` on the
/// terminal outbox the poll already drains. A refused
/// clear names itself under the description (v1 toasts;
/// no toast surface here) and the confirm stays up.
/// A 4px accent meter on an ink-12% track, 451 wide
/// (v1 Storage `Progress`), with its tertiary line.
fn storage_meter(fraction: f32, line: Option<String>, t: Tokens) -> El {
    let mut meter = col().gap(6.0).pt(8.0).w(451.0).child(
        el().w(451.0).h(4.0).radius(2.0).fill(t.wash(0.12)).child(
            el().w(451.0 * fraction.clamp(0.0, 1.0))
                .h(4.0)
                .radius(2.0)
                .fill(accent(t)),
        ),
    );
    if let Some(line) = line {
        meter = meter.child(
            label(&line, 12.0, 400.0, t.dim(0.5))
                .font(font(12.0, 400.0).lh(16.0))
                .wrap()
                .w(451.0)
                .shrink(),
        );
    }
    meter
}

/// One Storage row with a description column that may
/// carry a meter / extra line under it (v1 `Described`).
fn storage_row(title: &str, desc: El, control: El, t: Tokens) -> El {
    row()
        .items_center()
        .gap(20.0)
        .pl(19.0)
        .pr(19.0)
        .pt(17.0)
        .pb(15.0)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(4.0)
                .child(
                    label(title, 14.0, 500.0, t.text)
                        .font(font(14.0, 500.0).lh(21.0))
                        .wrap(),
                )
                .child(desc),
        )
        .child(control)
}

fn storage_desc(text: &str, t: Tokens) -> El {
    label(text, 14.0, 400.0, t.dim(0.57))
        .font(font(14.0, 400.0).lh(22.4))
        .wrap()
        .w(451.0)
        .shrink()
}

/// The sizes card rows (v1 `StorageView`): Database,
/// Images and files (media-rewrite meter while moving),
/// Terminal history when scrollback is held, and the
/// Reclaim row for the current `reclaimView`.
fn storage_rows(s: &State, t: Tokens) -> Vec<El> {
    use crate::storage_rpc::{ReclaimView, format_bytes, reclaim_view};
    let st = &s.settings;
    let stats = st.storage.as_ref();
    let value = |bytes: Option<u64>| bytes.map_or_else(|| "…".to_owned(), format_bytes);
    let mut rows = vec![value_row(
        "Database",
        "Threads, their history and settings.",
        &value(stats.map(|stats| stats.database_bytes)),
        t,
    )];
    let moving = stats.filter(|stats| !stats.media_done);
    if let Some(stats) = moving {
        let line = if stats.media_total > 0 {
            format!(
                "Moving images out of the database · {} of {}",
                format_count(
                    u32::try_from(stats.media_processed.min(stats.media_total)).unwrap_or(u32::MAX)
                ),
                format_count(u32::try_from(stats.media_total).unwrap_or(u32::MAX)),
            )
        } else {
            "Moving images out of the database".to_owned()
        };
        let fraction = crate::storage_rpc::fraction(stats.media_processed, stats.media_total);
        rows.push(storage_row(
            "Images and files",
            col()
                .child(storage_desc(
                    "Screenshots, pasted images and documents agents read.",
                    t,
                ))
                .child(storage_meter(fraction, Some(line), t)),
            label(&format_bytes(stats.files_bytes), 14.0, 400.0, t.dim(0.62)),
            t,
        ));
    } else {
        rows.push(value_row(
            "Images and files",
            "Screenshots, pasted images and documents agents read.",
            &value(stats.map(|stats| stats.files_bytes)),
            t,
        ));
    }
    if let Some(stats) = stats.filter(|stats| stats.terminal_scrollback_bytes > 0) {
        rows.push(value_row(
            "Terminal history",
            "Kept in memory so terminals can reconnect mid-scroll.",
            &format_bytes(stats.terminal_scrollback_bytes),
            t,
        ));
    }
    let reclaim_button = |text: &'static str| {
        button("storage-reclaim", text, t, |s: &mut State| {
            if s.settings.press_reclaim(s.client.is_some().into()) {
                s.settings.queue_call(Call::StorageReclaim);
            }
        })
    };
    let (desc, control): (El, El) = match reclaim_view(stats) {
        ReclaimView::Loading => (
            storage_desc(
                if st.storage_error {
                    "Koko could not read the sizes. Reopen this page to try again."
                } else {
                    "Reading sizes…"
                },
                t,
            ),
            el(),
        ),
        ReclaimView::Idle { free } => (
            storage_desc(
                &format!(
                    "Compacts the database to free about {}. It takes a few minutes, and you can keep working.",
                    format_bytes(free)
                ),
                t,
            ),
            if st.storage_starting {
                disabled_button("storage-reclaim", "Reclaim space", t)
            } else {
                reclaim_button("Reclaim space")
            },
        ),
        ReclaimView::Moving => (
            storage_desc(
                "Available once images finish moving out of the database. Older threads keep showing their images.",
                t,
            ),
            disabled_button("storage-reclaim", "Reclaim space", t),
        ),
        ReclaimView::Reclaiming { written, total } => {
            let fraction =
                written.map_or(1.0, |written| crate::storage_rpc::fraction(written, total));
            let line = written.map(|written| {
                format!(
                    "{} of {} written",
                    format_bytes(written),
                    format_bytes(total)
                )
            });
            (
                col()
                    .child(storage_desc(
                        "Compacting the database. You can keep working; new messages may wait a few seconds at the end.",
                        t,
                    ))
                    .child(storage_meter(fraction, line, t)),
                disabled_button("storage-reclaim", "Reclaim space", t),
            )
        }
        ReclaimView::Done { freed } => (
            label(
                &format!("Freed {}.", format_bytes(freed)),
                14.0,
                400.0,
                t.text,
            )
            .font(font(14.0, 400.0).lh(22.4))
            .wrap()
            .w(451.0)
            .shrink(),
            el(),
        ),
        ReclaimView::LowDisk { need, free } => (
            storage_desc(
                &format!(
                    "Needs about {} free to run, and this computer has {}. Free up some space, then try again.",
                    format_bytes(need),
                    format_bytes(free)
                ),
                t,
            ),
            el(),
        ),
        ReclaimView::Nothing => (
            storage_desc("Nothing to reclaim. The database has no unused space.", t),
            el(),
        ),
        ReclaimView::Failed => (
            col()
                .child(
                    label(
                        "Reclaiming stopped before it finished.",
                        14.0,
                        400.0,
                        if t.dark {
                            hue(0x00FF_8A83)
                        } else {
                            hue(0x00C4_2520)
                        },
                    )
                    .font(font(14.0, 400.0).lh(22.4))
                    .wrap()
                    .w(451.0)
                    .shrink(),
                )
                .child(storage_desc(
                    "Your data is unchanged. Try again, and keep Koko open until it’s done.",
                    t,
                )),
            if st.storage_starting {
                disabled_button("storage-reclaim", "Try again", t)
            } else {
                reclaim_button("Try again")
            },
        ),
    };
    rows.push(storage_row("Reclaim space", desc, control, t));
    rows
}

/// Storage > Reset Koko (v1 settings/FactoryReset.tsx):
/// the red button opens a two-step dialog — "Reset Koko?"
/// (No / Yes), then typing `reset` enables the erase
/// button in the same dialog. While it runs the button
/// names the phase and the dialog can't be dismissed; a
/// failure keeps it open with the reason and nothing was
/// erased. The section hides when a remote daemon is
/// named (v1 `canFactoryReset`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResetStep {
    Closed,
    Confirm,
    Type,
    Running,
}

/// The word to type (v1 `RESET_WORD`).
pub const RESET_WORD: &str = "reset";

/// Whether the typed text enables the button: the word
/// itself, ignoring case and surrounding spaces (v1
/// `resetWordMatches`).
pub fn reset_word_matches(typed: &str) -> bool {
    typed.trim().eq_ignore_ascii_case(RESET_WORD)
}

/// Spoken line for the dialog (v1 `factoryResetSpoken`):
/// the phase/error announcer's single source.
pub fn factory_reset_spoken(running: On, phase: Option<&str>, error: Option<&str>) -> String {
    if let Some(error) = error {
        return if error.ends_with(['.', '!', '?']) {
            error.to_owned()
        } else {
            format!("{error}.")
        };
    }
    if running == On::No {
        return String::new();
    }
    phase
        .unwrap_or("Erasing everything and restarting Koko.")
        .to_owned()
}

/// v1 `osLabels().onThisComputer`.
fn on_this_computer() -> &'static str {
    if cfg!(target_os = "macos") {
        "on this Mac"
    } else {
        "on this computer"
    }
}

fn reset_section(t: Tokens) -> El {
    section(
        "Reset Koko",
        vec![setting_row(
            "Reset Koko",
            &format!(
                "Erase everything Koko keeps {} and start again from setup.",
                on_this_computer()
            ),
            destructive_button("factory-reset", "Reset Koko", On::No, t, |s: &mut State| {
                s.settings.reset_typed = TextEdit::default();
                s.settings.reset_error = None;
                s.settings.reset_phase = None;
                s.settings.reset_step = ResetStep::Confirm;
            }),
            t,
        )],
        t,
    )
}

/// Large dialog button (v1 kit Button size lg).
#[derive(Clone, Copy, PartialEq, Eq)]
enum ResetButton {
    Secondary,
    Destructive,
    Disabled,
}

fn reset_dialog_button(
    key: &str,
    text: &str,
    kind: ResetButton,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let (fill, ink) = match kind {
        ResetButton::Disabled => (t.wash(0.05), t.dim(0.45)),
        ResetButton::Destructive => (t.red, Color::WHITE),
        ResetButton::Secondary => (t.wash(0.06), t.text),
    };
    let mut button = row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(36.0)
        .items_center()
        .px(16.0)
        .radius(9.0)
        .fill(fill)
        .child(label(text, 14.0, 500.0, ink));
    if kind != ResetButton::Disabled {
        button = button.hover(t.wash(0.10)).on_press(on_press);
    }
    button
}

fn factory_reset_dialog(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    let running = st.reset_step == ResetStep::Running;
    let typing = matches!(st.reset_step, ResetStep::Type | ResetStep::Running);
    let matches = reset_word_matches(&st.reset_typed.text);
    let here = on_this_computer();
    let (title, desc) = if typing {
        (
            format!("Type “{RESET_WORD}” to erase everything"),
            "Agents and terminals stop, everything is erased, and Koko restarts at setup."
                .to_owned(),
        )
    } else {
        (
            "Reset Koko?".to_owned(),
            format!(
                "This erases every thread, project, worktree, machine, setting and sign-in Koko keeps {here}. It can’t be undone."
            ),
        )
    };
    let mut panel = col()
        .key("factory-reset-dialog")
        .w(448.0)
        .radius(22.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(8.0, 40.0, Color::BLACK.alpha(0.25))
        .clip_rounded(22.0)
        .child(
            col()
                .gap(6.0)
                .px(16.0)
                .pt(16.0)
                .pb(8.0)
                .child(label(&title, 18.0, 600.0, t.text).wrap())
                .child(label(&desc, 14.0, 400.0, t.dim(0.68)).wrap()),
        );
    if typing {
        let mut field = col().gap(6.0).px(16.0).pt(8.0).child(
            row()
                .h(40.0)
                .items_center()
                .px(12.0)
                .radius(10.0)
                .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
                .border(
                    1.0,
                    if st.reset_error.is_some() {
                        t.red
                    } else {
                        t.wash(0.09)
                    },
                )
                .child(
                    text_input(&st.reset_typed, font(14.0, 400.0).mono())
                        .single_line()
                        .key("factory-reset-input")
                        .label(format!("Type {RESET_WORD} to confirm"))
                        .placeholder(RESET_WORD.to_owned(), t.dim(0.5))
                        .color(t.text)
                        .on_edit(|s: &mut State| {
                            s.settings.reset_error = None;
                            &mut s.settings.reset_typed
                        })
                        .on_submit(|s: &mut State, _: &mut rune::Tx| {
                            start_factory_reset(s);
                        })
                        .grow(1.0)
                        .shrink(),
                ),
        );
        if let Some(error) = &st.reset_error {
            field = field.child(label(error, 13.0, 400.0, t.red).wrap());
        }
        panel = panel.child(field);
    }
    let footer = if typing {
        row()
            .gap(8.0)
            .child(reset_dialog_button(
                "factory-reset-cancel",
                "Cancel",
                if running {
                    ResetButton::Disabled
                } else {
                    ResetButton::Secondary
                },
                t,
                |s: &mut State| close_factory_reset(s),
            ))
            .child(reset_dialog_button(
                "factory-reset-submit",
                if running {
                    st.reset_phase.unwrap_or("Erase and restart")
                } else {
                    "Erase and restart"
                },
                if matches && !running {
                    ResetButton::Destructive
                } else {
                    ResetButton::Disabled
                },
                t,
                |s: &mut State| start_factory_reset(s),
            ))
    } else {
        row()
            .gap(8.0)
            .child(reset_dialog_button(
                "factory-reset-no",
                "No",
                ResetButton::Secondary,
                t,
                |s: &mut State| close_factory_reset(s),
            ))
            .child(reset_dialog_button(
                "factory-reset-yes",
                "Yes",
                ResetButton::Destructive,
                t,
                |s: &mut State| s.settings.reset_step = ResetStep::Type,
            ))
    };
    panel = panel.child(
        row()
            .justify_end()
            .items_center()
            .px(16.0)
            .py(12.0)
            .child(footer),
    );
    col()
        .key("factory-reset-scrim")
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK.alpha(0.6))
        .child(panel)
        .child(
            el().key("factory-reset-announcer")
                .size(1.0, 1.0)
                .label(factory_reset_spoken(
                    running.into(),
                    st.reset_phase,
                    st.reset_error.as_deref(),
                ))
                .live_region(LiveRegion::Polite)
                .absolute(0.0, 0.0),
        )
        .absolute(0.0, 0.0)
}

/// Close unless running (v1 `close`).
pub fn close_factory_reset(s: &mut State) {
    if s.settings.reset_step != ResetStep::Running {
        s.settings.reset_step = ResetStep::Closed;
    }
}

/// Confirm the erase (v1 `start`): only on the typed
/// word, never twice; the run settles in `tick`.
fn start_factory_reset(s: &mut State) {
    if s.settings.reset_step != ResetStep::Type || !reset_word_matches(&s.settings.reset_typed.text)
    {
        return;
    }
    s.settings.reset_step = ResetStep::Running;
    s.settings.reset_error = None;
    s.settings.reset_phase = None;
    s.settings.outbox.push(Out::FactoryReset);
}

/// Storage > Worktrees (v1 a29d4c6
/// settings/StorageWorktrees.tsx): every Koko-managed
/// worktree by project, status + conversations +
/// estimated size, free-up removes only the safe ones
/// in the current view behind a confirm dialog; the
/// daemon decides what is safe and re-checks each just
/// before removal. Paints only when the daemon lists
/// `storage.worktrees.v1`. Project filter opens the
/// r59 select popover; loading paints its label
/// where v1 paints a skeleton bar (skeletons owed).
fn worktrees_section(s: &State, t: Tokens) -> Option<El> {
    use crate::storage_rpc::{WorktreeHealth, format_bytes, free_up_label, group_worktrees};
    let st = &s.settings;
    if !st.worktrees_supported {
        return None;
    }
    let rows: &[crate::storage_rpc::Worktree] = st.worktrees.as_deref().unwrap_or_default();
    let in_project: Vec<&crate::storage_rpc::Worktree> = rows
        .iter()
        .filter(|row| {
            st.wt_project
                .as_deref()
                .is_none_or(|project| row.project_id == project)
        })
        .collect();
    let safe = st.wt_safe_rows();
    let visible: Vec<&crate::storage_rpc::Worktree> = in_project
        .iter()
        .copied()
        .filter(|wt| match st.wt_show {
            1 => wt.health == WorktreeHealth::Safe,
            2 => wt.health != WorktreeHealth::Safe,
            _ => true,
        })
        .collect();
    let visible_owned: Vec<crate::storage_rpc::Worktree> =
        visible.iter().map(|row| (*row).clone()).collect();
    let total_desc = if st.worktrees_error {
        "Koko could not read the worktrees. Reopen this page to try again.".to_owned()
    } else if st.worktrees.is_none() {
        "Loading worktrees".to_owned()
    } else {
        format!(
            "{}. Sizes are estimates.",
            crate::storage_rpc::worktrees_total_line(&in_project)
        )
    };
    // Filters accessory (v1: only once rows exist).
    let filters = if rows.is_empty() {
        None
    } else {
        let mut bar = row().items_center().gap(8.0);
        let groups = group_worktrees(rows);
        let options = [
            format!("All {}", in_project.len()),
            format!("Can be freed {}", safe.len()),
            format!("Kept {}", in_project.len() - safe.len()),
        ];
        if groups.len() > 1 {
            let current = st.wt_project.as_ref().map_or_else(
                || "All projects".to_owned(),
                |project| {
                    groups
                        .iter()
                        .find(|group| &group.0 == project)
                        .map_or_else(|| "All projects".to_owned(), |group| group.1.clone())
                },
            );
            let selected = st
                .wt_project
                .as_ref()
                .and_then(|project| groups.iter().position(|group| &group.0 == project))
                .map_or(0, |i| i + 1);
            let choices: Vec<(String, String)> =
                std::iter::once((String::new(), "All projects".to_owned()))
                    .chain(
                        groups
                            .iter()
                            .map(|group| (group.0.clone(), group.1.clone())),
                    )
                    .collect();
            // Popover anchor sits after this section;
            // the trigger centres in the 36 header
            // (13 from the section top, pb 10 folded),
            // so the centre is the painted card height
            // plus header/pad back up. Row pitches:
            // storage row 17+15 pad, title 21, gap 4,
            // desc lines 22.4 at ~62 chars in 451;
            // worktree rows add the 18 path line;
            // group headers 53 (+26.4 measuring);
            // 1px dividers. Estimated, like the
            // segmented track width beside the trigger
            // (13/500 labels, 25 pad per segment).
            let lines = |text: &str| {
                #[expect(clippy::cast_precision_loss, reason = "label length is small")]
                let n = text.chars().count() as f32;
                (n / 62.0).ceil().max(1.0)
            };
            let mut card = 57.0 + 22.4 * lines(&total_desc);
            if let Some(outcome) = &st.wt_outcome {
                card += 2.0 + 21.7 * lines(outcome);
            }
            let mut painted_rows = 1.0;
            for group in group_worktrees(&visible_owned) {
                if st.wt_project.is_none() {
                    card += 53.0 + if group.4 > 0 { 26.4 } else { 0.0 };
                    painted_rows += 1.0;
                }
                for &at in &group.2 {
                    card += 77.4 + 22.4 * lines(&visible_owned[at].detail());
                    painted_rows += 1.0;
                }
            }
            card += painted_rows - 1.0;
            let center = -(53.0 + card);
            let seg_text = |text: &str| {
                text.chars()
                    .map(|c| match c {
                        ' ' => 3.5,
                        '0'..='9' => 7.2,
                        'A'..='Z' => 8.5,
                        'i' | 'l' | 'f' | 't' | 'r' => 4.0,
                        _ => 6.8,
                    })
                    .sum::<f32>()
            };
            let track_w = 8.0
                + options
                    .iter()
                    .map(|name| 25.0 + seg_text(name))
                    .sum::<f32>();
            bar = bar.child(
                select(
                    "storage-worktrees-project",
                    &current,
                    t,
                    move |s: &mut State| {
                        s.settings.toggle_dynamic_select_menu_sized(
                            SelectMenu::StorageProject,
                            choices.clone(),
                            selected,
                            String::new(),
                            center,
                            190.0,
                            // Trigger right edge sits
                            // track + 8 gap in from the
                            // column edge; seam pad is 19.
                            track_w + 8.0 - 19.0,
                            "storage-worktrees-project",
                        );
                    },
                )
                .w(190.0),
            );
        }
        let mut track = row()
            .key("storage-worktrees-show")
            .h(28.0)
            .items_center()
            .padding(2.0)
            .gap(2.0)
            .radius(14.0)
            .fill(t.wash(if t.dark { 0.06 } else { 0.05 }));
        for (i, name) in options.iter().enumerate() {
            let on = i == st.wt_show;
            track = track.child(
                row()
                    .key(format!("storage-worktrees-show-{i}"))
                    .role("button")
                    .label(name.clone())
                    .a11y_selected(on)
                    .h(24.0)
                    .items_center()
                    .px(12.5)
                    .radius(12.0)
                    .fill(if on {
                        accent(t).alpha(if t.dark { 0.16 } else { 0.12 })
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(t.wash(0.05))
                    .on_press(move |s: &mut State| s.settings.wt_show = i)
                    .child(label(
                        name,
                        13.0,
                        500.0,
                        if on { accent_fg(t) } else { t.dim(0.68) },
                    )),
            );
        }
        Some(bar.child(track))
    };
    let mut desc = col().gap(2.0).child(storage_desc(&total_desc, t));
    if let Some(outcome) = &st.wt_outcome {
        desc = desc.child(
            label(outcome, 14.0, 400.0, t.text)
                .font(font(14.0, 400.0).lh(21.7))
                .wrap()
                .w(451.0)
                .shrink(),
        );
    }
    let title = if st.wt_project.is_none() {
        "All worktrees".to_owned()
    } else {
        st.wt_scope_name()
    };
    let control = if safe.is_empty() {
        el()
    } else {
        button(
            "storage-worktrees-free",
            &free_up_label(safe.len()),
            t,
            |s: &mut State| {
                s.settings.wt_outcome = None;
                s.settings.wt_free_error = None;
                s.settings.wt_confirming = true;
            },
        )
    };
    let mut painted = vec![storage_row(&title, desc, control, t)];
    // Group headers only in the all-projects view (v1).
    for group in group_worktrees(&visible_owned) {
        if st.wt_project.is_none() {
            painted.push(setting_row(
                &group.1,
                if group.4 > 0 { "Measuring…" } else { "" },
                label(
                    &if group.3 > 0 {
                        format!("about {}", format_bytes(group.3))
                    } else {
                        String::new()
                    },
                    14.0,
                    400.0,
                    t.dim(0.62),
                ),
                t,
            ));
        }
        for &at in &group.2 {
            let wt = &visible_owned[at];
            let size = match wt.estimated_bytes {
                None => "Measuring…".to_owned(),
                Some(bytes) if bytes > 0 => format_bytes(bytes),
                Some(_) => String::new(),
            };
            let status = col()
                .gap(2.0)
                .child(row().justify_end().child(label(
                    wt.health.label(),
                    13.0,
                    500.0,
                    if wt.health == WorktreeHealth::Safe {
                        t.green
                    } else {
                        t.dim(0.62)
                    },
                )))
                .child(
                    row()
                        .justify_end()
                        .child(label(&size, 13.0, 400.0, t.dim(0.62))),
                );
            painted.push(storage_row(
                &wt.branch,
                col().gap(2.0).child(storage_desc(&wt.detail(), t)).child(
                    label(&wt.path, 12.0, 400.0, t.dim(0.45))
                        .font(font(12.0, 400.0).lh(18.0))
                        .truncate()
                        .w(451.0)
                        .shrink(),
                ),
                status,
                t,
            ));
        }
    }
    Some(section_trailing("Worktrees", filters, painted, t))
}

/// Free-up confirm (v1 AlertDialog 448: title
/// "Free up N worktrees?", body `freeUpBody`, Cancel
/// outline / Free up destructive; busy while freeing,
/// a refusal stays in the dialog).
fn worktrees_free_dialog(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    let safe = st.wt_safe_rows();
    let title = format!("{}?", crate::storage_rpc::free_up_label(safe.len()));
    let body = crate::storage_rpc::free_up_body(&safe, &st.wt_scope_name());
    let mut panel = col()
        .key("storage-worktrees-confirm")
        .w(448.0)
        .radius(22.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(8.0, 40.0, Color::BLACK.alpha(0.25))
        .clip_rounded(22.0)
        .child(
            col()
                .gap(6.0)
                .px(16.0)
                .pt(16.0)
                .pb(8.0)
                .child(label(&title, 18.0, 600.0, t.text).wrap())
                .child(label(&body, 14.0, 400.0, t.dim(0.68)).wrap()),
        );
    if let Some(error) = &st.wt_free_error {
        panel = panel.child(label(error, 13.0, 400.0, t.red).wrap().px(16.0).pt(8.0));
    }
    let footer = row()
        .gap(8.0)
        .child(reset_dialog_button(
            "storage-worktrees-cancel",
            "Cancel",
            if st.wt_freeing {
                ResetButton::Disabled
            } else {
                ResetButton::Secondary
            },
            t,
            |s: &mut State| {
                if !s.settings.wt_freeing {
                    s.settings.wt_confirming = false;
                }
            },
        ))
        .child(reset_dialog_button(
            "storage-worktrees-confirm-free",
            "Free up",
            if st.wt_freeing {
                ResetButton::Disabled
            } else {
                ResetButton::Destructive
            },
            t,
            |s: &mut State| {
                s.settings.press_free_worktrees(s.client.is_some().into());
            },
        ));
    panel = panel.child(
        row()
            .justify_end()
            .items_center()
            .px(16.0)
            .py(12.0)
            .child(footer),
    );
    col()
        .key("storage-worktrees-scrim")
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK.alpha(0.6))
        .child(panel)
        .absolute(0.0, 0.0)
}

fn storage_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    let total = s.rest.term.history_total;
    let kept = total.map_or(0, |(total, _)| total);
    let failed = s.rest.term.history_error.clone();
    let busy = history_clear_busy(st.history_clearing.into(), total, failed.is_some().into());
    let control = if st.history_confirming && kept > 0 {
        row()
            .gap(6.0)
            .child(destructive_button(
                "history-clear-confirm",
                "Clear all",
                busy.into(),
                t,
                |s: &mut State| {
                    if s.settings.press_clear_history(s.client.is_some().into()) {
                        s.rest.term.clear_history();
                    }
                },
            ))
            .child(ghost_button(
                "history-clear-keep",
                "Keep",
                t,
                |s: &mut State| {
                    s.settings.history_confirming = false;
                    s.settings.history_clearing = false;
                },
            ))
    } else if kept > 0 {
        button("history-clear", "Clear history", t, |s: &mut State| {
            s.settings.history_confirming = true;
        })
    } else {
        disabled_button("history-clear", "Clear history", t)
    };
    let mut history_text = col()
        .grow(1.0)
        .shrink()
        .gap(4.0)
        .child(
            label("Recorded commands", 14.0, 500.0, t.text)
                .font(font(14.0, 500.0).lh(21.0))
                .wrap(),
        )
        .child(
            label(&history_desc(total), 14.0, 400.0, t.dim(0.62))
                .font(font(14.0, 400.0).lh(22.4))
                .wrap()
                .w(451.0)
                .shrink(),
        );
    if let Some(error) = &failed {
        history_text = history_text.child(
            label(
                error,
                13.0,
                400.0,
                if t.dark {
                    hue(0x00FF_8A83)
                } else {
                    hue(0x00C4_2520)
                },
            )
            .wrap()
            .w(451.0)
            .shrink(),
        );
    }
    let mut sections = vec![section("Storage", storage_rows(s, t), t)];
    if let Some(worktrees) = worktrees_section(s, t) {
        sections.push(worktrees);
    }
    sections.push(section(
        "Terminal command history",
        vec![
            row()
                .items_center()
                .gap(20.0)
                .px(18.0)
                .py(16.0)
                .child(history_text)
                .child(control),
        ],
        t,
    ));
    if crate::bundle::can_factory_reset() {
        sections.push(reset_section(t));
    }
    // Select popover floats over the pane (zero-height
    // anchor after the Worktrees section, r59).
    if let Some((at, menu)) = select_menu_view(st, t) {
        sections.insert(at.min(sections.len()), menu);
    }
    sections
}

/// Outbox section (v1 Machines `Outbox`): work waiting for
/// a machine that is away, or stuck — Copy edit / Retry /
/// Cancel per row, "{n} waiting" accessory. `None` while
/// nothing waits (v1 paints no section).
fn machines_outbox_section(s: &State, t: Tokens) -> Option<El> {
    let names: Vec<(&str, &str)> = s
        .rest
        .machines
        .iter()
        .map(|m| (m.id.as_str(), m.name.as_str()))
        .collect();
    let rows = crate::machines_rpc::outbox_rows(&s.rest.outbox_items, &names);
    if rows.is_empty() {
        return None;
    }
    let waiting = rows.len();
    let painted = rows
        .into_iter()
        .map(|item| {
            let busy = s.rest.outbox_busy.as_deref() == Some(item.id.as_str());
            let mut controls = row().items_center().gap(8.0);
            if let Some(edit) = item.edit_text.clone() {
                controls = controls.child(button(
                    &format!("outbox-copy-{}", item.id),
                    "Copy edit",
                    t,
                    move |s: &mut State| {
                        s.rest.notice = Some(match crate::copy_file::write_clipboard_text(&edit) {
                            Ok(()) => "Edit copied".to_owned(),
                            Err(_) => "Could not copy your edit.".to_owned(),
                        });
                    },
                ));
            }
            if item.can_retry {
                let id = item.id.clone();
                controls = controls.child(if busy {
                    disabled_button(&format!("outbox-retry-{id}"), "Retry", t)
                } else {
                    button(
                        &format!("outbox-retry-{id}"),
                        "Retry",
                        t,
                        move |s: &mut State| {
                            s.rest
                                .queue_machine(crate::machines_rpc::MachineAction::OutboxRetry {
                                    id: id.clone(),
                                });
                        },
                    )
                });
            }
            if item.can_cancel {
                let id = item.id.clone();
                controls = controls.child(if busy {
                    disabled_button(&format!("outbox-cancel-{id}"), "Cancel", t)
                } else {
                    button(
                        &format!("outbox-cancel-{id}"),
                        "Cancel",
                        t,
                        move |s: &mut State| {
                            s.rest.queue_machine(
                                crate::machines_rpc::MachineAction::OutboxCancel { id: id.clone() },
                            );
                        },
                    )
                });
            }
            setting_row(&item.title, &item.detail, controls, t)
        })
        .collect();
    Some(section_trailing(
        "Outbox",
        Some(label(
            &format!("{waiting} waiting"),
            13.0,
            400.0,
            t.dim(0.62),
        )),
        painted,
        t,
    ))
}

/// Doctor results block (v1 `DoctorResults`): summary line,
/// then failures first, each with what to do next. Stays
/// until the next check.
fn machines_doctor_results(s: &State, t: Tokens) -> Option<El> {
    let report = s.rest.doctor_report.as_ref()?;
    let names: Vec<(&str, &str)> = s
        .rest
        .machines
        .iter()
        .map(|m| (m.id.as_str(), m.name.as_str()))
        .collect();
    let mut block = col()
        .key("machines-doctor-results".to_owned())
        .gap(8.0)
        .pl(18.0)
        .pr(18.0)
        .pt(12.0)
        .pb(14.0)
        .child(
            label(
                &crate::machines_rpc::doctor_summary(report),
                13.0,
                500.0,
                t.dim(0.62),
            )
            .font(font(13.0, 500.0).lh(20.0)),
        );
    for check in crate::machines_rpc::doctor_rows(report, &names) {
        let dot = match check.tone {
            crate::machines_rpc::DoctorTone::Good => t.green,
            crate::machines_rpc::DoctorTone::Warn => hue(0x00D9_7706),
            crate::machines_rpc::DoctorTone::Bad => t.red,
        };
        let mut text = col().grow(1.0).shrink().gap(1.0).child(
            label(&check.title, 13.0, 400.0, t.text)
                .font(font(13.0, 400.0).lh(20.0))
                .wrap(),
        );
        if !check.next.is_empty() {
            text = text.child(
                label(&check.next, 13.0, 400.0, t.dim(0.62))
                    .font(font(13.0, 400.0).lh(20.0))
                    .wrap(),
            );
        }
        block = block.child(
            row()
                .key(format!("doctor-{}", check.id))
                .items_start()
                .gap(8.0)
                .child(
                    el().h(20.0)
                        .items_center()
                        .child(el().size(8.0, 8.0).radius(4.0).fill(dot)),
                )
                .child(text),
        );
    }
    Some(block)
}

/// Settings > Machines: the network card + member list
/// (`crate::rest::machines_pane`), then the v1 depth rows
/// with a daemon call behind them, live-only so the seeded
/// missing-Tailscale card (the parity ref) is unchanged:
/// Outbox (`outbox.list`/`retry`/`cancel`), Updates follow
/// row (`network.follow_updates.set`), Your-network
/// keep-reachable (`network.keep_reachable.set`),
/// keep-network-data (whole-document `settings.update`)
/// and Check the network (`network.doctor`).
/// SSH-add stays owed; clipboard-auto landed r41
/// (docs/machines-rpc.md).
fn machines_sections(s: &State, t: Tokens) -> Vec<El> {
    let mut sections = crate::rest::machines_pane(s, t);
    let st = &s.settings;
    if !s.rest.machines_live {
        return sections;
    }
    // Outbox (v1 order: before Updates), only while work
    // waits; the list is read on pane entry.
    if let Some(outbox) = machines_outbox_section(s, t) {
        sections.push(outbox);
    }
    // Share clipboard automatically (v1 ClipboardAuto):
    // only with more than one machine, so one computer
    // sees no setting and no change. State is the
    // daemon's `clipboard.status` answer (disabled until
    // it lands / while a toggle flies, v1); the press
    // queues `network.allow.set` for the local member and
    // the switch flips only on its settle.
    if s.rest.machines.len() > 1
        && let Some(local_id) = s
            .rest
            .machines
            .iter()
            .find(|m| m.local)
            .map(|m| m.id.clone())
    {
        let control = match s.rest.clipboard_auto {
            Some(on) if !s.rest.clipboard_auto_busy => switch(
                "machines-clipboard-auto",
                on.into(),
                t,
                move |s: &mut State| {
                    s.rest
                        .queue_machine(crate::machines_rpc::MachineAction::SetClipboardAuto {
                            machine_id: local_id.clone(),
                            allowed: !on,
                        });
                },
            ),
            state => el()
                .key("machines-clipboard-auto".to_owned())
                .role("switch")
                .label("machines-clipboard-auto".to_owned())
                .a11y_selected(state == Some(true))
                .size(32.0, 20.0)
                .radius(10.0)
                .fill(if state == Some(true) {
                    accent(t)
                } else if t.dark {
                    hue(0x004A_4A4A)
                } else {
                    hue(0x00D4_D4D4)
                })
                .child(
                    el().size(16.0, 16.0)
                        .radius(8.0)
                        .fill(Color::WHITE.alpha(0.55))
                        .absolute(if state == Some(true) { 14.0 } else { 2.0 }, 2.0),
                ),
        };
        sections.push(section(
            "This machine",
            vec![setting_row(
                "Share clipboard automatically",
                "Copies you make here appear on your other machines that also turned this on. Anything that looks like a password or a key is never shared.",
                control,
                t,
            )],
            t,
        ));
    }
    // Background sync + Balancing (v1 Machines.tsx
    // `BackgroundSync`/`Balancing`, after ClipboardAuto):
    // per-device prefs, only with more than one machine,
    // so one computer sees no setting and no change. The
    // network-off branch shows Background sync alone
    // (saved machines, no Balancing); Balancing joins it
    // only once the network is on (or not yet read). The
    // consumers (terminal-link gate, balancing pick) are
    // federation work, still owed; the often-offline row
    // note needs uptime data this client does not hold.
    if s.rest.machines.len() > 1 {
        sections.push(section(
            "Background sync",
            vec![setting_row(
                "Other computers",
                "Full keeps every computer's projects, chats and terminal alerts connected. Light keeps projects, chats and attention, and connects a computer's terminals when you open it; terminal finish alerts from a computer you have not opened yet wait until you do, and open terminals are never cut off. Saved on this device.",
                seg_row(
                    "machines-background-sync-mode",
                    &["Full", "Light"],
                    usize::from(st.background_sync_light),
                    t,
                    |s: &mut State, i| s.settings.set_background_sync_light((i == 1).into()),
                ),
                t,
            )],
            t,
        ));
        let balance_on = st.balance_enabled;
        let mut balance_rows = vec![setting_row(
            "Balance across machines",
            "New threads in shared projects start on the machine that can take them best: online, with an account for the model, and least busy. A machine you pick in the composer always wins, and the draft names where the thread will run before you send.",
            switch(
                "machines-balance",
                balance_on.into(),
                t,
                move |s: &mut State| s.settings.set_balance_enabled((!balance_on).into()),
            ),
            t,
        )];
        if balance_on {
            let labels: Vec<&str> = crate::machines_rpc::MACHINE_WEIGHTS
                .iter()
                .map(|(_, label)| *label)
                .collect();
            for machine in &s.rest.machines {
                let id = machine.id.clone();
                let weight = st
                    .balance_weights
                    .iter()
                    .find(|(saved, _)| saved == &id)
                    .map(|(_, weight)| weight.as_str());
                let title = if machine.local {
                    format!("{} (this computer)", machine.name)
                } else {
                    machine.name.clone()
                };
                balance_rows.push(setting_row(
                    &title,
                    "",
                    seg_row(
                        &format!("machine-weight-{id}"),
                        &labels,
                        crate::machines_rpc::machine_weight_index(weight),
                        t,
                        move |s: &mut State, i| {
                            s.settings
                                .set_machine_weight(&id, crate::machines_rpc::MACHINE_WEIGHTS[i].0);
                        },
                    ),
                    t,
                ));
            }
        }
        if s.rest.network_enabled || !s.rest.machines_loaded {
            sections.push(section("New threads", balance_rows, t));
        }
    }
    // Updates (v1 settings/Updates.tsx + Machines.tsx
    // `Updates` + updateRun.ts): "Update all machines"
    // begins a checking row per member, then queues
    // `network.update_all`; the run reconciles on every
    // status fold, persists, and a failed row retries
    // that machine alone. Summary is the refusal, else
    // the run summary once a run stands, else the
    // behind-count / check line. Follow switch disabled
    // until `follow_updates` reports (v1
    // `following === undefined`).
    let latest = s
        .rest
        .machines
        .iter()
        .find(|m| m.local)
        .and_then(|m| m.version.clone());
    let behind = s
        .rest
        .machines
        .iter()
        .filter(|m| {
            !m.local && crate::machines_rpc::is_behind(m.version.as_deref(), latest.as_deref())
        })
        .count();
    let update_rows = s.rest.update_paint_rows();
    let update_active = update_rows.iter().any(|row| row.phase.is_updating());
    let summary = if let Some(error) = &s.rest.update_error {
        error.clone()
    } else if s.rest.update_has_run() {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| {
                i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
            });
        crate::update_run::update_run_summary(&update_rows, now)
    } else if behind > 0 {
        format!("{behind} machines can update")
    } else {
        "Check for updates on your machines.".to_owned()
    };
    let follow_control = match st.follow_updates {
        Some(on) => switch(
            "machines-follow-updates",
            on.into(),
            t,
            move |s: &mut State| {
                let next = !on;
                if s.rest
                    .queue_machine(crate::machines_rpc::MachineAction::SetFollowUpdates(next))
                {
                    s.settings.follow_updates = Some(next);
                }
            },
        ),
        None => el()
            .key("machines-follow-updates".to_owned())
            .role("switch")
            .label("machines-follow-updates".to_owned())
            .size(32.0, 20.0)
            .radius(10.0)
            .fill(if t.dark {
                hue(0x004A_4A4A)
            } else {
                hue(0x00D4_D4D4)
            })
            .child(
                el().size(16.0, 16.0)
                    .radius(8.0)
                    .fill(Color::WHITE.alpha(0.55))
                    .absolute(2.0, 2.0),
            ),
    };
    // Announcer (v1 machine-updates-announcer): the
    // summary/row lines are plain text, this polite
    // live region is their single spoken source. It
    // sits outside the section card so no divider
    // paints for it.
    sections.push(
        el().key("machine-updates-announcer")
            .role("status")
            .live_region(LiveRegion::Polite)
            .label(crate::update_run::machine_updates_spoken(
                &update_rows,
                &summary,
            ))
            .size(0.0, 0.0),
    );
    let mut update_section_rows = vec![setting_row("", &summary, el(), t)];
    for update_row in update_rows {
        use crate::update_run::UpdatePhase;
        let failed = update_row.phase == UpdatePhase::Failed;
        let text = if failed {
            format!("Failed: {}", update_row.text)
        } else {
            update_row.text.clone()
        };
        let mut text_col = col()
            .grow(1.0)
            .shrink()
            .gap(3.0)
            .child(
                label(&update_row.name, 14.0, 500.0, t.text)
                    .font(font(14.0, 500.0).lh(21.0))
                    .truncate(),
            )
            .child(
                label(&text, 13.0, 400.0, if failed { t.red } else { t.dim(0.57) })
                    .font(font(13.0, 400.0).lh(20.0))
                    .wrap(),
            );
        if update_row.phase == UpdatePhase::Downloading
            && let Some(progress) = update_row.progress
        {
            text_col = text_col.child(
                el().label(format!("Download {progress:.0}%"))
                    .w(160.0)
                    .h(3.0)
                    .radius(2.0)
                    .fill(t.wash(0.10))
                    .child(
                        #[expect(
                            clippy::cast_possible_truncation,
                            reason = "download percent clamped to 0-100 before scaling to the 160px bar"
                        )]
                        el().w((160.0 * progress.clamp(0.0, 100.0) / 100.0) as f32)
                            .h(3.0)
                            .radius(2.0)
                            .fill(t.dim(0.57)),
                    ),
            );
        }
        let version = if update_row.phase.is_updating()
            && let Some(target) = &update_row.target_version
        {
            format!("{} → {target}", update_row.current_version)
        } else {
            update_row.current_version.clone()
        };
        let mut painted = row()
            .key(format!("update-result-{}", update_row.machine_id))
            .items_center()
            .gap(12.0)
            .pl(19.0)
            .pr(19.0)
            .pt(10.0)
            .pb(10.0)
            .child(
                el().w(12.0)
                    .center()
                    .child(if update_row.phase == UpdatePhase::Updated {
                        icon(&CHECK, 12.0).color(t.green)
                    } else {
                        el().size(7.0, 7.0).radius(3.5).fill(if failed {
                            t.red
                        } else if update_row.phase.is_updating() {
                            hue(0x00D9_8A2E)
                        } else {
                            t.dim(0.35)
                        })
                    }),
            )
            .child(text_col)
            .child(label(&version, 13.0, 400.0, t.dim(0.62)));
        if failed {
            let machine_id = update_row.machine_id;
            painted = painted.child(button(
                &format!("update-retry-{machine_id}"),
                "Retry",
                t,
                move |s: &mut State| {
                    s.rest
                        .queue_machine(crate::machines_rpc::MachineAction::RetryUpdate {
                            machine_id: machine_id.clone(),
                        });
                },
            ));
        }
        update_section_rows.push(painted);
    }
    update_section_rows.push(setting_row(
        "Keep all machines on the same version",
        "A machine updates itself, once it is idle, when another one runs a newer version. A deb or rpm install shows the command to run instead.",
        follow_control,
        t,
    ));
    sections.push(section_trailing(
        "Updates",
        Some(if s.rest.update_busy || update_active {
            disabled_button("machines-update-all", "Update all machines", t)
        } else {
            button(
                "machines-update-all",
                "Update all machines",
                t,
                |s: &mut State| {
                    s.rest
                        .queue_machine(crate::machines_rpc::MachineAction::UpdateAll);
                },
            )
        }),
        update_section_rows,
        t,
    ));
    let mut rows = Vec::new();
    if let Some(on) = st.keep_reachable {
        rows.push(setting_row(
            "Keep this machine reachable when Koko is closed",
            if on {
                "Koko starts in the background when you sign in, so your other machines reach this one with the app closed."
            } else {
                "Your other machines reach this one only while Koko is open."
            },
            switch(
                "machines-keep-reachable",
                on.into(),
                t,
                move |s: &mut State| {
                    let next = !on;
                    // Single-flight: a dropped press (another
                    // mutation flying) leaves the switch as
                    // the daemon last reported it.
                    if s.rest.queue_machine(
                        crate::machines_rpc::MachineAction::SetKeepReachable(next),
                    ) {
                        s.settings.keep_reachable = Some(next);
                    }
                },
            ),
            t,
        ));
    }
    if let Some(on) = st.keep_network_data {
        rows.push(setting_row(
            "Keep network data",
            "Keep cached project and thread lists from your other machines on this computer.",
            switch(
                "machines-keep-network-data",
                on.into(),
                t,
                move |s: &mut State| {
                    let next = !on;
                    s.settings.keep_network_data = Some(next);
                    s.settings.patch(
                        "network.keep_network_data",
                        if next { "true" } else { "false" },
                    );
                },
            ),
            t,
        ));
    }
    // Check the network (v1 Your-network doctor row): Run
    // check queues `network.doctor`, busy while it flies;
    // results stay below the row until the next check. A
    // refused check settles as the pane problem (v1 toast).
    rows.push(setting_row(
        "Check the network",
        "Looks at Tailscale, the pairing and each machine, and says what to fix.",
        if s.rest.doctor_busy {
            disabled_button("machines-doctor", "Run check", t)
        } else {
            button("machines-doctor", "Run check", t, |s: &mut State| {
                s.rest
                    .queue_machine(crate::machines_rpc::MachineAction::Doctor);
            })
        },
        t,
    ));
    if let Some(results) = machines_doctor_results(s, t) {
        rows.push(results);
    }
    // Filter trigger label as the section accessory when
    // several machines exist (v1 MachineFilter label; the
    // chosen filter itself is set from the sidebar menu).
    let accessory = if s.rest.machines.len() > 1 {
        let rows: Vec<(&str, &str)> = s
            .rest
            .machines
            .iter()
            .map(|m| (m.id.as_str(), m.name.as_str()))
            .collect();
        Some(label(
            &crate::machines_rpc::filter_label(&rows, st.machine_filter.as_deref()),
            13.0,
            400.0,
            t.dim(0.62),
        ))
    } else {
        None
    };
    sections.push(section_trailing("Your network", accessory, rows, t));
    sections
}

fn pane(s: &State, t: Tokens) -> Vec<El> {
    match TABS[s.settings.tab.min(TABS.len() - 1)].id {
        "general" => general_pane(s, t),
        "appearance" => appearance_pane(s, t),
        "notifications" => notifications_pane(s, t),
        "keyboard" => keyboard_pane(s, t),
        "memory" => crate::pals_memory::pane(s, t),
        "agents" => agents_pane(s, t),
        "devices" => devices_pane(s, t),
        "accounts" => accounts_pane(s, t),
        "tools" => tools_pane(s, t),
        "projects" => projects_pane(s, t),
        "machines" => machines_sections(s, t),
        "storage" => storage_pane(s, t),
        id => generic_pane(s, t, id),
    }
}

/// Agent-providers sub-pages (v1 AGENT_PAGES segmented,
/// fill): Agents / Models / Behavior / Coordinator /
/// Updates. Opens on Agents.
fn agent_pages(s: &State, t: Tokens) -> El {
    const PAGES: [&str; 5] = ["Agents", "Models", "Behavior", "Coordinator", "Updates"];
    let mut track = row()
        .key("agent-page")
        .h(28.0)
        .items_center()
        .padding(2.0)
        .gap(2.0)
        .radius(9.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.05 }));
    for (i, name) in PAGES.iter().enumerate() {
        let on = i == s.settings.agent_page;
        track = track.child(
            row()
                .key(format!("agent-page-{i}"))
                .role("button")
                .label((*name).to_owned())
                .a11y_selected(on)
                .h(24.0)
                .grow(1.0)
                .center()
                .radius(7.0)
                // v1 kit Segmented: accent-tint thumb
                // (light .12 / dark .18), accent-fg label;
                // dark reads lime, light pale blue.
                .fill(if on {
                    accent(t).alpha(if t.dark { 0.18 } else { 0.12 })
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.04))
                .on_press(move |s: &mut State| {
                    s.settings.agent_page = i;
                    s.settings.select_menu = None;
                })
                .child(label(
                    name,
                    13.0,
                    500.0,
                    if on { accent_fg(t) } else { t.dim(0.68) },
                )),
        );
    }
    track
}

/// Whole settings page inside the card (nav + content pane).
pub fn view(s: &State, t: Tokens) -> El {
    let tab = &TABS[s.settings.tab.min(TABS.len() - 1)];
    // ml-2: centred 680 column rounds 1px right of the
    // 49fe014 refs (card border x451 vs ref x450).
    let mut column = col().w(680.0).pt(27.0).ml(-2.0);
    let mut title_row = row()
        .items_center()
        .child(label(tab.label, 28.0, 600.0, t.text).grow(1.0));
    if tab.id == "accounts" {
        // v1 Add account carries the accounts glyph and
        // sits 3px above the title centre line.
        title_row = title_row.child(
            row()
                .key("accounts-add")
                .role("button")
                .label("Add account")
                .h(28.0)
                .items_center()
                .gap(6.0)
                .px(12.0)
                .mb(6.0)
                .radius(8.0)
                .fill(t.wash(if t.dark { 0.075 } else { 0.05 }))
                .hover(t.wash(0.09))
                .on_press(|s: &mut State| s.features.open_account_sheet(None, None, false, None))
                .child(icon(&USERS, 14.0).color(t.pack(0x00FF_8DB6)))
                .child(label("Add account", 13.0, 500.0, t.text)),
        );
    }
    let mut heading = col()
        .gap(if tab.id == "agents" || tab.id == "appearance" {
            15.0
        } else {
            11.0
        })
        .pb(if tab.id == "appearance" {
            24.0
        } else if tab.id == "agents" {
            20.0
        } else if tab.desc.is_empty() {
            33.0
        } else {
            35.0
        })
        .child(title_row);
    if tab.id == "agents" {
        // v1 agent-page header: title + fill segmented
        // (Agents opens first), no description line.
        heading = heading.child(agent_pages(s, t));
    } else if !tab.desc.is_empty() {
        heading = heading.child(label(tab.desc, 14.0, 400.0, t.dim(0.57)).wrap());
    }
    if tab.id == "appearance" {
        // v1 8b581ff: page segmented under the heading.
        heading = heading.child(appearance_pages(s, t));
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
        // Scroll viewport stops above the shell's
        // bottom frame line (ref y811), which the
        // pane card otherwise paints over.
        .pb(1.0)
        .min_h(0.0)
        .items_center()
        .fill(t.content)
        .corners([0.0, 12.0, 12.0, 0.0])
        .border_sides([0.6, 0.6, 0.6, 0.0], t.page_edge())
        .child(column.scroll(ScrollSpec::default()).shrink().min_h(0.0));
    row()
        .key("page-settings")
        .grow(1.0)
        .h_full()
        .child(nav(s, t))
        .child(content)
}

/// One MCP gateway server (`McpGatewayServer` subset the
/// Tools pane paints/edits; `raw` is the daemon's server
/// object verbatim for toggle saves).
#[derive(Debug, Clone, PartialEq)]
pub struct McpServer {
    pub name: String,
    pub enabled: bool,
    pub kind: String,
    pub command: String,
    pub args: Vec<String>,
    pub cwd: String,
    pub url: String,
    /// Env (stdio) / headers (http), daemon order.
    pub values: Vec<(String, Option<String>, bool)>,
    pub projects: Option<Vec<String>>,
    pub harnesses: Option<Vec<String>>,
    pub threads: Option<Vec<String>>,
    pub process: String,
    pub keep_running: bool,
    pub raw: serde_json::Value,
}

/// One server + its live status (`McpGatewayServerView`).
#[derive(Debug, Clone, PartialEq)]
pub struct McpEntry {
    pub server: McpServer,
    pub state: String,
    pub problem: Option<String>,
    pub tools: usize,
    pub omitted: usize,
    pub missing_secrets: Vec<String>,
    pub missing_variables: Vec<String>,
    pub stopped_idle: bool,
    pub per_thread: bool,
}

/// `mcp_gateway.get` view.
#[derive(Debug, Clone, PartialEq)]
pub struct McpView {
    pub enabled: bool,
    pub servers: Vec<McpEntry>,
    pub max_servers: usize,
}

/// A server found in an agent's own settings.
#[derive(Debug, Clone, PartialEq)]
pub struct McpFound {
    pub harness: String,
    pub name: String,
    pub server: McpServer,
    pub added: bool,
}

fn parse_mcp_server(v: &serde_json::Value) -> McpServer {
    let text = |value: &serde_json::Value, k: &str| {
        value
            .get(k)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let list = |value: &serde_json::Value, k: &str| {
        value
            .get(k)
            .and_then(serde_json::Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(serde_json::Value::as_str)
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
    };
    let transport = v.get("transport").cloned().unwrap_or_default();
    let kind = text(&transport, "kind");
    let values_obj = transport
        .get(if kind == "http" { "headers" } else { "env" })
        .and_then(serde_json::Value::as_object);
    let values = values_obj
        .map(|map| {
            map.iter()
                .map(|(key, value)| {
                    (
                        key.clone(),
                        value
                            .get("value")
                            .and_then(serde_json::Value::as_str)
                            .map(str::to_owned),
                        value
                            .get("secret")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(false),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let scope = v.get("scope").cloned().unwrap_or_default();
    McpServer {
        name: text(v, "name"),
        enabled: v.get("enabled").and_then(serde_json::Value::as_bool) != Some(false),
        kind,
        command: text(&transport, "command"),
        args: list(&transport, "args").unwrap_or_default(),
        cwd: text(&transport, "cwd"),
        url: text(&transport, "url"),
        values,
        projects: list(&scope, "projects"),
        harnesses: list(&scope, "harnesses"),
        threads: list(&scope, "threads"),
        process: {
            let process = text(v, "process");
            if process.is_empty() {
                "auto".to_owned()
            } else {
                process
            }
        },
        keep_running: v
            .get("keep_running")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
        raw: v.clone(),
    }
}

fn parse_mcp_view(v: &serde_json::Value) -> McpView {
    let servers = v
        .get("servers")
        .and_then(serde_json::Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| {
                    let status = row.get("status").cloned().unwrap_or_default();
                    let names = |k: &str| {
                        status
                            .get(k)
                            .and_then(serde_json::Value::as_array)
                            .map(|items| {
                                items
                                    .iter()
                                    .filter_map(serde_json::Value::as_str)
                                    .map(str::to_owned)
                                    .collect()
                            })
                            .unwrap_or_default()
                    };
                    let count = |k: &str| {
                        status
                            .get(k)
                            .and_then(serde_json::Value::as_array)
                            .map_or(0, Vec::len)
                    };
                    McpEntry {
                        server: parse_mcp_server(
                            row.get("server").unwrap_or(&serde_json::Value::Null),
                        ),
                        state: status
                            .get("state")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or("unknown")
                            .to_owned(),
                        problem: status
                            .get("problem")
                            .and_then(serde_json::Value::as_str)
                            .filter(|text| !text.is_empty())
                            .map(str::to_owned),
                        tools: count("tools"),
                        omitted: count("omitted_tools"),
                        missing_secrets: names("missing_secrets"),
                        missing_variables: names("missing_variables"),
                        stopped_idle: status
                            .get("stopped_idle")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(false),
                        per_thread: row
                            .get("per_thread")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(false),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    McpView {
        enabled: v
            .get("enabled")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
        servers,
        max_servers: v
            .get("max_servers")
            .and_then(serde_json::Value::as_u64)
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(30),
    }
}

/// Mini theme preview (v1 `MiniPreview`): sidebar + content
/// bars and accent/semantic chips from the seed.
fn theme_mini_preview(def: &crate::theme::ThemeDef) -> El {
    let step = if def.variant.is_dark() {
        0xFF_FFFF
    } else {
        0x00_0000
    };
    let sidebar = crate::theme::mix(def.surface, step, 0.05);
    let card = crate::theme::mix(def.surface, step, 0.09);
    let bar = |h: f32, w: f32, rgb: u32, a: f32| el().h(h).w(w).radius(2.0).fill(hue(rgb).alpha(a));
    row()
        .h(88.0)
        .radius(10.0)
        .clip_rounded(10.0)
        .fill(hue(def.surface))
        .border(1.0, hue(crate::theme::mix(def.surface, def.ink, 0.16)))
        .child(
            col()
                .w(120.0)
                .padding(10.0)
                .gap(6.0)
                .fill(hue(sidebar))
                .child(bar(5.0, 72.0, def.accent, 1.0))
                .child(bar(4.0, 88.0, def.ink, 0.35))
                .child(bar(4.0, 64.0, def.ink, 0.25)),
        )
        .child(
            col()
                .grow(1.0)
                .padding(12.0)
                .gap(7.0)
                .child(bar(6.0, 150.0, def.ink, 0.85))
                .child(bar(4.0, 240.0, def.ink, 0.45))
                .child(
                    row()
                        .items_center()
                        .gap(6.0)
                        .mt(4.0)
                        .child(el().size(52.0, 18.0).radius(5.0).fill(hue(def.accent)))
                        .child(el().size(34.0, 18.0).radius(5.0).fill(hue(card)))
                        .child(bar(6.0, 16.0, def.diff_added, 1.0))
                        .child(bar(6.0, 16.0, def.diff_removed, 1.0)),
                ),
        )
}

/// Boxed text field for the studio sheet (v1 kit TextField).
#[expect(
    clippy::too_many_arguments,
    reason = "field paint inputs mirror v1 TextField props"
)]
fn theme_text(
    edit: &TextEdit,
    key: &str,
    label_text: &str,
    placeholder: &str,
    width: f32,
    mono: On,
    invalid: On,
    t: Tokens,
    on_edit: impl Fn(&mut State) -> &mut TextEdit + 'static,
) -> El {
    let mut input = text_input(
        edit,
        if mono == On::Yes {
            font(13.0, 400.0).mono()
        } else {
            font(13.0, 400.0)
        },
    );
    input = input.single_line();
    row()
        .w(width)
        .h(32.0)
        .items_center()
        .px(10.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
        .border(
            1.0,
            if invalid == On::Yes {
                t.red
            } else {
                t.wash(0.09)
            },
        )
        .child(
            input
                .key(key.to_owned())
                .label(label_text.to_owned())
                .color(t.text)
                .placeholder(placeholder.to_owned(), t.dim(0.4))
                .on_edit(on_edit)
                .grow(1.0)
                .shrink(),
        )
}

/// A slider drag value as a stored percent/boost: the
/// drag fraction already clamps it to the slider range.
fn slider_u8(value: f32) -> u8 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "slider drag clamps to 0..=max first"
    )]
    let clamped = value.round().clamp(0.0, 200.0) as u8;
    clamped
}

/// Delay as a 0-based slider value (offset by the v1
/// minimum, exact in f32 at these magnitudes).
fn autosave_slider_value(ms: u32) -> f32 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "delay is at most 10000, exact in f32"
    )]
    let value = (ms - crate::dock::AUTOSAVE_MIN_MS) as f32;
    value
}

/// v1 EditorSection value label: `2 s`, `0.5 s`, `10 s`.
fn autosave_delay_label(ms: u32) -> String {
    if ms.is_multiple_of(1000) {
        format!("{} s", ms / 1000)
    } else {
        format!("{}.5 s", ms / 1000)
    }
}

/// Slider (v1 kit Slider): 220 track, accent fill, thumb,
/// value label trailing. Drag reports 0..=max.
fn theme_slider(
    key: &str,
    label_text: &str,
    value: f32,
    max: f32,
    value_label: String,
    t: Tokens,
    on_value: impl Fn(&mut State, f32) + 'static,
) -> El {
    let frac = (value / max).clamp(0.0, 1.0);
    row()
        .items_center()
        .gap(8.0)
        .child(
            row()
                .key(key.to_owned())
                .role("slider")
                .label(label_text.to_owned())
                .w(220.0)
                .h(20.0)
                .items_center()
                .on_drag(
                    move |s: &mut State, drag: &mut rune::Drag, _tx: &mut rune::Tx| {
                        on_value(s, (drag.x / 220.0).clamp(0.0, 1.0) * max);
                    },
                )
                .child(
                    row()
                        .w(220.0)
                        .h(4.0)
                        .radius(2.0)
                        .fill(t.wash(0.14))
                        .child(el().w(220.0 * frac).h(4.0).radius(2.0).fill(accent(t))),
                )
                .child(
                    // Knob rides the fill end: pulled back
                    // over the 220px track by negative margin
                    // (no absolute positioning in this tree).
                    el().size(14.0, 14.0)
                        .radius(7.0)
                        .ml(220.0 * frac - 227.0)
                        .mr(213.0 - 220.0 * frac)
                        .fill(t.text)
                        .border(1.0, t.wash(0.2)),
                ),
        )
        .child(label(&value_label, 12.0, 400.0, t.dim(0.62)).w(36.0))
}

/// One studio color field (v1 `ColorField`): label, swatch
/// toggle, hex entry; expanded quick swatches + HSL sliders.
fn theme_color_field(s: &State, index: usize, name: &'static str, t: Tokens) -> El {
    let Some(sheet) = &s.settings.theme_sheet else {
        return el().size(0.0, 0.0);
    };
    let def = sheet.draft_def();
    let value = def.colors()[index];
    let field = sheet.hex.get(index).cloned().unwrap_or_default();
    let text = field.text.trim();
    let with_hash = if text.starts_with('#') || text.is_empty() {
        text.to_owned()
    } else {
        format!("#{text}")
    };
    let invalid = crate::theme::parse_hex6(&with_hash).is_none();
    let open = sheet.open_color == Some(index);
    let test_id = [
        "theme-color-surface",
        "theme-color-ink",
        "theme-color-accent",
        "theme-color-added",
        "theme-color-removed",
        "theme-color-skill",
    ][index];
    let mut col_el = col().gap(6.0).child(
        row()
            .items_center()
            .gap(12.0)
            .child(label(name, 13.0, 500.0, t.text).grow(1.0))
            .child(
                el().key(format!("{test_id}-swatch"))
                    .role("button")
                    .label(format!("Adjust {name} color"))
                    .a11y_selected(open)
                    .size(24.0, 24.0)
                    .radius(6.0)
                    .fill(hue(value))
                    .border(1.0, if open { accent(t) } else { t.wash(0.24) })
                    .on_press(move |s: &mut State| {
                        if let Some(sheet) = &mut s.settings.theme_sheet {
                            sheet.open_color = if sheet.open_color == Some(index) {
                                None
                            } else {
                                Some(index)
                            };
                        }
                    }),
            )
            .child(theme_text(
                &field,
                test_id,
                &format!("{name} hex color"),
                "#151515",
                92.0,
                On::Yes,
                invalid.into(),
                t,
                move |s: &mut State| match &mut s.settings.theme_sheet {
                    Some(sheet) => {
                        if index >= sheet.hex.len() {
                            sheet.hex.resize(index + 1, TextEdit::default());
                        }
                        &mut sheet.hex[index]
                    }
                    None => &mut s.settings.query,
                },
            )),
    );
    if open {
        const QUICK: [u32; 12] = [
            0xD8F795, 0x526D28, 0x151515, 0xF1F0EA, 0x0169CC, 0xCBA6F7, 0x7AA2F7, 0xFF79C6,
            0x40C977, 0xFA423E, 0xE6B450, 0x88C0D0,
        ];
        let mut swatches = row().gap(6.0).items_center();
        for rgb in QUICK {
            swatches = swatches.child(
                el().key(format!("{test_id}-quick-{rgb:06x}"))
                    .role("button")
                    .label(format!("Pick {}", crate::theme::hex_string(rgb)))
                    .a11y_selected(value == rgb)
                    .size(18.0, 18.0)
                    .radius(4.0)
                    .fill(hue(rgb))
                    .border(
                        if value == rgb { 2.0 } else { 1.0 },
                        if value == rgb {
                            accent(t)
                        } else {
                            t.wash(0.16)
                        },
                    )
                    .on_press(move |s: &mut State| {
                        if let Some(sheet) = &mut s.settings.theme_sheet {
                            sheet.set_color(index, rgb);
                        }
                    }),
            );
        }
        let (h, sat, light) = crate::theme::hex_to_hsl(value);
        let hsl_row = |label_text: &'static str,
                       key: String,
                       value: f32,
                       max: f32,
                       value_label: String,
                       pick: fn(u16, u8, u8, f32) -> u32| {
            row()
                .items_center()
                .gap(8.0)
                .child(label(label_text, 11.0, 400.0, t.dim(0.62)).w(64.0))
                .child(theme_slider(
                    &key,
                    &format!("{name} {}", label_text.to_lowercase()),
                    value,
                    max,
                    value_label,
                    t,
                    move |s: &mut State, next: f32| {
                        if let Some(sheet) = &mut s.settings.theme_sheet {
                            let current = sheet.draft_def().colors()[index];
                            let (h, sat, light) = crate::theme::hex_to_hsl(current);
                            sheet.set_color(index, pick(h, sat, light, next));
                        }
                    },
                ))
        };
        col_el = col_el.child(
            col()
                .gap(8.0)
                .padding(10.0)
                .radius(8.0)
                .fill(t.wash(0.04))
                .border(1.0, t.border_light())
                .child(swatches)
                .child(hsl_row(
                    "Hue",
                    format!("{test_id}-hue"),
                    f32::from(h),
                    360.0,
                    format!("{h}°"),
                    |_, sat, light, next| {
                        #[expect(
                            clippy::cast_possible_truncation,
                            clippy::cast_sign_loss,
                            reason = "slider value clamped to 0..=360"
                        )]
                        crate::theme::hsl_to_hex(next.round() as u16, sat, light)
                    },
                ))
                .child(hsl_row(
                    "Saturation",
                    format!("{test_id}-saturation"),
                    f32::from(sat),
                    100.0,
                    format!("{sat}%"),
                    |h, _, light, next| {
                        #[expect(
                            clippy::cast_possible_truncation,
                            clippy::cast_sign_loss,
                            reason = "slider value clamped to 0..=100"
                        )]
                        crate::theme::hsl_to_hex(h, next.round() as u8, light)
                    },
                ))
                .child(hsl_row(
                    "Lightness",
                    format!("{test_id}-lightness"),
                    f32::from(light),
                    100.0,
                    format!("{light}%"),
                    |h, sat, _, next| {
                        #[expect(
                            clippy::cast_possible_truncation,
                            clippy::cast_sign_loss,
                            reason = "slider value clamped to 0..=100"
                        )]
                        crate::theme::hsl_to_hex(h, sat, next.round() as u8)
                    },
                )),
        );
    }
    col_el
}

/// Theme studio sheet (v1 `ThemeStudioSheet`, width 480):
/// editor with live preview, or the import body. Hosted as
/// a right-docked panel over a scrim like the tools sheet.
fn theme_sheet_view(s: &State, t: Tokens) -> Option<El> {
    let sheet = s.settings.theme_sheet.as_ref()?;
    let (title, desc) = if sheet.import {
        (
            "Import theme".to_owned(),
            "Supports Koko codes, Codex codes, VS Code JSON, Zed JSON, Ghostty, and Base16."
                .to_owned(),
        )
    } else if sheet.is_new {
        (
            "Create custom theme".to_owned(),
            "Changes preview live on this window until you save or cancel.".to_owned(),
        )
    } else {
        (
            format!("Edit {}", sheet.initial_name),
            "Changes preview live on this window until you save or cancel.".to_owned(),
        )
    };
    let mut body = col().px(24.0).pt(4.0).pb(24.0).gap(16.0);
    let mut footer = row().items_center().gap(8.0).px(24.0).py(16.0);
    if sheet.import {
        let parsed = if sheet.import_text.text.trim().is_empty() {
            None
        } else {
            Some(crate::theme::import_text_full(&sheet.import_text.text))
        };
        body = body.child(
            col()
                .gap(14.0)
                .child(
                    row().justify_end().child(
                        row()
                            .key("theme-import-file")
                            .role("button")
                            .label("Choose file…".to_owned())
                            .h(28.0)
                            .items_center()
                            .px(12.0)
                            .radius(8.0)
                            .fill(t.wash(if t.dark { 0.075 } else { 0.05 }))
                            .hover(t.wash(0.09))
                            .on_press(|_: &mut State, tx: &mut rune::Tx| {
                                let options = rune::FileDialogOptions {
                                    title: "Choose theme file".into(),
                                    ..Default::default()
                                };
                                tx.open_files(options, |s: &mut State, result, _| match result {
                                    Ok(Some(files)) => {
                                        if let Some(path) = files.first() {
                                            match std::fs::read_to_string(path) {
                                                Ok(content) => {
                                                    if let Some(sheet) = &mut s.settings.theme_sheet
                                                    {
                                                        sheet.import_text = TextEdit::new(&content);
                                                        sheet.error = None;
                                                    }
                                                }
                                                Err(_) => {
                                                    if let Some(sheet) = &mut s.settings.theme_sheet
                                                    {
                                                        sheet.error = Some(
                                                            "Could not read the selected file."
                                                                .to_owned(),
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    Ok(None) => {}
                                    Err(_) => {
                                        if let Some(sheet) = &mut s.settings.theme_sheet {
                                            sheet.error = Some(
                                                "Could not read the selected file.".to_owned(),
                                            );
                                        }
                                    }
                                });
                            })
                            .child(label("Choose file…", 13.0, 500.0, t.text)),
                    ),
                )
                .child(
                    row()
                        .h(132.0)
                        .px(10.0)
                        .py(8.0)
                        .radius(8.0)
                        .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
                        .border(1.0, t.wash(0.09))
                        .child(
                            text_input(&sheet.import_text, font(13.0, 400.0).mono())
                                .key("theme-import-text".to_owned())
                                .label("Theme source".to_owned())
                                .color(t.text)
                                .placeholder(
                                    "Paste koko-theme-v1:..., codex-theme-v1:..., VS Code JSON, Zed JSON, or Ghostty config"
                                        .to_owned(),
                                    t.dim(0.4),
                                )
                                .on_edit(|s: &mut State| match &mut s.settings.theme_sheet {
                                    Some(sheet) => &mut sheet.import_text,
                                    None => &mut s.settings.query,
                                })
                                .grow(1.0)
                                .shrink(),
                        ),
                ),
        );
        match &parsed {
            Some(Ok(imported)) => {
                let def = &imported.def;
                let mut preview = def.clone();
                let override_name = sheet.import_name.text.trim();
                if !override_name.is_empty() {
                    preview.name = override_name.to_owned();
                }
                // Low-contrast warnings (v1 import sheet):
                // headline + per-token lines between the
                // preview and the name row; import still
                // commits.
                let warnings = def.contrast_warnings();
                let mut preview_col = col()
                    .gap(10.0)
                    .child(label(&imported.detected_line(), 12.0, 400.0, t.dim(0.62)))
                    .child(theme_mini_preview(&preview));
                if !warnings.is_empty() {
                    let mut block = col()
                        .key("theme-import-contrast")
                        .role("status")
                        .gap(2.0)
                        .child(label(
                            &crate::theme::contrast_warning_headline(warnings.len()),
                            12.0,
                            500.0,
                            hue(0x00D9_7706),
                        ));
                    for warning in &warnings {
                        block = block.child(label(&warning.line(), 12.0, 400.0, t.dim(0.62)));
                    }
                    preview_col = preview_col.child(block);
                }
                body = body.child(
                    preview_col.child(
                        row()
                            .items_center()
                            .gap(12.0)
                            .child(label("Name", 13.0, 500.0, t.text).grow(1.0))
                            .child(theme_text(
                                &sheet.import_name,
                                "theme-import-name",
                                "Imported theme name",
                                &def.name,
                                240.0,
                                On::No,
                                On::No,
                                t,
                                |s: &mut State| match &mut s.settings.theme_sheet {
                                    Some(sheet) => &mut sheet.import_name,
                                    None => &mut s.settings.query,
                                },
                            )),
                    ),
                );
            }
            Some(Err(error)) => {
                body = body.child(label(error, 12.0, 400.0, t.red).wrap());
            }
            None => {}
        }
        if let Some(error) = &sheet.error {
            body = body.child(label(error, 12.0, 400.0, t.red).wrap());
        }
        let can_import = matches!(parsed, Some(Ok(_)));
        footer = footer
            .child(el().grow(1.0))
            .child(button(
                "theme-import-cancel",
                "Cancel",
                t,
                |s: &mut State| {
                    s.settings.theme_sheet = None;
                },
            ))
            .child(
                primary_btn("theme-import-submit", "Import theme", t, |s: &mut State| {
                    if let Some(notice) = s.settings.commit_theme_import() {
                        s.rest.notice = Some(notice);
                    }
                })
                .opacity(if can_import { 1.0 } else { 0.45 }),
            );
    } else {
        let def = sheet.draft_def();
        let ratio = crate::theme::contrast(def.ink, def.surface);
        let grade = if ratio >= 7.0 {
            "AAA"
        } else if ratio >= 4.5 {
            "AA"
        } else {
            "Low"
        };
        let grade_color = if ratio >= 4.5 {
            t.green
        } else {
            hue(0x00D9_7706)
        };
        let copy_def = def.clone();
        let mut fields = col().gap(12.0);
        for (index, name) in [
            "Background",
            "Text",
            "Accent",
            "Added / Diff +",
            "Removed / Diff -",
            "Highlight",
        ]
        .iter()
        .enumerate()
        {
            fields = fields.child(theme_color_field(s, index, name, t));
        }
        body = body
            .child(theme_mini_preview(&def))
            .child(
                row()
                    .items_center()
                    .gap(12.0)
                    .child(label("Name", 13.0, 500.0, t.text).grow(1.0))
                    .child(theme_text(
                        &sheet.name,
                        "theme-studio-name",
                        "Theme name",
                        "My Koko theme",
                        240.0,
                        On::No,
                        On::No,
                        t,
                        |s: &mut State| match &mut s.settings.theme_sheet {
                            Some(sheet) => &mut sheet.name,
                            None => &mut s.settings.query,
                        },
                    )),
            )
            .child(
                row()
                    .items_center()
                    .gap(12.0)
                    .child(label("Base mode", 13.0, 500.0, t.text).grow(1.0))
                    .child(segmented(
                        "theme-studio-variant",
                        &["Dark", "Light"],
                        usize::from(!def.variant.is_dark()),
                        t,
                        |s, i| {
                            if let Some(sheet) = &mut s.settings.theme_sheet {
                                sheet.draft.variant = if i == 0 {
                                    crate::theme::Variant::Dark
                                } else {
                                    crate::theme::Variant::Light
                                };
                            }
                        },
                    )),
            )
            .child(
                row()
                    .items_center()
                    .gap(12.0)
                    .pt(4.0)
                    .border_sides([1.0, 0.0, 0.0, 0.0], t.border_light())
                    .child(
                        label(
                            &format!("Text contrast: {ratio:.1}:1 ({grade})"),
                            12.0,
                            400.0,
                            grade_color,
                        )
                        .grow(1.0),
                    )
                    .child(ghost_btn(
                        "theme-studio-copy-code",
                        "Copy code",
                        t.dim(0.8),
                        t,
                        move |s: &mut State| {
                            let bg = s.settings.backgrounds.get(copy_def.variant).clone();
                            match crate::copy_file::write_clipboard_text(
                                &copy_def.share_string_with(Some(&bg)),
                            ) {
                                Ok(()) => {
                                    s.rest.notice = Some("Theme share code copied.".to_owned());
                                }
                                Err(_) => {
                                    if let Some(sheet) = &mut s.settings.theme_sheet {
                                        sheet.error =
                                            Some("Could not copy to the clipboard.".to_owned());
                                    }
                                }
                            }
                        },
                    )),
            )
            .child(fields)
            .child(
                row()
                    .items_center()
                    .gap(12.0)
                    .pt(6.0)
                    .border_sides([1.0, 0.0, 0.0, 0.0], t.border_light())
                    .child(label("Contrast", 13.0, 500.0, t.text).grow(1.0))
                    .child(theme_slider(
                        "theme-studio-contrast",
                        "Theme contrast",
                        f32::from(def.contrast),
                        100.0,
                        format!("{}%", def.contrast),
                        t,
                        |s: &mut State, next: f32| {
                            if let Some(sheet) = &mut s.settings.theme_sheet {
                                #[expect(
                                    clippy::cast_possible_truncation,
                                    clippy::cast_sign_loss,
                                    reason = "slider value clamped to 0..=100"
                                )]
                                let contrast = next.round() as u8;
                                sheet.draft.contrast = contrast;
                            }
                        },
                    )),
            );
        if let Some(error) = &sheet.error {
            body = body.child(label(error, 12.0, 400.0, t.red).wrap());
        }
        if !sheet.is_new {
            footer = footer.child(ghost_btn(
                "theme-studio-delete",
                "Delete",
                t.red,
                t,
                |s: &mut State| {
                    if let Some(notice) = s.settings.delete_theme_sheet() {
                        s.rest.notice = Some(notice);
                    }
                },
            ));
        }
        footer = footer
            .child(el().grow(1.0))
            .child(button(
                "theme-studio-cancel",
                "Cancel",
                t,
                |s: &mut State| {
                    s.settings.theme_sheet = None;
                },
            ))
            .child(primary_btn(
                "theme-studio-save",
                "Save theme",
                t,
                |s: &mut State| {
                    if let Some(notice) = s.settings.save_theme_sheet() {
                        s.rest.notice = Some(notice);
                    }
                },
            ));
    }
    let panel = col()
        .key("theme-studio-sheet")
        .w(480.0)
        .h_full()
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(8.0, 40.0, Color::BLACK.alpha(0.25))
        .child(
            row()
                .px(24.0)
                .pt(24.0)
                .pb(12.0)
                .gap(12.0)
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(8.0)
                        .child(label(&title, 20.0, 600.0, t.text))
                        .child(label(&desc, 14.0, 400.0, t.dim(0.62)).wrap()),
                )
                .child(
                    el().key("theme-studio-close")
                        .role("button")
                        .label("Close".to_owned())
                        .size(32.0, 32.0)
                        .radius(8.0)
                        .center()
                        .hover(t.wash(0.05))
                        .on_press(|s: &mut State| s.settings.theme_sheet = None)
                        .child(label("×", 20.0, 400.0, t.dim(0.62))),
                ),
        )
        .child(
            body.scroll(ScrollSpec::default())
                .shrink()
                .min_h(0.0)
                .grow(1.0),
        )
        .child(el().h(1.0).fill(t.wash(0.09)))
        .child(footer);
    Some(
        row()
            .key("theme-studio-scrim")
            .w_full()
            .h_full()
            .justify_end()
            .fill(Color::BLACK.alpha(0.6))
            .child(panel)
            .absolute(0.0, 0.0),
    )
}

/// Tools server sheet form (v1 ServerForm); text lives in
/// `Settings::tools_edits` slots (0 name, 1 command,
/// 2 args, 3 cwd, 4 url, then key/value pairs) so
/// text_input can borrow a slot by captured index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolForm {
    pub enabled: bool,
    /// 0 = Command (stdio), 1 = Web address (http).
    pub kind: usize,
    /// (secret, saved) per value row.
    pub values: Vec<(bool, bool)>,
    pub projects: Option<Vec<String>>,
    pub harnesses: Option<Vec<String>>,
    pub threads: Option<Vec<String>>,
    /// 0 auto, 1 shared, 2 per_thread.
    pub process: usize,
    pub keep_running: bool,
}

/// Open Tools sheet: edit / add / add-found.
#[derive(Debug)]
pub struct ToolSheet {
    pub entry_name: Option<String>,
    pub found: Option<(String, String)>,
    pub form: ToolForm,
    pub problem: Option<String>,
    pub error: Option<String>,
    pub saving: bool,
    pub confirming_remove: bool,
    /// Recent-call lines (text, tone); `None` = reading.
    pub operations: Option<Vec<(String, String)>>,
}

const GATEWAY_HARNESSES: [&str; 8] = [
    "claude-code",
    "codex",
    "opencode",
    "cursor",
    "grok-build",
    "muse",
    "omp",
    "acp",
];

fn provider_display_name(kind: &str) -> &str {
    match kind {
        "claude-code" => "Claude Code",
        "codex" => "Codex",
        "opencode" => "OpenCode",
        "pi" => "Pi",
        "omp" => "Oh My Pi",
        "cursor" => "Cursor",
        "antigravity" => "Antigravity",
        "grok-build" => "Grok Build",
        "muse" => "Muse Code",
        "acp" => "Added agents",
        other => other,
    }
}

/// Servers that need the person first (v1 serverOrder).
fn mcp_order(servers: &[McpEntry]) -> Vec<McpEntry> {
    let rank = |entry: &McpEntry| {
        if mcp_needs_attention(entry) && entry.state != "failed" {
            0
        } else if entry.state == "failed" {
            1
        } else {
            2
        }
    };
    let mut rows = servers.to_vec();
    rows.sort_by(|a, b| {
        rank(a)
            .cmp(&rank(b))
            .then_with(|| a.server.name.cmp(&b.server.name))
    });
    rows
}

/// A saved server the person has to act on: a missing
/// value, a refused sign-in, or a failed start (v1
/// `needsAttention`, 43caa04).
fn mcp_needs_attention(entry: &McpEntry) -> bool {
    entry.state == "needs_sign_in"
        || entry.state == "failed"
        || !entry.missing_secrets.is_empty()
        || !entry.missing_variables.is_empty()
}

/// Whether a server matches the Tools search: its name,
/// its address or command, or the agent it was found in
/// (v1 `serverMatches`, 43caa04).
fn mcp_server_matches(server: &McpServer, query: &str, source: &str) -> bool {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return true;
    }
    [server.name.as_str(), &mcp_transport_summary(server), source]
        .iter()
        .any(|field| field.to_lowercase().contains(&needle))
}

/// The Tools page under a search (v1 `filterTools`,
/// 43caa04): kept saved + found rows, and how many hidden
/// saved servers need the person, so a filtered page
/// never reads as all clear.
fn filter_tools(
    servers: &[McpEntry],
    found: &[McpFound],
    query: &str,
) -> (Vec<McpEntry>, Vec<McpFound>, usize) {
    let kept: Vec<McpEntry> = servers
        .iter()
        .filter(|entry| mcp_server_matches(&entry.server, query, ""))
        .cloned()
        .collect();
    let hidden_attention = servers
        .iter()
        .filter(|entry| {
            mcp_needs_attention(entry)
                && !kept
                    .iter()
                    .any(|kept| kept.server.name == entry.server.name)
        })
        .count();
    let kept_found = found
        .iter()
        .filter(|entry| {
            mcp_server_matches(&entry.server, query, provider_display_name(&entry.harness))
        })
        .cloned()
        .collect();
    (kept, kept_found, hidden_attention)
}

/// (line, tone, fix) — v1 serverStatus, 12f9ba8 copy.
fn mcp_status(entry: &McpEntry, gateway_on: On) -> (String, &'static str, Option<&'static str>) {
    let missing = &entry.missing_secrets;
    let variables = &entry.missing_variables;
    if !missing.is_empty() && !variables.is_empty() {
        return (
            format!(
                "Needs secret {} and environment variable {}. Use Add token to enter the secret, and set the variable for Koko or add a default.",
                missing.join(", "),
                variables.join(", ")
            ),
            "warning",
            Some("add_token"),
        );
    }
    if !missing.is_empty() {
        return (
            format!(
                "Needs {}. Use Add token to enter the value.",
                missing.join(", ")
            ),
            "warning",
            Some("add_token"),
        );
    }
    if !variables.is_empty() {
        let plural = variables.len() > 1;
        return (
            format!(
                "Needs environment variable{} {}. Set {} for Koko, or press the row to add a default.",
                if plural { "s" } else { "" },
                variables.join(", "),
                if plural { "them" } else { "it" }
            ),
            "warning",
            None,
        );
    }
    if gateway_on == On::No {
        return ("Off while the gateway is off.".to_owned(), "normal", None);
    }
    if !entry.server.enabled {
        return ("Turned off.".to_owned(), "normal", None);
    }
    match entry.state.as_str() {
        "connected" => {
            let tools = format!(
                "Running, {} {}",
                entry.tools,
                if entry.tools == 1 { "tool" } else { "tools" }
            );
            (
                if entry.omitted > 0 {
                    format!("{tools}. {} left out of agents’ lists.", entry.omitted)
                } else {
                    format!("{tools}.")
                },
                "normal",
                None,
            )
        }
        "needs_sign_in" => (
            entry
                .problem
                .clone()
                .unwrap_or_else(|| "The server refused Koko’s credentials.".to_owned()),
            "warning",
            Some("add_token"),
        ),
        "failed" => (
            entry
                .problem
                .clone()
                .unwrap_or_else(|| "It didn’t start.".to_owned()),
            "danger",
            Some("check"),
        ),
        "off" => ("Turned off.".to_owned(), "normal", None),
        _ => {
            if entry.stopped_idle {
                (
                    "Stopped because no thread used it for a while. It starts again when a thread needs it.".to_owned(),
                    "normal",
                    Some("check"),
                )
            } else {
                (
                    "Starts when a thread that may use it begins a turn.".to_owned(),
                    "normal",
                    Some("check"),
                )
            }
        }
    }
}

fn mcp_transport_summary(server: &McpServer) -> String {
    if server.kind == "http" {
        server.url.clone()
    } else {
        let mut parts = vec![server.command.clone()];
        parts.extend(server.args.iter().cloned());
        parts.join(" ")
    }
}

fn mcp_process_summary(entry: &McpEntry) -> Option<String> {
    if entry.server.kind != "stdio" {
        return None;
    }
    let mode = if entry.per_thread {
        "One process per thread"
    } else {
        "One shared process"
    };
    Some(if entry.server.process == "auto" {
        format!("{mode} (automatic)")
    } else {
        mode.to_owned()
    })
}

fn mcp_scope_summary(server: &McpServer, project_name: impl Fn(&str) -> Option<String>) -> String {
    let mut parts = Vec::new();
    if let Some(projects) = &server.projects {
        parts.push(if projects.is_empty() {
            "no projects".to_owned()
        } else {
            projects
                .iter()
                .map(|id| project_name(id).unwrap_or_else(|| "a removed project".to_owned()))
                .collect::<Vec<_>>()
                .join(", ")
        });
    }
    if let Some(threads) = &server.threads {
        parts.push(format!(
            "{} {}",
            threads.len(),
            if threads.len() == 1 {
                "thread"
            } else {
                "threads"
            }
        ));
    }
    if let Some(harnesses) = &server.harnesses {
        parts.push(if harnesses.is_empty() {
            "no agents".to_owned()
        } else {
            harnesses
                .iter()
                .map(|kind| provider_display_name(kind))
                .collect::<Vec<_>>()
                .join(", ")
        });
    }
    if parts.is_empty() {
        "Every project and agent".to_owned()
    } else {
        format!("Only {}", parts.join(" · "))
    }
}

fn mcp_name_problem(name: &str) -> Option<&'static str> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Some("Give the server a name.");
    }
    if trimmed.chars().count() > 48 {
        return Some("Use at most 48 characters.");
    }
    let valid = trimmed
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_lowercase())
        && trimmed
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    if !valid {
        return Some("Start with a lowercase letter, then use lowercase letters, digits, - or _.");
    }
    if trimmed.starts_with("koko") {
        return Some("Names starting with “koko” are Koko’s own.");
    }
    if trimmed.contains("__") || trimmed.ends_with('_') {
        return Some("Don’t use __ or end the name with _.");
    }
    None
}

fn mcp_operation_line(tool: &str, state: &str, problem: Option<&str>) -> (String, &'static str) {
    match state {
        "completed" => (format!("{tool} finished"), "normal"),
        "running" => (format!("{tool} is running"), "normal"),
        "interrupted" => (
            format!("{tool} was cut off when Koko stopped, and was not sent again"),
            "warning",
        ),
        _ => (
            match problem {
                Some(problem) => format!("{tool} failed: {problem}"),
                None => format!("{tool} failed"),
            },
            "danger",
        ),
    }
}

/// v1 serverFromForm: the server to save, or the first
/// thing to fix.
fn build_mcp_server(
    form: &ToolForm,
    text: &impl Fn(usize) -> String,
) -> Result<serde_json::Value, String> {
    use serde_json::json;
    let name = text(0);
    if let Some(problem) = mcp_name_problem(&name) {
        return Err(problem.to_owned());
    }
    let mut values = serde_json::Map::new();
    for (i, (secret, saved)) in form.values.iter().enumerate() {
        let key = text(5 + i * 2).trim().to_owned();
        let value = text(6 + i * 2);
        if key.is_empty() && value.is_empty() {
            continue;
        }
        if key.is_empty() {
            return Err(if form.kind == 0 {
                "Name every environment variable.".to_owned()
            } else {
                "Name every header.".to_owned()
            });
        }
        if values.contains_key(&key) {
            return Err(format!("{key} is listed twice."));
        }
        if *secret {
            if value.is_empty() && !saved {
                return Err(format!("Enter the secret value for {key}."));
            }
            values.insert(
                key,
                if value.is_empty() {
                    json!({ "secret": true })
                } else {
                    json!({ "value": value, "secret": true })
                },
            );
        } else {
            values.insert(key, json!({ "value": value }));
        }
    }
    let mut scope = serde_json::Map::new();
    if let Some(projects) = &form.projects {
        scope.insert("projects".to_owned(), json!(projects));
    }
    if let Some(harnesses) = &form.harnesses {
        scope.insert("harnesses".to_owned(), json!(harnesses));
    }
    if let Some(threads) = &form.threads {
        scope.insert("threads".to_owned(), json!(threads));
    }
    if form.kind == 0 {
        let command = text(1).trim().to_owned();
        if command.is_empty() {
            return Err("Enter the command that starts the server.".to_owned());
        }
        let args: Vec<String> = text(2)
            .lines()
            .map(|line| line.trim().to_owned())
            .filter(|line| !line.is_empty())
            .collect();
        let cwd = text(3).trim().to_owned();
        let mut transport = json!({ "kind": "stdio", "command": command });
        if !args.is_empty() {
            transport["args"] = json!(args);
        }
        if !cwd.is_empty() {
            transport["cwd"] = json!(cwd);
        }
        if !values.is_empty() {
            transport["env"] = serde_json::Value::Object(values);
        }
        let mut server = json!({
            "name": name.trim(),
            "enabled": form.enabled,
            "transport": transport,
            "scope": scope,
        });
        if form.process != 0 {
            server["process"] = json!(["auto", "shared", "per_thread"][form.process.min(2)]);
        }
        if form.keep_running {
            server["keep_running"] = json!(true);
        }
        Ok(server)
    } else {
        let url = text(4).trim().to_owned();
        if url.is_empty() {
            return Err("Enter the server’s address.".to_owned());
        }
        let lower = url.to_lowercase();
        let local_http = ["http://localhost", "http://127.0.0.1", "http://[::1]"]
            .iter()
            .any(|prefix| {
                lower.starts_with(prefix)
                    && matches!(
                        lower[prefix.len()..].chars().next(),
                        None | Some(':' | '/' | '?')
                    )
            });
        if !lower.starts_with("https://") && !local_http {
            return Err(
                "Use an https:// address. Plain http:// is only for a server on this computer."
                    .to_owned(),
            );
        }
        let mut transport = json!({ "kind": "http", "url": url });
        if !values.is_empty() {
            transport["headers"] = serde_json::Value::Object(values);
        }
        Ok(json!({
            "name": name.trim(),
            "enabled": form.enabled,
            "transport": transport,
            "scope": scope,
        }))
    }
}

/// Pairing access model (v1 environments/pairingAccess.ts
/// subset): address suggestion, Tailscale mode rules,
/// summary/onboarding copy. Pure; tested below.
fn is_loopback_address(address: &str) -> bool {
    let host = host_of(address);
    host == "localhost" || host.ends_with(".localhost") || host == "::1" || host.starts_with("127.")
}

fn host_of(url: &str) -> String {
    let rest = url.trim().split("://").nth(1).unwrap_or(url.trim());
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let authority = authority.rsplit('@').next().unwrap_or(authority);
    if let Some(rest) = authority.strip_prefix('[') {
        return rest.split(']').next().unwrap_or("").to_lowercase();
    }
    authority.split(':').next().unwrap_or("").to_lowercase()
}

fn suggested_address(endpoints: &[String], exposure: Option<&ExposureInfo>) -> String {
    let remote: Vec<&String> = endpoints
        .iter()
        .filter(|url| !is_loopback_address(url))
        .collect();
    let secure = |url: &String| url.starts_with("wss://") || url.starts_with("https://");
    let dns_host = exposure
        .and_then(|e| e.dns_name.as_ref())
        .map(|name| name.to_lowercase());
    let ts_ip = exposure.and_then(|e| e.tailscale_ip.clone());
    let serve_url = exposure
        .and_then(|e| e.serve_url.clone())
        .filter(|url| !is_loopback_address(url))
        .or_else(|| {
            remote
                .iter()
                .find(|url| secure(url))
                .map(|url| (*url).clone())
        });
    let magic_dns_ws = remote
        .iter()
        .find(|url| {
            !secure(url)
                && dns_host.as_ref().map_or_else(
                    || host_of(url).ends_with(".ts.net"),
                    |dns| host_of(url) == *dns,
                )
        })
        .map(|url| (*url).clone());
    let tailscale_ip_ws = remote
        .iter()
        .find(|url| !secure(url) && ts_ip.as_ref().is_some_and(|ip| host_of(url) == *ip))
        .map(|url| (*url).clone());
    let first = remote.first().map(|url| (*url).clone());
    let picked = match exposure.and_then(|e| e.mode.as_deref()) {
        Some("magic_dns_https") => serve_url.or(magic_dns_ws).or(tailscale_ip_ws).or(first),
        Some("magic_dns_ws") => magic_dns_ws.or(serve_url).or(tailscale_ip_ws).or(first),
        Some("tailscale_ip_ws") => tailscale_ip_ws.or(magic_dns_ws).or(serve_url).or(first),
        _ => serve_url.or(magic_dns_ws).or(tailscale_ip_ws).or(first),
    };
    picked.unwrap_or_default()
}

fn supports_modes(e: &ExposureInfo) -> bool {
    e.mode.is_some() || e.installed.is_some()
}

fn can_enable_tailscale(e: &ExposureInfo) -> bool {
    if !supports_modes(e) {
        return e.tailscale_ip.is_some();
    }
    if e.running != Some(true) {
        return false;
    }
    e.tailscale_ip.is_some()
        || (e.magic_dns == Some(true) && e.https_certs == Some(true) && e.dns_name.is_some())
}

/// (mode, label, unavailable reason) in v1 order.
fn tailscale_modes(e: &ExposureInfo) -> [(&'static str, &'static str, Option<&'static str>); 3] {
    let installed = e.installed.unwrap_or(true);
    let running = e.running.unwrap_or(e.tailscale_ip.is_some());
    let has_ip = e.tailscale_ip.is_some();
    let has_dns = e.magic_dns == Some(true) && e.dns_name.is_some();
    let has_https = e.https_certs == Some(true);
    let base = if !installed {
        Some("Install Tailscale first.")
    } else if !running {
        Some("Start Tailscale and sign in first.")
    } else {
        None
    };
    [
        (
            "magic_dns_https",
            "MagicDNS HTTPS",
            base.or(if !has_dns {
                Some("Enable MagicDNS in Tailscale DNS settings.")
            } else if !has_https {
                Some("Enable HTTPS Certificates in Tailscale DNS settings.")
            } else {
                None
            }),
        ),
        (
            "magic_dns_ws",
            "MagicDNS WS",
            base.or(if !has_ip {
                Some("Unavailable in Tailscale userspace mode (no bindable IP).")
            } else if !has_dns {
                Some("Enable MagicDNS in Tailscale DNS settings.")
            } else {
                None
            }),
        ),
        (
            "tailscale_ip_ws",
            "Tailscale IP",
            base.or(if !has_ip {
                Some("Unavailable in Tailscale userspace mode (no bindable IP).")
            } else {
                None
            }),
        ),
    ]
}

fn effective_mode(e: &ExposureInfo) -> &'static str {
    let modes = tailscale_modes(e);
    let requested = e.mode.as_deref().unwrap_or("magic_dns_ws");
    if let Some((mode, _, None)) = modes.iter().find(|(mode, _, _)| *mode == requested) {
        return mode;
    }
    modes
        .iter()
        .find(|(_, _, unavailable)| unavailable.is_none())
        .map_or("magic_dns_ws", |(mode, _, _)| mode)
}

fn default_enable_mode(e: &ExposureInfo) -> &'static str {
    let modes = tailscale_modes(e);
    let available = |want: &str| {
        modes
            .iter()
            .any(|(mode, _, unavailable)| *mode == want && unavailable.is_none())
    };
    if let Some(mode) = e.mode.as_deref()
        && available(mode)
    {
        return match mode {
            "magic_dns_https" => "magic_dns_https",
            "tailscale_ip_ws" => "tailscale_ip_ws",
            _ => "magic_dns_ws",
        };
    }
    if available("magic_dns_ws") {
        "magic_dns_ws"
    } else if available("magic_dns_https") {
        "magic_dns_https"
    } else {
        "tailscale_ip_ws"
    }
}

fn tailscale_summary(e: &ExposureInfo) -> String {
    if !supports_modes(e) {
        return match (&e.tailscale_ip, e.tailscale) {
            (Some(ip), true) => format!("Devices on your tailnet connect to {ip} directly."),
            (Some(_), false) => {
                "Lets phones and other devices on your tailnet pair without a tunnel.".to_owned()
            }
            _ => "Tailscale is not running on this machine.".to_owned(),
        };
    }
    if e.installed != Some(true) {
        return "Install Tailscale so your phone can pair without an SSH tunnel.".to_owned();
    }
    if e.running != Some(true) {
        return e.detail.as_ref().map_or_else(
            || "Sign in to Tailscale to pair over your tailnet.".to_owned(),
            |detail| format!("{detail}. Sign in to pair over Tailscale."),
        );
    }
    if !e.tailscale {
        return "Lets phones on your tailnet pair without an SSH tunnel.".to_owned();
    }
    if e.mode.as_deref() == Some("magic_dns_https")
        && let Some(url) = &e.serve_url
    {
        let clean = url
            .strip_prefix("wss://")
            .unwrap_or(url)
            .strip_suffix("/ws")
            .unwrap_or(url.strip_prefix("wss://").unwrap_or(url));
        return format!("Phones connect via {clean} (HTTPS).");
    }
    if e.mode.as_deref() == Some("magic_dns_ws")
        && let Some(name) = &e.dns_name
    {
        return format!("Phones connect via {name} (MagicDNS WS).");
    }
    if let Some(ip) = &e.tailscale_ip {
        return format!("Devices on your tailnet connect to {ip} directly.");
    }
    "Reachable over Tailscale.".to_owned()
}

fn tailscale_mode_caption(e: &ExposureInfo, mode: &str) -> String {
    match mode {
        "magic_dns_https" => match e.serve_port {
            Some(port) if port != 443 => format!(
                "Koko automatically configures Tailscale Serve on HTTPS port {port} (preserving port 443)."
            ),
            _ => "Koko automatically configures Tailscale Serve over HTTPS (wss://) for Android, iOS, and desktop.".to_owned(),
        },
        "magic_dns_ws" => "Uses your MagicDNS *.ts.net name directly on the Tailscale listener (works on Android and iOS without Tailscale Serve).".to_owned(),
        _ => "Uses your raw 100.x Tailscale IP directly (desktop/iOS only; Android blocks raw IP cleartext connections).".to_owned(),
    }
}

/// (title, body, steps, warn) — v1 tailscaleOnboarding.
fn tailscale_onboarding(
    e: &ExposureInfo,
) -> Option<(&'static str, &'static str, &'static [&'static str], On)> {
    if !supports_modes(e) {
        return None;
    }
    if e.installed != Some(true) {
        return Some((
            "Tailscale is not installed",
            "Install Tailscale on this computer and your phone, and sign in to the same account to pair from anywhere.",
            &[
                "Download and install Tailscale on this computer.",
                "Open Tailscale and sign in to your account.",
                "Come back here and click Check again.",
            ],
            On::Yes,
        ));
    }
    if e.running != Some(true) {
        return Some((
            "Tailscale is not running",
            "Open Tailscale on this computer and sign in, then check again to pair over MagicDNS or HTTPS.",
            &[
                "Open the Tailscale app and make sure it is connected.",
                "Make sure MagicDNS is enabled in your Tailscale DNS settings (on by default for new tailnets).",
                "Click Check again below.",
            ],
            On::Yes,
        ));
    }
    if e.tailscale_ip.is_none() && (e.magic_dns != Some(true) || e.https_certs != Some(true)) {
        return Some((
            "Tailscale has no local address to bind",
            "Tailscale is running in userspace mode without a network interface IP. Enable MagicDNS and HTTPS Certificates so Koko can expose pairing automatically via Tailscale Serve.",
            &[
                "Open Tailscale DNS settings in your browser.",
                "Enable MagicDNS and HTTPS Certificates.",
                "Click Check again, then choose MagicDNS HTTPS.",
            ],
            On::Yes,
        ));
    }
    if e.magic_dns != Some(true) || e.dns_name.is_none() {
        return Some((
            "Enable MagicDNS for Android pairing",
            "Android release builds block raw IP addresses like 100.x.x.x. Turn on MagicDNS in Tailscale so your phone can connect to a *.ts.net address.",
            &[
                "Open Tailscale DNS settings in your browser.",
                "Click Enable MagicDNS (and optionally Enable HTTPS Certificates for wss://).",
                "Click Check again below.",
            ],
            On::Yes,
        ));
    }
    if e.https_certs != Some(true) {
        return Some((
            "Want encrypted wss:// (HTTPS) pairing?",
            "MagicDNS WS is ready and works on Android & iOS. To also unlock MagicDNS HTTPS (automatic Tailscale Serve), enable HTTPS Certificates in Tailscale.",
            &[
                "Open Tailscale DNS settings.",
                "Under HTTPS Certificates, click Enable HTTPS.",
                "Click Check again, then switch to MagicDNS HTTPS.",
            ],
            On::No,
        ));
    }
    None
}

/// v1 address.ts normalizeDaemonUrl: http→ws, https→wss,
/// default port 4173 only for bare hosts, `/ws` suffix.
fn normalize_daemon_url(address: &str) -> String {
    let (scheme, rest, bare) = if let Some(rest) = address.strip_prefix("https://") {
        ("wss", rest, false)
    } else if let Some(rest) = address.strip_prefix("http://") {
        ("ws", rest, false)
    } else if let Some(rest) = address.strip_prefix("wss://") {
        ("wss", rest, false)
    } else if let Some(rest) = address.strip_prefix("ws://") {
        ("ws", rest, false)
    } else {
        ("ws", address, true)
    };
    let rest = rest.trim_end_matches('/');
    let (host, path) = match rest.split_once('/') {
        Some((host, path)) => (host, path),
        None => (rest, ""),
    };
    let host = if bare && !host.contains(':') {
        format!("{host}:4173")
    } else {
        host.to_owned()
    };
    if path.is_empty() {
        format!("{scheme}://{host}/ws")
    } else {
        format!("{scheme}://{host}/{path}")
    }
}

/// `koko://pair?url=…&code=…&environment=…` (v1
/// pairingInvitation; URLSearchParams encoding).
fn pairing_link(address: &str, code: &str, environment_id: &str) -> Option<String> {
    let address = address.trim();
    if address.is_empty() || environment_id.is_empty() {
        return None;
    }
    let url = normalize_daemon_url(address);
    // Port zero names no daemon (v1 address.ts refuses it).
    if !crate::daemon::usable_authority(&url) {
        return None;
    }
    let encode = |value: &str| {
        let mut out = String::new();
        for byte in value.bytes() {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => {
                    out.push(char::from(byte));
                }
                b' ' => out.push('+'),
                _ => out.push_str(&format!("%{byte:02X}")),
            }
        }
        out
    };
    Some(format!(
        "koko://pair?url={}&code={}&environment={}",
        encode(&url),
        encode(code),
        encode(environment_id)
    ))
}

/// QR tile (v1 QrTile): white rounded square, modules
/// run-merged per row, 4-module quiet zone.
pub(crate) fn qr_tile(link: &str, size: f32) -> El {
    let tile = el()
        .size(size, size)
        .radius((size * 0.078).round())
        .fill(Color::WHITE)
        .center();
    let Ok(qr) = qrcodegen::QrCode::encode_text(link, qrcodegen::QrCodeEcc::Medium) else {
        return tile;
    };
    let modules = qr.size();
    let inner = size - (size * 0.0625).round() * 2.0;
    #[expect(clippy::cast_precision_loss, reason = "QR module count is tiny")]
    let module = inner / (modules + 8) as f32;
    let mut grid = col().w(inner).h(inner).pt(module * 4.0);
    for y in 0..modules {
        let mut line = row().h(module).pl(module * 4.0);
        let mut x = 0;
        while x < modules {
            if qr.get_module(x, y) {
                let start = x;
                while x < modules && qr.get_module(x, y) {
                    x += 1;
                }
                #[expect(clippy::cast_precision_loss, reason = "QR run length is tiny")]
                let width = (x - start) as f32 * module;
                line = line.child(el().w(width).h(module).fill(Color::BLACK));
            } else {
                let start = x;
                while x < modules && !qr.get_module(x, y) {
                    x += 1;
                }
                #[expect(clippy::cast_precision_loss, reason = "QR run length is tiny")]
                let width = (x - start) as f32 * module;
                line = line.child(el().w(width).h(module));
            }
        }
        grid = grid.child(line);
    }
    tile.child(grid)
}

fn caption(text: &str, t: Tokens) -> El {
    label(text, 12.0, 400.0, t.dim(0.62))
        .font(font(12.0, 400.0).lh(16.5))
        .wrap()
}

fn group_title(title: &str, detail: Option<String>, trailing: Option<El>, t: Tokens) -> El {
    let mut head = row()
        .min_h(24.0)
        .items_center()
        .gap(6.0)
        .pl(2.0)
        .child(label(title, 12.0, 600.0, t.dim(0.8)));
    if let Some(detail) = detail {
        head = head.child(label(&detail, 12.0, 400.0, t.dim(0.45)));
    }
    head = head.child(el().grow(1.0));
    if let Some(trailing) = trailing {
        head = head.child(trailing);
    }
    head
}

/// Bordered group card (v1 Dialogs Group): rows split by
/// hairlines, pad 12/10.
fn group_card(rows: Vec<El>, t: Tokens) -> El {
    let mut card = col()
        .radius(12.0)
        .border(1.0, t.wash(0.09))
        .fill(t.wash(if t.dark { 0.02 } else { 0.012 }))
        .clip_rounded(12.0);
    for (i, row_el) in rows.into_iter().enumerate() {
        if i > 0 {
            card = card.child(el().h(1.0).fill(t.wash(0.09)));
        }
        card = card.child(col().px(12.0).py(10.0).gap(8.0).child(row_el));
    }
    card
}

fn group_row(icon_glyph: &'static Icon, title: &str, cap: &str, control: El, t: Tokens) -> El {
    row()
        .items_center()
        .gap(10.0)
        .child(
            el().size(28.0, 28.0)
                .radius(8.0)
                .center()
                .fill(t.wash(if t.dark { 0.06 } else { 0.05 }))
                .child(icon(icon_glyph, 15.0).color(t.dim(0.62))),
        )
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(1.0)
                .child(label(title, 13.0, 500.0, t.text).truncate())
                .child(caption(cap, t)),
        )
        .child(control)
}

fn code_digits(code: &str, expired: On, t: Tokens) -> El {
    let expired = expired == On::Yes;
    let mut digits = row().items_center().gap(4.0);
    for (i, digit) in code.chars().enumerate() {
        if i == 3 {
            digits = digits.child(el().w(2.0));
        }
        digits = digits.child(
            el().size(26.0, 34.0)
                .radius(7.0)
                .center()
                .border(1.0, t.wash(0.09))
                .fill(t.wash(if t.dark { 0.05 } else { 0.03 }))
                .child(
                    label(
                        &digit.to_string(),
                        19.0,
                        500.0,
                        if expired { t.dim(0.45) } else { t.text },
                    )
                    .font(font(19.0, 500.0).lh(24.0).mono()),
                ),
        );
    }
    digits
}

/// Root overlay for settings-owned modals: pair dialog,
/// then the Tools server sheet.
pub fn overlay(s: &State, t: Tokens) -> Option<El> {
    if s.settings.reset_step != ResetStep::Closed {
        return Some(factory_reset_dialog(s, t));
    }
    if s.settings.wt_confirming {
        return Some(worktrees_free_dialog(s, t));
    }
    if s.settings.pair.is_some() {
        return Some(pair_dialog(s, t));
    }
    if s.settings.theme_sheet.is_some() {
        return theme_sheet_view(s, t);
    }
    tools_sheet(s, t)
}

fn pair_dialog(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    let Some(pair) = &st.pair else {
        return el().size(0.0, 0.0);
    };
    let masking = st.mask_sensitive;
    let writes = st.access_writes;
    let machines = s.rest.machines.len();
    let desc = if machines > 1 {
        "Give a phone or another computer access to This computer and, through it, your other machines."
    } else {
        "Give a phone or another computer access to This computer."
    };
    let mut body = col().px(20.0).pb(20.0).gap(18.0);
    // Connection group.
    if let Some(exposure) = &st.exposure {
        let mut rows = Vec::new();
        let can_enable = can_enable_tailscale(exposure);
        let switch_disabled = pair.exposure_busy || !writes || (!exposure.tailscale && !can_enable);
        let tailscale = exposure.tailscale;
        let mode_for_enable = default_enable_mode(exposure).to_owned();
        rows.push(group_row(
            &WIFI,
            "Reachable over Tailscale",
            &tailscale_summary(exposure),
            switch(
                "environment-tailscale",
                tailscale.into(),
                t,
                move |s: &mut State| {
                    if switch_disabled {
                        return;
                    }
                    if let Some(pair) = &mut s.settings.pair {
                        pair.exposure_busy = true;
                        pair.error = None;
                    }
                    s.settings.queue_call(Call::ExposureSet {
                        tailscale: !tailscale,
                        mode: (!tailscale).then(|| mode_for_enable.clone()),
                    });
                },
            )
            .opacity(if switch_disabled { 0.5 } else { 1.0 }),
            t,
        ));
        if supports_modes(exposure) && exposure.running == Some(true) {
            let active = effective_mode(exposure);
            let mut track = row()
                .h(28.0)
                .items_center()
                .padding(2.0)
                .gap(2.0)
                .radius(11.0)
                .fill(t.wash(if t.dark { 0.06 } else { 0.05 }));
            for (mode, label_text, unavailable) in tailscale_modes(exposure) {
                let on = mode == active;
                let mode_owned = mode.to_owned();
                track = track.child(
                    row()
                        .key(format!("environment-tailscale-mode-{mode}"))
                        .role("button")
                        .label(label_text.to_owned())
                        .a11y_selected(on)
                        .h(24.0)
                        .grow(1.0)
                        .center()
                        .radius(9.0)
                        .fill(if on {
                            accent(t).alpha(if t.dark { 0.18 } else { 0.12 })
                        } else {
                            Color::TRANSPARENT
                        })
                        .opacity(if unavailable.is_some() { 0.45 } else { 1.0 })
                        .hover(t.wash(0.04))
                        .on_press(move |s: &mut State| {
                            if unavailable.is_some() || !s.settings.access_writes {
                                return;
                            }
                            if let Some(pair) = &mut s.settings.pair {
                                if pair.exposure_busy {
                                    return;
                                }
                                pair.exposure_busy = true;
                                pair.error = None;
                            }
                            s.settings.queue_call(Call::ExposureSet {
                                tailscale: true,
                                mode: Some(mode_owned.clone()),
                            });
                        })
                        .child(label(
                            label_text,
                            12.0,
                            500.0,
                            if on { accent_fg(t) } else { t.dim(0.68) },
                        )),
                );
            }
            rows.push(
                col()
                    .gap(6.0)
                    .child(track)
                    .child(caption(&tailscale_mode_caption(exposure, active), t)),
            );
        }
        if let Some((title, text, steps, warn)) = tailscale_onboarding(exposure) {
            let mut block = col().gap(6.0).child(
                row()
                    .items_center()
                    .gap(8.0)
                    .child(el().size(7.0, 7.0).radius(4.0).fill(if warn == On::Yes {
                        hue(0x00D9_7706)
                    } else {
                        t.dim(0.45)
                    }))
                    .child(label(title, 13.0, 600.0, t.text).grow(1.0).shrink().wrap()),
            );
            block = block.child(caption(text, t));
            for (i, step) in steps.iter().enumerate() {
                block = block.child(caption(&format!("{}. {step}", i + 1), t));
            }
            block = block.child(row().child(ghost_btn(
                "tailscale-recheck",
                "Check again",
                t.dim(0.8),
                t,
                |s: &mut State| s.settings.queue_call(Call::Exposure),
            )));
            rows.push(block);
        }
        body = body.child(
            col()
                .gap(6.0)
                .child(group_title("Connection", None, None, t))
                .child(group_card(rows, t)),
        );
    }
    // Access form or invitation.
    if let Some(invitation) = &pair.invitation {
        let role_label = PAIR_ROLES[pair.role.min(3)].1;
        let expiry_label = PAIR_EXPIRY[pair.expiry.min(4)].1.to_lowercase();
        let trailing = writes.then(|| {
            ghost_btn(
                "pairing-new",
                "Change access",
                t.dim(0.8),
                t,
                |s: &mut State| {
                    if let Some(pair) = &mut s.settings.pair {
                        pair.invitation = None;
                        pair.error = None;
                    }
                },
            )
        });
        let mut rows = Vec::new();
        if masking {
            rows.push(caption(
                "Pairing details are hidden while sensitive details are masked. Turn masking off in Settings to show the code.",
                t,
            ));
        } else {
            let address = st.pair_address.text.trim().to_owned();
            let link = pairing_link(&address, &invitation.code, &st.environment_id);
            let loopback = !address.is_empty() && is_loopback_address(&address);
            let qr_link = if invitation.expired || loopback {
                None
            } else {
                link.clone()
            };
            let expires_at = invitation
                .expires_at
                .get(11..16)
                .unwrap_or_default()
                .to_owned();
            let mut main = row().items_center().gap(14.0);
            if let Some(qr_link) = &qr_link {
                main = main.child(
                    el().key("pairing-qr-open")
                        .role("button")
                        .label("Enlarge pairing QR code".to_owned())
                        .on_press(|s: &mut State| {
                            if let Some(pair) = &mut s.settings.pair {
                                pair.zoom = true;
                            }
                        })
                        .child(qr_tile(qr_link, 128.0)),
                );
            }
            let mut side = col().gap(8.0).grow(1.0).shrink();
            side = side.child(caption(
                if qr_link.is_some() {
                    "Scan with the Koko app, or enter the code"
                } else {
                    "Enter this code on the other device"
                },
                t,
            ));
            side = side.child(code_digits(&invitation.code, invitation.expired.into(), t));
            side = side.child(
                label(
                    &if invitation.expired {
                        "This code has expired.".to_owned()
                    } else {
                        format!("Single use, valid until {expires_at}")
                    },
                    12.0,
                    400.0,
                    if invitation.expired {
                        t.red
                    } else {
                        t.dim(0.62)
                    },
                )
                .font(font(12.0, 400.0).lh(16.5)),
            );
            if invitation.expired {
                side = side.child(row().child(primary_btn(
                    "pairing-create",
                    if pair.busy { "Creating…" } else { "New code" },
                    t,
                    |s: &mut State| {
                        if s.settings.access_writes {
                            s.settings.create_invitation();
                        }
                    },
                )));
            } else {
                let copy_link = link;
                side = side.child(
                    row().child(
                        row()
                            .key("pairing-copy")
                            .role("button")
                            .label("Copy invitation link".to_owned())
                            .h(28.0)
                            .items_center()
                            .px(12.0)
                            .radius(8.0)
                            .fill(t.text)
                            .hover(t.dim(0.85))
                            .opacity(if copy_link.is_some() { 1.0 } else { 0.5 })
                            .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                                if let Some(link) = &copy_link {
                                    tx.copy(link.clone());
                                    if let Some(pair) = &mut s.settings.pair {
                                        pair.copied = true;
                                    }
                                }
                            })
                            .child(label(
                                if pair.copied {
                                    "Copied"
                                } else {
                                    "Copy invitation link"
                                },
                                13.0,
                                500.0,
                                t.content,
                            )),
                    ),
                );
            }
            main = main.child(side);
            rows.push(main);
            let mut address_block = col()
                .gap(4.0)
                .child(caption("Address the other device connects to", t));
            address_block = address_block.child(
                row()
                    .h(32.0)
                    .items_center()
                    .px(10.0)
                    .radius(8.0)
                    .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
                    .border(
                        1.0,
                        if address.is_empty() || loopback {
                            hue(0x00D9_7706).alpha(0.6)
                        } else {
                            t.wash(0.09)
                        },
                    )
                    .child(
                        text_input(&st.pair_address, font(13.0, 400.0).mono())
                            .single_line()
                            .key("pairing-address")
                            .label("Connection address")
                            .color(t.text)
                            .placeholder("https://machine.example.ts.net".to_owned(), t.dim(0.4))
                            .on_edit(|s: &mut State| &mut s.settings.pair_address)
                            .grow(1.0)
                            .shrink(),
                    ),
            );
            if address.is_empty() {
                address_block = address_block.child(
                    label(
                        "Enter an address the other device can reach, such as your Tailscale HTTPS address.",
                        12.0,
                        400.0,
                        hue(0x00B4_5309),
                    )
                    .font(font(12.0, 400.0).lh(16.5))
                    .wrap(),
                );
            }
            if loopback {
                let hint = if st
                    .exposure
                    .as_ref()
                    .is_some_and(|e| e.tailscale_ip.is_some() && !e.tailscale)
                {
                    "This address only works on this machine. Turn on Reachable over Tailscale to get one other devices can use."
                } else {
                    "This address only works on this machine. Enter one the other device can reach."
                };
                address_block = address_block.child(
                    label(hint, 12.0, 400.0, hue(0x00B4_5309))
                        .font(font(12.0, 400.0).lh(16.5))
                        .wrap(),
                );
            }
            rows.push(address_block);
        }
        body = body.child(
            col()
                .gap(6.0)
                .child(group_title(
                    "Invitation",
                    Some(format!("{role_label} · token expires {expiry_label}")),
                    trailing,
                    t,
                ))
                .child(group_card(rows, t)),
        );
    } else if writes {
        let role = pair.role.min(3);
        let needs_approval = pair_elevated(role) && !pair.allow_elevated;
        let mut rows = vec![
            col()
                .gap(6.0)
                .child(
                    row()
                        .items_center()
                        .gap(10.0)
                        .child(label("Role", 13.0, 500.0, t.text).grow(1.0))
                        .child(segmented(
                            "pairing-role",
                            &["Viewer", "Agent", "Operator", "Admin"],
                            role,
                            t,
                            |s: &mut State, i: usize| {
                                if let Some(pair) = &mut s.settings.pair {
                                    pair.role = i;
                                    if !pair_elevated(i) {
                                        pair.allow_elevated = false;
                                    }
                                }
                            },
                        )),
                )
                .child(caption(PAIR_ROLES[role].2, t)),
        ];
        if pair_elevated(role) {
            let allow = pair.allow_elevated;
            rows.push(group_row(
                &SHIELD,
                "Approve elevated access",
                &format!(
                    "I understand this device can run terminal commands{}.",
                    if role == 3 {
                        " and administer accounts and the network"
                    } else {
                        ""
                    }
                ),
                switch(
                    "pairing-allow-elevated",
                    allow.into(),
                    t,
                    |s: &mut State| {
                        if let Some(pair) = &mut s.settings.pair {
                            pair.allow_elevated = !pair.allow_elevated;
                        }
                    },
                ),
                t,
            ));
        }
        rows.push(
            row()
                .items_center()
                .gap(10.0)
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(1.0)
                        .child(label("Access expires", 13.0, 500.0, t.text))
                        .child(caption("When this device's access ends.", t)),
                )
                .child(select(
                    "pairing-expiry",
                    PAIR_EXPIRY[pair.expiry.min(4)].1,
                    t,
                    |s: &mut State| {
                        if let Some(pair) = &mut s.settings.pair {
                            pair.expiry = (pair.expiry + 1) % PAIR_EXPIRY.len();
                        }
                    },
                )),
        );
        let mut access = col()
            .gap(6.0)
            .child(group_title("Access", None, None, t))
            .child(group_card(rows, t))
            .child(
                row()
                    .key("pairing-create")
                    .role("button")
                    .label("Create invitation".to_owned())
                    .h(36.0)
                    .mt(4.0)
                    .center()
                    .gap(6.0)
                    .radius(9.0)
                    .fill(t.text)
                    .hover(t.dim(0.85))
                    .opacity(if needs_approval || pair.busy {
                        0.5
                    } else {
                        1.0
                    })
                    .on_press(|s: &mut State| {
                        let ready = s.settings.pair.as_ref().is_some_and(|pair| {
                            !pair.busy && !(pair_elevated(pair.role) && !pair.allow_elevated)
                        });
                        if ready {
                            s.settings.create_invitation();
                        }
                    })
                    .child(icon(&PLUS, 14.0).color(t.content))
                    .child(label(
                        if pair.busy {
                            "Creating…"
                        } else {
                            "Create invitation"
                        },
                        14.0,
                        500.0,
                        t.content,
                    )),
            );
        if needs_approval {
            access = access.child(
                label(
                    "Approve elevated access above to create an invitation with this role.",
                    12.0,
                    400.0,
                    t.dim(0.62),
                )
                .font(font(12.0, 400.0).lh(16.5))
                .wrap(),
            );
        }
        body = body.child(access);
    }
    if let Some(error) = &pair.error {
        body = body.child(
            label(error, 13.0, 400.0, t.red)
                .key("environment-access-error")
                .wrap(),
        );
    }
    // Paired devices group.
    let devices = st.devices.as_deref().unwrap_or(&[]);
    let active: Vec<&DeviceRow> = devices.iter().filter(|d| !d.revoked).collect();
    let revoked: Vec<&DeviceRow> = devices.iter().filter(|d| d.revoked).collect();
    let trailing = (writes && active.len() > 1 && !masking).then(|| {
        ghost_btn("revoke-all", "Revoke all", t.red, t, |s: &mut State| {
            s.settings.queue_call(Call::RevokeAll);
        })
    });
    let mut devices_block = col().gap(6.0).child(group_title(
        "Paired devices",
        (!active.is_empty()).then(|| active.len().to_string()),
        trailing,
        t,
    ));
    if active.is_empty() {
        devices_block = devices_block.child(
            caption(
                "No devices yet. Create an invitation, then open it on the device you want to connect.",
                t,
            )
            .pl(2.0),
        );
    } else {
        let rows = active
            .iter()
            .map(|device| {
                let id = device.id.clone();
                let control = if writes && !masking {
                    ghost_btn(
                        &format!("revoke-{}", device.id),
                        "Revoke",
                        t.red,
                        t,
                        move |s: &mut State| {
                            s.settings.queue_call(Call::Revoke(id.clone()));
                        },
                    )
                } else {
                    el().size(0.0, 0.0)
                };
                group_row(
                    &PHONE,
                    if masking {
                        "Hidden device"
                    } else {
                        &device.label
                    },
                    &device.caption,
                    control,
                    t,
                )
            })
            .collect();
        devices_block = devices_block.child(group_card(rows, t));
    }
    if !writes {
        devices_block = devices_block.child(caption(
            "This connection can see paired devices but cannot change access. Manage paired devices on that computer.",
            t,
        ));
    }
    if !revoked.is_empty() {
        devices_block = devices_block.child(
            row()
                .key("paired-devices-revoked")
                .role("button")
                .label(format!("{} revoked", revoked.len()))
                .items_center()
                .gap(6.0)
                .on_press(|s: &mut State| {
                    if let Some(pair) = &mut s.settings.pair {
                        pair.show_revoked = !pair.show_revoked;
                    }
                })
                .child(
                    icon(if pair.show_revoked { &CHEV_D } else { &CHEV_R }, 12.0)
                        .color(t.dim(0.62)),
                )
                .child(label(
                    &format!("{} revoked", revoked.len()),
                    13.0,
                    500.0,
                    t.dim(0.62),
                )),
        );
        if pair.show_revoked {
            let rows = revoked
                .iter()
                .map(|device| {
                    let restore_id = device.id.clone();
                    let delete_id = device.id.clone();
                    let control = if writes && !masking {
                        row()
                            .gap(6.0)
                            .child(ghost_btn(
                                &format!("restore-{}", device.id),
                                "Restore",
                                t.dim(0.8),
                                t,
                                move |s: &mut State| {
                                    s.settings.queue_call(Call::Restore(restore_id.clone()));
                                },
                            ))
                            .child(ghost_btn(
                                &format!("delete-{}", device.id),
                                "Delete",
                                t.red,
                                t,
                                move |s: &mut State| {
                                    s.settings.queue_call(Call::DeleteToken(delete_id.clone()));
                                },
                            ))
                    } else {
                        row()
                    };
                    let role = PAIR_ROLES
                        .iter()
                        .find(|(wire, _, _)| *wire == device.role)
                        .map_or(device.role.as_str(), |(_, label, _)| *label);
                    group_row(
                        &PHONE,
                        if masking {
                            "Hidden device"
                        } else {
                            &device.label
                        },
                        role,
                        control,
                        t,
                    )
                })
                .collect();
            devices_block = devices_block.child(group_card(rows, t));
        }
    }
    body = body.child(devices_block);
    // Zoom lightbox covers the dialog card (v1).
    if pair.zoom
        && !masking
        && let Some(invitation) = &pair.invitation
        && let Some(link) = pairing_link(
            st.pair_address.text.trim(),
            &invitation.code,
            &st.environment_id,
        )
    {
        let panel = col()
            .key("pairing-qr-zoom")
            .w(480.0)
            .radius(22.0)
            .fill(t.popover)
            .border(1.0, t.wash(0.10))
            .shadow(8.0, 40.0, Color::BLACK.alpha(0.25))
            .items_center()
            .py(28.0)
            .gap(14.0)
            .role("button")
            .label("Pairing QR code, enlarged".to_owned())
            .on_press(|s: &mut State| {
                if let Some(pair) = &mut s.settings.pair {
                    pair.zoom = false;
                }
            })
            .child(qr_tile(&link, 320.0))
            .child(code_digits(&invitation.code, invitation.expired.into(), t))
            .child(caption("Click anywhere or press Esc to close", t));
        return col()
            .key("pair-dialog-scrim")
            .w_full()
            .h_full()
            .center()
            .fill(Color::BLACK.alpha(0.6))
            .child(panel)
            .absolute(0.0, 0.0);
    }
    let panel = col()
        .key("environment-dialog")
        .w(480.0)
        .max_h(720.0)
        .radius(22.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(8.0, 40.0, Color::BLACK.alpha(0.25))
        .clip_rounded(22.0)
        .child(
            row()
                .px(20.0)
                .pt(18.0)
                .pb(14.0)
                .gap(12.0)
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(6.0)
                        .child(label("Pair a device", 18.0, 600.0, t.text))
                        .child(label(desc, 14.0, 400.0, t.dim(0.62)).wrap()),
                )
                .child(
                    el().key("pair-dialog-close")
                        .role("button")
                        .label("Close".to_owned())
                        .size(28.0, 28.0)
                        .radius(7.0)
                        .center()
                        .hover(t.wash(0.05))
                        .on_press(|s: &mut State| s.settings.pair = None)
                        .child(label("×", 18.0, 400.0, t.dim(0.62))),
                ),
        )
        .child(body.scroll(ScrollSpec::default()).shrink().min_h(0.0));
    col()
        .key("pair-dialog-scrim")
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK.alpha(0.6))
        .child(panel)
        .absolute(0.0, 0.0)
}

/// Tools pane (v1 settings/Tools.tsx at 141fec4): search
/// field + Add server on top (43caa04; the field x is the
/// one clear control, ae5ecc4), gateway switch, server
/// rows that open their sheet on press (switch + one fix
/// outside the press area), found rows that open the
/// prefilled sheet switched off. A search hides sections
/// with no matches and notes hidden servers that need
/// attention.
fn tools_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    let view = st.tools.as_ref();
    let gateway_on = view.is_some_and(|view| view.enabled);
    let busy = !st.tools_busy.is_empty();
    let gateway_disabled = view.is_none() || st.tools_busy == "gateway";
    let full = view.is_some_and(|view| view.servers.len() >= view.max_servers);
    let add_disabled = view.is_none() || full;
    let query = st.tools_query.text.clone();
    let searching = !query.trim().is_empty();
    let ordered = view.map_or_else(Vec::new, |view| mcp_order(&view.servers));
    let newly: Vec<McpFound> = st.tools_found.as_ref().map_or_else(Vec::new, |found| {
        found.iter().filter(|entry| !entry.added).cloned().collect()
    });
    let (kept_servers, kept_found, hidden_attention) = filter_tools(&ordered, &newly, &query);
    let nothing_matches = searching
        && view.is_some()
        && st.tools_found.is_some()
        && kept_servers.is_empty()
        && kept_found.is_empty();
    // Search + Add server (v1 PageBlock, gap 8, pb 24).
    let mut search_field = row()
        .key("tools-search")
        .grow(1.0)
        .shrink()
        .h(28.0)
        .items_center()
        .gap(6.0)
        .pl(8.0)
        .pr(6.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
        .child(icon(&SEARCH, 14.0).color(t.dim(0.62)))
        .child(
            text_input(&st.tools_query, font(13.5, 400.0))
                .key("tools-search-input")
                .label("Search servers")
                .color(t.text)
                .placeholder("Search servers".to_owned(), t.dim(0.5))
                .on_edit(|s: &mut State| &mut s.settings.tools_query)
                .grow(1.0)
                .shrink(),
        );
    if !query.is_empty() {
        search_field = search_field.child(
            el().key("tools-search-clear")
                .role("button")
                .label("Clear search")
                .size(16.0, 16.0)
                .radius(8.0)
                .center()
                .fill(t.wash(0.12))
                .hover(t.wash(0.2))
                .on_press(|s: &mut State| s.settings.tools_query = TextEdit::default())
                .child(label(
                    "\u{00d7}",
                    10.0,
                    400.0,
                    if t.dark {
                        hue(0x0018_1818)
                    } else {
                        Color::WHITE
                    },
                )),
        );
    }
    let mut search_block = col().key("tools-search-block").gap(8.0).pb(24.0).child(
        row().items_center().gap(10.0).child(search_field).child(
            button("tools-add-server", "Add server", t, move |s: &mut State| {
                if !add_disabled {
                    s.settings.open_tool_sheet(None, None);
                }
            })
            .opacity(if add_disabled { 0.5 } else { 1.0 }),
        ),
    );
    if searching && hidden_attention > 0 {
        search_block = search_block.child(
            label(
                &format!(
                    "{hidden_attention} hidden {} attention.",
                    if hidden_attention == 1 {
                        "server needs"
                    } else {
                        "servers need"
                    }
                ),
                13.0,
                400.0,
                hue(0x00B4_5309),
            )
            .key("tools-hidden-attention")
            .font(font(13.0, 400.0).lh(19.5)),
        );
    }
    let mut out = vec![search_block];
    out.push(section(
        "MCP gateway",
        vec![setting_row(
            "Offer these servers to agents",
            "Set up an MCP server once and Koko gives its tools to the threads you choose, through Koko’s own connection. Agents never see its sign-ins or secret values. Changes apply from each thread’s next turn.",
            switch(
                "tools-gateway-switch",
                gateway_on.into(),
                t,
                move |s: &mut State| {
                    if gateway_disabled {
                        return;
                    }
                    s.settings.tools_busy = "gateway".to_owned();
                    s.settings.tools_error = None;
                    s.settings.queue_call(Call::ToolsSetEnabled(!gateway_on));
                },
            )
            .opacity(if gateway_disabled { 0.5 } else { 1.0 }),
            t,
        )],
        t,
    ));
    // Servers: hidden under a search with no saved match,
    // unless the view has not landed or an error paints.
    if !searching || !kept_servers.is_empty() || view.is_none() || st.tools_error.is_some() {
        let mut rows = Vec::new();
        if let Some(error) = &st.tools_error {
            rows.push(
                label(
                    &format!("Couldn't read the MCP gateway. {error}"),
                    14.0,
                    400.0,
                    t.red,
                )
                .px(18.0)
                .py(16.0)
                .wrap(),
            );
        }
        match view {
            None => {
                if st.tools_error.is_none() {
                    rows.push(setting_row(
                        "",
                        "Reading the servers…",
                        el().size(0.0, 0.0),
                        t,
                    ));
                }
            }
            Some(view) if view.servers.is_empty() => {
                rows.push(setting_row(
                    "No servers yet",
                    "Add a server by the command that starts it, or by its web address.",
                    el().size(0.0, 0.0),
                    t,
                ));
            }
            Some(view) => {
                for entry in &kept_servers {
                    rows.push(mcp_server_row(s, entry, gateway_on.into(), busy.into(), t));
                }
                if full && !searching {
                    rows.push(setting_row(
                        "",
                        &format!(
                            "This machine has {} servers, the most it keeps. Remove one to add another.",
                            view.max_servers
                        ),
                        el().size(0.0, 0.0),
                        t,
                    ));
                }
            }
        }
        out.push(section("Servers", rows, t));
    }
    // Found in agents' settings: same hiding rule.
    if !searching || !kept_found.is_empty() || st.tools_found.is_none() {
        let mut found_rows = Vec::new();
        if let Some(error) = &st.tools_found_error {
            found_rows.push(
                label(
                    &format!("Couldn't read your agents’ MCP settings. {error}"),
                    14.0,
                    400.0,
                    t.red,
                )
                .px(18.0)
                .py(16.0)
                .wrap(),
            );
        }
        match &st.tools_found {
            None => {
                if st.tools_found_error.is_none() {
                    found_rows.push(setting_row(
                        "",
                        "Reading your agents’ settings…",
                        el().size(0.0, 0.0),
                        t,
                    ));
                }
            }
            Some(_) => {
                if newly.is_empty() {
                    found_rows.push(setting_row(
                        "Nothing new",
                        "Servers named in Claude Code, Codex, OpenCode, Omp or Pi settings show up here. Koko reads those files and changes nothing in them.",
                        el().size(0.0, 0.0),
                        t,
                    ));
                }
                for entry in &kept_found {
                    let found = entry.clone();
                    let press_disabled = view.is_none() || full || busy;
                    found_rows.push(mcp_press_row(
                        &format!("tools-found-open-{}-{}", entry.harness, entry.name),
                        &format!("Add {}", entry.name),
                        &entry.name,
                        &format!(
                            "{} · {}",
                            provider_display_name(&entry.harness),
                            mcp_transport_summary(&entry.server)
                        ),
                        "normal",
                        None,
                        press_disabled.into(),
                        el().size(0.0, 0.0),
                        move |s: &mut State| {
                            if !press_disabled {
                                s.settings.open_tool_sheet(None, Some(&found));
                            }
                        },
                        t,
                    ));
                }
            }
        }
        out.push(section("Found in your agents’ settings", found_rows, t));
    }
    if nothing_matches {
        out.push(
            col().key("tools-no-matches").pb(30.0).child(
                label(
                    &format!("No servers match “{}”.", query.trim()),
                    14.0,
                    400.0,
                    t.dim(0.62),
                )
                .font(font(14.0, 400.0).lh(21.7)),
            ),
        );
    }
    out
}

fn mcp_tile(t: Tokens) -> El {
    el().size(32.0, 32.0)
        .radius(8.0)
        .center()
        .fill(t.wash(if t.dark { 0.075 } else { 0.05 }))
        .child(icon(&PUZZLE, 16.0).color(t.dim(0.62)))
}

/// Pressable settings row (v1 controls Row onPress): lead
/// tile + title/status/status-2 form one button with hover
/// fill; trailing controls stay outside the press area.
#[expect(
    clippy::too_many_arguments,
    reason = "row paint inputs mirror v1 Row props"
)]
fn mcp_press_row(
    key: &str,
    press_label: &str,
    title: &str,
    status: &str,
    tone: &str,
    status2: Option<String>,
    press_disabled: On,
    trailing: El,
    on_press: impl Fn(&mut State) + 'static,
    t: Tokens,
) -> El {
    let disabled = press_disabled == On::Yes;
    let status_color = match tone {
        "danger" => t.red,
        "warning" => hue(0x00B4_5309),
        _ => t.dim(0.62),
    };
    let mut text_col = col()
        .grow(1.0)
        .shrink()
        .gap(4.0)
        .child(
            label(
                title,
                14.0,
                500.0,
                if disabled { t.dim(0.45) } else { t.text },
            )
            .font(font(14.0, 500.0).lh(21.0))
            .truncate(),
        )
        .child(
            label(status, 14.0, 400.0, status_color)
                .font(font(14.0, 400.0).lh(21.7))
                .wrap()
                .w(451.0)
                .shrink(),
        );
    if let Some(status2) = status2 {
        text_col = text_col.child(
            label(&status2, 14.0, 400.0, t.dim(0.62))
                .font(font(14.0, 400.0).lh(21.7))
                .wrap()
                .w(451.0)
                .shrink()
                .pt(4.0),
        );
    }
    row()
        .items_center()
        .gap(20.0)
        .px(18.0)
        .py(16.0)
        .child(
            row()
                .key(key.to_owned())
                .role("button")
                .label(press_label.to_owned())
                .grow(1.0)
                .shrink()
                .items_center()
                .gap(20.0)
                .ml(-10.0)
                .mr(-10.0)
                .mt(-8.0)
                .mb(-8.0)
                .px(10.0)
                .py(8.0)
                .radius(8.0)
                .hover(t.wash(0.04))
                .on_press(on_press)
                .child(mcp_tile(t).opacity(if disabled { 0.64 } else { 1.0 }))
                .child(text_col),
        )
        .child(trailing)
}

fn mcp_server_row(s: &State, entry: &McpEntry, gateway_on: On, busy: On, t: Tokens) -> El {
    let gateway_on = gateway_on == On::Yes;
    let busy = busy == On::Yes;
    let name = entry.server.name.clone();
    let (line, tone, fix) = mcp_status(entry, gateway_on.into());
    let status2 = [
        Some(mcp_transport_summary(&entry.server)),
        mcp_process_summary(entry),
        Some(mcp_scope_summary(&entry.server, |id| {
            s.projects
                .iter()
                .find(|project| project.id == id)
                .map(|project| project.name.clone())
        })),
    ]
    .into_iter()
    .flatten()
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(" · ");
    let entry_for_sheet = entry.clone();
    let mut trailing = row().items_center().gap(8.0);
    if fix == Some("add_token") {
        let entry_for_fix = entry.clone();
        trailing = trailing.child(button(
            &format!("tools-fix-{name}"),
            "Add token",
            t,
            move |s: &mut State| {
                if s.settings.tools_busy.is_empty() {
                    s.settings.open_tool_sheet(Some(&entry_for_fix), None);
                }
            },
        ));
    }
    if fix == Some("check") && gateway_on && entry.server.enabled {
        let check_name = name.clone();
        let busy_here = s.settings.tools_busy == name;
        trailing = trailing.child(ghost_btn(
            &format!("tools-check-{name}"),
            if busy_here {
                "Starting…"
            } else if entry.state == "failed" {
                "Try again"
            } else {
                "Start now"
            },
            t.dim(0.8),
            t,
            move |s: &mut State| {
                if s.settings.tools_busy.is_empty() {
                    s.settings.tools_busy = check_name.clone();
                    s.settings.tools_error = None;
                    s.settings.queue_call(Call::ToolsCheck(check_name.clone()));
                }
            },
        ));
    }
    let raw = entry.server.raw.clone();
    let enabled = entry.server.enabled;
    let toggle_name = name.clone();
    trailing = trailing.child(
        switch(
            &format!("tools-enabled-{name}"),
            enabled.into(),
            t,
            move |s: &mut State| {
                if !s.settings.tools_busy.is_empty() {
                    return;
                }
                let mut server = raw.clone();
                server["enabled"] = serde_json::json!(!enabled);
                s.settings.tools_busy = toggle_name.clone();
                s.settings.tools_error = None;
                s.settings.queue_call(Call::ToolsSave {
                    server: server.to_string(),
                    previous_name: None,
                    found: None,
                });
            },
        )
        .opacity(if busy { 0.5 } else { 1.0 }),
    );
    mcp_press_row(
        &format!("tools-open-{name}"),
        &format!("Edit {name}"),
        &name,
        &line,
        tone,
        Some(status2),
        busy.into(),
        trailing,
        move |s: &mut State| {
            if s.settings.tools_busy.is_empty() {
                s.settings.open_tool_sheet(Some(&entry_for_sheet), None);
            }
        },
        t,
    )
}

/// Segmented row with per-option press (sheet forms).
fn seg_row(
    key: &str,
    options: &[&str],
    selected: usize,
    t: Tokens,
    pick: impl Fn(&mut State, usize) + Clone + 'static,
) -> El {
    let mut track = row()
        .key(key.to_owned())
        .h(28.0)
        .items_center()
        .padding(2.0)
        .gap(2.0)
        .radius(11.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.05 }));
    for (i, name) in options.iter().enumerate() {
        let on = i == selected;
        let pick = pick.clone();
        track = track.child(
            row()
                .key(format!("{key}-{i}"))
                .role("button")
                .label((*name).to_owned())
                .a11y_selected(on)
                .h(24.0)
                .grow(1.0)
                .center()
                .radius(9.0)
                .fill(if on {
                    accent(t).alpha(if t.dark { 0.18 } else { 0.12 })
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.04))
                .on_press(move |s: &mut State| pick(s, i))
                .child(label(
                    name,
                    13.0,
                    500.0,
                    if on { accent_fg(t) } else { t.dim(0.68) },
                )),
        );
    }
    track
}

fn sheet_field(title: &str, hint: &str, control: El, t: Tokens) -> El {
    let mut field = col()
        .gap(6.0)
        .child(label(title, 14.0, 500.0, t.text).font(font(14.0, 500.0).lh(21.0)))
        .child(control);
    if !hint.is_empty() {
        field = field.child(
            label(hint, 12.0, 400.0, t.dim(0.62))
                .font(font(12.0, 400.0).lh(18.0))
                .wrap(),
        );
    }
    field
}

fn sheet_text(
    s: &State,
    slot: usize,
    key: &str,
    label_text: &str,
    placeholder: &str,
    secret: crate::edit_menu::Masked,
    t: Tokens,
) -> El {
    let edit = s
        .settings
        .tools_edits
        .get(slot)
        .cloned()
        .unwrap_or_default();
    // Leak-free slot borrow: the edit shown is a clone for
    // paint; on_edit returns the live slot by index. The
    // pool is sized when the sheet opens / rows are added.
    // A value marked Secret paints masked and never cuts
    // or copies (v1 948c8db masked-field rule; Rune
    // `El::secure` also drops selection/undo/IME and
    // redacts accessibility text). Unchecking Secret
    // reveals it again, as v1's `secure: !revealed`.
    let mut input = text_input(&edit, font(13.0, 400.0).mono());
    if secret == crate::edit_menu::Masked::Yes {
        input = input.secure();
    }
    row()
        .w_full()
        .h(32.0)
        .items_center()
        .px(10.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
        .border(1.0, t.wash(0.09))
        .child(
            input
                .single_line()
                .key(key.to_owned())
                .label(label_text.to_owned())
                .color(t.text)
                .placeholder(placeholder.to_owned(), t.dim(0.4))
                .on_edit(move |s: &mut State| {
                    if slot >= s.settings.tools_edits.len() {
                        s.settings.tools_edits.resize(slot + 1, TextEdit::default());
                    }
                    &mut s.settings.tools_edits[slot]
                })
                .grow(1.0)
                .shrink(),
        )
}

fn sheet_check(
    key: &str,
    label_text: &str,
    checked: On,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let checked = checked == On::Yes;
    row()
        .key(key.to_owned())
        .role("checkbox")
        .label(label_text.to_owned())
        .a11y_selected(checked)
        .items_center()
        .gap(8.0)
        .on_press(on_press)
        .child(
            el().size(18.0, 18.0)
                .radius(5.0)
                .center()
                .fill(if checked {
                    accent(t)
                } else {
                    Color::TRANSPARENT
                })
                .border(1.0, if checked { accent(t) } else { t.dim(0.35) })
                .child(if checked {
                    label("✓", 12.0, 700.0, t.on_accent())
                } else {
                    el().size(0.0, 0.0)
                }),
        )
        .child(label(label_text, 14.0, 400.0, t.text))
}

/// Tools server sheet (v1 ServerSheet): right-docked 520
/// panel over a scrim; remove confirm over it.
fn tools_sheet(s: &State, t: Tokens) -> Option<El> {
    let st = &s.settings;
    let sheet = st.tools_sheet.as_ref()?;
    let form = &sheet.form;
    let agent = sheet
        .found
        .as_ref()
        .map(|(harness, _)| provider_display_name(harness).to_owned())
        .unwrap_or_default();
    let (title, desc) = if let Some(name) = &sheet.entry_name {
        (
            format!("Edit {name}"),
            "Saving restarts the server. Threads pick up the change on their next turn.".to_owned(),
        )
    } else if let Some((_, name)) = &sheet.found {
        (
            format!("Add {name} from {agent}"),
            format!(
                "Check what {agent}’s settings say, then add it. It stays off until you switch it on, and {agent}’s settings stay as they are."
            ),
        )
    } else {
        (
            "Add server".to_owned(),
            "Koko starts the server and lists its tools for the threads you choose.".to_owned(),
        )
    };
    let mut body = col().px(24.0).pt(4.0).pb(24.0).gap(16.0);
    body = body.child(sheet_field(
        "Name",
        "Agents see its tools as name__tool.",
        sheet_text(
            s,
            0,
            "tools-form-name",
            "Server name",
            "github",
            crate::edit_menu::Masked::No,
            t,
        ),
        t,
    ));
    body = body.child(seg_row(
        "tools-form-kind",
        &["Command", "Web address"],
        form.kind,
        t,
        |s: &mut State, i: usize| {
            if let Some(sheet) = &mut s.settings.tools_sheet
                && sheet.form.kind != i
            {
                sheet.form.kind = i;
                sheet.form.values.clear();
                s.settings.tools_edits.truncate(5);
            }
        },
    ));
    if form.kind == 0 {
        body = body.child(sheet_field(
            "Command",
            "A program on this computer’s PATH, or its full path. ${NAME} reads Koko’s environment.",
            sheet_text(s, 1, "tools-form-command", "Command", "npx", crate::edit_menu::Masked::No, t),
            t,
        ));
        body = body.child(sheet_field(
            "Arguments",
            "One per line.",
            sheet_text(
                s,
                2,
                "tools-form-args",
                "Arguments",
                "-y",
                crate::edit_menu::Masked::No,
                t,
            ),
            t,
        ));
        body = body.child(sheet_field(
            "Working folder",
            "Optional. A full path.",
            sheet_text(
                s,
                3,
                "tools-form-cwd",
                "Working folder",
                "",
                crate::edit_menu::Masked::No,
                t,
            ),
            t,
        ));
        body = body.child(sheet_field(
            "Processes",
            "Automatic runs a browser server once per thread, so chats never share its tabs or sign-ins, and any other server once for every thread.",
            seg_row(
                "tools-form-process",
                &["Automatic", "One shared", "One per thread"],
                form.process,
                t,
                |s: &mut State, i: usize| {
                    if let Some(sheet) = &mut s.settings.tools_sheet {
                        sheet.form.process = i;
                    }
                },
            ),
            t,
        ));
        body = body.child(sheet_field(
            "When idle",
            "Off: stopped after 30 minutes with no thread using it, and started again when one does. On: kept running, for a server that holds state that must stay warm.",
            row().child(switch(
                "tools-form-keep-running",
                form.keep_running.into(),
                t,
                |s: &mut State| {
                    if let Some(sheet) = &mut s.settings.tools_sheet {
                        sheet.form.keep_running = !sheet.form.keep_running;
                    }
                },
            )),
            t,
        ));
    } else {
        body = body.child(sheet_field(
            "Address",
            "https://, or http:// for a server on this computer.",
            sheet_text(
                s,
                4,
                "tools-form-url",
                "Address",
                "https://example.com/mcp",
                crate::edit_menu::Masked::No,
                t,
            ),
            t,
        ));
    }
    // Env / headers values.
    let noun = if form.kind == 0 {
        "Environment"
    } else {
        "Headers"
    };
    let mut values_block = col().gap(8.0);
    for (i, (secret, saved)) in form.values.iter().enumerate() {
        let key_slot = 5 + i * 2;
        let placeholder = if *saved {
            if sheet.found.is_some() {
                format!("From {agent}; type to replace")
            } else {
                "Saved; type to replace".to_owned()
            }
        } else {
            String::new()
        };
        values_block = values_block.child(
            row()
                .items_center()
                .gap(8.0)
                .child(el().w(138.0).child(sheet_text(
                    s,
                    key_slot,
                    &format!("tools-form-key-{i}"),
                    &format!("{noun} name"),
                    if form.kind == 0 {
                        "GITHUB_TOKEN"
                    } else {
                        "Authorization"
                    },
                    crate::edit_menu::Masked::No,
                    t,
                )))
                .child(el().w(168.0).child(sheet_text(
                    s,
                    key_slot + 1,
                    &format!("tools-form-value-{i}"),
                    "Value",
                    &placeholder,
                    (*secret).into(),
                    t,
                )))
                .child(sheet_check(
                    &format!("tools-form-secret-{i}"),
                    "Secret",
                    (*secret).into(),
                    t,
                    move |s: &mut State| {
                        if let Some(sheet) = &mut s.settings.tools_sheet
                            && let Some(row) = sheet.form.values.get_mut(i)
                        {
                            row.0 = !row.0;
                            row.1 = row.0 && row.1;
                        }
                    },
                ))
                .child(ghost_btn(
                    &format!("tools-form-remove-{i}"),
                    "Remove",
                    t.dim(0.8),
                    t,
                    move |s: &mut State| {
                        if let Some(sheet) = &mut s.settings.tools_sheet
                            && i < sheet.form.values.len()
                        {
                            sheet.form.values.remove(i);
                            let edits = &mut s.settings.tools_edits;
                            if 6 + i * 2 < edits.len() {
                                edits.remove(6 + i * 2);
                                edits.remove(5 + i * 2);
                            }
                        }
                    },
                )),
        );
    }
    let http = form.kind == 1;
    values_block = values_block.child(row().child(ghost_btn(
        "tools-form-add-value",
        if http { "Add header" } else { "Add variable" },
        t.dim(0.8),
        t,
        move |s: &mut State| {
            if let Some(sheet) = &mut s.settings.tools_sheet {
                sheet.form.values.push((http, false));
                s.settings.tools_edits.push(TextEdit::default());
                s.settings.tools_edits.push(TextEdit::default());
            }
        },
    )));
    body = body.child(sheet_field(
        noun,
        if form.kind == 0 {
            "Mark tokens and keys secret: Koko keeps them in its encrypted store and never shows them again."
        } else {
            "Put a token in a secret header, such as Authorization."
        },
        values_block,
        t,
    ));
    // Projects scope.
    let mut projects_block = col().gap(0.0).child(seg_row(
        "tools-form-projects",
        &["Every project", "Only some"],
        usize::from(form.projects.is_some()),
        t,
        |s: &mut State, i: usize| {
            if let Some(sheet) = &mut s.settings.tools_sheet {
                sheet.form.projects = if i == 0 {
                    None
                } else {
                    Some(sheet.form.projects.clone().unwrap_or_default())
                };
            }
        },
    ));
    if let Some(chosen) = &form.projects {
        let mut list = col().gap(6.0).pt(8.0);
        for project in &s.projects {
            let id = project.id.clone();
            let checked = chosen.contains(&id);
            list = list.child(sheet_check(
                &format!("tools-form-project-{id}"),
                &project.name,
                checked.into(),
                t,
                move |s: &mut State| {
                    if let Some(sheet) = &mut s.settings.tools_sheet
                        && let Some(projects) = &mut sheet.form.projects
                    {
                        if projects.contains(&id) {
                            projects.retain(|p| p != &id);
                        } else {
                            projects.push(id.clone());
                        }
                    }
                },
            ));
        }
        projects_block = projects_block.child(list);
    }
    body = body.child(sheet_field(
        "Projects",
        "Threads in these projects can use it.",
        projects_block,
        t,
    ));
    // Agents scope.
    let mut agents_block = col().gap(0.0).child(seg_row(
        "tools-form-harnesses",
        &["Every agent", "Only some"],
        usize::from(form.harnesses.is_some()),
        t,
        |s: &mut State, i: usize| {
            if let Some(sheet) = &mut s.settings.tools_sheet {
                sheet.form.harnesses = if i == 0 {
                    None
                } else {
                    Some(sheet.form.harnesses.clone().unwrap_or_default())
                };
            }
        },
    ));
    if let Some(chosen) = &form.harnesses {
        let mut list = col().gap(6.0).pt(8.0);
        for kind in GATEWAY_HARNESSES {
            let checked = chosen.iter().any(|h| h == kind);
            list = list.child(sheet_check(
                &format!("tools-form-harness-{kind}"),
                provider_display_name(kind),
                checked.into(),
                t,
                move |s: &mut State| {
                    if let Some(sheet) = &mut s.settings.tools_sheet
                        && let Some(harnesses) = &mut sheet.form.harnesses
                    {
                        if harnesses.iter().any(|h| h == kind) {
                            harnesses.retain(|h| h != kind);
                        } else {
                            harnesses.push(kind.to_owned());
                        }
                    }
                },
            ));
        }
        agents_block = agents_block.child(list);
    }
    body = body.child(sheet_field(
        "Agents",
        "Pi and Antigravity can’t use gateway servers yet.",
        agents_block,
        t,
    ));
    if sheet.entry_name.is_some() {
        let calls = match &sheet.operations {
            Some(lines) if !lines.is_empty() => {
                let mut list = col().gap(4.0);
                for (line, tone) in lines {
                    list = list.child(
                        label(
                            line,
                            14.0,
                            400.0,
                            match tone.as_str() {
                                "danger" => t.red,
                                "warning" => hue(0x00B4_5309),
                                _ => t.dim(0.62),
                            },
                        )
                        .font(font(14.0, 400.0).lh(21.7))
                        .wrap(),
                    );
                }
                list
            }
            Some(_) => col().child(label("No calls yet.", 14.0, 400.0, t.dim(0.62))),
            None => col().child(label("Reading…", 14.0, 400.0, t.dim(0.62))),
        };
        body = body.child(sheet_field(
            "Recent calls",
            "Each call is recorded before it is sent. A call cut off by a stop is never sent again.",
            calls,
            t,
        ));
    }
    if let Some(problem) = &sheet.problem {
        body = body.child(label(problem, 14.0, 400.0, t.red).wrap());
    }
    if let Some(error) = &sheet.error {
        body = body.child(
            label(error, 14.0, 400.0, t.red)
                .key("tools-form-error")
                .wrap(),
        );
    }
    let save_label = if sheet.saving {
        "Saving…"
    } else if sheet.entry_name.is_some() {
        "Save"
    } else if sheet.found.is_some() {
        "Add, switched off"
    } else {
        "Add"
    };
    let mut footer = row().items_center().gap(8.0).px(24.0).py(16.0);
    if sheet.entry_name.is_some() {
        footer = footer.child(
            row()
                .key("tools-remove")
                .role("button")
                .label("Remove".to_owned())
                .h(32.0)
                .items_center()
                .px(14.0)
                .radius(8.0)
                .fill(t.red)
                .hover(t.red.alpha(0.85))
                .on_press(|s: &mut State| {
                    if let Some(sheet) = &mut s.settings.tools_sheet
                        && !sheet.saving
                    {
                        sheet.confirming_remove = true;
                    }
                })
                .child(label("Remove", 13.5, 500.0, Color::WHITE)),
        );
    }
    footer = footer
        .child(el().grow(1.0))
        .child(button("tools-cancel", "Cancel", t, |s: &mut State| {
            s.settings.tools_sheet = None;
        }))
        .child(primary_btn("tools-save", save_label, t, |s: &mut State| {
            s.settings.save_tool_sheet();
        }));
    let panel = col()
        .key("tools-server-sheet")
        .w(520.0)
        .h_full()
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(8.0, 40.0, Color::BLACK.alpha(0.25))
        .child(
            row()
                .px(24.0)
                .pt(24.0)
                .pb(12.0)
                .gap(12.0)
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(8.0)
                        .child(label(&title, 20.0, 600.0, t.text))
                        .child(label(&desc, 14.0, 400.0, t.dim(0.62)).wrap()),
                )
                .child(
                    el().key("tools-sheet-close")
                        .role("button")
                        .label("Close".to_owned())
                        .size(32.0, 32.0)
                        .radius(8.0)
                        .center()
                        .hover(t.wash(0.05))
                        .on_press(|s: &mut State| s.settings.tools_sheet = None)
                        .child(label("×", 20.0, 400.0, t.dim(0.62))),
                ),
        )
        .child(
            body.scroll(ScrollSpec::default())
                .shrink()
                .min_h(0.0)
                .grow(1.0),
        )
        .child(el().h(1.0).fill(t.wash(0.09)))
        .child(footer);
    let layer = row()
        .key("tools-sheet-scrim")
        .w_full()
        .h_full()
        .justify_end()
        .fill(Color::BLACK.alpha(0.6))
        .child(panel)
        .absolute(0.0, 0.0);
    if sheet.confirming_remove
        && let Some(name) = &sheet.entry_name
    {
        let remove_name = name.clone();
        let confirm = col()
            .key("tools-remove-confirm")
            .w(448.0)
            .radius(22.0)
            .fill(t.popover)
            .border(1.0, t.wash(0.10))
            .shadow(8.0, 40.0, Color::BLACK.alpha(0.25))
            .clip_rounded(22.0)
            .child(
                col()
                    .gap(6.0)
                    .px(16.0)
                    .pt(16.0)
                    .pb(8.0)
                    .child(label(&format!("Remove {name}?"), 18.0, 600.0, t.text).wrap())
                    .child(
                        label(
                            "Koko stops the server and deletes its saved secrets. Your agents’ own settings stay as they are.",
                            14.0,
                            400.0,
                            t.dim(0.68),
                        )
                        .wrap(),
                    ),
            )
            .child(
                row()
                    .justify_end()
                    .items_center()
                    .gap(8.0)
                    .px(16.0)
                    .py(12.0)
                    .child(button("tools-remove-cancel", "Cancel", t, |s: &mut State| {
                        if let Some(sheet) = &mut s.settings.tools_sheet {
                            sheet.confirming_remove = false;
                        }
                    }))
                    .child(
                        row()
                            .key("tools-remove-yes")
                            .role("button")
                            .label(format!("Remove {name}"))
                            .h(36.0)
                            .items_center()
                            .px(16.0)
                            .radius(9.0)
                            .fill(t.red)
                            .hover(t.red.alpha(0.85))
                            .on_press(move |s: &mut State| {
                                if let Some(sheet) = &mut s.settings.tools_sheet {
                                    sheet.saving = true;
                                    sheet.confirming_remove = false;
                                }
                                s.settings
                                    .queue_call(Call::ToolsRemove(remove_name.clone()));
                            })
                            .child(label(&format!("Remove {name}"), 14.0, 500.0, Color::WHITE)),
                    ),
            );
        return Some(
            col()
                .w_full()
                .h_full()
                .child(layer)
                .child(
                    col()
                        .w_full()
                        .h_full()
                        .center()
                        .fill(Color::BLACK.alpha(0.6))
                        .child(confirm)
                        .absolute(0.0, 0.0),
                )
                .absolute(0.0, 0.0),
        );
    }
    Some(layer)
}

/// Requests surface: queue slivers + the front card over the
/// composer column (v1 StackedPanel + ApprovalCard). Only
/// the front request paints; answering advances the queue.
pub fn requests_view(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    let mut column = col().key("requests-column").w(736.0).items_center();
    let Some(front) = st.requests.first() else {
        // Restore notice (v1 ExpiredNotice, 2454237): a
        // declined/expired draft no composer took back yet.
        // Sentence hint wraps and shrinks so it never clips
        // behind Dismiss/Restore at narrow widths.
        let thread_id = crate::current_thread_id(s);
        let pending = st.question_drafts.iter().find(|draft| {
            draft.restore_pending
                && (draft.thread_id.is_empty() || draft.thread_id == thread_id)
                && (!draft_restore_lines(draft).is_empty()
                    || !draft_restore_attachments(draft).is_empty())
        });
        let Some(pending) = pending else {
            return column;
        };
        let key = pending.key.clone();
        let dismiss_key = key.clone();
        return column.child(
            col()
                .key("request-restore-notice")
                .w(736.0)
                .radius(13.0)
                .fill(t.popover)
                .border(1.0, t.wash(0.076))
                .px(16.0)
                .py(12.0)
                .gap(4.0)
                .child(label("Your typed answer is saved", 14.0, 600.0, t.text))
                .child(
                    row()
                        .items_center()
                        .gap(10.0)
                        .child(
                            label(
                                "Restore them into the composer to review and send.",
                                13.0,
                                400.0,
                                t.dim(0.62),
                            )
                            .wrap()
                            .grow(1.0)
                            .shrink(),
                        )
                        .child(button(
                            "request-restore-dismiss",
                            "Dismiss",
                            t,
                            move |s: &mut State| {
                                s.settings.clear_question_draft(&dismiss_key);
                            },
                        ))
                        .child(button(
                            "request-restore-answers",
                            "Restore answers",
                            t,
                            move |s: &mut State| {
                                crate::restore_pending_draft(s, &key);
                            },
                        )),
                ),
        );
    };
    // Sheets peeking above the card while more wait (max 2).
    let sliver = |width: f32, alpha: f32| {
        el().w(width)
            .h(5.0)
            // Sliver tops pitch 4 in the refs
            // (443/447, front card top 451).
            .mb(-1.0)
            .corners([10.0, 10.0, 0.0, 0.0])
            .fill(t.popover.alpha(alpha))
            // Border fades with the sheet (refs: sliver
            // top rows 232/230 light, 38/50 dark).
            .border(1.0, t.wash(0.076 * alpha))
    };
    if st.requests.len() > 2 {
        column = column.child(sliver(736.0 * 0.84, 0.45));
    }
    if st.requests.len() > 1 {
        column = column.child(sliver(736.0 * 0.887, 0.7));
    }
    let mut card = col()
        .key("request-card")
        .w(736.0)
        .radius(13.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.076))
        .child(
            // Card top moved down 2 with the slivers;
            // hide row gives it back so body pitch
            // (well/options) stays on the ref rows.
            row().mt(5.0).mb(-2.0).mx(6.0).child(el().grow(1.0)).child(
                row()
                    .key("request-hide")
                    .role("button")
                    .label("Hide this request while reading")
                    .h(22.0)
                    .items_center()
                    .px(8.0)
                    .radius(7.0)
                    .hover(t.wash(0.045))
                    .on_press(|s: &mut State| {
                        s.settings.requests_open = false;
                    })
                    .child(label("Hide while I read", 12.0, 500.0, t.dim(0.45))),
            ),
        );
    // Card geometry off the 6b5042c refs: front card
    // x422-1157 (736 wide, composer width), y451-714,
    // hide ink y463, header tile y490-513, well
    // y524-559, highlighted fill y570-601, option
    // badges y577/611/647, hint kbd y682-699. Header
    // and hint rows sit 1px high in the ref than a
    // plain centred stack paints them; the well and
    // option pitches below give the pixel back so
    // every later row stays on its ref row.
    // px17: ref content x439-1140 inside the 422-1157
    // card (border counts toward the 16 inset in v1).
    let mut body = col().px(17.0).pt(15.0).pb(13.0);
    // Header: glyph tile, title, queue badge, folder chip.
    let mut header = row()
        .mt(-1.0)
        .items_center()
        .gap(10.0)
        .min_h(24.0)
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
                    .color(t.dim(0.62)),
                ),
        )
        .child(
            label(&front.title, 14.0, 600.0, t.text)
                .grow(1.0)
                .shrink()
                .truncate(),
        );
    if st.requests.len() > 1 {
        header = header.child(
            row()
                .h(20.0)
                .items_center()
                .px(7.0)
                .radius(10.0)
                .fill(accent(t).alpha(if t.dark { 0.16 } else { 0.10 }))
                .child(label(
                    &format!("1 of {}", st.requests.len()),
                    11.5,
                    600.0,
                    accent_fg(t),
                )),
        );
    }
    header = header.child(
        row()
            .h(22.0)
            .items_center()
            .gap(5.0)
            .pl(7.0)
            .pr(9.0)
            .radius(11.0)
            .fill(t.wash(0.06))
            .child(icon(&FOLDER, 13.0).color(t.pack(0x00FE_C844)))
            .child(label(&front.chip, 12.0, 500.0, t.dim(0.68)).truncate()),
    );
    body = body.child(header);
    // Content well: command mono with $ gutter, else plain.
    let well_text = if front.mono_well {
        row()
            .gap(10.0)
            .child(label("$", 12.0, 400.0, t.dim(0.45)).font(font(12.0, 400.0).mono()))
            .child(
                label(&front.well, 12.0, 400.0, t.dim(0.88))
                    .font(font(12.0, 400.0).mono())
                    .wrap()
                    .grow(1.0)
                    .shrink(),
            )
    } else {
        row().child(
            label(&front.well, 13.0, 400.0, t.dim(0.88))
                .wrap()
                .grow(1.0)
                .shrink(),
        )
    };
    body = body.child(
        col()
            .key("request-well")
            .mt(10.0)
            .pl(10.0)
            .pr(12.0)
            .pt(11.0)
            .pb(10.0)
            .radius(9.0)
            .fill(if t.dark {
                hue(0x0023_2323)
            } else {
                hue(0x00EA_E9E4)
            })
            .border(1.0, t.wash(0.06))
            .child(well_text),
    );
    // Typed answer (v1 QuestionCard custom field /
    // ui_input form): declining returns it to the composer.
    if front.custom {
        body = body.child(
            col()
                .key("request-custom")
                .mt(10.0)
                .gap(6.0)
                .child(label("Your answer", 12.0, 500.0, t.dim(0.62)))
                .child(
                    row()
                        .h(32.0)
                        .items_center()
                        .px(10.0)
                        .radius(9.0)
                        .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
                        .border(1.0, t.wash(0.08))
                        .child(
                            text_input(&st.request_custom, font(13.5, 400.0))
                                .key("request-custom-input")
                                .label("Your answer")
                                .color(t.text)
                                .placeholder("Type your answer".to_owned(), t.dim(0.5))
                                .on_edit(|s: &mut State| &mut s.settings.request_custom)
                                .grow(1.0)
                                .shrink(),
                        ),
                ),
        );
    }
    // Numbered rows, bled 8 into the gutter. Ref pitch:
    // highlighted fill 32 tall, plain rows 36, no gap —
    // badges land y577/611/647.
    let mut rows = col().mt(10.0).mx(-8.0);
    for (i, (name, _kind)) in front.options.iter().enumerate() {
        let highlighted = i == 0;
        let fg = if highlighted { accent_fg(t) } else { t.text };
        rows = rows.child(
            row()
                .key(format!("request-option-{i}"))
                .role("button")
                .label(name.clone())
                .min_h(if highlighted { 32.0 } else { 36.0 })
                .items_center()
                .gap(10.0)
                .px(8.0)
                .py(7.0)
                .radius(10.0)
                .fill(if highlighted {
                    accent(t).alpha(if t.dark { 0.16 } else { 0.09 })
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.045))
                .on_press(move |s: &mut State| crate::answer_request(s, i))
                .child(
                    el().w(24.0).h(18.0).center().child(
                        el().size(18.0, 18.0)
                            .radius(5.0)
                            .center()
                            .border(
                                1.0,
                                if highlighted {
                                    accent(t).alpha(0.6)
                                } else {
                                    t.wash(0.12)
                                },
                            )
                            .child(label(
                                &format!("{}", i + 1),
                                11.0,
                                600.0,
                                if highlighted { fg } else { t.dim(0.62) },
                            )),
                    ),
                )
                .child(
                    option_label(name, fg, if highlighted { 600.0 } else { 500.0 }, t)
                        .grow(1.0)
                        .shrink(),
                )
                .child(if highlighted {
                    label("↵", 13.0, 400.0, fg)
                } else {
                    el().size(13.0, 13.0)
                }),
        );
    }
    body = body.child(rows);
    // Hint line + Cancel turn.
    let kbd = |keys: &str| {
        row()
            .h(18.0)
            .items_center()
            .px(5.0)
            .radius(5.0)
            .border(1.0, t.wash(0.10))
            .child(label(keys, 11.0, 500.0, t.dim(0.50)))
    };
    let hint = |text: &str| label(text, 12.0, 400.0, t.dim(0.36));
    body = body.child(
        row()
            .mt(6.0)
            .min_h(22.0)
            .items_center()
            .gap(5.0)
            .child(kbd("↑"))
            .child(kbd("↓"))
            .child(hint("to move"))
            .child(hint("·"))
            .child(kbd("1"))
            .child(hint("–"))
            .child(kbd(&front.options.len().to_string()))
            .child(hint("or"))
            .child(kbd("Enter"))
            .child(hint("to choose"))
            .child(el().grow(1.0))
            .child(
                row()
                    .key("request-cancel")
                    .role("button")
                    .label("Cancel turn")
                    .h(22.0)
                    .items_center()
                    .gap(6.0)
                    .pl(8.0)
                    .pr(6.0)
                    .radius(7.0)
                    .hover(t.wash(0.06))
                    .on_press(|s: &mut State| {
                        s.settings.cancel_turn();
                    })
                    .child(label("Cancel turn", 12.0, 500.0, t.dim(0.50)))
                    .child(kbd("esc")),
            ),
    );
    card = card.child(body);
    column.child(card)
}

/// Option label with `code` parts as mono chips (RowLabel).
fn option_label(name: &str, fg: Color, weight: f32, t: Tokens) -> El {
    if !name.contains('`') {
        return label(name, 13.0, weight, fg).truncate();
    }
    let mut row_el = row().items_center().gap(4.0);
    for (i, part) in name.split('`').enumerate() {
        if part.is_empty() {
            continue;
        }
        if i % 2 == 1 {
            row_el = row_el.child(
                row()
                    .h(20.0)
                    .items_center()
                    .px(5.0)
                    .radius(5.0)
                    .fill(if weight > 500.0 {
                        accent(t).alpha(0.2)
                    } else {
                        t.wash(0.06)
                    })
                    .child(label(part, 11.5, 400.0, fg).font(font(11.5, 400.0).mono())),
            );
        } else {
            row_el = row_el.child(label(part.trim(), 13.0, weight, fg));
        }
    }
    row_el
}

/// One starter template (v1 `ScheduleTemplate`).
pub struct Template {
    /// v1 template id; the dismissal key.
    pub id: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
    /// Timing line on the empty-page cards.
    pub timing: &'static str,
    pub prompt: &'static str,
    pub timing_json: &'static str,
}

/// Starter templates (v1 SCHEDULE_TEMPLATES). Pressing
/// one opens the editor prefilled, unsaved.
static TEMPLATES: [Template; 3] = [
    Template {
        id: "nightly-test-self-healing",
        name: "Nightly test self-healing",
        blurb: "Run the tests overnight, fix what broke",
        timing: "Every day at 2:00 AM",
        prompt: "Run the project\u{2019}s test suite. If everything passes, say so in one line. If tests fail, work out whether the code or the test is wrong, make the smallest fix on a new branch, run the failing tests again, and open a pull request describing the failure and the fix. Do not merge anything.",
        timing_json: "{\"kind\":\"daily\",\"time\":\"02:00\"}",
    },
    Template {
        id: "pr-gatekeeper",
        name: "PR gatekeeper",
        blurb: "Watch open pull requests for blockers",
        timing: "Weekdays at 9:00 AM",
        prompt: "Check the open pull requests. For each one, report whether its checks pass, whether it has merge conflicts, and whether it is waiting on review. Flag anything that has been blocked for more than a day and say what would unblock it. Do not merge, approve or close anything.",
        timing_json: "{\"kind\":\"weekly\",\"days\":[1,2,3,4,5],\"time\":\"09:00\"}",
    },
    Template {
        id: "dependency-watch",
        name: "Dependency watch",
        blurb: "Outdated and vulnerable dependencies, weekly",
        timing: "Mondays at 7:30 AM",
        prompt: "Check for outdated dependencies and known vulnerabilities. Update patch and minor versions, run the test suite, and open a pull request if it passes. List major-version updates and anything you could not update, with the reason. Do not merge anything.",
        timing_json: "{\"kind\":\"weekly\",\"days\":[1],\"time\":\"07:30\"}",
    },
];

/// Schedules rail page: list in the sidebar's place +
/// the editor for the open/new schedule, or the
/// choose-a-schedule empty page with starter templates.
/// v1 `PastRuns` (ScheduleEditor.tsx): header + run strip,
/// one row per run, and — when older runs exist past the
/// limit — one quiet line naming how many recent runs are
/// shown (945bf8c).
fn past_runs(st: &Settings, t: Tokens) -> El {
    let runs = st.schedule_runs.as_deref();
    let mut head =
        row()
            .items_center()
            .gap(12.0)
            .pb(8.0)
            .child(label("Past runs", 14.0, 600.0, t.text));
    if let Some(runs) = runs.filter(|runs| !runs.is_empty()) {
        // RunStrip: last 14, oldest first, 12px squares.
        let mut strip = row().key("schedule-run-strip").gap(3.0);
        for run in runs.iter().take(14).collect::<Vec<_>>().into_iter().rev() {
            let square = el()
                .key(format!("schedule-run-square-{}", run.id))
                .label(format!(
                    "{}, {}",
                    run.outcome_label(),
                    full_when(&run.started_at)
                ))
                .size(12.0, 12.0)
                .radius(3.0);
            strip = strip.child(match run.outcome.as_str() {
                "started" | "succeeded" => square.fill(t.green.alpha(0.75)),
                "failed" => square.fill(t.red),
                "skipped" => square.fill(t.wash(0.09)),
                "starting" => square.border(1.0, t.dim(0.45)),
                _ => square,
            });
        }
        head = head.child(strip);
    }
    let mut section = col().key("schedule-runs").pt(36.0).child(head);
    if let Some(error) = &st.schedule_runs_error {
        section = section.child(label(error, 12.0, 400.0, t.red).wrap());
    }
    if let Some(runs) = runs {
        if runs.is_empty() {
            section = section.child(label("No runs yet.", 13.0, 400.0, t.dim(0.62)));
        }
        for run in runs {
            let glyph = match run.outcome.as_str() {
                "started" | "succeeded" => icon(&CHECK, 14.0).color(t.green),
                "failed" => icon(&ALERT, 14.0).color(t.red),
                "skipped" => el().size(9.0, 2.0).radius(1.0).fill(t.dim(0.45)),
                _ => icon(&CLOCK, 14.0).color(t.dim(0.45)),
            };
            let meta = [
                full_when(&run.started_at),
                run.late_note.clone().unwrap_or_default(),
                run.reason
                    .clone()
                    .unwrap_or_else(|| run.machine_name.clone()),
            ]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
            let mut text_col = col()
                .grow(1.0)
                .shrink()
                .gap(1.0)
                .child(label(&run.outcome_label(), 13.0, 400.0, t.text))
                .child(label(&meta, 12.0, 400.0, t.dim(0.45)).wrap());
            if let Some(output) = &run.output {
                let shown = output.lines().take(3).collect::<Vec<_>>().join("\n");
                text_col = text_col.child(label(&shown, 12.0, 400.0, t.dim(0.62)).wrap());
            }
            let mut run_row = row()
                .key(format!("schedule-run-{}", run.id))
                .min_h(40.0)
                .gap(10.0)
                .py(6.0)
                .child(el().w(16.0).h(18.0).center().child(glyph))
                .child(text_col);
            if let Some(thread_id) = run
                .thread_id
                .clone()
                .filter(|_| run.queued || matches!(run.outcome.as_str(), "started" | "failed"))
            {
                run_row = run_row.child(button(
                    &format!("schedule-run-open-{}", run.id),
                    "Open thread",
                    t,
                    move |s: &mut State| {
                        s.record_nav();
                        s.settings.schedules_open = false;
                        s.new_chat = false;
                        if thread_id != s.open_thread {
                            s.open_thread = thread_id.clone();
                            s.pending_open = Some(thread_id.clone());
                            s.transcript.clear();
                        }
                    },
                ));
            }
            section = section.child(run_row);
        }
        if st.schedule_runs_older {
            section = section.child(
                col()
                    .key("schedule-runs-older-note")
                    .pt(6.0)
                    .pl(26.0)
                    .child(label(
                        &format!("Showing the {} most recent runs.", runs.len()),
                        12.0,
                        400.0,
                        t.dim(0.45),
                    )),
            );
        }
    }
    section
}

/// Editor text field bound to a `schedule_edits` slot
/// (clone for paint, live slot on edit, like sheet_text).
fn schedule_field(
    s: &State,
    slot: usize,
    key: &str,
    label_text: &str,
    placeholder: &str,
    size_weight: (f32, f32),
    t: Tokens,
) -> El {
    let edit = s
        .settings
        .schedule_edits
        .get(slot)
        .cloned()
        .unwrap_or_default();
    text_input(&edit, font(size_weight.0, size_weight.1))
        .key(key.to_owned())
        .label(label_text.to_owned())
        .color(t.text)
        .placeholder(placeholder.to_owned(), t.dim(0.45))
        .on_edit(move |s: &mut State| {
            if slot >= s.settings.schedule_edits.len() {
                s.settings
                    .schedule_edits
                    .resize(slot + 1, TextEdit::default());
            }
            &mut s.settings.schedule_edits[slot]
        })
        .grow(1.0)
        .shrink()
}

/// Small boxed field (v1 kit TextField): wash fill, border.
fn schedule_boxed_field(
    s: &State,
    slot: usize,
    key: &str,
    label_text: &str,
    placeholder: &str,
    width: f32,
    t: Tokens,
) -> El {
    row()
        .w(width)
        .h(32.0)
        .items_center()
        .px(10.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
        .border(1.0, t.wash(0.09))
        .child(
            schedule_field(s, slot, key, label_text, placeholder, (13.0, 400.0), t).single_line(),
        )
}

/// A row of the runs-with card (v1 CardRow): glyph + name
/// in the 98 label column, picker after, hairline divided.
fn schedule_card_row(label_text: &str, control: El, divided: On, t: Tokens) -> El {
    let mut row_el = row()
        .min_h(44.0)
        .items_center()
        .gap(10.0)
        .child(
            row()
                .w(98.0)
                .shrink()
                .items_center()
                .gap(9.0)
                .child(
                    el().size(16.0, 16.0)
                        .center()
                        .child(icon(&CALENDAR, 15.0).color(t.dim(0.62))),
                )
                .child(label(label_text, 13.0, 400.0, t.dim(0.62))),
        )
        .child(control);
    if divided == On::Yes {
        row_el = row_el.border_sides([1.0, 0.0, 0.0, 0.0], t.card_edge);
    }
    row_el
}

/// More-options form row (v1 FormRow): 112 label column.
fn schedule_form_row(label_text: &str, control: El, t: Tokens) -> El {
    row()
        .min_h(32.0)
        .items_center()
        .child(
            label(label_text, 13.0, 400.0, t.dim(0.62))
                .w(112.0)
                .shrink(),
        )
        .child(control)
}

/// One schedule model choice from the live
/// `providers.list` catalog (v1 ScheduleEditor reuses the
/// composer ModelPicker over `status.models`).
#[derive(Debug, Clone, PartialEq, Eq)]
struct ScheduleModel {
    id: String,
    name: String,
    efforts: Vec<String>,
    default_effort: Option<String>,
    is_default: bool,
}

/// Models the draft's agent offers; empty until the
/// catalog answers (the row then shows the saved model
/// by name and pressing it does nothing, never a fake
/// list). Per-model efforts fall back to the provider's
/// `supported_efforts`, as the composer picker does.
fn schedule_models(s: &State, provider_kind: &str) -> Vec<ScheduleModel> {
    let Some(row) = s.catalog.iter().find(|row| row.kind == provider_kind) else {
        return Vec::new();
    };
    row.models
        .iter()
        .map(|model| ScheduleModel {
            id: model.id.clone(),
            name: model.display_name.clone(),
            efforts: if model.efforts.is_empty() {
                row.supported_efforts.clone()
            } else {
                model.efforts.clone()
            },
            default_effort: model.default_effort.clone(),
            is_default: model.is_default,
        })
        .collect()
}

/// Next model on a cycle press: Default (`None`, v1
/// `model: null`) then each catalog model in order,
/// wrapping. A saved model the catalog no longer knows
/// cycles to Default first (it stays visible until
/// pressed). Picking a model carries its default effort
/// (v1 `onModelChange` patches model+effort together);
/// Default clears both.
fn next_schedule_model(
    models: &[ScheduleModel],
    current: &str,
) -> Option<(Option<String>, Option<String>)> {
    if models.is_empty() {
        return None;
    }
    let next = if current.is_empty() {
        Some(&models[0])
    } else {
        match models.iter().position(|model| model.id == current) {
            Some(index) => models.get(index + 1),
            None => None,
        }
    };
    Some(match next {
        Some(model) => (Some(model.id.clone()), model.default_effort.clone()),
        None => (None, None),
    })
}

/// Efforts for the draft's model: the picked model's, or
/// the catalog default model's when the draft model is
/// Default/unknown (v1 `current` in ScheduleEditor).
fn schedule_efforts(models: &[ScheduleModel], current_model: &str) -> Vec<String> {
    models
        .iter()
        .find(|model| model.id == current_model)
        .or_else(|| models.iter().find(|model| model.is_default))
        .map(|model| model.efforts.clone())
        .unwrap_or_default()
}

/// Next effort on a cycle press: Default (`None`, v1
/// `effort: null`) then each offered effort, wrapping;
/// an unoffered saved effort cycles to Default.
fn next_schedule_effort(efforts: &[String], current: &str) -> Option<Option<String>> {
    if efforts.is_empty() {
        return None;
    }
    Some(if current.is_empty() {
        Some(efforts[0].clone())
    } else {
        match efforts.iter().position(|effort| effort == current) {
            Some(index) => efforts.get(index + 1).cloned(),
            None => None,
        }
    })
}

/// Effort display label for a wire value (`xhigh` = XHigh,
/// as the composer picker paints it).
fn schedule_effort_label(wire: &str) -> String {
    match wire {
        "xhigh" => "XHigh".to_owned(),
        other => {
            let mut chars = other.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().collect::<String>() + chars.as_str()
            })
        }
    }
}

/// Sets one draft field from a picker press (locked repo
/// schedules refuse, v1 `patch`).
fn schedule_patch(s: &mut State, key: &str, value: serde_json::Value) {
    if schedule_locked(s) {
        return;
    }
    if let Some(editor) = &mut s.settings.schedule_editor {
        editor.draft[key] = value;
        editor.error = None;
    }
}

/// A shared schedule follows its repository file (v1
/// `locked`): the form shows it, edits refuse.
fn schedule_locked(s: &State) -> bool {
    let Some(id) = s
        .settings
        .schedule_editor
        .as_ref()
        .and_then(|editor| editor.id.as_ref())
    else {
        return false;
    };
    s.settings
        .schedules
        .iter()
        .find(|row| &row.id == id)
        .and_then(|row| serde_json::from_str::<serde_json::Value>(&row.raw).ok())
        .is_some_and(|schedule| schedule.get("repo").is_some_and(|repo| !repo.is_null()))
}

fn schedule_segment_pick(s: &mut State, index: usize) {
    if schedule_locked(s) {
        return;
    }
    let preset = match index {
        1 => {
            if s.settings
                .schedule_editor
                .as_ref()
                .is_some_and(|editor| editor.preset == "after_finish")
            {
                "after_finish"
            } else {
                "every_hours"
            }
        }
        2 => "once",
        _ => "weekdays",
    };
    s.settings.choose_schedule_preset(preset);
}

/// Kit TimePicker (v1 `kit/TimePicker.tsx`): hour and
/// minute scrolling columns, 176 tall, 28px options,
/// chosen on the accent; picking emits "HH:MM" into the
/// timing slot. In-flow under the time field here (v1
/// popover seam owed); opening does not centre-scroll
/// the columns yet.
fn schedule_time_picker(s: &State, slot: usize, t: Tokens) -> El {
    let value = s
        .settings
        .schedule_edits
        .get(slot)
        .map_or_else(String::new, |edit| edit.text.clone());
    let (hour, minute) = parse_time(&value);
    let column = |name: &str, count: u32, selected: u32, is_hour: bool| {
        let mut items = col().gap(2.0).padding(4.0);
        for entry in 0..count {
            let on = entry == selected;
            items = items.child(
                el().key(format!("schedule-time-picker-{name}-{entry:02}"))
                    .role("option")
                    .label(format!("{entry:02}"))
                    .a11y_selected(on)
                    .h(28.0)
                    .radius(10.0)
                    .center()
                    .fill(if on { accent(t) } else { Color::TRANSPARENT })
                    .hover(t.wash(0.08))
                    .on_press(move |s: &mut State| {
                        if schedule_locked(s) {
                            return;
                        }
                        let current = s
                            .settings
                            .schedule_edits
                            .get(slot)
                            .map_or_else(String::new, |edit| edit.text.clone());
                        let (h, m) = parse_time(&current);
                        if is_hour {
                            s.settings.pick_schedule_time(slot, entry, m);
                        } else {
                            s.settings.pick_schedule_time(slot, h, entry);
                        }
                    })
                    .child(label(
                        &format!("{entry:02}"),
                        13.0,
                        500.0,
                        if on { t.content } else { t.dim(0.62) },
                    )),
            );
        }
        col()
            .key(format!("schedule-time-picker-{name}"))
            .label(if is_hour { "Hour" } else { "Minute" })
            .grow(1.0)
            .shrink()
            .h(176.0)
            .child(items.scroll(ScrollSpec::default()).shrink().min_h(0.0))
    };
    row()
        .key("schedule-time-picker")
        .gap(4.0)
        .w(168.0)
        .child(column("hour", 24, hour, true))
        .child(el().w(1.0).fill(t.card_edge))
        .child(column("minute", 60, minute, false))
}

/// The schedule editor page (v1 ScheduleEditor.tsx):
/// name, summary, banners, prompt card, When card,
/// runs-with card, More options, save row, past runs.
/// Picker menus cycle on press in this build (the popover
/// seam is owed repo-wide); values and wire shapes are
/// v1's.
fn schedule_editor_view(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    let Some(editor) = &st.schedule_editor else {
        return col();
    };
    let draft = st.editor_draft().unwrap_or_default();
    let creating = editor.id.is_none();
    let locked = schedule_locked(s);
    let dirty = st.editor_dirty();
    let sched_row = editor
        .id
        .as_ref()
        .and_then(|id| st.schedules.iter().find(|row| &row.id == id));
    let raw: serde_json::Value = sched_row
        .and_then(|row| serde_json::from_str(&row.raw).ok())
        .unwrap_or_default();
    let text = |value: &serde_json::Value, key: &str| {
        value
            .get(key)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let timing = draft.get("timing").cloned().unwrap_or_default();
    let enabled = draft
        .get("enabled")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(true);
    let machine = draft.get("machine").cloned().unwrap_or_default();
    let machine_name = match text(&machine, "kind").as_str() {
        "fixed" => text(&machine, "name"),
        "any" => "any computer that's online".to_owned(),
        _ => "this computer".to_owned(),
    };
    let project_id = text(&draft, "project_id");
    let project_name = s
        .projects
        .iter()
        .find(|project| project.id == project_id && !project_id.is_empty())
        .map(|project| project.name.clone())
        .unwrap_or_else(|| project_id.clone());
    let provider_kind = draft
        .pointer("/provider/kind")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("claude-code")
        .to_owned();
    let agent_name = AGENT_KINDS
        .iter()
        .position(|kind| *kind == provider_kind)
        .map(|index| AGENTS[index].to_owned())
        .unwrap_or_else(|| provider_kind.clone());
    let model_name = text(&draft, "model");
    let permission = text(&draft, "permission_mode");
    let permission_label = PERMISSION_WIRE
        .iter()
        .position(|wire| *wire == permission)
        .map(|index| PERMISSION_MODES[index].0.to_owned())
        .unwrap_or_else(|| "Ask".to_owned());

    let mut page = col().key("schedule-editor").w(620.0).shrink();
    // Title-bar actions ride the page top in this build
    // (v1 SchedulesBar): Cancel creating, Pause/Resume +
    // Run now + Delete existing.
    let mut actions = row().items_center().gap(8.0).pb(12.0);
    actions = actions.child(el().grow(1.0));
    if creating {
        actions = actions.child(ghost_button(
            "schedule-cancel",
            "Cancel",
            t,
            |s: &mut State| {
                s.settings.schedule_editor = None;
                s.settings.open_schedule = None;
            },
        ));
    } else if let Some(row) = sched_row {
        let (id, was_enabled) = (row.id.clone(), row.enabled);
        actions = actions.child(button(
            "schedule-toggle",
            if was_enabled { "Pause" } else { "Resume" },
            t,
            move |s: &mut State| {
                if let Some(row) = s.settings.schedules.iter_mut().find(|row| row.id == id) {
                    row.enabled = !was_enabled;
                }
                s.settings.outbox.push(Out::ScheduleEnabled {
                    id: id.clone(),
                    enabled: !was_enabled,
                });
            },
        ));
        let run_id = row.id.clone();
        actions = actions.child(button(
            "schedule-run-now",
            "Run now",
            t,
            move |s: &mut State| {
                s.settings.queue_call(Call::ScheduleRunNow(run_id.clone()));
            },
        ));
        // v1's More menu Duplicate rides the page top
        // with the other title-bar actions (the menu seam
        // is owed with Share; see docs/tasks-r46.md).
        let dup_id = row.id.clone();
        actions = actions.child(ghost_button(
            "schedule-duplicate",
            "Duplicate",
            t,
            move |s: &mut State| {
                s.settings.duplicate_schedule(&dup_id);
            },
        ));
        actions = actions.child(ghost_button(
            "schedule-delete",
            "Delete…",
            t,
            |s: &mut State| {
                if let Some(editor) = &mut s.settings.schedule_editor {
                    editor.confirming_delete = true;
                }
            },
        ));
    }
    page = page.child(actions);
    if editor.confirming_delete {
        let id = editor.id.clone().unwrap_or_default();
        let name = text(&draft, "name");
        page = page.child(
            col()
                .key("delete-schedule")
                .gap(8.0)
                .padding(14.0)
                .mb(12.0)
                .radius(13.0)
                .fill(card_fill(t))
                .border(1.0, t.wash(0.09))
                .child(label(
                    &format!("Delete \u{201c}{name}\u{201d}?"),
                    14.0,
                    600.0,
                    t.text,
                ))
                .child(
                    label(
                        "It stops running, a run in progress is stopped, and its run history is removed. Its sessions are kept.",
                        13.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .wrap(),
                )
                .child(
                    row()
                        .gap(8.0)
                        .child(ghost_button(
                            "delete-schedule-cancel",
                            "Cancel",
                            t,
                            |s: &mut State| {
                                if let Some(editor) = &mut s.settings.schedule_editor {
                                    editor.confirming_delete = false;
                                }
                            },
                        ))
                        .child(destructive_button(
                            "delete-schedule-confirm",
                            "Delete schedule",
                            On::No,
                            t,
                            move |s: &mut State| {
                                s.settings
                                    .queue_call(Call::ScheduleDelete(id.clone()));
                            },
                        )),
                ),
        );
    }
    // Name: 28/650 borderless, placeholder is the prompt's
    // first line (v1).
    let prompt_first = text(&draft, "prompt")
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("Schedule name")
        .chars()
        .take(120)
        .collect::<String>();
    page = page.child(
        row().h(40.0).items_center().child(
            schedule_field(
                s,
                0,
                "schedule-name",
                "Name",
                &prompt_first,
                (28.0, 650.0),
                t,
            )
            .single_line(),
        ),
    );
    // Summary card (existing at top, creating above save).
    let preview_times: Vec<String> = editor
        .preview
        .as_ref()
        .map(|(times, _)| times.clone())
        .unwrap_or_default();
    let timing_error = editor.preview.as_ref().and_then(|(_, error)| error.clone());
    let next = if dirty || creating {
        preview_times.first().cloned()
    } else {
        sched_row
            .map(|row| row.next_run_at.clone())
            .filter(|next| !next.is_empty())
    };
    let phrase = timing_phrase(&timing);
    let place = if text(&machine, "kind") == "any" {
        "on any computer that's online".to_owned()
    } else {
        format!("on {machine_name}")
    };
    let (headline, detail) = if !enabled {
        (
            "Paused".to_owned(),
            format!("Once resumed, it runs {phrase} {place}."),
        )
    } else if let Some(next) = &next {
        (
            format!(
                "{} run {}",
                if creating { "First" } else { "Next" },
                full_when(next)
            ),
            format!(
                "{}{} {place}. {}",
                phrase
                    .chars()
                    .next()
                    .map_or(String::new(), |c| c.to_uppercase().collect()),
                &phrase[phrase.chars().next().map_or(0, char::len_utf8)..],
                if text(&draft, "missed") == "skip" {
                    "If it can't run then, that run is skipped."
                } else {
                    "If it can't run then, it runs once when it's back."
                }
            ),
        )
    } else if text(&timing, "kind") == "once" && !creating {
        ("It has run".to_owned(), format!("{phrase} {place}."))
    } else {
        ("No run coming up".to_owned(), format!("{phrase} {place}."))
    };
    let last_failed = raw
        .get("last_run")
        .filter(|run| text(run, "outcome") == "failed")
        .cloned();
    // v1 Summary countdown beside the headline, accent
    // ink; paused/finished schedules carry no next run
    // in v1's summary parts, so no countdown either.
    // Painted from the frame's now (v1 re-renders each
    // minute; this build repaints on its poll cadence).
    let until = if enabled {
        next.as_deref()
            .and_then(|next| schedule_countdown(next, crate::daemon::now_unix()))
    } else {
        None
    };
    let summary = |prominent: On| {
        let prominent = prominent == On::Yes;
        let mut headline_row = row().items_center().gap(8.0).child(label(
            &headline,
            if prominent { 17.0 } else { 14.0 },
            600.0,
            t.text,
        ));
        if let Some(until) = &until {
            headline_row = headline_row.child(label(
                until,
                if prominent { 15.0 } else { 13.0 },
                600.0,
                accent_fg(t),
            ));
        }
        let (tile, glyph_color, tile_fill) = if !enabled {
            (40.0, t.dim(0.62), t.wash(0.06))
        } else if last_failed.is_some() && prominent {
            (40.0, t.red, t.red.alpha(0.14))
        } else {
            (
                if prominent { 40.0 } else { 32.0 },
                accent_fg(t),
                accent(t).alpha(0.14),
            )
        };
        row()
            .key(if prominent {
                "schedule-summary"
            } else {
                "schedule-summary-new"
            })
            .items_center()
            .gap(12.0)
            .padding(if prominent { 14.0 } else { 12.0 })
            .radius(13.0)
            .fill(if enabled {
                accent(t).alpha(if t.dark { 0.10 } else { 0.06 })
            } else {
                t.wash(0.05)
            })
            .child(
                el().size(tile, tile)
                    .radius(if prominent { 12.0 } else { 10.0 })
                    .center()
                    .fill(tile_fill)
                    .child(icon(&CLOCK, if prominent { 20.0 } else { 17.0 }).color(glyph_color)),
            )
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .gap(2.0)
                    .child(headline_row)
                    .child(label(&detail, 12.5, 400.0, t.dim(0.62)).wrap()),
            )
    };
    if !creating && timing_error.is_none() {
        page = page.child(col().pt(16.0).child(summary(On::Yes)));
    }
    // Banners: shared/proposed review, waiting, paused,
    // last failed (v1 ProblemRows, plain card form).
    let banner = |key: &str, title: &str, body: &str, danger: On| {
        col()
            .key(key.to_owned())
            .gap(2.0)
            .padding(12.0)
            .mt(10.0)
            .radius(12.0)
            .fill(if danger == On::Yes {
                t.red.alpha(0.08)
            } else {
                card_fill(t)
            })
            .border(1.0, t.wash(0.09))
            .child(label(title, 13.0, 600.0, t.text))
            .child(label(body, 12.5, 400.0, t.dim(0.62)).wrap())
    };
    if let Some(repo) = raw.get("repo").filter(|repo| !repo.is_null()) {
        let approved = text(repo, "approved_hash");
        let hash = text(repo, "content_hash");
        let (title, body) = if !text(repo, "retired_at").is_empty() {
            (
                "Removed from the repository",
                "Its entry left .koko/schedules.json, so it won't run again. Its past runs stay below, and you can delete it.",
            )
        } else if hash.is_empty() {
            (
                "Its entry in .koko/schedules.json can't be read",
                "It won't run until the file is fixed.",
            )
        } else if approved == hash {
            (
                "Shared in .koko/schedules.json",
                "Approved on this computer. To change it, edit the file; any change needs your approval again.",
            )
        } else {
            (
                "A schedule shared in this repository",
                "Anyone who can change .koko/schedules.json wrote this, so read it before you approve.",
            )
        };
        page = page.child(banner("schedule-shared", title, body, On::No));
        if !hash.is_empty() && approved != hash && text(repo, "retired_at").is_empty() {
            let id = editor.id.clone().unwrap_or_default();
            page = page.child(row().pt(8.0).child(primary_btn(
                "schedule-approve",
                "Approve on this computer",
                t,
                move |s: &mut State| {
                    s.settings.queue_call(Call::ScheduleApprove {
                        id: id.clone(),
                        content_hash: hash.clone(),
                    });
                },
            )));
        }
    } else if let Some(proposal) = raw.get("proposal").filter(|p| !p.is_null()) {
        let hash = text(proposal, "content_hash");
        if text(proposal, "approved_hash") != hash {
            page = page.child(banner(
                "schedule-proposed",
                "An agent proposed this schedule",
                "It won't run until you approve it.",
                On::No,
            ));
            let id = editor.id.clone().unwrap_or_default();
            page = page.child(row().pt(8.0).child(primary_btn(
                "schedule-approve",
                "Approve",
                t,
                move |s: &mut State| {
                    s.settings.queue_call(Call::ScheduleApprove {
                        id: id.clone(),
                        content_hash: hash.clone(),
                    });
                },
            )));
        }
    }
    if !text(&raw, "waiting_reason").is_empty() {
        page = page.child(banner(
            "schedule-waiting",
            "Waiting to run",
            &text(&raw, "waiting_reason"),
            On::No,
        ));
    }
    if !text(&raw, "paused_reason").is_empty() {
        page = page.child(banner(
            "schedule-paused-reason",
            "Paused by Koko",
            &text(&raw, "paused_reason"),
            On::Yes,
        ));
    }
    if let Some(failed) = &last_failed {
        let thread_id = text(failed, "thread_id");
        let mut card = banner(
            "schedule-last-failed",
            if thread_id.is_empty() {
                "The last run didn't start"
            } else {
                "The last run failed"
            },
            &{
                let reason = text(failed, "reason");
                if reason.is_empty() {
                    "Try again, or check the agent and the computer it runs on.".to_owned()
                } else {
                    reason
                }
            },
            On::Yes,
        );
        let id = editor.id.clone().unwrap_or_default();
        let mut buttons = row().gap(8.0).pt(6.0);
        if !thread_id.is_empty() {
            buttons = buttons.child(button(
                "schedule-last-failed-open",
                "Open thread",
                t,
                move |s: &mut State| {
                    s.record_nav();
                    s.settings.schedules_open = false;
                    s.new_chat = false;
                    if thread_id != s.open_thread {
                        s.open_thread = thread_id.clone();
                        s.pending_open = Some(thread_id.clone());
                        s.transcript.clear();
                    }
                },
            ));
        }
        buttons = buttons.child(button(
            "schedule-last-failed-retry",
            "Try again",
            t,
            move |s: &mut State| {
                s.settings.queue_call(Call::ScheduleRunNow(id.clone()));
            },
        ));
        card = card.child(buttons);
        page = page.child(card);
    }
    // Prompt card.
    page = page.child(
        col()
            .key("schedule-prompt-card")
            .gap(6.0)
            .padding(14.0)
            .mt(if creating { 16.0 } else { 20.0 })
            .radius(13.0)
            .fill(card_fill(t))
            .border(1.0, t.wash(0.09))
            .child(label(
                "What should the agent do each time?",
                13.0,
                500.0,
                t.dim(0.62),
            ))
            .child(
                schedule_field(
                    s,
                    1,
                    "schedule-prompt",
                    "What should the agent do each time?",
                    "Check last night's CI runs and open an issue for each new failure",
                    (14.0, 400.0),
                    t,
                )
                .min_h(52.0),
            ),
    );
    // When card.
    let segment = match editor.preset.as_str() {
        "every_hours" | "after_finish" => 1,
        "once" => 2,
        _ => 0,
    };
    let mut when = col()
        .key("schedule-when")
        .gap(14.0)
        .padding(14.0)
        .mt(12.0)
        .radius(13.0)
        .fill(card_fill(t))
        .border(1.0, t.wash(0.09));
    if editor.preset != "cron" {
        when = when.child(row().child(segmented(
            "schedule-preset",
            &["Days of the week", "On an interval", "Once"],
            segment,
            t,
            schedule_segment_pick,
        )));
    }
    match editor.preset.as_str() {
        "cron" => {
            when = when.child(
                row()
                    .items_center()
                    .gap(10.0)
                    .child(label("Cron line", 13.0, 400.0, t.dim(0.62)))
                    .child(schedule_boxed_field(
                        s,
                        2,
                        "schedule-cron",
                        "Cron line",
                        "30 9 * * 1-5",
                        220.0,
                        t,
                    )),
            );
        }
        "every_hours" | "after_finish" => {
            let after = editor.preset == "after_finish";
            let unit = if after {
                let minutes: u64 = st
                    .schedule_edits
                    .get(2)
                    .and_then(|edit| edit.text.trim().parse().ok())
                    .unwrap_or(30);
                if minutes == 1 { "minute" } else { "minutes" }
            } else {
                let hours: u64 = st
                    .schedule_edits
                    .get(2)
                    .and_then(|edit| edit.text.trim().parse().ok())
                    .unwrap_or(1);
                if hours == 1 { "hour" } else { "hours" }
            };
            when = when
                .child(
                    row()
                        .items_center()
                        .gap(10.0)
                        .child(label("Every", 15.0, 500.0, t.text))
                        .child(schedule_boxed_field(
                            s,
                            2,
                            if after {
                                "schedule-after-finish-minutes"
                            } else {
                                "schedule-hours"
                            },
                            if after {
                                "Minutes after the previous run finishes"
                            } else {
                                "Hours between runs"
                            },
                            if after { "30" } else { "1" },
                            90.0,
                            t,
                        ))
                        .child(label(unit, 13.0, 400.0, t.dim(0.62)))
                        .child(if after {
                            label("after the previous run finishes", 13.0, 400.0, t.dim(0.62))
                        } else {
                            label("", 13.0, 400.0, t.dim(0.62))
                        }),
                )
                .child(
                    row()
                        .items_center()
                        .gap(10.0)
                        .child(switch(
                            "schedule-after-finish",
                            On::from(after),
                            t,
                            move |s: &mut State| {
                                if schedule_locked(s) {
                                    return;
                                }
                                s.settings.choose_schedule_preset(if after {
                                    "every_hours"
                                } else {
                                    "after_finish"
                                });
                            },
                        ))
                        .child(
                            label(
                                "Count from when the previous run finishes, so a long run pushes the next one out.",
                                12.0,
                                400.0,
                                t.dim(0.45),
                            )
                            .wrap()
                            .grow(1.0)
                            .shrink(),
                        ),
                );
        }
        "once" => {
            when = when.child(
                row()
                    .items_center()
                    .gap(14.0)
                    .child(schedule_boxed_field(
                        s,
                        3,
                        "schedule-time",
                        "Time",
                        "09:00",
                        90.0,
                        t,
                    ))
                    .child(label("on", 13.0, 400.0, t.dim(0.62)))
                    .child(schedule_boxed_field(
                        s,
                        2,
                        "schedule-date",
                        "Date",
                        "YYYY-MM-DD",
                        130.0,
                        t,
                    )),
            );
        }
        _ => {
            let days = timing_days(&timing);
            let mut pills = row().gap(6.0);
            for (day, letter) in ["S", "M", "T", "W", "T", "F", "S"].iter().enumerate() {
                let on = days.contains(&(day as u64));
                pills = pills.child(
                    el().key(format!("schedule-day-{day}"))
                        .role("checkbox")
                        .label(DAY_NAMES[day].to_owned())
                        .a11y_selected(on)
                        .size(32.0, 32.0)
                        .radius(16.0)
                        .center()
                        .fill(if on {
                            accent(t).alpha(0.16)
                        } else {
                            t.wash(0.05)
                        })
                        .hover(t.wash(0.08))
                        .on_press(move |s: &mut State| {
                            if schedule_locked(s) {
                                return;
                            }
                            s.settings.toggle_schedule_day(day as u64);
                        })
                        .child(label(
                            letter,
                            12.0,
                            600.0,
                            if on { accent_fg(t) } else { t.dim(0.62) },
                        )),
                );
            }
            when = when.child(
                row()
                    .items_center()
                    .gap(22.0)
                    .child(
                        row()
                            .h(54.0)
                            .items_center()
                            .pl(14.0)
                            .pr(10.0)
                            .radius(13.0)
                            .fill(t.wash(0.05))
                            .child(
                                schedule_field(
                                    s,
                                    2,
                                    "schedule-time",
                                    "Time",
                                    "09:00",
                                    (32.0, 650.0),
                                    t,
                                )
                                .single_line()
                                .w(110.0),
                            ),
                    )
                    .child(col().gap(6.0).child(pills).child(label(
                        &days_caption(&days),
                        12.0,
                        400.0,
                        if days.is_empty() { t.red } else { t.dim(0.62) },
                    ))),
            );
        }
    }
    if matches!(
        editor.preset.as_str(),
        "daily" | "weekdays" | "days" | "once"
    ) {
        let slot = if editor.preset == "once" { 3 } else { 2 };
        let open = editor.time_picker_open;
        when = when.child(row().items_center().gap(8.0).child(ghost_button(
            "schedule-time-picker-toggle",
            if open {
                "Hide time picker"
            } else {
                "Pick a time"
            },
            t,
            |s: &mut State| {
                if let Some(editor) = &mut s.settings.schedule_editor {
                    editor.time_picker_open = !editor.time_picker_open;
                }
            },
        )));
        if open {
            when = when.child(schedule_time_picker(s, slot, t));
        }
    }
    when = when.child(el().h(1.0).fill(t.card_edge));
    if let Some(error) = &timing_error {
        when = when.child(label(error, 12.0, 400.0, t.red).wrap());
    } else if editor.preview.is_some() && preview_times.is_empty() {
        when = when.child(label(
            "That time has passed. Pick one in the future.",
            12.0,
            400.0,
            t.red,
        ));
    } else if !preview_times.is_empty() {
        let mut tiles = row().key("schedule-preview").gap(8.0);
        for (index, at) in preview_times.iter().take(5).enumerate() {
            let when_label = full_when(at);
            let weekday = when_label.split(',').next().unwrap_or_default().to_owned();
            let day = at.get(8..10).unwrap_or_default().trim_start_matches('0');
            let clock = at.get(11..16).unwrap_or_default();
            tiles = tiles.child(
                col()
                    .key(format!("schedule-next-{index}"))
                    .label(when_label)
                    .grow(1.0)
                    .shrink()
                    .h(64.0)
                    .items_center()
                    .justify_center()
                    .radius(10.0)
                    .fill(if index == 0 {
                        accent(t).alpha(if t.dark { 0.12 } else { 0.07 })
                    } else {
                        t.wash(0.05)
                    })
                    .border(if index == 0 { 1.0 } else { 0.0 }, accent(t).alpha(0.35))
                    .child(label(
                        &weekday,
                        11.0,
                        500.0,
                        if index == 0 {
                            accent_fg(t)
                        } else {
                            t.dim(0.62)
                        },
                    ))
                    .child(label(
                        if day.is_empty() { "–" } else { day },
                        18.0,
                        650.0,
                        if index == 0 { accent_fg(t) } else { t.text },
                    ))
                    .child(label(&clock_label(clock), 11.0, 400.0, t.dim(0.45))),
            );
        }
        when = when.child(tiles);
    }
    page = page.child(when);
    // Runs-with card: Computer / Project / Agent.
    let projects: Vec<(String, String)> = s
        .projects
        .iter()
        .map(|project| (project.id.clone(), project.name.clone()))
        .collect();
    let machine_kind = text(&machine, "kind");
    let fixed_offline = machine_kind == "fixed"
        && s.rest
            .machines
            .iter()
            .find(|row| row.id == text(&machine, "machine_id"))
            .is_some_and(|row| !row.online);
    // Model/effort picking (v1 agent-row ModelPicker;
    // cycle selects here, popover owed repo-wide): the
    // live catalog for the draft's agent, Default = null.
    let sched_models = schedule_models(s, &provider_kind);
    let model_label = if model_name.is_empty() {
        "Default".to_owned()
    } else {
        sched_models
            .iter()
            .find(|model| model.id == model_name)
            .map_or_else(|| model_name.clone(), |model| model.name.clone())
    };
    let effort_name = text(&draft, "effort");
    let sched_efforts = schedule_efforts(&sched_models, &model_name);
    let effort_label = if effort_name.is_empty() {
        "Default".to_owned()
    } else {
        schedule_effort_label(&effort_name)
    };
    let mut runs_with = col()
        .key("schedule-runs-with")
        .px(14.0)
        .py(4.0)
        .mt(12.0)
        .radius(13.0)
        .fill(card_fill(t))
        .border(1.0, t.wash(0.09))
        .child(schedule_card_row(
            "Computer",
            row()
                .items_center()
                .gap(8.0)
                .child(select(
                    "schedule-machine",
                    &match machine_kind.as_str() {
                        "fixed" => machine_name,
                        "any" => "Any computer that's online".to_owned(),
                        _ => "This computer".to_owned(),
                    },
                    t,
                    move |s: &mut State| {
                        let others: Vec<(String, String)> = s
                            .rest
                            .machines
                            .iter()
                            .filter(|row| !row.local)
                            .map(|row| (row.id.clone(), row.name.clone()))
                            .collect();
                        let current = s
                            .settings
                            .schedule_editor
                            .as_ref()
                            .and_then(|editor| editor.draft.get("machine").cloned())
                            .unwrap_or_default();
                        let next = next_schedule_machine(&current, &others);
                        schedule_patch(s, "machine", next);
                    },
                ))
                .child(if fixed_offline {
                    label("Offline now", 12.0, 400.0, t.dim(0.45))
                } else {
                    label("", 12.0, 400.0, t.dim(0.45))
                }),
            On::No,
            t,
        ))
        .child(schedule_card_row(
            "Project",
            select(
                "schedule-project",
                if project_name.is_empty() {
                    "Choose a project"
                } else {
                    &project_name
                },
                t,
                move |s: &mut State| {
                    if projects.is_empty() {
                        return;
                    }
                    let current = s
                        .settings
                        .schedule_editor
                        .as_ref()
                        .map(|editor| text(&editor.draft, "project_id"))
                        .unwrap_or_default();
                    let index = projects
                        .iter()
                        .position(|(id, _)| *id == current)
                        .map_or(0, |index| (index + 1) % projects.len());
                    schedule_patch(
                        s,
                        "project_id",
                        serde_json::json!(projects[index].0.clone()),
                    );
                },
            ),
            On::Yes,
            t,
        ))
        .child(schedule_card_row(
            "Agent",
            select(
                "schedule-agent",
                &if model_name.is_empty() {
                    agent_name
                } else {
                    format!("{agent_name} · {model_name}")
                },
                t,
                move |s: &mut State| {
                    let current = s
                        .settings
                        .schedule_editor
                        .as_ref()
                        .and_then(|editor| {
                            editor
                                .draft
                                .pointer("/provider/kind")
                                .and_then(serde_json::Value::as_str)
                                .map(str::to_owned)
                        })
                        .unwrap_or_default();
                    let index = AGENT_KINDS
                        .iter()
                        .position(|kind| *kind == current)
                        .map_or(1, |index| (index + 1) % AGENT_KINDS.len());
                    // A different agent clears the model (v1).
                    schedule_patch(
                        s,
                        "provider",
                        serde_json::json!({"kind": AGENT_KINDS[index], "instance": "default"}),
                    );
                    schedule_patch(s, "model", serde_json::Value::Null);
                    schedule_patch(s, "effort", serde_json::Value::Null);
                },
            ),
            On::Yes,
            t,
        ))
        .child(schedule_card_row(
            "Model",
            select("schedule-model", &model_label, t, move |s: &mut State| {
                let kind = s
                    .settings
                    .schedule_editor
                    .as_ref()
                    .and_then(|editor| {
                        editor
                            .draft
                            .pointer("/provider/kind")
                            .and_then(serde_json::Value::as_str)
                            .map(str::to_owned)
                    })
                    .unwrap_or_default();
                let current = s
                    .settings
                    .schedule_editor
                    .as_ref()
                    .map(|editor| text(&editor.draft, "model"))
                    .unwrap_or_default();
                let models = schedule_models(s, &kind);
                if let Some((model, effort)) = next_schedule_model(&models, &current) {
                    schedule_patch(
                        s,
                        "model",
                        model.map_or(serde_json::Value::Null, serde_json::Value::String),
                    );
                    schedule_patch(
                        s,
                        "effort",
                        effort.map_or(serde_json::Value::Null, serde_json::Value::String),
                    );
                }
            }),
            On::Yes,
            t,
        ));
    // Account pick (v1 ModelPicker account tabs +
    // `onAccountChange`: instance only, model/effort
    // untouched; cycle select here, popover owed). The
    // row paints only when the agent has more than one
    // account (v1 `multi`) or the draft already names a
    // non-CLI instance, so a saved account stays visible
    // even before the list lands.
    let account_instance = draft
        .pointer("/provider/instance")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("default")
        .to_owned();
    let account_choices = schedule_account_choices(&s.settings.schedule_accounts, &provider_kind);
    let own_accounts = s
        .settings
        .schedule_accounts
        .iter()
        .filter(|a| a.kind == provider_kind)
        .count();
    if own_accounts > 1 || account_instance != "default" {
        let current = account_choices
            .iter()
            .find(|c| c.instance == account_instance);
        let account_label = match current {
            Some(choice) if choice.needs_sign_in => {
                format!("{} \u{b7} needs sign-in", choice.name)
            }
            Some(choice) => choice.name.clone(),
            None => "Account unavailable".to_owned(),
        };
        runs_with = runs_with.child(schedule_card_row(
            "Account",
            select(
                "schedule-account",
                &account_label,
                t,
                move |s: &mut State| {
                    let (kind, instance) = s
                        .settings
                        .schedule_editor
                        .as_ref()
                        .map(|editor| {
                            (
                                editor
                                    .draft
                                    .pointer("/provider/kind")
                                    .and_then(serde_json::Value::as_str)
                                    .unwrap_or_default()
                                    .to_owned(),
                                editor
                                    .draft
                                    .pointer("/provider/instance")
                                    .and_then(serde_json::Value::as_str)
                                    .unwrap_or("default")
                                    .to_owned(),
                            )
                        })
                        .unwrap_or_default();
                    let choices = schedule_account_choices(&s.settings.schedule_accounts, &kind);
                    if let Some(next) = next_schedule_account(&choices, &instance) {
                        schedule_patch(
                            s,
                            "provider",
                            serde_json::json!({"kind": kind, "instance": next}),
                        );
                    }
                },
            ),
            On::Yes,
            t,
        ));
    }
    if !sched_efforts.is_empty() || !effort_name.is_empty() {
        runs_with = runs_with.child(schedule_card_row(
            "Effort",
            select("schedule-effort", &effort_label, t, move |s: &mut State| {
                let (kind, model, current) = s
                    .settings
                    .schedule_editor
                    .as_ref()
                    .map(|editor| {
                        (
                            editor
                                .draft
                                .pointer("/provider/kind")
                                .and_then(serde_json::Value::as_str)
                                .unwrap_or_default()
                                .to_owned(),
                            text(&editor.draft, "model"),
                            text(&editor.draft, "effort"),
                        )
                    })
                    .unwrap_or_default();
                let models = schedule_models(s, &kind);
                let efforts = schedule_efforts(&models, &model);
                if let Some(effort) = next_schedule_effort(&efforts, &current) {
                    schedule_patch(
                        s,
                        "effort",
                        effort.map_or(serde_json::Value::Null, serde_json::Value::String),
                    );
                }
            }),
            On::Yes,
            t,
        ));
    }
    page = page.child(runs_with);
    // More options.
    let more_shown = editor.more_open || editor.preset == "cron";
    page = page.child(
        row()
            .key("schedule-more-options")
            .role("button")
            .label("More options")
            .a11y_selected(more_shown)
            .h(28.0)
            .items_center()
            .gap(6.0)
            .mt(18.0)
            .px(8.0)
            .radius(8.0)
            .hover(t.wash(0.06))
            .on_press(|s: &mut State| {
                if let Some(editor) = &mut s.settings.schedule_editor {
                    editor.more_open = !editor.more_open;
                }
            })
            .child(icon(&CHEV_R, 12.0).color(t.dim(0.62)))
            .child(label("More options", 13.0, 500.0, t.dim(0.62))),
    );
    if more_shown {
        let policy = text(&draft, "thread_policy");
        let policy_label = match policy.as_str() {
            "continue" => "Adds to one thread",
            "fresh_session" => "Adds to one thread, new session",
            _ => "Starts a new thread",
        };
        let delivery = text(&draft, "delivery");
        let missed = text(&draft, "missed");
        let mut more = col().key("schedule-more").gap(6.0).pt(8.0);
        more = more.child(schedule_form_row(
            "Each run",
            select("schedule-thread", policy_label, t, {
                let policy = policy.clone();
                move |s: &mut State| {
                    let next = match policy.as_str() {
                        "new_each" => "continue",
                        "continue" => "fresh_session",
                        _ => "new_each",
                    };
                    schedule_patch(s, "thread_policy", serde_json::json!(next));
                }
            }),
            t,
        ));
        if policy == "continue" {
            more = more.child(schedule_form_row(
                "If busy",
                select(
                    "schedule-delivery",
                    if delivery == "steer_or_start" {
                        "Steer or start"
                    } else {
                        "Queue"
                    },
                    t,
                    move |s: &mut State| {
                        let next = if delivery == "steer_or_start" {
                            "queue"
                        } else {
                            "steer_or_start"
                        };
                        schedule_patch(s, "delivery", serde_json::json!(next));
                    },
                ),
                t,
            ));
        }
        more = more.child(schedule_form_row(
            "If it can't run",
            select(
                "schedule-missed",
                if missed == "skip" {
                    "Skip that run"
                } else {
                    "Run once when possible"
                },
                t,
                move |s: &mut State| {
                    let next = if missed == "skip" { "run_once" } else { "skip" };
                    schedule_patch(s, "missed", serde_json::json!(next));
                },
            ),
            t,
        ));
        more = more.child(schedule_form_row(
            "Permissions",
            select(
                "schedule-permission",
                &permission_label,
                t,
                move |s: &mut State| {
                    let current = s
                        .settings
                        .schedule_editor
                        .as_ref()
                        .map(|editor| text(&editor.draft, "permission_mode"))
                        .unwrap_or_default();
                    let index = PERMISSION_WIRE
                        .iter()
                        .position(|wire| *wire == current)
                        .map_or(0, |index| (index + 1) % PERMISSION_WIRE.len());
                    schedule_patch(
                        s,
                        "permission_mode",
                        serde_json::json!(PERMISSION_WIRE[index]),
                    );
                },
            ),
            t,
        ));
        let zone = text(&draft, "time_zone");
        if !zone.is_empty() && !matches!(editor.preset.as_str(), "every_hours" | "after_finish") {
            more = more.child(schedule_form_row(
                "Time zone",
                label(&zone, 13.0, 400.0, t.dim(0.62)),
                t,
            ));
        }
        let cron_on = editor.preset == "cron";
        more = more.child(schedule_form_row(
            "Use a cron line",
            row()
                .items_center()
                .gap(10.0)
                .child(switch(
                    "schedule-use-cron",
                    On::from(cron_on),
                    t,
                    move |s: &mut State| {
                        if schedule_locked(s) {
                            return;
                        }
                        s.settings.choose_schedule_preset(if cron_on {
                            "weekdays"
                        } else {
                            "cron"
                        });
                    },
                ))
                .child(label(
                    "For timings the choices above can't express.",
                    12.0,
                    400.0,
                    t.dim(0.45),
                )),
            t,
        ));
        page = page.child(more);
    }
    if creating && timing_error.is_none() {
        page = page.child(col().pt(18.0).child(summary(On::No)));
    }
    if (!creating && dirty || creating) && !locked {
        let mut save_row = row().items_center().gap(10.0).pt(14.0);
        if !creating {
            save_row = save_row.child(ghost_button(
                "schedule-revert",
                "Discard changes",
                t,
                |s: &mut State| s.settings.discard_schedule_editor(),
            ));
        } else {
            save_row = save_row.child(el().grow(1.0));
        }
        if editor.saving || timing_error.is_some() {
            save_row = save_row.child(disabled_button(
                "schedule-save",
                if creating {
                    "Create schedule"
                } else {
                    "Save changes"
                },
                t,
            ));
        } else {
            // Create carries the add glyph (v1 d80a6a2
            // 62271a4, was the clock); Save stays bare.
            save_row = save_row.child(if creating {
                primary_btn_icon(
                    "schedule-save",
                    "Create schedule",
                    &PLUS,
                    t,
                    |s: &mut State| s.settings.save_schedule_editor(),
                )
            } else {
                primary_btn("schedule-save", "Save changes", t, |s: &mut State| {
                    s.settings.save_schedule_editor()
                })
            });
        }
        page = page.child(save_row);
    }
    if let Some(error) = &editor.error {
        page = page.child(col().pt(8.0).child(label(error, 12.0, 400.0, t.red).wrap()));
    }
    if !creating {
        page = page.child(past_runs(st, t));
    }
    col()
        .key("schedule-detail")
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .fill(t.content)
        .corners([0.0, 12.0, 12.0, 0.0])
        .border_sides([0.6, 0.6, 0.6, 0.6], t.card_edge)
        .items_center()
        .child(
            col()
                .pt(48.0)
                .pb(96.0)
                .child(page)
                .scroll(ScrollSpec::default())
                .shrink()
                .min_h(0.0),
        )
}

pub fn schedules_view(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    // New-schedule defaults: first project, picked agent.
    let default_project = s
        .projects
        .iter()
        .find(|project| !project.id.is_empty())
        .map(|project| project.id.clone())
        .unwrap_or_default();
    let default_agent = AGENT_KINDS[s.agent.min(AGENT_KINDS.len() - 1)];
    let mut list = col()
        .key("schedules-sidebar")
        .w(256.0)
        .h_full()
        .fill(t.sidebar)
        .corners([12.0, 0.0, 0.0, 12.0])
        .border_sides([0.6, 0.0, 0.6, 0.6], t.card_edge)
        .child(
            row()
                .h(48.0)
                .items_center()
                .pl(17.0)
                .pr(10.0)
                .gap(8.0)
                .child(label("Schedules", 15.0, 600.0, t.text).grow(1.0))
                .child(
                    el().key("schedule-new")
                        .role("button")
                        .label("New schedule")
                        .size(28.0, 28.0)
                        .radius(7.0)
                        .center()
                        .hover(t.wash(0.045))
                        .on_press({
                            let project = default_project.clone();
                            move |s: &mut State| {
                                s.settings
                                    .new_schedule_editor(&project, default_agent, None);
                            }
                        })
                        .child(icon(&CAL_LINES, 16.0).color(t.dim(0.75))),
                ),
        );
    let mut rows = col().grow(1.0).min_h(0.0);
    for (i, sched) in st.schedules.iter().enumerate() {
        rows = rows.child(
            col().px(8.0).child(
                row()
                    .key(format!("schedule-row-{}", sched.id))
                    .role("button")
                    .label(sched.name.clone())
                    .h(44.0)
                    .items_center()
                    .gap(9.0)
                    .pl(9.0)
                    .pr(40.0)
                    .radius(7.0)
                    .hover(t.wash(0.04))
                    .fill(if st.open_schedule == Some(i) {
                        t.wash(0.04)
                    } else {
                        Color::TRANSPARENT
                    })
                    .on_press(move |s: &mut State| {
                        s.settings.open_schedule_editor(i);
                    })
                    .child(
                        el().w(16.0)
                            .center()
                            .child(el().size(7.0, 7.0).radius(4.0).fill(hue(0x009A_86CF))),
                    )
                    .child(
                        col()
                            .grow(1.0)
                            .shrink()
                            .gap(2.0)
                            .child(
                                label(
                                    &sched.name,
                                    13.0,
                                    400.0,
                                    if sched.enabled { t.text } else { t.dim(0.62) },
                                )
                                .truncate(),
                            )
                            .child(
                                label(&fit_words(&sched.line, 31), 12.0, 400.0, t.dim(0.45))
                                    .truncate(),
                            ),
                    ),
            ),
        );
    }
    list = list.child(rows.scroll(ScrollSpec::default()).shrink().min_h(0.0));
    // Suggested automations under the list; nothing
    // paints once hidden, all dismissed, or all already
    // scheduled (v1 Suggested returns null).
    let offered = st.suggested_templates();
    let mut suggested = col().key("schedules-suggested").px(8.0).pb(10.0);
    if !offered.is_empty() {
        suggested = suggested.child(
            row()
                .items_center()
                .gap(8.0)
                .pl(8.0)
                .pr(2.0)
                .pt(10.0)
                .pb(4.0)
                .child(label("Suggested", 12.0, 600.0, t.dim(0.62)).grow(1.0))
                .child(
                    row()
                        .key("schedules-suggested-not-now")
                        .role("button")
                        .label("Not now")
                        .h(24.0)
                        .items_center()
                        .px(8.0)
                        .radius(6.0)
                        .hover(t.wash(0.045))
                        .on_press(|s: &mut State| {
                            s.settings.hide_suggestions();
                        })
                        .child(label("Not now", 12.0, 500.0, t.dim(0.62))),
                ),
        );
        for template in offered {
            let (id, name, blurb, prompt, timing_json) = (
                template.id,
                template.name,
                template.blurb,
                template.prompt,
                template.timing_json,
            );
            let project = default_project.clone();
            suggested = suggested.child(
                row()
                    .key(format!("schedules-suggested-{name}"))
                    .role("button")
                    .label(format!("New schedule from template: {name}"))
                    .min_h(44.0)
                    .on_press(move |s: &mut State| {
                        let timing: serde_json::Value =
                            serde_json::from_str(timing_json).unwrap_or_default();
                        s.settings.new_schedule_editor(
                            &project,
                            default_agent,
                            Some((name, prompt, timing)),
                        );
                    })
                    .items_center()
                    .gap(9.0)
                    .pl(9.0)
                    .pr(2.0)
                    .radius(7.0)
                    .hover(t.wash(0.04))
                    .child(
                        col()
                            .grow(1.0)
                            .shrink()
                            .gap(1.0)
                            .child(label(name, 13.0, 400.0, t.text).truncate())
                            .child(label(blurb, 12.0, 400.0, t.dim(0.45)).truncate()),
                    )
                    .child(
                        el().key(format!("schedules-suggested-dismiss-{id}"))
                            .role("button")
                            .label(format!("Dismiss {name}"))
                            .size(28.0, 28.0)
                            .radius(7.0)
                            .center()
                            .hover(t.wash(0.045))
                            .on_press(move |s: &mut State| {
                                s.settings.dismiss_suggestion(id);
                            })
                            .child(icon(&X_CLOSE, 12.0).color(t.dim(0.62))),
                    ),
            );
        }
        list = list.child(suggested);
    }
    // Empty page: media card, title, description, primary
    // button, starter template cards.
    let mut cards = row().gap(8.0).w(560.0);
    for (i, template) in TEMPLATES.iter().enumerate() {
        let (name, blurb, timing, prompt, timing_json) = (
            template.name,
            template.blurb,
            template.timing,
            template.prompt,
            template.timing_json,
        );
        let project = default_project.clone();
        cards = cards.child(
            col()
                .key(format!("schedules-template-{name}"))
                .role("button")
                .label(format!("New schedule from template: {name}"))
                .on_press(move |s: &mut State| {
                    let timing: serde_json::Value =
                        serde_json::from_str(timing_json).unwrap_or_default();
                    s.settings.new_schedule_editor(
                        &project,
                        default_agent,
                        Some((name, prompt, timing)),
                    );
                })
                .grow(1.0)
                // Ref template cards land y481-609 with
                // borders; min_h130 paints that box.
                .min_h(130.0)
                .gap(2.0)
                .padding(11.0)
                .radius(12.0)
                .fill(card_fill(t))
                .border(1.0, t.wash(0.09))
                .hover(t.wash(0.03))
                .child(
                    el().size(26.0, 26.0)
                        .mb(8.0)
                        .radius(8.0)
                        .center()
                        .fill(t.wash(0.06))
                        .child(
                            icon(
                                match i {
                                    0 => &WARN_TRI,
                                    1 => &LIST_LINES,
                                    _ => &REFRESH,
                                },
                                15.0,
                            )
                            .color(t.dim(0.62)),
                        ),
                )
                .child(label(name, 13.0, 600.0, t.text).wrap())
                .child(label(blurb, 12.0, 400.0, t.dim(0.62)).wrap())
                .child(label(timing, 12.0, 400.0, t.dim(0.53)).truncate()),
        );
    }
    if st.schedule_editor.is_some() {
        return row()
            .grow(1.0)
            .h_full()
            .min_h(0.0)
            .child(list)
            .child(schedule_editor_view(s, t));
    }
    let page = col()
        .key("schedules-empty")
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .items_center()
        .justify_center()
        .gap(27.0)
        .padding(48.0)
        .fill(t.content)
        .corners([0.0, 12.0, 12.0, 0.0])
        .border_sides([0.6, 0.6, 0.6, 0.6], t.card_edge)
        .child(
            col()
                .items_center()
                .child(
                    // Stacked tiles peeking behind (ref).
                    el().size(36.0, 36.0)
                        .mb(25.0)
                        .child(
                            el().size(36.0, 36.0)
                                .radius(8.0)
                                .fill(hue(if t.dark { 0x0017_1717 } else { 0x00F3_F3EE }))
                                .border(1.0, t.wash(0.10))
                                .absolute(-4.0, 1.0),
                        )
                        .child(
                            el().size(36.0, 36.0)
                                .radius(8.0)
                                .fill(hue(if t.dark { 0x0017_1717 } else { 0x00F3_F3EE }))
                                .border(1.0, t.wash(0.10))
                                .absolute(4.0, 1.0),
                        )
                        .child(
                            el().size(36.0, 36.0)
                                .radius(8.0)
                                .center()
                                .fill(hue(if t.dark { 0x0017_1717 } else { 0x00F3_F3EE }))
                                .border(1.0, t.wash(0.10))
                                .shadow(1.0, 3.0, Color::BLACK.alpha(0.05))
                                .child(icon(&CAL_LINES, 18.0).color(t.dim(0.75))),
                        ),
                )
                .child(label("Choose a schedule", 20.0, 600.0, t.text))
                .child(
                    label(
                        "An agent runs your prompt at the times you pick.",
                        14.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .mt(6.0),
                ),
        )
        .child(
            col()
                .items_center()
                .gap(16.0)
                .child(
                    row()
                        .key("schedules-create")
                        .role("button")
                        .label("New schedule")
                        // 28 tall on the refs (y384-411).
                        .h(28.0)
                        .items_center()
                        .gap(6.0)
                        .px(14.0)
                        .radius(8.0)
                        .fill(accent(t).alpha(0.14))
                        .hover(accent(t).alpha(0.20))
                        .on_press({
                            let project = default_project;
                            move |s: &mut State| {
                                s.settings
                                    .new_schedule_editor(&project, default_agent, None);
                            }
                        })
                        .child(icon(&PLUS, 14.0).color(accent(t)))
                        .child(label("New schedule", 13.5, 500.0, accent(t))),
                )
                .child(
                    col()
                        .items_center()
                        .gap(8.0)
                        .pt(28.0)
                        .child(label("Start from a template", 12.0, 400.0, t.dim(0.62)))
                        .child(cards),
                ),
        );
    row()
        .key("page-schedules")
        .grow(1.0)
        .h_full()
        .child(list)
        .child(page)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listed_providers_hides_cursor_behind_grok() {
        // v1 selectableProviders: Cursor's entry only
        // where still needed; acp never lists here.
        let row = |kind: &str, available: bool| crate::daemon::ProviderRow {
            kind: kind.to_owned(),
            display_name: kind.to_owned(),
            available,
            unavailable_reason: None,
            version: None,
            binary_path: None,
            supported_efforts: Vec::new(),
            models: Vec::new(),
            instances: Vec::new(),
        };
        let kinds = |catalog: &[crate::daemon::ProviderRow]| {
            listed_providers(catalog)
                .iter()
                .map(|p| p.kind.clone())
                .collect::<Vec<_>>()
        };
        let both = vec![
            row("cursor", true),
            row("grok-build", true),
            row("acp", true),
        ];
        assert_eq!(kinds(&both), ["grok-build"]);
        let cursor_only = vec![row("cursor", true), row("grok-build", false)];
        assert_eq!(kinds(&cursor_only), ["cursor", "grok-build"]);
        let no_grok = vec![row("cursor", true), row("codex", true)];
        assert_eq!(kinds(&no_grok), ["cursor", "codex"]);
    }

    #[test]
    fn nav_glyphs_match_ref_marks() {
        // 04b022b ref nav: outline gear/command, crossed
        // tools, plug for Plugins, monitor+phone.
        let name = |id: &str| TABS.iter().find(|t| t.id == id).map(|t| t.glyph.name);
        assert_eq!(name("general"), Some("gear-outline"));
        assert_eq!(name("keyboard"), Some("command"));
        assert_eq!(name("tools"), Some("tools-crossed"));
        assert_eq!(name("plugins"), Some("plug-nav"));
        assert_eq!(name("computer"), Some("monitor-phone"));
    }

    #[test]
    fn past_runs_fold_older_flag_and_labels() {
        // v1 945bf8c: older_runs_exist rides schedules.get;
        // absent (older daemon) reads false.
        let value = serde_json::json!({
            "schedule": {"id": "s1"},
            "runs": [
                {"id": "r2", "outcome": "failed", "trigger": "scheduled",
                 "started_at": "2026-12-23T09:00:00Z", "reason": "offline"},
                {"id": "r1", "outcome": "started", "trigger": "catch_up",
                 "occurrences": 3, "thread_id": "t1",
                 "started_at": "2026-12-22T21:05:00Z"}
            ],
            "older_runs_exist": true
        });
        let (runs, older) = parse_schedule_runs(&value);
        assert!(older);
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].outcome_label(), "Didn\u{2019}t start");
        assert_eq!(runs[1].outcome_label(), "Ran late \u{b7} 3 missed runs");
        // fullWhen paints the reader's clock: pinned
        // UTC keeps the seeded words, Tokyo shifts
        // both runs nine hours (and the first's day).
        assert_eq!(full_when_at(&runs[0].started_at, 0), "Wed, Dec 23, 9:00 AM");
        assert_eq!(full_when_at(&runs[1].started_at, 0), "Tue, Dec 22, 9:05 PM");
        assert_eq!(
            full_when_at(&runs[0].started_at, 9 * 3600),
            "Wed, Dec 23, 6:00 PM"
        );
        assert_eq!(
            full_when_at(&runs[1].started_at, 9 * 3600),
            "Wed, Dec 23, 6:05 AM"
        );
        assert_eq!(full_when("junk"), "");
        // Once fields/instant round-trip on the local
        // clock (v1 localParts + new Date): 09:00 JST
        // is 00:00Z, and typed fields read back local.
        assert_eq!(
            once_fields_at("2026-12-23T00:00:00Z", 9 * 3600),
            ("2026-12-23".to_owned(), "09:00".to_owned())
        );
        assert_eq!(
            once_instant_at("2026-12-23", "09:00", |_| 9 * 3600).as_deref(),
            Some("2026-12-23T00:00:00Z")
        );
        assert_eq!(
            once_instant_at("2026-12-23", "09:00", |_| -5 * 3600).as_deref(),
            Some("2026-12-23T14:00:00Z")
        );
        // Overflow rolls like JS Date; unreadable
        // fields name nothing (old timing kept).
        assert_eq!(
            once_instant_at("2026-02-30", "09:00", |_| 0).as_deref(),
            Some("2026-03-02T09:00:00Z")
        );
        assert_eq!(once_instant_at("2026-13-01", "09:00", |_| 0), None);
        assert_eq!(once_instant_at("junk", "09:00", |_| 0), None);
        assert_eq!(once_instant_at("2026-12-23", "9am", |_| 0), None);
        // timingFor once: tomorrow's local date at the
        // carried clock. Dec 22 20:00Z is Dec 23 05:00
        // JST, so tomorrow 09:00 JST is Dec 24 00:00Z.
        let dec22 = crate::features::parse_iso_unix("2026-12-22T20:00:00Z").expect("instant");
        assert_eq!(
            once_tomorrow_at(dec22, "09:00", |_| 9 * 3600).as_deref(),
            Some("2026-12-24T00:00:00Z")
        );
        let (_, older) = parse_schedule_runs(&serde_json::json!({"runs": []}));
        assert!(!older);
        // Fold lands only for the schedule asked about; a
        // failed reload clears the older flag (fc0363e).
        let mut st = Settings {
            schedule_runs_for: Some("s1".to_owned()),
            ..Settings::default()
        };
        st.apply_call(&Call::ScheduleRuns("other".to_owned()), Ok(value.clone()));
        assert!(st.schedule_runs.is_none());
        st.apply_call(&Call::ScheduleRuns("s1".to_owned()), Ok(value));
        assert_eq!(st.schedule_runs.as_ref().map(Vec::len), Some(2));
        assert!(st.schedule_runs_older);
        st.apply_call(
            &Call::ScheduleRuns("s1".to_owned()),
            Err("daemon away".to_owned()),
        );
        assert!(!st.schedule_runs_older);
        assert!(
            st.schedule_runs_error
                .as_deref()
                .is_some_and(|line| line.contains("past runs"))
        );
        // Wire shape is v1 loadRuns exactly.
        assert_eq!(
            Call::ScheduleRuns("s1".to_owned()).rpc(),
            (
                "schedules.get",
                serde_json::json!({"id": "s1", "run_limit": 50})
            )
        );
    }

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
    fn doc_apply_and_patch_queue_daemon_write() {
        let mut st = Settings::default();
        // No doc: patch records locally, nothing queued.
        apply_toggle(&mut st, "worktrees_default");
        assert!(st.outbox.is_empty());
        st.apply_doc(serde_json::json!({
            "default_provider": "codex",
            "default_permission_mode": "auto",
            "worktrees_default": true,
            "generate_titles": false,
            "orchestration": {"max_active_children": 8},
        }));
        assert_eq!(st.default_provider, 0);
        assert_eq!(st.default_permission, 2);
        assert!(st.worktrees_default);
        assert!(!st.generate_titles);
        assert_eq!(st.max_active_children, 8);
        apply_toggle(&mut st, "generate_titles");
        assert_eq!(st.outbox, vec![Out::SettingsDoc]);
        assert_eq!(
            st.doc.as_ref().unwrap()["generate_titles"],
            serde_json::json!(true)
        );
        // Answer queues approvals.respond with deny for decline.
        st.requests = seed_requests();
        st.requests_open = true;
        st.answer(2);
        assert_eq!(
            st.outbox.last(),
            Some(&Out::Respond {
                id: "r4-approval-1".to_owned(),
                decision: "deny".to_owned(),
            })
        );
    }

    #[test]
    fn settle_rows_follow_daemon_field_presence_and_write() {
        let mut st = Settings::default();
        // Absent fields: rows hidden (None), as v1.
        st.apply_doc(serde_json::json!({ "generate_titles": true }));
        assert_eq!(st.older_after, None);
        assert_eq!(st.archive_settled_after, None);
        // Present values land; null reads as daemon default.
        st.apply_doc(serde_json::json!({
            "older_after": "one_day",
            "archive_settled_after": null,
            "unknown_future_key": {"keep": true},
        }));
        assert_eq!(st.older_after.as_deref(), Some("one_day"));
        assert_eq!(st.archive_settled_after.as_deref(), Some("never"));
        // A pick writes the wire value into the held doc
        // and queues the settings.update outbox arm;
        // sibling unknown keys survive the write.
        st.older_after = Some("three_days".to_owned());
        st.patch("older_after", "three_days");
        st.archive_settled_after = Some("thirty_days".to_owned());
        st.patch("archive_settled_after", "thirty_days");
        let doc = st.doc.as_ref().unwrap();
        assert_eq!(doc["older_after"], serde_json::json!("three_days"));
        assert_eq!(
            doc["archive_settled_after"],
            serde_json::json!("thirty_days")
        );
        assert_eq!(doc["unknown_future_key"], serde_json::json!({"keep": true}));
        assert_eq!(st.outbox, vec![Out::SettingsDoc, Out::SettingsDoc]);
        // Unknown choice never writes.
        st.patch("older_after", "eventually");
        assert_eq!(st.doc.as_ref().unwrap()["older_after"], "three_days");
        assert_eq!(st.outbox.len(), 2);
    }

    #[test]
    fn account_rows_write_provider_doc_like_v1() {
        let mut st = Settings::default();
        st.apply_doc(serde_json::json!({
            "providers": {"codex": {
                "env": {"A": "1"},
                "default_account": "work",
                "idle_compaction": {"work": "never"},
                "project_accounts": {"/a": "default", "/b": "work", "/c": "default"},
            }},
            "unknown_future_key": {"keep": true},
        }));
        // Another account is default: switch paints off,
        // pressing it writes default_account null (v1
        // makeDefault terminal leg), siblings survive.
        assert!(!account_is_default(st.doc.as_ref(), "codex"));
        st.account_make_default("codex");
        let doc = st.doc.as_ref().unwrap();
        assert_eq!(
            doc["providers"]["codex"]["default_account"],
            serde_json::Value::Null
        );
        assert_eq!(
            doc["providers"]["codex"]["env"],
            serde_json::json!({"A": "1"})
        );
        assert_eq!(doc["unknown_future_key"], serde_json::json!({"keep": true}));
        assert_eq!(st.outbox, vec![Out::SettingsDoc]);
        // Already default: v1 no-op, nothing queued.
        st.account_make_default("codex");
        assert_eq!(st.outbox.len(), 1);
        // Idle cycle: default -> when_you_return -> ... ->
        // never -> default (key deleted, other instance kept).
        assert_eq!(account_idle(st.doc.as_ref(), "codex"), None);
        st.account_cycle_idle("codex");
        assert_eq!(
            account_idle(st.doc.as_ref(), "codex").as_deref(),
            Some("when_you_return")
        );
        st.account_cycle_idle("codex");
        st.account_cycle_idle("codex");
        assert_eq!(
            account_idle(st.doc.as_ref(), "codex").as_deref(),
            Some("never")
        );
        st.account_cycle_idle("codex");
        assert_eq!(account_idle(st.doc.as_ref(), "codex"), None);
        assert_eq!(
            st.doc.as_ref().unwrap()["providers"]["codex"]["idle_compaction"]["work"],
            "never"
        );
        // Projects: open seeds from stored paths; save
        // repoints checked, removes unchecked own paths,
        // keeps another account's path.
        st.account_open_projects("codex");
        assert!(st.account_projects_open);
        assert_eq!(st.account_projects_checked.len(), 2);
        st.account_projects_checked = vec!["/a".into(), "/d".into()];
        st.account_save_projects(
            "codex",
            &["/a".into(), "/b".into(), "/c".into(), "/d".into()],
        );
        assert!(!st.account_projects_open);
        assert_eq!(
            st.doc.as_ref().unwrap()["providers"]["codex"]["project_accounts"],
            serde_json::json!({"/a": "default", "/b": "work", "/d": "default"})
        );
    }

    #[test]
    fn omp_profiles_save_default_and_project_like_v1() {
        let mut st = Settings::default();
        st.apply_doc(serde_json::json!({
            "providers": {"omp": {"env": {"OTHER": "1"}, "binary": "/bin/omp"}},
            "unknown_future_key": {"keep": true},
        }));
        // No stored profile: inherit (Use environment).
        assert_eq!(omp_profile(st.doc.as_ref(), None), None);
        assert_eq!(omp_mode(None, On::No), 0);
        // Cycle: inherit -> OMP default saves "default"
        // into env, siblings + unknown keys survive, the
        // whole-document update queues, and v1's spread
        // materializes project_profiles.
        st.cycle_omp_profile(None);
        let doc = st.doc.as_ref().unwrap();
        assert_eq!(doc["providers"]["omp"]["env"]["OMP_PROFILE"], "default");
        assert_eq!(doc["providers"]["omp"]["env"]["OTHER"], "1");
        assert_eq!(doc["providers"]["omp"]["binary"], "/bin/omp");
        assert_eq!(
            doc["providers"]["omp"]["project_profiles"],
            serde_json::json!({})
        );
        assert_eq!(doc["unknown_future_key"], serde_json::json!({"keep": true}));
        assert_eq!(st.outbox, vec![Out::SettingsDoc]);
        assert_eq!(omp_mode(Some("default"), On::No), 1);
        // Cycle: default -> named opens the field only,
        // nothing saves yet.
        st.cycle_omp_profile(None);
        assert!(st.omp_naming);
        assert_eq!(omp_mode(Some("default"), On::Yes), 2);
        assert_eq!(st.outbox.len(), 1);
        // Blank name never saves (submit or blur).
        st.omp_name = TextEdit::new("  ");
        st.save_omp_name(None, On::No);
        st.save_omp_name(None, On::Yes);
        assert_eq!(st.outbox.len(), 1);
        // Typed name trims and saves on submit.
        st.omp_name = TextEdit::new(" work ");
        st.save_omp_name(None, On::No);
        assert_eq!(
            st.doc.as_ref().unwrap()["providers"]["omp"]["env"]["OMP_PROFILE"],
            "work"
        );
        assert_eq!(omp_mode(Some("work"), On::No), 2);
        // Blur with the unchanged name writes nothing.
        let queued = st.outbox.len();
        st.save_omp_name(None, On::Yes);
        assert_eq!(st.outbox.len(), queued);
        // Cycle: named -> inherit deletes the key, never
        // stores "", and closes the field.
        st.cycle_omp_profile(None);
        assert!(!st.omp_naming);
        assert!(
            st.doc.as_ref().unwrap()["providers"]["omp"]["env"]
                .get("OMP_PROFILE")
                .is_none()
        );
        // Project override: named save keys by path,
        // inherit deletes only that path.
        st.save_omp_profile(Some("/a"), "alpha");
        st.save_omp_profile(Some("/b"), "beta");
        assert_eq!(
            omp_profile(st.doc.as_ref(), Some("/a")).as_deref(),
            Some("alpha")
        );
        st.cycle_omp_profile(Some("/a")); // named -> inherit
        assert_eq!(omp_profile(st.doc.as_ref(), Some("/a")), None);
        assert_eq!(
            omp_profile(st.doc.as_ref(), Some("/b")).as_deref(),
            Some("beta")
        );
        // Project cycle from inherit saves "default" for
        // that path only; the default profile stays unset.
        st.cycle_omp_profile(Some("/a"));
        assert_eq!(
            omp_profile(st.doc.as_ref(), Some("/a")).as_deref(),
            Some("default")
        );
        assert_eq!(omp_profile(st.doc.as_ref(), None), None);
        // Blank stored values read as inherit.
        st.apply_doc(serde_json::json!({
            "providers": {"omp": {"env": {"OMP_PROFILE": " "},
                "project_profiles": {"/a": ""}}},
        }));
        assert_eq!(omp_profile(st.doc.as_ref(), None), None);
        assert_eq!(omp_profile(st.doc.as_ref(), Some("/a")), None);
    }

    #[test]
    fn muse_api_key_saves_and_removes_like_v1() {
        let mut st = Settings::default();
        st.apply_doc(serde_json::json!({
            "providers": {"muse": {"env": {"OTHER": "1"}, "binary": "/bin/muse"}},
            "unknown_future_key": {"keep": true},
        }));
        assert!(!provider_has_api_key(
            st.doc.as_ref(),
            "muse",
            "META_API_KEY"
        ));
        // Blank save is v1's disabled button: no write,
        // and never a remove in disguise.
        assert!(!st.set_provider_api_key("muse", "META_API_KEY", Some("  ")));
        assert!(st.outbox.is_empty());
        // Save trims, keeps env/binary siblings and unknown
        // keys, queues the whole-document update, and the
        // patch record never carries the value.
        assert!(st.set_provider_api_key("muse", "META_API_KEY", Some(" key-1 ")));
        let doc = st.doc.as_ref().unwrap();
        assert_eq!(doc["providers"]["muse"]["env"]["META_API_KEY"], "key-1");
        assert_eq!(doc["providers"]["muse"]["env"]["OTHER"], "1");
        assert_eq!(doc["providers"]["muse"]["binary"], "/bin/muse");
        assert_eq!(doc["unknown_future_key"], serde_json::json!({"keep": true}));
        assert!(provider_has_api_key(
            st.doc.as_ref(),
            "muse",
            "META_API_KEY"
        ));
        assert_eq!(st.outbox, vec![Out::SettingsDoc]);
        assert_eq!(st.patches, vec!["provider_key:muse.META_API_KEY=saved"]);
        // Remove deletes only the variable; removing again
        // writes nothing.
        assert!(st.set_provider_api_key("muse", "META_API_KEY", None));
        let doc = st.doc.as_ref().unwrap();
        assert!(
            doc["providers"]["muse"]["env"]
                .get("META_API_KEY")
                .is_none()
        );
        assert_eq!(doc["providers"]["muse"]["env"]["OTHER"], "1");
        assert_eq!(st.outbox.len(), 2);
        assert!(!st.set_provider_api_key("muse", "META_API_KEY", None));
        assert_eq!(st.outbox.len(), 2);
        // Display name + gateway harness (v1 7d6028d).
        assert_eq!(provider_display_name("muse"), "Muse Code");
        assert!(GATEWAY_HARNESSES.contains(&"muse"));
        // Search entry lands on Agent providers, not
        // Appearance (v1 sections.ts muse/agents).
        let mut st = Settings {
            query: TextEdit::new("meta api key"),
            ..Settings::default()
        };
        assert!(st.visible_tabs().contains(&AGENTS_TAB));
        assert!(st.open_section("muse"));
        assert_eq!(st.tab, AGENTS_TAB);
        assert_eq!(st.agent_page, 0);
    }

    #[test]
    fn project_cleanup_writes_merge_into_thread_cleanup() {
        let mut st = Settings::default();
        // Daemon map mirrors whole: sibling project and
        // unknown fields survive every write below.
        st.apply_doc(serde_json::json!({
            "older_after": "seven_days",
            "thread_cleanup": {
                "p1": {"clean_on_settle": true, "future_knob": 3},
                "p2": {"stop_on_settle": true},
            },
            "unknown_future_key": {"keep": true},
        }));
        assert_eq!(st.cleanup_of("p1")["clean_on_settle"], true);
        assert_eq!(st.cleanup_of("nope"), serde_json::json!({}));
        // Switch + selects merge into p1 only and queue
        // the settings.update outbox arm each time.
        assert!(st.set_thread_cleanup("p1", &serde_json::json!({"stop_on_settle": true})));
        assert!(st.set_thread_cleanup(
            "p1",
            &serde_json::json!({"older_after": "one_day", "settle_after": "two_hours"})
        ));
        let doc = st.doc.as_ref().unwrap();
        assert_eq!(
            doc["thread_cleanup"]["p1"],
            serde_json::json!({
                "clean_on_settle": true,
                "future_knob": 3,
                "stop_on_settle": true,
                "older_after": "one_day",
                "settle_after": "two_hours",
            })
        );
        assert_eq!(
            doc["thread_cleanup"]["p2"],
            serde_json::json!({"stop_on_settle": true})
        );
        assert_eq!(doc["unknown_future_key"], serde_json::json!({"keep": true}));
        assert_eq!(st.outbox, vec![Out::SettingsDoc, Out::SettingsDoc]);
        // Inherit deletes the override key (v1
        // changeOlderAfter), siblings stay.
        assert!(st.set_thread_cleanup("p1", &serde_json::json!({"older_after": null})));
        assert!(
            st.doc.as_ref().unwrap()["thread_cleanup"]["p1"]
                .get("older_after")
                .is_none()
        );
        // Folders: parse drops paths/.git/dupes, a real
        // list writes, the default list writes [], an
        // empty parse restores and writes nothing.
        st.cleanup_folders = TextEdit::new("target, out ../x .git target a/b");
        st.save_cleanup_folders("p1");
        assert_eq!(
            st.doc.as_ref().unwrap()["thread_cleanup"]["p1"]["build_output_folders"],
            serde_json::json!(["target", "out"])
        );
        st.cleanup_folders = TextEdit::new(DEFAULT_BUILD_OUTPUT_FOLDERS.join(", "));
        st.save_cleanup_folders("p1");
        assert_eq!(
            st.doc.as_ref().unwrap()["thread_cleanup"]["p1"]["build_output_folders"],
            serde_json::json!([])
        );
        let queued = st.outbox.len();
        st.cleanup_folders = TextEdit::new(" . .. ");
        st.save_cleanup_folders("p1");
        assert_eq!(st.outbox.len(), queued);
        assert_eq!(
            st.cleanup_folders.text,
            DEFAULT_BUILD_OUTPUT_FOLDERS.join(", ")
        );
        // Seeded (no document / empty seed id): mirror
        // flips locally, no daemon write is claimed.
        let mut seeded = Settings::default();
        assert!(!seeded.set_thread_cleanup("p1", &serde_json::json!({"clean_on_archive": true})));
        assert_eq!(seeded.cleanup_of("p1")["clean_on_archive"], true);
        assert!(seeded.outbox.is_empty());
    }

    #[test]
    fn daemon_switches_persist_at_v1_fields() {
        let mut st = Settings::default();
        st.apply_doc(serde_json::json!({
            "fetch_base_branch": false,
            "automatic_worktree_cleanup": true,
            "check_harness_versions": false,
            "auto_update_daemon": true,
            "update_track": "dev",
            "ask_deadlines": {"enabled": false, "max_seconds": 600},
            "background": {
                "save_power_on_battery": true,
                "keep_awake_while_working": false,
                "session_idle_minutes": 30,
            },
        }));
        assert!(!st.fetch_base_branch);
        assert!(st.automatic_worktree_cleanup);
        assert!(!st.check_harness_versions);
        assert_eq!(st.extra.get(9), Some(&true));
        assert!(st.update_track_dev);
        assert!(!st.ask_deadlines);
        assert!(st.save_power_on_battery);
        assert!(!st.keep_awake_while_working);
        for key in [
            "fetch_base_branch",
            "automatic_worktree_cleanup",
            "check_harness_versions",
            "ask_deadlines",
            "save_power_on_battery",
            "keep_awake_while_working",
        ] {
            apply_toggle(&mut st, key);
        }
        st.patch("extra_9", "false");
        st.patch("update_track", "stable");
        let doc = st.doc.as_ref().unwrap();
        assert_eq!(doc["fetch_base_branch"], serde_json::json!(true));
        assert_eq!(doc["automatic_worktree_cleanup"], serde_json::json!(false));
        assert_eq!(doc["check_harness_versions"], serde_json::json!(true));
        assert_eq!(doc["auto_update_daemon"], serde_json::json!(false));
        assert_eq!(doc["update_track"], serde_json::json!("stable"));
        // Nested writes keep their siblings.
        assert_eq!(
            doc["ask_deadlines"],
            serde_json::json!({"enabled": true, "max_seconds": 600})
        );
        assert_eq!(
            doc["background"]["save_power_on_battery"],
            serde_json::json!(false)
        );
        assert_eq!(
            doc["background"]["keep_awake_while_working"],
            serde_json::json!(true)
        );
        assert_eq!(
            doc["background"]["session_idle_minutes"],
            serde_json::json!(30)
        );
        // Absent fields read as v1 defaults; a missing
        // background object writes nothing.
        let mut bare = Settings::default();
        bare.apply_doc(serde_json::json!({}));
        assert!(bare.fetch_base_branch);
        assert!(!bare.automatic_worktree_cleanup);
        assert!(bare.check_harness_versions);
        assert!(bare.ask_deadlines);
        assert!(!bare.update_track_dev);
        apply_toggle(&mut bare, "ask_deadlines");
        apply_toggle(&mut bare, "save_power_on_battery");
        let doc = bare.doc.as_ref().unwrap();
        assert_eq!(
            doc["ask_deadlines"],
            serde_json::json!({"enabled": false, "max_seconds": 900})
        );
        assert!(doc.get("background").is_none());
    }

    #[test]
    fn device_local_switches_round_trip() {
        let dir =
            std::env::temp_dir().join(format!("koko-rune-device-prefs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("device-prefs.json");
        std::fs::write(
            &path,
            serde_json::json!({
                "koko.askBeforeClose": false,
                "privacy.maskSensitive": true,
                "editor.autosave": "yes",
                "badge.enabled": "sometimes",
                "composer.shape": "legacy",
                "koko.iconSet": "kubai",
                "motion.iconAnimation": false,
                "transcript.density": "hide-all",
                "diff.settings": {"layout": "split", "wordDiff": true},
                "sibling": 1,
            })
            .to_string(),
        )
        .unwrap();
        let mut st = Settings::default();
        st.load_device_prefs_from(path.clone());
        assert!(!st.ask_before_close);
        assert!(st.mask_sensitive);
        assert!(!st.autosave, "only literal true is on");
        assert!(st.badge_count, "non-boolean badge reads on");
        assert_eq!(st.composer_style, 2, "legacy kept exact");
        assert_eq!(st.icon_pack, 1, "koko.iconSet kubai");
        assert!(!st.icon_animation, "motion.iconAnimation false");
        assert_eq!(st.transcript_density, 2, "hide-all kept exact");
        assert!(st.diff_layout_split, "diff.settings layout split");
        // Onboarding picks write the same v1 pref keys.
        st.patch("icon_set", "anime");
        st.patch("icon_animation", "true");
        st.patch("transcript_density", "minimal");
        st.patch("composer_style", "legacy");
        let saved: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved["koko.iconSet"], serde_json::json!("anime"));
        assert_eq!(saved["motion.iconAnimation"], serde_json::json!(true));
        assert_eq!(saved["transcript.density"], serde_json::json!("minimal"));
        assert_eq!(saved["composer.shape"], serde_json::json!("legacy"));
        assert_eq!(
            saved["diff.settings"]["wordDiff"],
            serde_json::json!(true),
            "diff siblings survive pref writes"
        );
        apply_toggle(&mut st, "wrap_lines");
        apply_toggle(&mut st, "mask_sensitive");
        let saved: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved["koko.files.wrap"], serde_json::json!(false));
        assert_eq!(saved["privacy.maskSensitive"], serde_json::json!(false));
        assert_eq!(saved["sibling"], serde_json::json!(1), "siblings kept");
        // Existing but unreadable: masking stays on.
        std::fs::write(&path, "not json").unwrap();
        let mut st = Settings::default();
        st.load_device_prefs_from(path.clone());
        assert!(st.mask_sensitive);
        // Missing file: plain defaults, toggles create it.
        std::fs::remove_file(&path).unwrap();
        let mut st = Settings::default();
        st.load_device_prefs_from(path.clone());
        assert!(!st.mask_sensitive);
        apply_toggle(&mut st, "badge_count");
        let saved: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved["badge.enabled"], serde_json::json!(false));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn machines_device_prefs_round_trip() {
        let dir =
            std::env::temp_dir().join(format!("koko-rune-machines-prefs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("device-prefs.json");
        std::fs::write(
            &path,
            serde_json::json!({
                "koko.machines.backgroundSync": "light",
                "koko.machines.balance": {
                    "enabled": true,
                    "weights": {"studio": "less", "odd": "heavy"},
                },
                "sibling": 1,
            })
            .to_string(),
        )
        .unwrap();
        let mut st = Settings::default();
        st.load_device_prefs_from(path.clone());
        assert!(st.background_sync_light);
        assert!(st.balance_enabled);
        assert_eq!(
            st.balance_weights,
            [("studio".to_owned(), "less".to_owned())],
            "unknown weight dropped on load"
        );
        // Picks persist under the v1 keys; Normal drops out.
        st.set_background_sync_light(On::No);
        st.set_machine_weight("studio", "normal");
        st.set_machine_weight("vps", "manual");
        st.set_machine_weight("vps", "heavy");
        st.set_balance_enabled(On::No);
        let saved: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            saved["koko.machines.backgroundSync"],
            serde_json::json!("full")
        );
        assert_eq!(
            saved["koko.machines.balance"],
            serde_json::json!({"enabled": false, "weights": {"vps": "manual"}})
        );
        assert_eq!(saved["sibling"], serde_json::json!(1), "siblings kept");
        // Same-value background pick records nothing (v1).
        let patches = st.patches.len();
        st.set_background_sync_light(On::No);
        assert_eq!(st.patches.len(), patches);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn appearance_choice_persists_like_v1() {
        // v1 appearance.ts migrate: only light/dark
        // survive; missing/corrupt/unknown is system,
        // the fresh-install default.
        assert_eq!(appearance_theme(None), 2);
        assert_eq!(
            appearance_theme(Some(&serde_json::json!({"theme": "sepia"}))),
            2
        );
        assert_eq!(
            appearance_theme(Some(&serde_json::json!({"theme": "dark"}))),
            1
        );
        assert_eq!(Settings::default().theme, 2);
        // resolvedAppearance: system rides the launch
        // variant, explicit picks ignore it.
        assert_eq!(resolved_mode(2, Mode::Dark), Mode::Dark);
        assert_eq!(resolved_mode(2, Mode::Light), Mode::Light);
        assert_eq!(resolved_mode(0, Mode::Dark), Mode::Light);
        assert_eq!(resolved_mode(1, Mode::Light), Mode::Dark);

        let dir = std::env::temp_dir().join(format!("koko-rune-appearance-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("appearance.json");
        // A window-material sibling survives a theme pick
        // (v1 spreads the stored prefs) and the file is
        // stamped v3.
        std::fs::write(
            &path,
            serde_json::json!({"version": 3, "theme": "light", "window": {"dark": {"material": "solid"}}})
                .to_string(),
        )
        .unwrap();
        let mut st = Settings::default();
        assert_eq!(st.load_appearance_from(path.clone()), Mode::Light);
        assert_eq!(st.theme, 0);
        st.patch("appearance", "dark");
        let saved: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved["version"], serde_json::json!(3));
        assert_eq!(saved["theme"], serde_json::json!("dark"));
        assert_eq!(
            saved["window"]["dark"]["material"],
            serde_json::json!("solid")
        );
        // Relaunch reads the pick back; a bogus value
        // writes nothing.
        let mut st = Settings::default();
        assert_eq!(st.load_appearance_from(path.clone()), Mode::Dark);
        assert_eq!(st.theme, 1);
        st.patch("appearance", "sepia");
        let saved: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved["theme"], serde_json::json!("dark"));
        // Seeded (no path): picks record, write nothing.
        let mut seeded = Settings::default();
        seeded.patch("appearance", "dark");
        assert_eq!(seeded.patches, vec!["appearance=dark".to_owned()]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn window_material_migrates_and_persists_like_v1() {
        // Seeded state is the solid reference capture.
        let seeded = Settings::default();
        assert!(!seeded.window_material[0].translucent);
        assert_eq!(
            seeded.window_material[0].summary(crate::theme::Variant::Dark),
            "Contrast 0%"
        );
        // v3 normalize: clamps, legacy shared boost,
        // lastContentOpacity 100 falls back, blur/surface
        // null survive.
        let doc = serde_json::json!({
            "version": 3, "theme": "dark", "contrastBoost": 40,
            "window": {
                "dark": {"material": "translucent", "sidebarOpacity": 140,
                         "contentOpacity": 90, "lastContentOpacity": 100,
                         "blur": null, "surfaceOpacity": 62},
                "light": {"material": "solid", "contrastBoost": 250}
            }
        });
        let [dark, light] = migrate_window(Some(&doc));
        assert!(dark.translucent && !dark.sidebar_only());
        assert_eq!(dark.contrast_boost, 40);
        assert_eq!(dark.sidebar_opacity, 100);
        assert_eq!(
            dark.last_content_opacity,
            VariantMaterial::platform_default().last_content_opacity
        );
        assert_eq!(dark.blur, None);
        assert_eq!(dark.surface_opacity, Some(62));
        assert_eq!(
            dark.summary(crate::theme::Variant::Dark),
            "Contrast 40% · Sidebar 100% · Content 90% · Surface 62%"
        );
        assert!(!light.translucent);
        assert_eq!(light.contrast_boost, 200);
        // v2 single opacity + sidebarOnly; unversioned
        // glass switch keeps whole-window glass.
        let v2 = serde_json::json!({"version": 2, "window": {
            "dark": {"material": "translucent", "opacity": 70, "sidebarOnly": true},
            "light": {"opacity": 10, "sidebarOnly": false}}});
        let [dark, light] = migrate_window(Some(&v2));
        assert_eq!(
            (
                dark.sidebar_opacity,
                dark.content_opacity,
                dark.last_content_opacity
            ),
            (70, 100, 70)
        );
        assert_eq!((light.sidebar_opacity, light.content_opacity), (15, 15));
        let glass = migrate_window(Some(&serde_json::json!({"translucent": true})));
        assert!(
            glass
                .iter()
                .all(|m| m.translucent && m.content_opacity == 90 && m.blur == Some(64))
        );
        // Edit persists both variants + held theme, and a
        // relaunch reads the pick back per variant.
        let dir = std::env::temp_dir().join(format!("koko-rune-material-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("appearance.json");
        // Unknown keys a newer v1 wrote — top level,
        // beside the variants, inside a variant — must
        // survive a material save here.
        std::fs::write(
            &path,
            serde_json::json!({
                "version": 3, "theme": "system", "futureTop": 1,
                "window": {
                    "futureBeside": true,
                    "dark": {"material": "solid", "futureDark": "keep"},
                    "light": {"futureLight": [1, 2]}
                }
            })
            .to_string(),
        )
        .unwrap();
        let mut st = Settings::default();
        st.load_appearance_from(path.clone());
        st.set_window_material(crate::theme::Variant::Dark, |m| {
            m.translucent = true;
            m.content_opacity = 88;
            m.last_content_opacity = 88;
        });
        let saved: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved["version"], serde_json::json!(3));
        assert_eq!(
            saved["window"]["dark"]["material"],
            serde_json::json!("translucent")
        );
        assert_eq!(
            saved["window"]["dark"]["contentOpacity"],
            serde_json::json!(88)
        );
        assert!(saved["window"]["light"].is_object());
        assert_eq!(saved["futureTop"], serde_json::json!(1), "top sibling kept");
        assert_eq!(
            saved["window"]["futureBeside"],
            serde_json::json!(true),
            "window sibling kept"
        );
        assert_eq!(
            saved["window"]["dark"]["futureDark"],
            serde_json::json!("keep"),
            "unknown variant key kept"
        );
        assert_eq!(
            saved["window"]["light"]["futureLight"],
            serde_json::json!([1, 2]),
            "unknown light key kept"
        );
        let mut again = Settings::default();
        again.load_appearance_from(path);
        assert!(again.window_material[0].translucent);
        assert_eq!(again.window_material[0].content_opacity, 88);
        // Reset to defaults keeps material + Sidebar only.
        let mut m = again.window_material[0];
        m.content_opacity = 100;
        m.contrast_boost = 90;
        assert!(!m.advanced_default(crate::theme::Variant::Dark));
        m.reset_advanced();
        assert!(m.translucent && m.sidebar_only() && m.contrast_boost == 0);
        assert!(m.advanced_default(crate::theme::Variant::Dark));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn extra_rows_without_v1_field_never_reach_the_doc() {
        // r26 audit vs 04b022b: only extra_9
        // (auto_update_daemon) has a v1 daemon field. The
        // other named rows flip locally and must not invent
        // a settings field or queue a doc write.
        let mut st = Settings::default();
        st.apply_doc(serde_json::json!({ "auto_update_daemon": false }));
        for idx in [0, 2, 3, 4, 5, 6] {
            st.patch(&format!("extra_{idx}"), "false");
        }
        assert!(st.outbox.is_empty(), "no doc write queued");
        let doc = st.doc.as_ref().unwrap();
        assert_eq!(doc.as_object().unwrap().len(), 1);
        assert_eq!(doc["auto_update_daemon"], serde_json::json!(false));
        // The one real row still writes its exact field.
        st.patch("extra_9", "true");
        assert_eq!(st.outbox, vec![Out::SettingsDoc]);
        assert_eq!(
            st.doc.as_ref().unwrap()["auto_update_daemon"],
            serde_json::json!(true)
        );
    }

    #[test]
    fn cancel_turn_interrupts_front_request_thread() {
        let mut st = Settings::default();
        assert!(!st.cancel_turn(), "no front request");
        st.requests = seed_requests();
        assert!(!st.cancel_turn(), "seeded row has no thread");
        assert!(st.outbox.is_empty());
        st.requests[0].thread_id = "thread-7".to_owned();
        assert!(st.cancel_turn());
        assert_eq!(
            st.outbox,
            vec![Out::Interrupt {
                thread_id: "thread-7".to_owned()
            }]
        );
        assert_eq!(st.patches, vec!["request_cancel=turn".to_owned()]);
        // The card stays until the daemon settles the turn.
        assert_eq!(st.requests.len(), 3);
    }

    #[test]
    fn suggested_templates_hide_dismiss_and_existing() {
        let dir =
            std::env::temp_dir().join(format!("koko-rune-suggestions-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("schedules-suggestions.json");
        let mut st = Settings::default();
        // Seeded schedules match no template: all offered,
        // the seeded scene paints unchanged.
        assert_eq!(st.suggested_templates().len(), 3);
        st.load_suggestions_from(path.clone());
        st.dismiss_suggestion("pr-gatekeeper");
        st.dismiss_suggestion("pr-gatekeeper");
        assert_eq!(st.dismissed_suggestions, vec!["pr-gatekeeper"]);
        let saved: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved, serde_json::json!({ "dismissed": ["pr-gatekeeper"] }));
        // A like-named schedule retires its template (v1
        // suggestedTemplates, trimmed + case-insensitive).
        st.schedules[0].name = " dependency watch ".to_owned();
        let offered: Vec<&str> = st
            .suggested_templates()
            .iter()
            .map(|template| template.id)
            .collect();
        assert_eq!(offered, vec!["nightly-test-self-healing"]);
        // Reload: dismissal persists; "Not now" hides for
        // the run only and writes nothing.
        let mut reloaded = Settings::default();
        reloaded.load_suggestions_from(path.clone());
        assert_eq!(reloaded.dismissed_suggestions, vec!["pr-gatekeeper"]);
        reloaded.hide_suggestions();
        assert!(reloaded.suggested_templates().is_empty());
        let saved: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved, serde_json::json!({ "dismissed": ["pr-gatekeeper"] }));
        // Unreadable file: nothing dismissed (v1 catch).
        std::fs::write(&path, "not json").unwrap();
        let mut bare = Settings::default();
        bare.load_suggestions_from(path);
        assert!(bare.dismissed_suggestions.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn approval_mapping_command_edit_question() {
        let cmd = request_from_approval(
            &serde_json::json!({
                "id": "a1", "tool_name": "Bash",
                "input": {"command": "cargo test"},
                "suggestions": [{"rules": [{"ruleContent": "cargo test:*"}]}],
            }),
            "/seed",
        );
        assert_eq!(cmd.title, "Run this command?");
        assert_eq!(
            cmd.options[1].0,
            "Allow `cargo test` commands for this session"
        );
        assert_eq!(cmd.options.last().unwrap().1, "decline");
        let edit = request_from_approval(
            &serde_json::json!({
                "id": "a2", "tool_name": "Edit",
                "input": {"file_path": "src/x.rs"}, "suggestions": [],
            }),
            "/seed",
        );
        assert_eq!(edit.title, "Apply this edit?");
        assert_eq!(edit.well, "src/x.rs");
    }

    #[test]
    fn declined_question_returns_typed_answer_once() {
        // v1 questionDrafts.test.ts (2919c24): typed answer
        // + attachments return each once, duplicates drop.
        let draft = QuestionDraft {
            key: "q1".to_owned(),
            thread_id: "t1".to_owned(),
            updated_at: 1,
            restore_pending: false,
            answers: vec![QuestionDraftAnswer {
                id: "0".to_owned(),
                title: "Which  database?".to_owned(),
                selected: vec!["Postgres".to_owned()],
                custom: " with pooling ".to_owned(),
                touched: true,
                attachments: vec![
                    QuestionDraftAttachment {
                        kind: "image".to_owned(),
                        name: "shot.png".to_owned(),
                        asset_id: Some("asset-1".to_owned()),
                        path: None,
                    },
                    QuestionDraftAttachment {
                        kind: "image".to_owned(),
                        name: "shot.png".to_owned(),
                        asset_id: Some("asset-1".to_owned()),
                        path: None,
                    },
                    QuestionDraftAttachment {
                        kind: "file".to_owned(),
                        name: "notes.md".to_owned(),
                        asset_id: None,
                        path: Some("/tmp/notes.md".to_owned()),
                    },
                    QuestionDraftAttachment {
                        kind: "file".to_owned(),
                        name: "ghost".to_owned(),
                        asset_id: None,
                        path: None,
                    },
                ],
            }],
        };
        assert_eq!(
            draft_restore_lines(&draft),
            vec!["For “Which database?”: Postgres, with pooling".to_owned()]
        );
        assert_eq!(draft_restore_attachments(&draft).len(), 2);
        // Attachment alone is worth keeping; untouched is not.
        let mut alone = draft.clone();
        alone.answers[0].selected.clear();
        alone.answers[0].custom.clear();
        assert!(draft_worth_saving(&alone));
        alone.answers[0].touched = false;
        assert!(!draft_worth_saving(&alone));
        assert!(draft_restore_lines(&alone).is_empty());
        assert!(draft_restore_attachments(&alone).is_empty());
        // Merge appends after the existing draft, never twice.
        let line = draft_restore_lines(&draft);
        let merged = merge_restore_text("already typed", &line);
        assert_eq!(merged, format!("already typed\n\n{}", line[0]));
        assert_eq!(merge_restore_text(&merged, &line), merged);
        assert_eq!(merge_restore_text("  ", &line), line[0]);
    }

    #[test]
    fn question_drafts_parse_restore_pending_and_attachments() {
        // v1: restorePending survives reload parse with
        // attachments; malformed entries drop.
        let raw = serde_json::json!({
            "q1": {
                "key": "q1", "threadId": "t1", "updatedAt": 5,
                "restorePending": true,
                "answers": [{
                    "id": "0", "title": "Ship it?", "selected": [],
                    "custom": "after tests", "touched": true,
                    "attachments": [
                        {"kind": "image", "name": "a.png", "asset_id": "x1"},
                        {"kind": "bogus", "name": "b.png", "asset_id": "x2"},
                        {"kind": "file", "name": "", "path": "/tmp/c"},
                    ],
                }],
            },
            "bad": {"answers": []},
            "empty": {
                "threadId": "t1", "updatedAt": 9,
                "answers": [{"id": "0", "title": "?", "selected": [],
                             "custom": "", "touched": false}],
            },
        });
        let drafts = parse_question_drafts(&raw);
        assert_eq!(drafts.len(), 1);
        assert!(drafts[0].restore_pending);
        assert_eq!(drafts[0].answers[0].attachments.len(), 1);
        // Round-trip through the persisted shape.
        let again = parse_question_drafts(&question_drafts_json(&drafts));
        assert_eq!(again, drafts);
    }

    #[test]
    fn decline_returns_typed_secret_and_empty_do_not() {
        let question = |secret: bool| {
            request_from_approval(
                &serde_json::json!({
                    "id": "q9", "tool_name": "AskUserQuestion",
                    "thread_id": "t1",
                    "input": {"questions": [{
                        "question": "Which database?",
                        "isSecret": secret,
                        "options": [{"label": "Postgres"}],
                    }]},
                }),
                "/seed",
            )
        };
        // Typed + decline: line returns, draft kept.
        let mut st = Settings {
            requests: vec![question(false)],
            requests_open: true,
            ..Settings::default()
        };
        assert!(st.requests[0].custom);
        st.sync_request_custom();
        st.request_custom = TextEdit::new("sqlite, local only");
        let ret = st.answer(1).expect("declined return");
        assert_eq!(ret.thread_id, "t1");
        assert_eq!(
            ret.lines,
            vec!["For “Which database?”: sqlite, local only".to_owned()]
        );
        assert_eq!(st.question_drafts.len(), 1);
        // Nothing typed: composer untouched, no draft.
        let mut st = Settings {
            requests: vec![question(false)],
            requests_open: true,
            ..Settings::default()
        };
        assert!(st.answer(1).is_none());
        assert!(st.question_drafts.is_empty());
        // Secret: no field, never saved or returned.
        let mut st = Settings {
            requests: vec![question(true)],
            requests_open: true,
            ..Settings::default()
        };
        assert!(st.requests[0].secret && !st.requests[0].custom);
        st.sync_request_custom();
        st.request_custom = TextEdit::new("hunter2");
        assert!(st.answer(1).is_none());
        assert!(st.question_drafts.is_empty());
        // ui_input form: summary names the returned line.
        let mut st = Settings {
            requests: vec![request_from_approval(
                &serde_json::json!({
                    "id": "f1", "tool_name": "ui_input",
                    "thread_id": "t1", "summary": "Branch name?",
                    "input": {"prefill": "feat/"},
                }),
                "/seed",
            )],
            requests_open: true,
            ..Settings::default()
        };
        st.sync_request_custom();
        assert_eq!(st.request_custom.text, "feat/");
        st.request_custom = TextEdit::new("feat/delta");
        let ret = st.answer(1).expect("form return");
        assert_eq!(ret.lines, vec!["For “Branch name?”: feat/delta".to_owned()]);
    }

    #[test]
    fn machines_tab_index_points_at_machines() {
        assert_eq!(TABS[MACHINES_TAB].id, "machines");
        assert_eq!(TABS[MACHINES_TAB].group, "System");
    }

    #[test]
    fn machines_network_rows_come_from_the_document() {
        let mut st = Settings::default();
        // No network section: both rows hidden (v1).
        st.apply_doc(serde_json::json!({"notifications": true}));
        assert_eq!(st.keep_reachable, None);
        assert_eq!(st.keep_network_data, None);
        // Network section without keep_reachable (older
        // daemon): that row hidden, keep-network-data on
        // unless explicitly off (v1 !== false).
        st.apply_doc(serde_json::json!({"network": {"enabled": true, "port": 4174}}));
        assert_eq!(st.keep_reachable, None);
        assert_eq!(st.keep_network_data, Some(true));
        st.apply_doc(serde_json::json!({"network": {
            "enabled": true, "keep_reachable": true, "keep_network_data": false,
        }}));
        assert_eq!(st.keep_reachable, Some(true));
        assert_eq!(st.keep_network_data, Some(false));
        // Toggling keep-network-data patches the nested
        // field, siblings kept, and queues settings.update.
        st.patch("network.keep_network_data", "true");
        let doc = st.doc.as_ref().unwrap();
        assert_eq!(
            doc.pointer("/network/keep_network_data"),
            Some(&serde_json::json!(true))
        );
        assert_eq!(
            doc.pointer("/network/keep_reachable"),
            Some(&serde_json::json!(true))
        );
        assert_eq!(st.outbox.last(), Some(&Out::SettingsDoc));
    }

    #[test]
    fn computer_status_folds_like_v1() {
        assert_eq!(TABS[COMPUTER_TAB].id, "computer");
        assert_eq!(
            Call::ComputerStatus.rpc(),
            ("computer.status", serde_json::json!({}))
        );
        assert!(!Call::ComputerStatus.is_mutation());
        let mut st = Settings::default();
        // Refused with nothing held: error word, no claim.
        st.apply_call(&Call::ComputerStatus, Err("nope".to_owned()));
        assert!(st.computer.is_none() && st.computer_error);
        st.apply_call(
            &Call::ComputerStatus,
            Ok(serde_json::json!({
                "supported": true, "enabled": true, "installed": true,
                "version": "1.0", "required_version": "1.0", "signed": true,
                "accessibility": "granted", "screen_recording": "granted",
                "ready": true, "checks": [], "driver": "cua_driver",
            })),
        );
        assert!(!st.computer_error);
        assert_eq!(
            crate::computer_rpc::driver_row(crate::computer_rpc::StatusRead::Held(
                st.computer.as_ref().unwrap()
            ))
            .0,
            "Ready"
        );
        // A later refusal keeps the held status painted.
        st.apply_call(&Call::ComputerStatus, Err("gone".to_owned()));
        assert!(st.computer.as_ref().is_some_and(|c| c.ready));
    }

    #[test]
    fn storage_tab_index_and_history_copy_match_v1() {
        assert_eq!(TABS[STORAGE_TAB].id, "storage");
        // Unanswered: v1 plain line, button disabled.
        assert_eq!(
            history_desc(None),
            "Commands run in Koko terminals, with their exit status. They stay on this computer."
        );
        assert_eq!(
            history_desc(Some((0, 5000))),
            "0 of 5,000 kept on this computer. Commands run in Koko terminals, with their exit status; secret-looking commands are masked in lists."
        );
        assert_eq!(format_count(1_234_567), "1,234,567");
        assert_eq!(format_count(999), "999");
    }

    #[test]
    fn clear_history_press_guards_like_v1() {
        let mut st = Settings::default();
        // No client: no call, no busy latch (v1 guard).
        assert!(!st.press_clear_history(On::No));
        assert!(!st.history_clearing);
        assert!(st.press_clear_history(On::Yes));
        // Already clearing: twin press dropped.
        assert!(!st.press_clear_history(On::Yes));
        // Busy until the fold reports zero kept or a failure.
        assert!(history_clear_busy(On::Yes, Some((12, 5000)), On::No));
        assert!(history_clear_busy(On::Yes, None, On::No));
        assert!(!history_clear_busy(On::Yes, Some((0, 5000)), On::No));
        assert!(!history_clear_busy(On::Yes, Some((12, 5000)), On::Yes));
        assert!(!history_clear_busy(On::No, Some((12, 5000)), On::No));
    }

    #[test]
    fn storage_stats_and_reclaim_fold_like_v1() {
        use crate::storage_rpc::Reclaim;
        let mut st = Settings::default();
        assert_eq!(
            Call::StorageStats.rpc(),
            ("storage.stats", serde_json::json!({}))
        );
        assert!(!Call::StorageStats.is_mutation());
        assert!(Call::StorageReclaim.is_mutation());
        // Refused read with nothing held: error line.
        st.apply_call(&Call::StorageStats, Err("nope".to_owned()));
        assert!(st.storage.is_none() && st.storage_error);
        st.apply_call(
            &Call::StorageStats,
            Ok(serde_json::json!({
                "database_bytes": 2_500_000,
                "files_bytes": 512,
                "reclaimable_bytes": 40_000_000,
                "needed_disk_bytes": 5_000_000,
                "media_rewrite": {"processed": 3, "total": 3, "done": true},
                "reclaim": {"state": "idle"},
            })),
        );
        assert!(!st.storage_error);
        assert_eq!(
            st.storage.as_ref().map(|stats| stats.database_bytes),
            Some(2_500_000)
        );
        // Press guard: no client / already starting.
        assert!(!st.press_reclaim(On::No));
        assert!(st.press_reclaim(On::Yes));
        assert!(!st.press_reclaim(On::Yes));
        // Settle merges the status and refreshes sizes
        // (v1 start() finally).
        st.apply_call(
            &Call::StorageReclaim,
            Ok(serde_json::json!({
                "state": "running", "written_bytes": 5, "total_bytes": 9,
            })),
        );
        assert!(!st.storage_starting);
        assert_eq!(
            st.storage.as_ref().map(|stats| &stats.reclaim),
            Some(&Reclaim::Running {
                written_bytes: Some(5),
                total_bytes: 9,
                finishing: false,
            })
        );
        assert_eq!(st.outbox.last(), Some(&Out::Call(Call::StorageStats)));
        // Refused reclaim paints failed (v1 catch).
        st.apply_call(&Call::StorageReclaim, Err("nope".to_owned()));
        assert_eq!(
            st.storage.as_ref().map(|stats| &stats.reclaim),
            Some(&Reclaim::Failed)
        );
        // Progress push merges live, no size re-read
        // while running (v1 notification leg); the
        // outbox already holds the settle refresh, so
        // drain it first to see the terminal queue.
        st.outbox.clear();
        st.apply_reclaim_progress(Reclaim::Running {
            written_bytes: Some(7),
            total_bytes: 9,
            finishing: false,
        });
        assert_eq!(
            st.storage.as_ref().map(|stats| &stats.reclaim),
            Some(&Reclaim::Running {
                written_bytes: Some(7),
                total_bytes: 9,
                finishing: false,
            })
        );
        assert!(st.outbox.is_empty());
        // Terminal push merges and re-reads sizes once;
        // a twin terminal push does not double-queue.
        st.apply_reclaim_progress(Reclaim::Done { freed_bytes: 42 });
        st.apply_reclaim_progress(Reclaim::Done { freed_bytes: 42 });
        assert_eq!(
            st.storage.as_ref().map(|stats| &stats.reclaim),
            Some(&Reclaim::Done { freed_bytes: 42 })
        );
        assert_eq!(st.outbox, vec![Out::Call(Call::StorageStats)]);
        // No sizes held: running merges nowhere and
        // queues nothing; terminal still refreshes.
        let mut bare = Settings::default();
        bare.apply_reclaim_progress(Reclaim::Running {
            written_bytes: None,
            total_bytes: 9,
            finishing: true,
        });
        assert!(bare.storage.is_none() && bare.outbox.is_empty());
        bare.apply_reclaim_progress(Reclaim::Failed);
        assert_eq!(bare.outbox, vec![Out::Call(Call::StorageStats)]);
    }

    #[test]
    fn storage_worktrees_list_measure_and_free_fold_like_v1() {
        let mut st = Settings::default();
        assert_eq!(
            Call::StorageWorktrees.rpc(),
            ("storage.worktrees", serde_json::json!({}))
        );
        assert!(!Call::StorageWorktrees.is_mutation());
        assert!(!Call::WorktreeUsage("/w/a".to_owned()).is_mutation());
        let free = Call::StorageWorktreesFree {
            paths: vec!["/w/a".to_owned()],
            project_id: Some("p1".to_owned()),
        };
        assert!(free.is_mutation());
        assert_eq!(
            free.rpc(),
            (
                "storage.worktrees.free",
                serde_json::json!({"paths": ["/w/a"], "project_id": "p1"})
            )
        );
        // List lands: unmeasured non-missing rows measure
        // one at a time, missing never does.
        st.apply_call(
            &Call::StorageWorktrees,
            Ok(serde_json::json!({"worktrees": [
                {"path": "/w/a", "project_id": "p1", "project_name": "Alpha",
                 "branch": "koko/a", "health": "safe", "threads": []},
                {"path": "/w/b", "project_id": "p1", "project_name": "Alpha",
                 "branch": "koko/b", "health": "dirty", "threads": []},
                {"path": "/w/c", "project_id": "p2", "project_name": "Beta",
                 "branch": "koko/c", "health": "missing", "threads": []},
            ]})),
        );
        assert_eq!(
            st.outbox,
            vec![Out::Call(Call::WorktreeUsage("/w/a".to_owned()))]
        );
        st.outbox.clear();
        st.apply_call(
            &Call::WorktreeUsage("/w/a".to_owned()),
            Ok(serde_json::json!({"total_bytes": 100, "build_output_bytes": 40})),
        );
        assert_eq!(
            st.worktrees.as_ref().map(|rows| rows[0].estimated_bytes),
            Some(Some(100))
        );
        assert_eq!(
            st.outbox,
            vec![Out::Call(Call::WorktreeUsage("/w/b".to_owned()))]
        );
        st.outbox.clear();
        // Refused measure settles size 0 and stops (v1);
        // the missing row is never queued.
        st.apply_call(&Call::WorktreeUsage("/w/b".to_owned()), Err("gone".into()));
        assert_eq!(
            st.worktrees.as_ref().map(|rows| rows[1].estimated_bytes),
            Some(Some(0))
        );
        assert!(st.outbox.is_empty() && st.wt_measuring.is_none());
        // Free press: guards, scope snapshot, busy latch.
        assert!(!st.press_free_worktrees(On::No));
        st.wt_project = Some("p2".to_owned());
        assert!(!st.press_free_worktrees(On::Yes));
        st.wt_project = Some("p1".to_owned());
        st.wt_confirming = true;
        assert!(st.press_free_worktrees(On::Yes));
        assert!(!st.press_free_worktrees(On::Yes));
        assert_eq!(st.outbox, vec![Out::Call(free.clone())]);
        st.outbox.clear();
        // Refusal keeps the dialog up with the reason.
        st.apply_call(&free, Err("daemon said no".to_owned()));
        assert!(st.wt_confirming && !st.wt_freeing);
        assert_eq!(st.wt_free_error.as_deref(), Some("daemon said no"));
        // Success closes, words the outcome, refreshes.
        assert!(st.press_free_worktrees(On::Yes));
        st.outbox.clear();
        st.apply_call(
            &free,
            Ok(serde_json::json!({
                "removed": [{"path": "/w/a", "estimated_bytes": 100}],
                "kept": [],
            })),
        );
        assert!(!st.wt_confirming && !st.wt_freeing);
        assert_eq!(
            st.wt_outcome.as_deref(),
            Some("Freed 1 worktree, about 100 bytes.")
        );
        assert_eq!(st.outbox, vec![Out::Call(Call::StorageWorktrees)]);
        // Refused list read paints the error line state.
        st.apply_call(&Call::StorageWorktrees, Err("nope".to_owned()));
        assert!(st.worktrees_error);
    }

    #[test]
    fn storage_media_rewrite_polls_every_4s_while_moving() {
        let mut st = Settings {
            open: true,
            tab: STORAGE_TAB,
            ..Settings::default()
        };
        st.apply_call(
            &Call::StorageStats,
            Ok(serde_json::json!({
                "database_bytes": 10,
                "files_bytes": 5,
                "reclaimable_bytes": 0,
                "needed_disk_bytes": 0,
                "media_rewrite": {"processed": 1, "total": 4, "done": false},
                "reclaim": {"state": "idle"},
            })),
        );
        // First sight arms only (tab entry already read);
        // the re-read lands at +4s, then every 4s.
        st.tick(100.0, On::Yes);
        assert!(st.outbox.is_empty());
        st.tick(103.9, On::Yes);
        assert!(st.outbox.is_empty());
        st.tick(104.0, On::Yes);
        assert_eq!(st.outbox, vec![Out::Call(Call::StorageStats)]);
        st.outbox.clear();
        st.tick(107.9, On::Yes);
        assert!(st.outbox.is_empty());
        st.tick(108.0, On::Yes);
        assert_eq!(st.outbox, vec![Out::Call(Call::StorageStats)]);
        // Rewrite done: interval dies, no more reads.
        st.outbox.clear();
        if let Some(stats) = &mut st.storage {
            stats.media_done = true;
        }
        st.tick(200.0, On::Yes);
        assert!(st.outbox.is_empty());
        assert_eq!(st.storage_poll_due, 0.0);
        // Leaving the tab disarms even mid-rewrite.
        if let Some(stats) = &mut st.storage {
            stats.media_done = false;
        }
        st.tick(300.0, On::Yes);
        assert_eq!(st.storage_poll_due, 304.0);
        st.tab = 0;
        st.tick(301.0, On::Yes);
        assert_eq!(st.storage_poll_due, 0.0);
        assert!(st.outbox.is_empty());
    }

    #[test]
    fn allowed_apps_value_reads_the_doc() {
        let mut st = Settings::default();
        assert_eq!(allowed_apps_value(&st), "None yet");
        st.doc = Some(serde_json::json!({}));
        assert_eq!(allowed_apps_value(&st), "None yet");
        st.doc = Some(serde_json::json!({
            "computer_use": {"always_allowed_apps": ["Finder"]}
        }));
        assert_eq!(allowed_apps_value(&st), "1 app");
        st.doc = Some(serde_json::json!({
            "computer_use": {"always_allowed_apps": ["Finder", "Safari"]}
        }));
        assert_eq!(allowed_apps_value(&st), "2 apps");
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

    #[test]
    fn theme_search_entries_and_deep_link_pages() {
        // v1 sections.ts ids/keywords: theme queries that
        // no tab label/keyword/description contains still
        // surface Appearance, best entry first.
        let mut st = Settings::default();
        for query in [
            "catppuccin",
            "mica",
            "wallpaper",
            "aurora",
            "window material",
        ] {
            st.query = TextEdit::new(query);
            assert!(
                st.visible_tabs().contains(&APPEARANCE_TAB),
                "{query} must surface Appearance"
            );
        }
        assert_eq!(search_entries("color theme")[0].id, "color-theme");
        assert_eq!(
            search_entries("translucent composer")[0].id,
            "translucent-composer"
        );
        assert_eq!(search_entries("readability tint")[0].id, "background-scrim");
        // appearancePageFor (v1 appearancePages.ts).
        assert_eq!(appearance_page_for(Some("background-canvas")), 2);
        assert_eq!(appearance_page_for(Some("privacy")), 3);
        assert_eq!(appearance_page_for(Some("composer-style")), 4);
        assert_eq!(appearance_page_for(Some("color-theme")), 1);
        assert_eq!(appearance_page_for(Some("window-material")), 1);
        assert_eq!(appearance_page_for(None), 1);
        // Deep links open Appearance on the holding page.
        assert!(st.open_section("background-blur"));
        assert!(st.open && st.tab == APPEARANCE_TAB && st.appearance_page == 2);
        assert!(st.open_section("translucent-composer"));
        assert_eq!(st.appearance_page, 4);
        assert!(st.open_section("color-theme"));
        assert_eq!(st.appearance_page, 1);
        assert!(!st.open_section("no-such-section"));
        // Translucent composer defaults on (v1 pref) and
        // toggles through the switch dispatch.
        assert!(st.composer_translucent);
        apply_toggle(&mut st, "composer_translucent");
        assert!(!st.composer_translucent);
        assert!(st.patches.iter().any(|p| p == "composer_translucent=false"));
    }

    #[test]
    fn memory_search_entries_surface_and_land_on_memory_tab() {
        // v1 sections.ts memory-scope/memory-entries:
        // queries no tab label/keyword/description holds
        // ("whose", "preferences", "references",
        // "feedback") still surface Memory, best first.
        let mut st = Settings::default();
        for query in ["whose memories", "preferences", "references", "feedback"] {
            st.query = TextEdit::new(query);
            assert!(
                st.visible_tabs().contains(&MEMORY_TAB),
                "{query} must surface Memory"
            );
        }
        assert_eq!(search_entries("whose memories")[0].id, "memory-scope");
        assert_eq!(search_entries("saved memories")[0].id, "memory-entries");
        // Deep links open Settings on Memory, query spent.
        st.query = TextEdit::new("preferences");
        assert!(st.open_section("memory-entries"));
        assert!(st.open && st.tab == MEMORY_TAB && st.query.text.is_empty());
        assert!(st.open_section("memory-scope"));
        assert!(st.open && st.tab == MEMORY_TAB);
    }
    #[test]
    fn registry_order_popular_first_and_search_covers_all() {
        let mut st = Settings::default();
        st.seed_agents();
        let agents = st.registry.as_ref().unwrap();
        assert_eq!(agents.len(), 37);
        let ordered = registry_order(agents, "");
        assert_eq!(ordered[0].id, "gemini");
        assert_eq!(ordered[5].id, "opencode");
        // Search reaches past the popular six.
        let hits = registry_order(agents, "agent 37");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, "agent-37");
        assert!(registry_order(agents, "zzzz").is_empty());
    }

    #[test]
    fn devices_parse_caption_revoke_and_reach_text() {
        let value = serde_json::json!({"tokens": [
            {"id": "boot", "label": "bootstrap", "revoked": false},
            {"id": "t1", "label": "Phone", "role": "operator", "revoked": false,
             "expires_at": "2027-01-22T00:00:00Z"},
        ]});
        let rows = parse_devices(&value, 0);
        assert_eq!(rows.len(), 1, "bootstrap hidden");
        assert_eq!(rows[0].caption, "Operator · never used · expires Jan 22");
        let mut st = Settings {
            devices: Some(rows),
            ..Settings::default()
        };
        st.apply_call(&Call::Revoke("t1".to_owned()), Ok(serde_json::json!({})));
        assert!(st.devices.as_ref().unwrap()[0].revoked);
        assert_eq!(reach_text(&["Studio".to_owned()]), "Studio");
        assert_eq!(
            reach_text(&["Studio".to_owned(), "Laptop".to_owned(), "Mini".to_owned()]),
            "Studio, Laptop and Mini"
        );
        assert_eq!(
            reach_text(&[
                "A".to_owned(),
                "B".to_owned(),
                "C".to_owned(),
                "D".to_owned()
            ]),
            "A and 3 other machines"
        );
    }

    #[test]
    fn compaction_and_disabled_providers_round_trip_doc() {
        let mut st = Settings::default();
        st.apply_doc(serde_json::json!({
            "disabled_providers": ["pi"],
            "compaction": {"idle": "never",
                "auto_compact_tokens": {"codex": 200000},
                "background": ["claude-code"],
                "background_start_percent": 80},
        }));
        assert_eq!(st.disabled_providers, Some(vec!["pi".to_owned()]));
        assert_eq!(st.compaction_idle, "never");
        assert_eq!(st.compaction_tokens, vec![("codex".to_owned(), 200_000)]);
        assert_eq!(st.compaction_background, vec!["claude-code".to_owned()]);
        assert_eq!(st.compaction_start, 80);
        st.patch("compaction.auto_compact_tokens", "codex=");
        st.patch("disabled_providers", "");
        let doc = st.doc.as_ref().unwrap();
        assert_eq!(doc.pointer("/compaction/auto_compact_tokens/codex"), None);
        assert_eq!(
            doc.pointer("/compaction/idle"),
            Some(&serde_json::json!("never"))
        );
        assert_eq!(
            doc.pointer("/disabled_providers"),
            Some(&serde_json::json!([]))
        );
    }
    #[test]
    fn pair_link_and_address_suggestion() {
        assert_eq!(
            pairing_link("https://studio.example.ts.net", "123456", "env-1").as_deref(),
            Some(
                "koko://pair?url=wss%3A%2F%2Fstudio.example.ts.net%2Fws&code=123456&environment=env-1"
            )
        );
        assert_eq!(pairing_link("", "123456", "env-1"), None);
        // Port zero is refused, never paired (v1 address.ts).
        assert_eq!(pairing_link("https://host:0", "123456", "env-1"), None);
        assert_eq!(pairing_link("host:0", "123456", "env-1"), None);
        assert!(is_loopback_address("http://127.0.0.1:4173"));
        assert!(!is_loopback_address("https://studio.example.ts.net"));
        let exposure = ExposureInfo {
            tailscale: true,
            dns_name: Some("studio.example.ts.net".to_owned()),
            mode: Some("magic_dns_ws".to_owned()),
            ..ExposureInfo::default()
        };
        assert_eq!(
            suggested_address(
                &[
                    "http://127.0.0.1:4173".to_owned(),
                    "ws://studio.example.ts.net:4173/ws".to_owned(),
                ],
                Some(&exposure),
            ),
            "ws://studio.example.ts.net:4173/ws"
        );
    }

    #[test]
    fn onboarding_invitation_queues_once_and_settles_link() {
        let mut st = Settings {
            environment_id: "env-1".to_owned(),
            ..Settings::default()
        };
        assert!(st.queue_onboarding_invitation());
        assert!(st.onboard_invite_busy);
        // v1 effect runs once per mount: re-entry queues nothing.
        assert!(!st.queue_onboarding_invitation());
        let calls: Vec<&Call> = st
            .outbox
            .iter()
            .filter_map(|out| match out {
                Out::Call(call) => Some(call),
                _ => None,
            })
            .collect();
        assert_eq!(calls, [&Call::Exposure, &Call::OnboardPairCreate]);
        assert_eq!(
            Call::OnboardPairCreate.rpc(),
            (
                "access.pairing.create",
                serde_json::json!({ "role": "operator", "expires_in_secs": 600 })
            )
        );
        st.apply_call(
            &Call::OnboardPairCreate,
            Ok(serde_json::json!({
                "code": "123456",
                "expires_at": "2026-12-26T00:10:00Z",
                "endpoints": ["http://127.0.0.1:4173", "ws://studio.example.ts.net:4173/ws"],
            })),
        );
        assert!(!st.onboard_invite_busy);
        assert_eq!(
            st.onboard_invite.as_deref(),
            Some(
                "koko://pair?url=ws%3A%2F%2Fstudio.example.ts.net%3A4173%2Fws&code=123456&environment=env-1"
            )
        );
        // Loopback-only and refused invitations paint no QR
        // (v1 placeholder), and a flow restart re-arms.
        st.reset_onboarding_invitation();
        assert!(st.queue_onboarding_invitation());
        st.apply_call(
            &Call::OnboardPairCreate,
            Ok(serde_json::json!({
                "code": "123456",
                "endpoints": ["http://127.0.0.1:4173"],
            })),
        );
        assert_eq!(st.onboard_invite, None);
        st.reset_onboarding_invitation();
        assert!(st.queue_onboarding_invitation());
        st.apply_call(&Call::OnboardPairCreate, Err("offline".to_owned()));
        assert!(!st.onboard_invite_busy);
        assert_eq!(st.onboard_invite, None);
    }

    #[test]
    fn tools_status_copy_and_order() {
        let mut st = Settings::default();
        st.seed_tools();
        let view = st.tools.as_ref().unwrap();
        let ordered = mcp_order(&view.servers);
        // Missing token first, then the running server.
        assert_eq!(ordered[0].server.name, "github");
        let (line, tone, fix) = mcp_status(&ordered[0], On::Yes);
        assert_eq!(
            line,
            "Needs Authorization. Use Add token to enter the value."
        );
        assert_eq!((tone, fix), ("warning", Some("add_token")));
        let (line, _, fix) = mcp_status(&ordered[1], On::Yes);
        assert_eq!(line, "Running, 14 tools.");
        assert_eq!(fix, None);
        // Variable-only: press-the-row copy, no fix button.
        let mut entry = ordered[1].clone();
        entry.missing_variables = vec!["API_URL".to_owned()];
        let (line, _, fix) = mcp_status(&entry, On::Yes);
        assert!(line.contains("press the row to add a default"), "{line}");
        assert_eq!(fix, None);
        assert_eq!(
            mcp_name_problem("GitHub"),
            Some("Start with a lowercase letter, then use lowercase letters, digits, - or _.")
        );
        assert_eq!(mcp_name_problem("github"), None);
    }

    #[test]
    fn tools_form_builds_and_found_saves_off() {
        let mut st = Settings::default();
        st.seed_tools();
        let found = st.tools_found.as_ref().unwrap()[0].clone();
        st.open_tool_sheet(None, Some(&found));
        st.save_tool_sheet();
        let call = st.outbox.last().unwrap().clone();
        assert!(
            matches!(call, Out::Call(Call::ToolsSave { .. })),
            "expected ToolsSave, got {call:?}"
        );
        let Out::Call(Call::ToolsSave {
            server,
            previous_name,
            found,
        }) = call
        else {
            return;
        };
        let server: serde_json::Value = serde_json::from_str(&server).unwrap();
        assert_eq!(server["name"], "linear");
        assert_eq!(server["enabled"], false);
        assert_eq!(previous_name, None);
        assert_eq!(found, Some(("claude-code".to_owned(), "linear".to_owned())));
    }
    #[test]
    fn tools_search_filters_and_counts_hidden_attention() {
        // v1 toolsModel.test.ts search suite (43caa04).
        let entry = |name: &str, state: &str, transport: serde_json::Value| {
            let view = parse_mcp_view(&serde_json::json!({
                "enabled": true, "max_servers": 30,
                "servers": [{"server": {"name": name, "enabled": true,
                    "transport": transport, "scope": {}},
                    "status": {"state": state}, "per_thread": false}],
            }));
            view.servers.into_iter().next().unwrap()
        };
        let stdio = |name: &str| serde_json::json!({"kind": "stdio", "command": "npx", "args": ["-y", name]});
        let saved = vec![
            entry("github", "connected", stdio("github")),
            entry(
                "docs",
                "connected",
                serde_json::json!({"kind": "http", "url": "https://example.com/mcp"}),
            ),
            entry("broken", "failed", stdio("broken")),
        ];
        let found = vec![
            McpFound {
                harness: "claude-code".to_owned(),
                name: "linear".to_owned(),
                server: parse_mcp_server(&serde_json::json!({
                    "name": "linear",
                    "transport": {"kind": "http", "url": "https://mcp.linear.app/mcp"},
                })),
                added: false,
            },
            McpFound {
                harness: "codex".to_owned(),
                name: "files".to_owned(),
                server: parse_mcp_server(&serde_json::json!({
                    "name": "files",
                    "transport": {"kind": "stdio", "command": "npx",
                        "args": ["-y", "server-files"]},
                })),
                added: false,
            },
        ];
        // Name, address, command, source agent; case-insensitive.
        assert!(mcp_server_matches(&saved[0].server, "GIT", ""));
        assert!(mcp_server_matches(&saved[1].server, "EXAMPLE.com", ""));
        assert!(mcp_server_matches(&found[1].server, "server-files", ""));
        let (_, kept, _) = filter_tools(&saved, &found, "claude");
        assert_eq!(
            kept.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(),
            ["linear"]
        );
        let (_, kept, _) = filter_tools(&saved, &found, "codex");
        assert_eq!(
            kept.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(),
            ["files"]
        );
        // Section with no matches empties; clearing restores.
        let (kept, kept_found, _) = filter_tools(&saved, &found, "linear");
        assert!(kept.is_empty() && kept_found.len() == 1);
        let (kept, kept_found, _) = filter_tools(&saved, &found, "zzz");
        assert!(kept.is_empty() && kept_found.is_empty());
        let (kept, kept_found, hidden) = filter_tools(&saved, &found, "  ");
        assert_eq!((kept.len(), kept_found.len(), hidden), (3, 2, 0));
        // Hidden attention counted, shown attention not.
        assert_eq!(filter_tools(&saved, &found, "github").2, 1);
        assert_eq!(filter_tools(&saved, &found, "broken").2, 0);
        let mut needy = entry("needy", "not_running", stdio("needy"));
        needy.missing_secrets = vec!["TOKEN".to_owned()];
        assert_eq!(filter_tools(&[needy], &[], "zzz").2, 1);
    }

    #[test]
    fn schedule_model_effort_cycles() {
        let model =
            |id: &str, efforts: &[&str], default: Option<&str>, is_default: bool| ScheduleModel {
                id: id.to_owned(),
                name: id.to_owned(),
                efforts: efforts.iter().map(|e| (*e).to_owned()).collect(),
                default_effort: default.map(str::to_owned),
                is_default,
            };
        let models = vec![
            model("opus", &["low", "high"], Some("high"), true),
            model("haiku", &["low"], None, false),
        ];
        // Default -> first model with its default effort,
        // -> next model (no default effort), -> Default.
        assert_eq!(
            next_schedule_model(&models, ""),
            Some((Some("opus".to_owned()), Some("high".to_owned())))
        );
        assert_eq!(
            next_schedule_model(&models, "opus"),
            Some((Some("haiku".to_owned()), None))
        );
        assert_eq!(next_schedule_model(&models, "haiku"), Some((None, None)));
        // Unknown saved model cycles to Default; no catalog
        // = no press effect.
        assert_eq!(next_schedule_model(&models, "gone"), Some((None, None)));
        assert_eq!(next_schedule_model(&[], ""), None);
        // Efforts follow the picked model, else the
        // catalog default model's.
        assert_eq!(schedule_efforts(&models, "haiku"), vec!["low".to_owned()]);
        assert_eq!(
            schedule_efforts(&models, ""),
            vec!["low".to_owned(), "high".to_owned()]
        );
        let efforts = schedule_efforts(&models, "opus");
        assert_eq!(
            next_schedule_effort(&efforts, ""),
            Some(Some("low".to_owned()))
        );
        assert_eq!(
            next_schedule_effort(&efforts, "low"),
            Some(Some("high".to_owned()))
        );
        assert_eq!(next_schedule_effort(&efforts, "high"), Some(None));
        assert_eq!(next_schedule_effort(&efforts, "max"), Some(None));
        assert_eq!(next_schedule_effort(&[], ""), None);
        assert_eq!(schedule_effort_label("xhigh"), "XHigh");
        assert_eq!(schedule_effort_label("low"), "Low");
    }

    #[test]
    fn schedule_machine_cycle_and_time_picker() {
        // v1 MachinePicker order: home, fixed others in
        // network order, any, wrap; no others toggles.
        let others = vec![
            ("m2".to_owned(), "fedora".to_owned()),
            ("m3".to_owned(), "mac".to_owned()),
        ];
        let home = serde_json::json!({"kind": "home"});
        let fixed2 = next_schedule_machine(&home, &others);
        assert_eq!(
            fixed2,
            serde_json::json!({"kind": "fixed", "machine_id": "m2", "name": "fedora"})
        );
        let fixed3 = next_schedule_machine(&fixed2, &others);
        assert_eq!(fixed3["machine_id"], "m3");
        assert_eq!(
            next_schedule_machine(&fixed3, &others),
            serde_json::json!({"kind": "any"})
        );
        assert_eq!(
            next_schedule_machine(&serde_json::json!({"kind": "any"}), &others),
            home
        );
        assert_eq!(
            next_schedule_machine(&home, &[]),
            serde_json::json!({"kind": "any"})
        );
        let gone = serde_json::json!({"kind": "fixed", "machine_id": "gone", "name": "old"});
        assert_eq!(
            next_schedule_machine(&gone, &others),
            serde_json::json!({"kind": "any"})
        );

        // v1 kit parseTime clamps; picker pick writes the
        // slot zero-padded and re-asks the preview.
        assert_eq!(parse_time("09:05"), (9, 5));
        assert_eq!(parse_time("25:99"), (23, 59));
        assert_eq!(parse_time("junk"), (0, 0));
        assert_eq!(parse_time("-1:-2"), (0, 0));
        let mut st = Settings::default();
        st.new_schedule_editor("proj-1", "claude-code", None);
        st.outbox.clear();
        st.pick_schedule_time(2, 7, 30);
        assert_eq!(st.schedule_edits[2].text, "07:30");
        assert_eq!(
            st.editor_draft().unwrap()["timing"],
            serde_json::json!({"kind": "weekly", "days": [1, 2, 3, 4, 5], "time": "07:30"})
        );
        assert!(
            st.outbox
                .iter()
                .any(|out| matches!(out, Out::Call(Call::SchedulePreview { .. }))),
            "preview re-asked: {:?}",
            st.outbox.len()
        );
    }

    #[test]
    fn schedule_account_choices_cycle_and_read_settle() {
        // v1 accountsOfKind/pickerTabs/accountNeedsSignIn
        // (7d6028d shared/lib/{accountUi,accounts}.ts) +
        // ScheduleEditor onAccountChange.
        let acct = |kind: &str, instance: &str, name: &str, status: &str| {
            crate::features::parse_limit_account(&serde_json::json!({
                "provider": {"kind": kind, "instance": instance},
                "name": name, "status": status,
            }))
            .unwrap()
        };
        let accounts = vec![
            acct("claude-code", "work", "Work", "signed_in"),
            acct("codex", "default", "Codex CLI", "signed_in"),
            acct("claude-code", "default", "ignored", "signed_in"),
            acct("claude-code", "old", "Old", "signed_out"),
        ];
        let choices = schedule_account_choices(&accounts, "claude-code");
        let names: Vec<(&str, &str, bool)> = choices
            .iter()
            .map(|c| (c.instance.as_str(), c.name.as_str(), c.needs_sign_in))
            .collect();
        assert_eq!(
            names,
            [
                ("default", "CLI account", false),
                ("work", "Work", false),
                ("old", "Old", true),
            ],
            "CLI first, named in list order, other kinds out"
        );
        // Cycle skips the needs-sign-in account and wraps.
        assert_eq!(
            next_schedule_account(&choices, "default").as_deref(),
            Some("work")
        );
        assert_eq!(
            next_schedule_account(&choices, "work").as_deref(),
            Some("default")
        );
        // A removed current instance cycles to the first
        // pickable account, never staying stale.
        assert_eq!(
            next_schedule_account(&choices, "gone").as_deref(),
            Some("default")
        );
        // No listed account: implicit CLI only, no cycle.
        let bare = schedule_account_choices(&accounts, "grok-build");
        assert_eq!(bare.len(), 1);
        assert_eq!(bare[0].name, "CLI account");
        assert_eq!(next_schedule_account(&bare, "default"), None);

        // Editor open queues the account read; the settle
        // holds the parsed list and a refusal keeps it.
        let mut st = Settings::default();
        st.new_schedule_editor("proj-1", "claude-code", None);
        assert!(
            st.outbox
                .iter()
                .any(|out| matches!(out, Out::Call(Call::ScheduleAccounts))),
            "account read queued on editor open"
        );
        assert_eq!(Call::ScheduleAccounts.rpc().0, "providers.accounts.list");
        assert!(!Call::ScheduleAccounts.is_mutation());
        st.apply_call(
            &Call::ScheduleAccounts,
            Ok(serde_json::json!({"accounts": [
                {"provider": {"kind": "claude-code", "instance": "work"},
                 "name": "Work", "status": "signed_in"},
            ]})),
        );
        assert_eq!(st.schedule_accounts.len(), 1);
        assert_eq!(st.schedule_accounts[0].name, "Work");
        st.apply_call(&Call::ScheduleAccounts, Err("offline".to_owned()));
        assert_eq!(st.schedule_accounts.len(), 1, "refusal keeps held list");
    }

    #[test]
    fn schedule_duplicate_paused_copy_and_countdown_words() {
        // v1 duplicateSchedule + countdown (7d6028d
        // schedules/store.ts + format.ts).
        let stored = serde_json::json!({
            "id": "s1", "name": "Nightly", "prompt": "Run the tests",
            "project_id": "proj-1",
            "provider": {"kind": "claude-code", "instance": "default"},
            "permission_mode": "supervised", "machine": {"kind": "home"},
            "timing": {"kind": "weekly", "days": [1,2,3,4,5], "time": "09:00"},
            "time_zone": "", "thread_policy": "new_each",
            "delivery": "queue", "missed": "skip", "enabled": true,
            "next_run_at": "2026-12-28T09:00:00Z",
            "thread_id": "t1", "created_at": "2026-12-20T00:00:00Z",
            "repo": {"content_hash": "abc"},
            "last_run": {"id": "r1", "outcome": "started", "queued": false},
        });
        let draft = duplicate_draft(&stored);
        assert_eq!(draft["name"], "Nightly copy");
        assert_eq!(draft["enabled"], false, "paused, never runs twice");
        assert_eq!(draft["prompt"], "Run the tests");
        assert_eq!(draft["project_id"], "proj-1");
        for dropped in [
            "id",
            "next_run_at",
            "thread_id",
            "created_at",
            "repo",
            "last_run",
        ] {
            assert!(draft.get(dropped).is_none(), "{dropped} dropped");
        }

        // Queue + wire: schedules.create with the copy draft.
        let mut st = Settings {
            schedules: vec![ScheduleRow {
                id: "s1".to_owned(),
                name: "Nightly".to_owned(),
                line: String::new(),
                enabled: true,
                project_id: "proj-1".to_owned(),
                raw: stored.to_string(),
                last_run_key: String::new(),
                next_run_at: "2026-12-28T09:00:00Z".to_owned(),
            }],
            ..Settings::default()
        };
        st.open_schedule_editor(0);
        st.outbox.clear();
        st.duplicate_schedule("s1");
        let queued = match st.outbox.last().cloned() {
            Some(Out::Call(call @ Call::ScheduleDuplicate(_))) => call,
            other => {
                assert!(other.is_none(), "duplicate queued");
                return;
            }
        };
        let (method, params) = queued.rpc();
        assert_eq!(method, "schedules.create");
        assert_eq!(params["name"], "Nightly copy");
        assert_eq!(params["enabled"], false);
        assert!(queued.is_mutation(), "refusal settles named, not dropped");

        // Settle: copy joins + opens clean, notice waits
        // for the shell pill.
        let mut copy = stored;
        copy["id"] = serde_json::json!("s2");
        copy["name"] = serde_json::json!("Nightly copy");
        copy["enabled"] = serde_json::json!(false);
        st.apply_call(&queued, Ok(copy));
        assert_eq!(st.schedules.len(), 2);
        assert_eq!(
            st.schedule_editor.as_ref().and_then(|e| e.id.as_deref()),
            Some("s2")
        );
        assert!(!st.editor_dirty());
        assert_eq!(st.schedule_notice.as_deref(), Some("Copy created, paused"));

        // Refusal names itself; the open copy is untouched.
        st.apply_call(&queued, Err("daemon away".to_owned()));
        assert!(
            st.schedule_editor
                .as_ref()
                .and_then(|e| e.error.as_deref())
                .is_some_and(|error| error.contains("Couldn't duplicate the schedule"))
        );
        assert_eq!(
            st.schedule_editor.as_ref().and_then(|e| e.id.as_deref()),
            Some("s2")
        );

        // Countdown words, v1 boundaries (now = a fixed
        // stamp; offsets in minutes).
        let now = crate::rest::rfc3339_secs("2026-12-27T09:00:00Z").expect("stamp");
        let at = |minutes: i64| crate::daemon::rfc3339_utc(now + minutes * 60);
        assert_eq!(schedule_countdown(&at(0), now).as_deref(), Some("now"));
        assert_eq!(schedule_countdown(&at(-5), now).as_deref(), Some("now"));
        assert_eq!(schedule_countdown(&at(5), now).as_deref(), Some("in 5 min"));
        assert_eq!(
            schedule_countdown(&at(59), now).as_deref(),
            Some("in 59 min")
        );
        assert_eq!(schedule_countdown(&at(60), now).as_deref(), Some("in 1 h"));
        assert_eq!(
            schedule_countdown(&at(192), now).as_deref(),
            Some("in 3 h 12 min")
        );
        assert_eq!(schedule_countdown(&at(540), now).as_deref(), Some("in 9 h"));
        assert_eq!(
            schedule_countdown(&at(600), now).as_deref(),
            Some("in 10 h")
        );
        assert_eq!(
            schedule_countdown(&at(840), now).as_deref(),
            Some("in 14 h")
        );
        assert_eq!(
            schedule_countdown(&at(4320), now).as_deref(),
            Some("in 3 days")
        );
        assert_eq!(schedule_countdown("junk", now), None);
    }

    #[test]
    fn schedule_editor_create_update_and_reload_on_last_run() {
        // Daemon arms verified at v1 49fe014:
        // schedules.create/update/preview/run/delete/
        // approve/mark_seen all dispatch in
        // crates/koko-daemon orchestrator/schedules.rs.
        let mut st = Settings::default();
        // New form: v1 initial draft, preview asked.
        st.new_schedule_editor("proj-1", "claude-code", None);
        assert!(st.editor_dirty());
        assert!(matches!(
            st.outbox.last(),
            Some(Out::Call(Call::SchedulePreview { .. }))
        ));
        // Empty prompt refuses in v1's words, no call queued.
        let queued = st.outbox.len();
        st.save_schedule_editor();
        assert_eq!(st.outbox.len(), queued);
        assert_eq!(
            st.schedule_editor.as_ref().and_then(|e| e.error.as_deref()),
            Some("Write what the agent should do each time.")
        );
        st.schedule_edits[0] = TextEdit::new("Nightly");
        st.schedule_edits[1] = TextEdit::new("Run the tests");
        st.save_schedule_editor();
        let draft = match st.outbox.last().cloned() {
            Some(Out::Call(Call::ScheduleCreate(draft))) => draft,
            other => {
                assert!(other.is_none(), "create queued");
                return;
            }
        };
        let (method, params) = Call::ScheduleCreate(draft).rpc();
        assert_eq!(method, "schedules.create");
        assert_eq!(params["name"], "Nightly");
        assert_eq!(params["timing"]["kind"], "weekly");
        assert_eq!(params["missed"], "skip");
        // Settle: row joins, editor clean and open on it.
        let created = serde_json::json!({
            "id": "s1", "name": "Nightly", "prompt": "Run the tests",
            "project_id": "proj-1",
            "provider": {"kind": "claude-code", "instance": "default"},
            "permission_mode": "supervised", "machine": {"kind": "home"},
            "timing": {"kind": "weekly", "days": [1,2,3,4,5], "time": "09:00"},
            "time_zone": "", "thread_policy": "new_each",
            "delivery": "queue", "missed": "skip", "enabled": true,
            "next_run_at": "2026-12-24T09:00:00Z",
            "last_run": {"id": "r1", "outcome": "started", "queued": false},
        });
        st.apply_call(&Call::ScheduleCreate("{}".to_owned()), Ok(created.clone()));
        assert!(!st.editor_dirty());
        assert_eq!(st.schedules.last().map(|row| row.id.as_str()), Some("s1"));
        // Edit + day pill: dirty, update wire shape exact.
        st.toggle_schedule_day(0);
        assert!(st.editor_dirty());
        st.discard_schedule_editor();
        assert!(!st.editor_dirty());
        st.schedule_edits[1] = TextEdit::new("Run the tests twice");
        st.save_schedule_editor();
        let (id, draft) = match st.outbox.last().cloned() {
            Some(Out::Call(Call::ScheduleUpdate { id, draft })) => (id, draft),
            other => {
                assert!(other.is_none(), "update queued");
                return;
            }
        };
        assert_eq!(id, "s1");
        let (method, params) = Call::ScheduleUpdate { id, draft }.rpc();
        assert_eq!(method, "schedules.update");
        assert_eq!(params["draft"]["prompt"], "Run the tests twice");
        // A refused save names itself, form stays dirty.
        st.apply_call(
            &Call::ScheduleUpdate {
                id: "s1".to_owned(),
                draft: "{}".to_owned(),
            },
            Err("daemon away".to_owned()),
        );
        assert!(st.editor_dirty());
        assert!(
            st.schedule_editor
                .as_ref()
                .and_then(|e| e.error.as_deref())
                .is_some_and(|error| error.contains("Couldn't save the schedule"))
        );
        // Reload on last_run: a list fold whose open row's
        // last_run changed re-asks schedules.get; an
        // unchanged fold does not.
        st.discard_schedule_editor();
        st.outbox.clear();
        let mut row = st.schedules.last().cloned().expect("row");
        st.apply_schedules_list(vec![row.clone()]);
        assert!(
            !st.outbox
                .iter()
                .any(|out| matches!(out, Out::Call(Call::ScheduleRuns(_)))),
            "unchanged last_run does not reload"
        );
        let mut moved = created;
        moved["last_run"] = serde_json::json!({"id": "r2", "outcome": "failed", "queued": false});
        row.raw = moved.to_string();
        row.last_run_key = last_run_key(&moved);
        st.apply_schedules_list(vec![row]);
        assert!(
            st.outbox
                .iter()
                .any(|out| matches!(out, Out::Call(Call::ScheduleRuns(id)) if id == "s1")),
            "changed last_run reloads past runs"
        );
        // Preset words + timing phrases (v1 format.ts).
        assert_eq!(
            timing_short(&serde_json::json!({"kind": "weekly", "days": [1], "time": "07:30"})),
            "Mondays at 7:30 AM"
        );
        assert_eq!(days_caption(&[1, 2, 3, 4, 5]), "Every weekday");
        // fitWords (v1 schedules/format): whole words,
        // and a character wider than the room left is
        // dropped whole, never split into half a glyph.
        assert_eq!(
            fit_words("Weekdays at 9:00 AM \u{b7} acme-web", 40),
            "Weekdays at 9:00 AM \u{b7} acme-web"
        );
        assert_eq!(
            fit_words(
                "Weekdays at 9:00 AM \u{b7} koko-website-redesign \u{b7} fedora",
                40
            ),
            "Weekdays at 9:00 AM \u{b7} koko-website\u{2026}"
        );
        assert_eq!(
            fit_words("Weekdays at 9:00 AM \u{b7} koko-website-redesign", 26),
            "Weekdays at 9:00 AM\u{2026}"
        );
        assert_eq!(
            fit_words("\u{1F680}\u{1F680}\u{1F680}", 4),
            "\u{1F680}\u{2026}"
        );
        assert_eq!(
            fit_words("\u{1F1EE}\u{1F1E9}\u{1F1EE}\u{1F1E9}", 5),
            "\u{1F1EE}\u{1F1E9}\u{2026}"
        );
        assert_eq!(fit_words("cafe\u{301} bar", 5), "caf\u{2026}");
        assert_eq!(
            preset_of(&serde_json::json!({"kind": "cron", "expr": "0 9 * * *"})),
            "cron"
        );
    }

    #[test]
    fn factory_reset_word_and_spoken() {
        // v1 resetWordMatches: case/space-insensitive exact.
        assert!(reset_word_matches("reset"));
        assert!(reset_word_matches("  RESET "));
        assert!(!reset_word_matches("rese"));
        assert!(!reset_word_matches("reset!"));
        assert!(!reset_word_matches(""));
        // v1 factoryResetSpoken.
        assert_eq!(factory_reset_spoken(On::No, None, None), "");
        assert_eq!(
            factory_reset_spoken(On::Yes, None, None),
            "Erasing everything and restarting Koko."
        );
        assert_eq!(
            factory_reset_spoken(On::Yes, Some("Stopping Koko…"), None),
            "Stopping Koko…"
        );
        assert_eq!(
            factory_reset_spoken(On::No, None, Some("Reset stopped")),
            "Reset stopped."
        );
        assert_eq!(
            factory_reset_spoken(On::Yes, Some("Stopping Koko…"), Some("Nope.")),
            "Nope."
        );
    }

    #[test]
    fn factory_reset_start_guards() {
        let mut s = State::default();
        // Wrong word / wrong step: nothing queues.
        s.settings.reset_step = ResetStep::Type;
        s.settings.reset_typed = TextEdit::new("nope");
        start_factory_reset(&mut s);
        assert_eq!(s.settings.reset_step, ResetStep::Type);
        assert!(s.settings.outbox.is_empty());
        // Typed word: running + one queued run; a second
        // start and a close are both refused while running.
        s.settings.reset_typed = TextEdit::new(" Reset ");
        start_factory_reset(&mut s);
        assert_eq!(s.settings.reset_step, ResetStep::Running);
        assert_eq!(s.settings.outbox, vec![Out::FactoryReset]);
        start_factory_reset(&mut s);
        close_factory_reset(&mut s);
        assert_eq!(s.settings.reset_step, ResetStep::Running);
        assert_eq!(s.settings.outbox.len(), 1);
    }

    #[test]
    fn select_popover_toggle_pick_and_clamp() {
        let mut st = Settings::default();
        // Opens highlighting the selected option;
        // pressing the same trigger closes (v1 Select).
        st.toggle_select_menu(SelectMenu::DefaultAgent);
        assert_eq!(st.select_menu, Some(SelectMenu::DefaultAgent));
        assert_eq!(st.select_active, st.default_provider);
        st.toggle_select_menu(SelectMenu::DefaultAgent);
        assert_eq!(st.select_menu, None);
        // Highlight clamps at both ends, never wraps.
        st.toggle_select_menu(SelectMenu::DefaultPermission);
        st.move_select_active(isize::MIN);
        assert_eq!(st.select_active, 0);
        st.move_select_active(isize::MAX);
        assert_eq!(st.select_active, PERMISSION_LABELS.len() - 1);
        st.move_select_active(1);
        assert_eq!(st.select_active, PERMISSION_LABELS.len() - 1);
        // Picking the current value closes without a
        // patch (v1 commit); a new value patches once.
        st.pick_select(st.default_permission);
        assert_eq!(st.select_menu, None);
        assert!(st.patches.is_empty());
        st.toggle_select_menu(SelectMenu::DefaultAgent);
        st.pick_select(0);
        assert_eq!(st.default_provider, 0);
        assert_eq!(st.patches, vec!["default_provider=Codex".to_owned()]);
        // Out-of-range pick closes, changes nothing.
        st.toggle_select_menu(SelectMenu::DefaultAgent);
        st.pick_select(99);
        assert_eq!(st.select_menu, None);
        assert_eq!(st.default_provider, 0);
        assert_eq!(st.patches.len(), 1);
    }

    #[test]
    fn settle_select_popovers_pick_and_patch() {
        let mut st = Settings {
            older_after: Some("seven_days".to_owned()),
            archive_settled_after: Some("never".to_owned()),
            ..Settings::default()
        };
        // Opens highlighting the saved choice (7 days
        // is index 5), arrows clamp, pick patches the
        // wire field once.
        st.toggle_select_menu(SelectMenu::OlderAfter);
        assert_eq!(st.select_active, 5);
        st.move_select_active(isize::MAX);
        assert_eq!(st.select_active, OLDER_AFTER_CHOICES.len() - 1);
        st.pick_select(1);
        assert_eq!(st.select_menu, None);
        assert_eq!(st.older_after.as_deref(), Some("thirty_minutes"));
        assert_eq!(st.patches, vec!["older_after=thirty_minutes".to_owned()]);
        // Picking the current archive value closes
        // without a patch; a new one patches.
        st.toggle_select_menu(SelectMenu::ArchiveSettledAfter);
        assert_eq!(st.select_active, 0);
        st.pick_select(0);
        assert_eq!(st.patches.len(), 1);
        st.toggle_select_menu(SelectMenu::ArchiveSettledAfter);
        st.pick_select(2);
        assert_eq!(st.archive_settled_after.as_deref(), Some("thirty_days"));
        assert_eq!(st.patches.len(), 2);
        assert_eq!(st.patches[1], "archive_settled_after=thirty_days");
        // Re-press closes; unknown saved value opens
        // on the first choice like the trigger paints.
        st.older_after = Some("bogus".to_owned());
        st.toggle_select_menu(SelectMenu::OlderAfter);
        assert_eq!(st.select_active, 0);
        st.toggle_select_menu(SelectMenu::OlderAfter);
        assert_eq!(st.select_menu, None);
    }

    #[test]
    fn threads_and_notes_selects_pick_patch_and_persist() {
        // Doc read (v1 primary.tsx Threads/Notes):
        // title_provider kind + acp_idle_limit land;
        // null/absent title = Thread's agent, unknown
        // idle limit reads the daemon default.
        let mut st = Settings::default();
        st.apply_doc(serde_json::json!({
            "title_provider": "codex",
            "acp_idle_limit": "off",
        }));
        assert_eq!(st.title_provider.as_deref(), Some("codex"));
        assert_eq!(st.acp_idle_limit, "off");
        assert!(acp_idle_hint(&st.acp_idle_limit).starts_with("Off:"));
        st.apply_doc(serde_json::json!({
            "title_provider": null,
            "acp_idle_limit": "bogus",
        }));
        assert_eq!(st.title_provider, None);
        assert_eq!(st.acp_idle_limit, "provider_default");

        // Picks patch the wire fields into the held
        // document (settings.update outbox), change-only.
        st.apply_doc(serde_json::json!({}));
        st.toggle_select_menu(SelectMenu::TitleAgent);
        assert_eq!(st.select_active, 0);
        st.pick_select(0);
        assert!(st.patches.is_empty(), "current value: no patch");
        st.toggle_select_menu(SelectMenu::TitleAgent);
        st.pick_select(2); // Claude Code
        assert_eq!(st.title_provider.as_deref(), Some("claude-code"));
        assert_eq!(st.doc.as_ref().unwrap()["title_provider"], "claude-code");
        st.toggle_select_menu(SelectMenu::TitleAgent);
        assert_eq!(st.select_active, 2);
        st.pick_select(0);
        assert_eq!(st.title_provider, None);
        assert!(st.doc.as_ref().unwrap()["title_provider"].is_null());
        st.toggle_select_menu(SelectMenu::AcpIdleLimit);
        st.pick_select(8); // Off
        assert_eq!(st.doc.as_ref().unwrap()["acp_idle_limit"], "off");

        // Unknown saved title kind survives the read and
        // a Thread's-agent pick still clears it.
        st.apply_doc(serde_json::json!({ "title_provider": "acp-x" }));
        assert_eq!(st.title_provider.as_deref(), Some("acp-x"));
        st.toggle_select_menu(SelectMenu::TitleAgent);
        st.pick_select(0);
        assert_eq!(st.title_provider, None);

        // Global notes: local file, not the daemon doc.
        let dir = std::env::temp_dir().join(format!("koko-rune-notes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut st = Settings::default();
        st.load_device_prefs_from(dir.join("device-prefs.json"));
        assert!(!st.global_notes_separate);
        st.toggle_select_menu(SelectMenu::GlobalNotes);
        st.pick_select(1);
        assert!(st.global_notes_separate);
        let saved: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(dir.join("notes-preferences.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(saved["globalHome"], "separate");
        let mut reloaded = Settings::default();
        reloaded.load_device_prefs_from(dir.join("device-prefs.json"));
        assert!(reloaded.global_notes_separate, "home reads back");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn projects_select_popovers_pick_and_patch() {
        let mut st = Settings {
            older_after: Some("seven_days".to_owned()),
            ..Settings::default()
        };
        st.apply_doc(serde_json::json!({
            "thread_cleanup": { "p1": { "older_after": "one_day", "settle_after": "never" } }
        }));
        let older_options: Vec<(String, String)> =
            std::iter::once(("inherit".to_owned(), "Use the general setting".to_owned()))
                .chain(
                    OLDER_AFTER_CHOICES
                        .iter()
                        .map(|(v, l)| ((*v).to_owned(), (*l).to_owned())),
                )
                .collect();
        // Opens highlighting the saved choice (one_day
        // is index 4 with inherit first); picking it
        // again writes nothing.
        st.toggle_dynamic_select_menu(
            SelectMenu::ProjectOlderAfter,
            older_options.clone(),
            4,
            "p1".to_owned(),
            0.0,
        );
        assert_eq!(st.select_active, 4);
        st.move_select_active(isize::MAX);
        assert_eq!(st.select_active, older_options.len() - 1);
        st.pick_select(4);
        assert!(st.patches.is_empty(), "current value: no patch");
        // Inherit deletes the key, siblings survive.
        st.toggle_dynamic_select_menu(
            SelectMenu::ProjectOlderAfter,
            older_options,
            4,
            "p1".to_owned(),
            0.0,
        );
        st.pick_select(0);
        assert_eq!(st.cleanup_of("p1")["settle_after"], "never");
        assert!(st.cleanup_of("p1").get("older_after").is_none());
        assert!(
            st.doc.as_ref().unwrap()["thread_cleanup"]["p1"]
                .get("older_after")
                .is_none()
        );
        // Settle pick patches the wire field once;
        // re-press closes without a write.
        let settle_options: Vec<(String, String)> = SETTLE_AFTER_CHOICES
            .iter()
            .map(|(v, l)| ((*v).to_owned(), (*l).to_owned()))
            .collect();
        st.toggle_dynamic_select_menu(
            SelectMenu::ProjectSettleAfter,
            settle_options.clone(),
            0,
            "p1".to_owned(),
            0.0,
        );
        st.toggle_dynamic_select_menu(
            SelectMenu::ProjectSettleAfter,
            settle_options.clone(),
            0,
            "p1".to_owned(),
            0.0,
        );
        assert_eq!(st.select_menu, None);
        st.toggle_dynamic_select_menu(
            SelectMenu::ProjectSettleAfter,
            settle_options,
            0,
            "p1".to_owned(),
            0.0,
        );
        st.pick_select(2);
        assert_eq!(st.cleanup_of("p1")["settle_after"], "two_hours");
        // Project pick moves the selection and drops
        // the folders draft key; same pick is a no-op.
        st.cleanup_project = "p1".to_owned();
        st.cleanup_folders_for = "p1".to_owned();
        let projects = vec![
            ("p1".to_owned(), "Alpha".to_owned()),
            ("p2".to_owned(), "Beta".to_owned()),
        ];
        st.toggle_dynamic_select_menu(
            SelectMenu::ProjectPick,
            projects.clone(),
            0,
            String::new(),
            0.0,
        );
        st.pick_select(0);
        assert_eq!(st.cleanup_folders_for, "p1");
        st.toggle_dynamic_select_menu(SelectMenu::ProjectPick, projects, 0, String::new(), 0.0);
        st.pick_select(1);
        assert_eq!(st.cleanup_project, "p2");
        assert_eq!(st.cleanup_folders_for, "");
    }

    #[test]
    fn omp_select_popovers_pick_and_patch() {
        let mut st = Settings::default();
        st.apply_doc(serde_json::json!({
            "providers": {"omp": {"env": {"OTHER": "1"}}},
        }));
        let options = vec![
            ("inherit".to_owned(), "Use environment".to_owned()),
            ("default".to_owned(), "OMP default".to_owned()),
            ("named".to_owned(), "Named profile".to_owned()),
        ];
        // Opens highlighting inherit; re-pick writes
        // nothing, re-press closes.
        st.toggle_dynamic_select_menu(
            SelectMenu::OmpProfile,
            options.clone(),
            0,
            String::new(),
            0.0,
        );
        assert_eq!(st.select_active, 0);
        st.pick_select(0);
        assert!(st.outbox.is_empty());
        st.toggle_dynamic_select_menu(
            SelectMenu::OmpProfile,
            options.clone(),
            0,
            String::new(),
            0.0,
        );
        st.toggle_dynamic_select_menu(
            SelectMenu::OmpProfile,
            options.clone(),
            0,
            String::new(),
            0.0,
        );
        assert_eq!(st.select_menu, None);
        // Direct jump inherit -> named opens the field
        // only (no cycle through default, no save).
        st.toggle_dynamic_select_menu(
            SelectMenu::OmpProfile,
            options.clone(),
            0,
            String::new(),
            0.0,
        );
        st.pick_select(2);
        assert!(st.omp_naming);
        assert!(st.outbox.is_empty());
        // Named -> OMP default closes the field and
        // saves "default", siblings survive.
        st.toggle_dynamic_select_menu(
            SelectMenu::OmpProfile,
            options.clone(),
            2,
            String::new(),
            0.0,
        );
        st.pick_select(1);
        assert!(!st.omp_naming);
        assert_eq!(
            st.doc.as_ref().unwrap()["providers"]["omp"]["env"]["OMP_PROFILE"],
            "default"
        );
        assert_eq!(
            st.doc.as_ref().unwrap()["providers"]["omp"]["env"]["OTHER"],
            "1"
        );
        // Project profile pick keys by the snapshot
        // target path only.
        st.toggle_dynamic_select_menu(
            SelectMenu::OmpProjectProfile,
            options,
            0,
            "/a".to_owned(),
            0.0,
        );
        st.pick_select(1);
        assert_eq!(
            st.doc.as_ref().unwrap()["providers"]["omp"]["project_profiles"]["/a"],
            "default"
        );
        // Project pick moves the selection and resets
        // the naming draft; same pick keeps it.
        st.omp_project = "/a".to_owned();
        st.omp_project_naming = true;
        st.omp_project_name = TextEdit::new("draft");
        let projects = vec![
            ("/a".to_owned(), "Alpha".to_owned()),
            ("/b".to_owned(), "Beta".to_owned()),
        ];
        st.toggle_dynamic_select_menu(
            SelectMenu::OmpProject,
            projects.clone(),
            0,
            String::new(),
            0.0,
        );
        st.pick_select(0);
        assert!(st.omp_project_naming);
        st.toggle_dynamic_select_menu(SelectMenu::OmpProject, projects, 0, String::new(), 0.0);
        st.pick_select(1);
        assert_eq!(st.omp_project, "/b");
        assert!(!st.omp_project_naming);
        assert_eq!(st.omp_project_name.text, "");
    }

    #[test]
    fn compaction_and_quiet_select_popovers_pick_and_patch() {
        let mut st = Settings::default();
        st.apply_doc(serde_json::json!({}));
        // Idle: opens on the saved choice, change-only
        // patch of compaction.idle.
        let idle_options: Vec<(String, String)> = COMPACTION_IDLE
            .iter()
            .map(|(v, l, _)| ((*v).to_owned(), (*l).to_owned()))
            .collect();
        st.toggle_dynamic_select_menu_sized(
            SelectMenu::CompactionIdle,
            idle_options.clone(),
            0,
            String::new(),
            0.0,
            190.0,
            0.0,
            "settings-idle-compaction",
        );
        assert_eq!(st.select_active, 0);
        st.pick_select(0);
        assert!(st.patches.is_empty(), "current value: no patch");
        st.toggle_dynamic_select_menu_sized(
            SelectMenu::CompactionIdle,
            idle_options,
            0,
            String::new(),
            0.0,
            190.0,
            0.0,
            "settings-idle-compaction",
        );
        // Re-pressing the same trigger closes.
        st.toggle_dynamic_select_menu_sized(
            SelectMenu::CompactionIdle,
            Vec::new(),
            0,
            String::new(),
            0.0,
            190.0,
            0.0,
            "settings-idle-compaction",
        );
        assert_eq!(st.select_menu, None);
        st.toggle_dynamic_select_menu(
            SelectMenu::CompactionIdle,
            COMPACTION_IDLE
                .iter()
                .map(|(v, l, _)| ((*v).to_owned(), (*l).to_owned()))
                .collect(),
            0,
            String::new(),
            0.0,
        );
        st.pick_select(2);
        assert_eq!(st.compaction_idle, "never");
        assert_eq!(st.doc.as_ref().unwrap()["compaction"]["idle"], "never");
        // Threshold: per-agent target, Default clears
        // the kind, a value sets it; another agent's
        // row reopens instead of closing.
        let choices: Vec<(String, String)> = COMPACTION_CHOICES
            .iter()
            .map(|c| (c.map_or_else(String::new, |n| n.to_string()), String::new()))
            .collect();
        st.toggle_dynamic_select_menu_sized(
            SelectMenu::CompactionThreshold,
            choices.clone(),
            0,
            "codex".to_owned(),
            0.0,
            96.0,
            137.0,
            "settings-auto-compact-codex",
        );
        st.toggle_dynamic_select_menu_sized(
            SelectMenu::CompactionThreshold,
            choices.clone(),
            0,
            "omp".to_owned(),
            0.0,
            96.0,
            137.0,
            "settings-auto-compact-omp",
        );
        assert_eq!(st.select_menu, Some(SelectMenu::CompactionThreshold));
        assert_eq!(st.select_target, "omp");
        st.pick_select(3); // 200K
        assert_eq!(st.compaction_tokens, vec![("omp".to_owned(), 200_000)]);
        st.toggle_dynamic_select_menu(
            SelectMenu::CompactionThreshold,
            choices,
            3,
            "omp".to_owned(),
            0.0,
        );
        st.pick_select(0); // Default clears
        assert!(st.compaction_tokens.is_empty());
        // Start percent + quiet hours: change-only.
        let starts: Vec<(String, String)> = COMPACTION_STARTS
            .iter()
            .map(|n| (n.to_string(), format!("{n}%")))
            .collect();
        st.toggle_dynamic_select_menu(SelectMenu::CompactionStart, starts, 3, String::new(), 0.0);
        st.pick_select(3);
        assert_eq!(st.compaction_start, 75);
        st.toggle_dynamic_select_menu(
            SelectMenu::CompactionStart,
            COMPACTION_STARTS
                .iter()
                .map(|n| (n.to_string(), format!("{n}%")))
                .collect(),
            3,
            String::new(),
            0.0,
        );
        st.pick_select(6);
        assert_eq!(st.compaction_start, 90);
        let hours: Vec<(String, String)> = (0..24)
            .map(|h| (h.to_string(), format!("{h:02}:00")))
            .collect();
        let from = usize::from(st.notify.quiet.start);
        st.toggle_dynamic_select_menu(
            SelectMenu::QuietFrom,
            hours.clone(),
            from,
            String::new(),
            0.0,
        );
        st.pick_select(from);
        assert_eq!(usize::from(st.notify.quiet.start), from);
        st.toggle_dynamic_select_menu(
            SelectMenu::QuietUntil,
            hours,
            usize::from(st.notify.quiet.end),
            String::new(),
            0.0,
        );
        st.pick_select(8);
        assert_eq!(st.notify.quiet.end, 8);
        // Static labels seam (type-ahead): painted
        // order, dynamic snapshot otherwise.
        st.toggle_select_menu(SelectMenu::GlobalNotes);
        assert_eq!(
            st.select_labels(),
            vec![
                "Shared across environments".to_owned(),
                "Separate per environment".to_owned()
            ]
        );
        assert_eq!(st.select_trigger, "settings-global-notes");
    }

    #[test]
    fn account_idle_and_storage_project_select_popovers_pick() {
        let mut st = Settings::default();
        st.apply_doc(serde_json::json!({
            "providers": {"codex": {"idle_compaction": {"default": "never", "work": "never"}}}
        }));
        // Account idle: opens on the saved mode,
        // change-only pick writes the instance key,
        // Use default deletes it, sibling survives.
        let options: Vec<(String, String)> =
            std::iter::once((String::new(), "Use default".to_owned()))
                .chain(
                    COMPACTION_IDLE
                        .iter()
                        .map(|(v, l, _)| ((*v).to_owned(), (*l).to_owned())),
                )
                .collect();
        st.toggle_dynamic_select_menu_sized(
            SelectMenu::AccountIdle,
            options.clone(),
            3,
            "codex".to_owned(),
            0.0,
            190.0,
            16.0,
            "account-compact",
        );
        assert_eq!(st.select_active, 3);
        st.pick_select(3);
        assert!(st.patches.is_empty(), "current mode: no patch");
        st.toggle_dynamic_select_menu_sized(
            SelectMenu::AccountIdle,
            options,
            3,
            "codex".to_owned(),
            0.0,
            190.0,
            16.0,
            "account-compact",
        );
        // Re-pressing the same trigger closes.
        st.toggle_dynamic_select_menu_sized(
            SelectMenu::AccountIdle,
            Vec::new(),
            0,
            "codex".to_owned(),
            0.0,
            190.0,
            16.0,
            "account-compact",
        );
        assert_eq!(st.select_menu, None);
        st.toggle_dynamic_select_menu(
            SelectMenu::AccountIdle,
            vec![
                (String::new(), "Use default".to_owned()),
                ("when_you_return".to_owned(), "When you return".to_owned()),
            ],
            3,
            "codex".to_owned(),
            0.0,
        );
        st.pick_select(0);
        assert_eq!(account_idle(st.doc.as_ref(), "codex"), None);
        assert_eq!(
            st.doc.as_ref().unwrap()["providers"]["codex"]["idle_compaction"]["work"],
            "never"
        );
        // Storage project filter: pick sets the filter
        // and clears the outcome; All projects clears
        // even a stored project that left the list.
        let projects = vec![
            (String::new(), "All projects".to_owned()),
            ("p1".to_owned(), "One".to_owned()),
            ("p2".to_owned(), "Two".to_owned()),
        ];
        st.wt_outcome = Some("Freed".to_owned());
        st.toggle_dynamic_select_menu(
            SelectMenu::StorageProject,
            projects.clone(),
            0,
            String::new(),
            0.0,
        );
        st.pick_select(2);
        assert_eq!(st.wt_project.as_deref(), Some("p2"));
        assert_eq!(st.wt_outcome, None);
        st.wt_project = Some("gone".to_owned());
        st.toggle_dynamic_select_menu(SelectMenu::StorageProject, projects, 0, String::new(), 0.0);
        st.pick_select(0);
        assert_eq!(st.wt_project, None);
    }

    #[test]
    fn max_agents_popover_picks_instead_of_cycling() {
        let mut st = Settings::default();
        let options: Vec<(String, String)> = (1..=16_u32)
            .map(|n| (n.to_string(), format!("{n} agents")))
            .collect();
        let selected = st.max_active_children.clamp(1, 16) - 1;
        st.toggle_dynamic_select_menu_sized(
            SelectMenu::MaxAgents,
            options.clone(),
            selected,
            String::new(),
            -80.9,
            96.0,
            0.0,
            "settings-max-agents",
        );
        assert_eq!(st.select_active, selected);
        // Same-value pick patches nothing.
        st.pick_select(selected);
        assert!(st.patches.is_empty());
        st.toggle_dynamic_select_menu_sized(
            SelectMenu::MaxAgents,
            options,
            selected,
            String::new(),
            -80.9,
            96.0,
            0.0,
            "settings-max-agents",
        );
        st.pick_select(15);
        assert_eq!(st.max_active_children, 16);
        assert_eq!(st.patches, ["max_active_children=16"]);
        assert_eq!(st.select_menu, None);
    }
}
