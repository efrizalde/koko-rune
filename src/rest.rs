//! R4 rest surfaces. Recorded from v1 `b482d8f` source
//! (rust-anything judge; geometry/tokens/copy transcribed
//! from the v1 files named below, then judged against the
//! b482d8f reference PNGs in `parity/r5/` where they exist):
//!
//! Palette (`nav/Palette.tsx`, b482d8f refs): 672 dialog at
//! top 156 over a dark scrim, plain search row 46 (no
//! field shell, no close X), 15px field, placeholder
//! "Search threads, notes, tasks, projects, and commands";
//! status segmented Active/Archived/All (`nav/paletteTabs.ts`)
//! with Ctrl+Tab caps trailing (no All-machines pill);
//! list max-height 347 pad-x 8, group header 12/500
//! pad-left 12, rows 32 radius 10 pad-x 8, 20 icon slot,
//! shortcut caps trailing; the highlighted row carries a
//! 2px brand-green outline over a wash fill. Suggested
//! opens Resume session / New thread / Toggle right
//! sidebar / Split right / Go back / Settle thread / Mark
//! thread unread / Next thread needing attention / Copy
//! link or path of this surface / New space…, then the
//! remaining commands below the fold.
//! Find in thread (`find/FindBar.tsx`): 440 card at the
//! transcript's top trailing corner (top 8, right 16),
//! radius 12 pad 4/6/4/4; search field 220, count min-width
//! 72 at 12 secondary, prev/next/close; From/To 11 tertiary
//! labels + 104 mono date fields; result rows pad 5/8
//! radius 8, role 11/500 + date 11, snippet 12/16 truncate.
//! Onboarding redesign lives in `crate::onboarding` +
//! `crate::orbital` + `crate::onboarding_style` +
//! `crate::gargantua` (v1 `onboarding/` at `04b022b`);
//! this file only carries its state and overlay mount.
//! Machines is the Settings > Machines pane
//! (`settings/Machines.tsx`, r5 ref): "Your network" card
//! with the couldn't-find-Tailscale row + Get Tailscale pill
//! and the T/W/L turn-on row; live member cards with status,
//! Rename / Pause / Remove / Add a machine extend below it.
//! Sidebar machine row opens the filter menu (All
//! machines + each member, checked = active filter,
//! writing `Settings::machine_filter` so the sidebar
//! lists actually filter); Manage machines opens the pane.
//! Terminal (`terminal/Terminal.tsx`): dock pane, tab strip
//! min-height 36 pad 6/4, new/history/agent-CLI/close
//! trailing; mono 12, row 16.2 (1.35), text starts 24 from
//! the dock edge; RPC `terminals.list/create/close/input/
//! resize/subscribe/history.list`.
//! Tasks (`tasks/{TasksPage,TasksSidebar,Header,TaskList}.tsx`,
//! `shared/state/tasksModel.ts`): sidebar header 48 pad
//! 16/10 "Tasks" 15/600 + new, search pad 10, filter rows
//! 30 radius 7 gap 9 pad 8 (All tasks/Inbox/Running/Needs
//! review/Recently done/Global, then Projects heading 42);
//! content header filter label 13/500 + List/Board segmented
//! and Display; group header 40/50 pad-left 30, label 13 +
//! count; task rows 40 pad 8/20, status glyph slot 26,
//! title 13, project+time right block 132; hints bar 36.
//! Statuses Inbox/To do/Running/Needs review/Done/Canceled,
//! list order running, needs_review, todo, inbox, done,
//! canceled; priorities No priority/Urgent/High/Medium/Low.
//! Dialogs (`kit/AlertDialog.tsx`, `dialogs/Dialogs.tsx`):
//! 512 card radius 22, scrim rgba(0,0,0,0.6), header pad
//! 16/16/8 gap 6, title 18/600, description 14, footer
//! right gap 8 pad 12/16, large buttons. Thread/project
//! rename is inline in v1 (`sidebar/rename*.ts`), so rename
//! edits the sidebar row in place, not a dialog.
//!
//! Honesty: seeded tasks/machines/terminal lines exist only
//! in `--snap` scenes (`seed_scene`, `tasks_seeded`); scenes
//! never dial kokod and mutate locally, exactly as before.
//! Live, the tasks page is wired to kokod (R5, docs/
//! r5-tasks.md): `tasks.items.list` at connect + on retry,
//! `tasks.items.changed` folds, quick-add creates, detail
//! status/priority/criteria update, in-place title/
//! description editing (docs/tasks-r50.md), delete + Undo —
//! all through `task_outbox`, settled by daemon events, no
//! optimistic paint (v1 `tasks/store.ts` waits, then upserts).
//! Loading ("Loading tasks…"), first-load failure (v1
//! `LoadFailure`: "Couldn’t load tasks" + Try again), loaded
//! refresh failure (problem line, rows stay), and the empty
//! state are v1's. Send to agent opens the run composer
//! (v1 `TaskDock`/`RunComposer` subset, docs/r5-tasks.md):
//! a prompt field under the detail; sending queues
//! `tasks.items.send` (or `tasks.items.followup` when the
//! latest run is live / needs review, v1's default kind)
//! with the composer's current provider/model/effort/
//! permission picks, and the settle upserts + notices
//! "{key} started". A selection's Send to agent opens the
//! batch composer over the list (docs/behavB-r40.md):
//! separate/combined mode, per-task remove, sending
//! queues `tasks.items.send_batch`; the settle upserts
//! started rows, keeps skipped selected, notices
//! "{n} tasks started". Hide hints is v1 `prefs({showHints:
//! false})`: a device-local preference (`task-prefs.json`
//! in the app root, v1 `koko.tasks.prefs:local`), never a
//! daemon call; Display re-enables it. Search is
//! daemon-wired (R5, docs/search-r5.md): the palette's
//! Archived/All rows read `threads.search` and find reads
//! `threads.find` over the whole history, debounced with
//! stale answers dropped; seeded scenes (no client) keep
//! the local fold, so snaps are unchanged. Machines are
//! live over `network.*` RPC (R5, docs/machines-rpc.md):
//! status fold, pairing join/code, enable/rename/remove/
//! pause, single-flight mutations. The terminal is
//! wired to live kokod PTY sessions (`crate::terminal`, R5) — no shell
//! output is faked.
//! Keyboard entry rides Rune `on_key_preview` at the root:
//! ⌘K palette, ⌘F find, ⌘G/⇧⌘G step, F2 rename, palette
//! ↑↓/Enter/Ctrl+Tab, Escape closes.
//! The focused terminal screen previews its own keys after
//! the root (v1 `onKeyDown`): terminal commands claimed
//! first (history/paste/copy/find/latest/select-all real
//! round10; explain/fix staging + right-click menu
//! round11), raw key
//! bytes to the shell via `terminal::send_key`, root
//! palette chords yielding while it holds focus. The
//! history panel is v1's palette: search (120 ms debounce),
//! scope/failures toggles, ↑↓ highlight, Enter insert,
//! Shift+Enter/Run run.
//! Palette intent commands are real (docs/palette-commands.md):
//! split right (second pane, cached inactive transcript),
//! go-back stack, settle (`threads.update {settle:true}` live,
//! local seeded), mark unread + attention order (blocked >
//! failed > unread), copy surface via Rune `Tx::copy_then`,
//! new space dialog (`spaces.create`/`spaces.list` live,
//! local seeded) appearing in the rail. v1 source was not on
//! disk; behaviour recorded from koko-v2's v1-judged core
//! (attention/org/spaces) + the audit in docs/.

use rune::{
    Color, El, Icon, Key, KeyEvent, LiveRegion, ScrollSpec, Span, TextEdit, col, el, icon, rich,
    row, text_input,
};

use crate::dock::{Link, Load};
use std::collections::{HashMap, VecDeque};

use crate::machines_rpc::{
    DoctorReport, FoundRow, MachineAction, MachineOutcome, NetworkStatus, OutboxItem,
    TailscaleState,
};
use crate::search_rpc::{
    ArchivedRow, FIND_DEBOUNCE, FIND_LIMIT, FIND_RENDER_PAGE, FindCount, FindHit, FindPage,
    FindStep, FindTarget, MAX_JUMP_PROBES, PALETTE_DEBOUNCE, SearchData, SearchFetch,
    SearchHitPage, SearchJumpTarget, find_count, find_day, first_index_from, resolve_search_hit,
    search_hit_page_direction, step_index, target_of,
};
use crate::update_run::{UpdateMachine, UpdatePhase, UpdateRunRow};
use crate::{
    ARCHIVE, CALENDAR, CHAT_PLUS, CHECK, CHEV_D, CHEV_R, DOWNLOAD, FEATHER, FOLDER, GEAR, HISTORY,
    LAPTOP, MARK, PANEL_R, PIN, PLUS, SEARCH, State, Status, TASKS, Thread, Tokens, X, font, glyph,
    hue, label, reconnect, term_font,
};

static TERM: Icon = glyph(
    "terminal",
    r#"<rect x="3" y="4.5" width="18" height="15" rx="2" fill="none" stroke="currentColor" stroke-width="2.1"/><path d="m7 9.5 3 2.5-3 2.5M12.5 15h4.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
/// Find-bar glyphs at v1 artwork (7d6028d): prev/next
/// are Line `chevron-up`/`chevron-down` (M6..18, stroke
/// 1.75), close/clear are identity `cancel-01` (Current
/// duotone set in every pack, M6..18 stroke 2.66), and
/// the field lead is Line `search-01` (circle c10.5 r7,
/// stroke 1.75). The shared CHEV_D/X/SEARCH marks paint
/// wider/thicker and cost Δ8 in the find header.
static CHEV_U: Icon = glyph(
    "chevron-up",
    r#"<path d="M6 15 L12 9 L18 15" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static FIND_CHEV_D: Icon = glyph(
    "find-chevron-down",
    r#"<path d="M6 9 L12 15 L18 9" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static FIND_X: Icon = glyph(
    "find-cancel",
    r#"<path d="M18 6L6 18M18 18L6 6" fill="none" stroke="currentColor" stroke-width="2.66" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static FIND_SEARCH: Icon = glyph(
    "find-search",
    r#"<path d="M17.5 10.5 A7 7 0 1 1 3.5 10.5 A7 7 0 1 1 17.5 10.5 Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M15.6 15.6 L20.5 20.5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
/// Key (v1 `key-01` Current artwork): palette
/// `secret-add` glyph.
pub(crate) static KEY: Icon = glyph(
    "key",
    r#"<path d="M15.5 14.5C18.8137 14.5 21.5 11.8137 21.5 8.5C21.5 5.18629 18.8137 2.5 15.5 2.5C12.1863 2.5 9.5 5.18629 9.5 8.5C9.5 9.38041 9.68962 10.2165 10.0303 10.9697L2.5 18.5V21.5H5.5V19.5H7.5V17.5H9.5L13.0303 13.9697C13.7835 14.3104 14.6196 14.5 15.5 14.5Z" fill="currentColor" fill-opacity="0.34"/><path d="M15.5 14.5C18.8137 14.5 21.5 11.8137 21.5 8.5C21.5 5.18629 18.8137 2.5 15.5 2.5C12.1863 2.5 9.5 5.18629 9.5 8.5C9.5 9.38041 9.68962 10.2165 10.0303 10.9697L2.5 18.5V21.5H5.5V19.5H7.5V17.5H9.5L13.0303 13.9697C13.7835 14.3104 14.6196 14.5 15.5 14.5Z" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/><path d="M17.5 6.5L16.5 7.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static MOON: Icon = glyph(
    "moon",
    r#"<path d="M20 14.5A8.5 8.5 0 1 1 9.5 4a7 7 0 0 0 10.5 10.5Z" fill="currentColor" fill-opacity="0.85" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/>"#,
);
static SUN: Icon = glyph(
    "sun",
    r#"<circle cx="12" cy="12" r="4" fill="currentColor" fill-opacity="0.85" stroke="currentColor" stroke-width="2.1"/><path d="M12 2.5v2.5M12 19v2.5M2.5 12H5M19 12h2.5M5 5l1.8 1.8M17.2 17.2 19 19M19 5l-1.8 1.8M6.8 17.2 5 19" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#,
);
/// Theme swatch (v1 palette `themeSwatch`): bordered
/// square with a center dot; the row colour is the theme
/// accent (v1 paints the surface behind the dot, which the
/// single-colour glyph slot cannot).
static SWATCH: Icon = glyph(
    "theme-swatch",
    r#"<rect x="4" y="4" width="16" height="16" rx="4.5" fill="none" stroke="currentColor" stroke-opacity="0.45" stroke-width="1.8"/><circle cx="12" cy="12" r="3.2" fill="currentColor"/>"#,
);
static NOTE: Icon = glyph(
    "note",
    r#"<path d="M6 2.5h8L19 7.5V21a.5.5 0 0 1-.5.5h-12A.5.5 0 0 1 6 21Z" fill="currentColor" fill-opacity="0.35" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/><path d="M9 12h6M9 15.5h6" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#,
);
pub(crate) static ALARM: Icon = glyph(
    "wake",
    r#"<circle cx="12" cy="13" r="7.5" fill="currentColor" fill-opacity="0.35" stroke="currentColor" stroke-width="2.1"/><path d="M12 9.5V13l2.5 1.8M5.5 3 3 5.5M18.5 3 21 5.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static PENCIL: Icon = glyph(
    "pencil",
    r#"<path d="M16.5 4.5a2.1 2.1 0 0 1 3 3L8 19l-4.2 1.2L5 16Z" fill="currentColor" fill-opacity="0.55" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/><path d="m14.5 6.5 3 3" stroke="currentColor" stroke-width="2.1"/>"#,
);
static SERVER: Icon = glyph(
    "server",
    r#"<rect x="3.5" y="4" width="17" height="7" rx="2" fill="currentColor" fill-opacity="0.45" stroke="currentColor" stroke-width="2.1"/><rect x="3.5" y="13" width="17" height="7" rx="2" fill="currentColor" fill-opacity="0.45" stroke="currentColor" stroke-width="2.1"/><circle cx="7" cy="7.5" r="1" fill="currentColor"/><circle cx="7" cy="16.5" r="1" fill="currentColor"/>"#,
);
static TAILSCALE_DOTS: Icon = glyph(
    "tailscale-dots",
    r#"<circle cx="5" cy="5" r="2" fill="currentColor" fill-opacity="0.4"/><circle cx="12" cy="5" r="2" fill="currentColor" fill-opacity="0.4"/><circle cx="19" cy="5" r="2" fill="currentColor" fill-opacity="0.4"/><circle cx="5" cy="12" r="2" fill="currentColor"/><circle cx="12" cy="12" r="2" fill="currentColor"/><circle cx="19" cy="12" r="2" fill="currentColor" fill-opacity="0.4"/><circle cx="5" cy="19" r="2" fill="currentColor" fill-opacity="0.4"/><circle cx="12" cy="19" r="2" fill="currentColor"/><circle cx="19" cy="19" r="2" fill="currentColor" fill-opacity="0.4"/>"#,
);
static WIFI: Icon = glyph(
    "wifi",
    r#"<path d="M3 9.5a13 13 0 0 1 18 0M5.8 13a8.5 8.5 0 0 1 12.4 0M8.6 16.4a4.2 4.2 0 0 1 6.8 0" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/><circle cx="12" cy="19.4" r="1.4" fill="currentColor"/>"#,
);
static EXT_LINK: Icon = glyph(
    "external-link",
    r#"<path d="M10 5H6a2 2 0 0 0-2 2v11a2 2 0 0 0 2 2h11a2 2 0 0 0 2-2v-4M14 4h6v6M20 4 11 13" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static CIRCLE: Icon = glyph(
    "circle",
    r#"<circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="2.1"/>"#,
);
static HALF: Icon = glyph(
    "circle-half",
    // Running mark on refs: ring + play triangle.
    r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="2.2"/><path d="M10.2 8.6 16 12l-5.8 3.4Z" fill="currentColor"/>"#,
);
static DASHED: Icon = glyph(
    "circle-dashed",
    r#"<circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="2.1" stroke-dasharray="3.2 3.4" stroke-linecap="round"/>"#,
);
static EYE_RING: Icon = glyph(
    "needs-review",
    // Ring + clock wedge (refs): filled sector top-right.
    r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="2.2"/><path d="M12 12V6.8a5.2 5.2 0 0 1 4.5 2.6Z" fill="currentColor"/>"#,
);
static CHECK_FILLED: Icon = glyph(
    "done",
    r##"<circle cx="12" cy="12" r="9" fill="currentColor"/><path d="m8.2 12.4 2.6 2.6 5-5.4" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>"##,
);
static BARS: Icon = glyph(
    "priority-bars",
    r#"<path d="M5 19v-4M10 19V9M15 19V5M20 19V7" stroke="currentColor" stroke-width="2.6" stroke-linecap="round"/>"#,
);
static SLIDERS_T: Icon = glyph(
    "sliders",
    r#"<path d="M4 7h9M17 7h3M4 12h3M11 12h9M4 17h11M19 17h1" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><circle cx="15" cy="7" r="2.2" fill="none" stroke="currentColor" stroke-width="2"/><circle cx="9" cy="12" r="2.2" fill="none" stroke="currentColor" stroke-width="2"/><circle cx="17" cy="17" r="2.2" fill="none" stroke="currentColor" stroke-width="2"/>"#,
);
static LIST_GLYPH: Icon = glyph(
    "view-list",
    r#"<path d="M9 6h11M9 12h11M9 18h11M4.5 6h.01M4.5 12h.01M4.5 18h.01" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/>"#,
);
static BOARD_GLYPH: Icon = glyph(
    "view-board",
    r#"<rect x="4" y="4" width="16" height="16" rx="2" fill="none" stroke="currentColor" stroke-width="2"/><path d="M9.3 4v16M14.7 4v16" stroke="currentColor" stroke-width="2"/>"#,
);
static SPLIT: Icon = glyph(
    "split-right",
    r#"<rect x="3.5" y="4.5" width="7" height="15" rx="1.5" fill="none" stroke="currentColor" stroke-width="2"/><rect x="13.5" y="4.5" width="7" height="15" rx="1.5" fill="none" stroke="currentColor" stroke-width="2"/>"#,
);
pub(crate) static UNDO: Icon = glyph(
    "go-back",
    r#"<path d="M19.5 12h-15M10 5.5 4.5 12l5.5 6.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
pub(crate) static CHECK_CIRCLE: Icon = glyph(
    "settle",
    r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="2"/><path d="m8.5 12.5 2.5 2.5 4.5-5.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static MAIL: Icon = glyph(
    "mark-unread",
    r#"<rect x="3" y="5.5" width="18" height="13" rx="2" fill="none" stroke="currentColor" stroke-width="2"/><path d="m4 7 8 6 8-6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
pub(crate) static FLAG: Icon = glyph(
    "attention",
    r#"<path d="M8 6h13M8 12h13M8 18h13" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><path d="M3.5 6h.01M3.5 12h.01M3.5 18h.01" stroke="currentColor" stroke-width="2.6" stroke-linecap="round"/>"#,
);
static ARROW_UP_MENU: Icon = glyph(
    "move-up",
    r#"<path d="M12 19V5M5.5 11.5 12 5l6.5 6.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static ARROW_DOWN_MENU: Icon = glyph(
    "move-down",
    r#"<path d="M12 5v14M5.5 12.5 12 19l6.5-6.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static TRASH_MENU: Icon = glyph(
    "delete-space",
    r#"<path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v6M14 11v6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static COPY: Icon = glyph(
    "copy-surface",
    r##"<rect x="9" y="9" width="11" height="11" rx="2" fill="#C8E6F8" fill-opacity="0.7" stroke="currentColor" stroke-width="2.1"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" transform="translate(2 2)" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"##,
);

/// Transcript reader position vs the tail (v1
/// `atTail`): scrolled up shows scroll-to-bottom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TailGap {
    AtTail,
    ScrolledUp,
}

/// Which rest page replaces sidebar+content in the card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Home,
    Tasks,
    Usage,
}

/// Palette status tab (v1 `PALETTE_STATUS_TABS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PaletteTab {
    #[default]
    Active,
    Archived,
    All,
}

/// Task status (v1 `TaskStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    Inbox,
    Todo,
    Running,
    NeedsReview,
    Done,
    Canceled,
}

impl TaskStatus {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Inbox => "Inbox",
            Self::Todo => "To do",
            Self::Running => "Running",
            Self::NeedsReview => "Needs review",
            Self::Done => "Done",
            Self::Canceled => "Canceled",
        }
    }

    /// v1 `LIST_STATUS_ORDER`.
    const ORDER: [Self; 6] = [
        Self::Running,
        Self::NeedsReview,
        Self::Todo,
        Self::Inbox,
        Self::Done,
        Self::Canceled,
    ];

    /// User-settable statuses (v1 `USER_STATUSES`, menu order).
    const USER: [Self; 4] = [Self::Inbox, Self::Todo, Self::Done, Self::Canceled];

    /// Wire word (v1 `TaskStatus`).
    pub const fn wire(self) -> &'static str {
        match self {
            Self::Inbox => "inbox",
            Self::Todo => "todo",
            Self::Running => "running",
            Self::NeedsReview => "needs_review",
            Self::Done => "done",
            Self::Canceled => "canceled",
        }
    }

    /// v1 `dropAction`: what dropping a task on this
    /// status does — Running opens Send to agent,
    /// Needs review refuses, the rest move there.
    const fn drop_action(self) -> TaskDropAction {
        match self {
            Self::Running => TaskDropAction::Send,
            Self::NeedsReview => TaskDropAction::None,
            _ => TaskDropAction::Move,
        }
    }

    /// Parses a wire word; a status this client predates is
    /// `None` and its row is skipped, never painted wrong.
    pub fn from_wire(word: &str) -> Option<Self> {
        match word {
            "inbox" => Some(Self::Inbox),
            "todo" => Some(Self::Todo),
            "running" => Some(Self::Running),
            "needs_review" => Some(Self::NeedsReview),
            "done" => Some(Self::Done),
            "canceled" => Some(Self::Canceled),
            _ => None,
        }
    }
}

/// What a task drop does (v1 `dropAction`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskDropAction {
    Move,
    Send,
    None,
}

/// One resolved drop slot (v1 drag `Target`): the status
/// region under the pointer and, in manual ordering, the
/// task it would land before (`None` = end of the group;
/// always `None` for Done/Canceled, whose rank is dead).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDrop {
    pub status: TaskStatus,
    pub before: Option<String>,
    pub action: TaskDropAction,
}

/// One painted status group at drag start, in list-content
/// coordinates (header top to the next header; rows are
/// 40px, Done paints its header only). Travel (`dy`) plus
/// the grab offset resolves the pointer against this, so
/// the scroll offset never enters the math.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskDragRegion {
    pub status: TaskStatus,
    pub top: f32,
    pub bottom: f32,
    /// `(identity, row top)` in painted order.
    pub rows: Vec<(String, f32)>,
}

/// A list-row drag in flight (v1 `tasks/drag.tsx`): armed
/// on press, active past 5px of travel, resolved against
/// the layout measured at press. The board has no measured
/// column geometry here, so board drag stays owed.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskDrag {
    /// Ordering at press (v1 drag reads prefs live; a
    /// press-time copy cannot drift mid-drag here).
    pub ordering: TaskOrdering,
    /// Dragged task identity (daemon id, seeded key).
    pub ident: String,
    pub from_status: TaskStatus,
    pub dx: f32,
    pub dy: f32,
    /// Pointer offset inside the source row at press.
    pub grab_y: f32,
    /// Source row top in list-content coordinates.
    pub source_top: f32,
    pub active: bool,
    pub target: Option<TaskDrop>,
    pub regions: Vec<TaskDragRegion>,
}

/// One task row (v1 `TaskItem` subset the page paints).
/// Seeded in scenes (empty `id`); live rows carry the daemon
/// id/project/revision/rank the CRUD calls name.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    /// Daemon task id; empty for seeded scene rows.
    pub id: String,
    pub key: String,
    pub title: String,
    pub status: TaskStatus,
    /// 0 none, 1 urgent, 2 high, 3 medium, 4 low (v1).
    pub priority: usize,
    /// Owning project id; empty = global scope.
    pub project_id: String,
    /// Project display name ("Global" when global/unknown).
    pub project: String,
    /// v1 `relativeTime(created_at)` at fold time; seeded
    /// scenes carry their fixed strings.
    pub when: String,
    /// Markdown body; acceptance criteria are its checklist
    /// lines (v1), folded into `criteria` for paint.
    pub body: String,
    pub criteria: Vec<(String, bool)>,
    /// Content revision; title/body updates guard on it.
    pub revision: i64,
    /// Board rank within its status column (ascending).
    pub rank: f64,
    /// RFC 3339 creation (the `when` source).
    pub created_at: String,
    /// RFC 3339 last update (upsert freshness tiebreak).
    pub updated_at: String,
    /// RFC 3339 last status change (v1 closed-group sort:
    /// finished work reads newest first, rank is dead).
    pub status_changed_at: String,
    /// Notes attached as context (v1 `note_ids`); sent with
    /// a run, plus `source_note_id`, as v1 `RunComposer`.
    pub note_ids: Vec<String>,
    /// The note whose checklist line created this task.
    pub source_note_id: Option<String>,
    /// Saved follow-up text for the next run (v1
    /// `pending_followup`); the daemon delivers + clears it
    /// on send, the composer only names it.
    pub pending_followup: Option<String>,
    /// Latest run (v1 `latestRun`: highest `number`), when
    /// the task has been sent before.
    pub run: Option<TaskRun>,
}

impl Task {
    /// v1 `RunComposer` default kind: follow up when a run
    /// exists and is live or the task needs review.
    pub fn followup_default(&self) -> bool {
        self.run
            .as_ref()
            .is_some_and(|run| run.live() || self.status == TaskStatus::NeedsReview)
    }

    /// Notes a run carries (v1 `RunComposer` notes memo):
    /// attached + source, deduped, order kept.
    pub fn run_note_ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = Vec::new();
        for id in self
            .note_ids
            .iter()
            .chain(self.source_note_id.iter())
            .filter(|id| !id.trim().is_empty())
        {
            if !ids.contains(id) {
                ids.push(id.clone());
            }
        }
        ids
    }
}

/// One task run (v1 `TaskRun` subset the composer reads).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskRun {
    /// 1-based within the task.
    pub number: u64,
    /// `running|waiting|completed|failed|interrupted`.
    pub state: String,
    /// The run's thread (follow-up target / Open).
    pub thread_id: String,
    /// Provider kind that ran it (follow-up tray label).
    pub provider_kind: String,
    /// Model that ran it, when reported.
    pub model: Option<String>,
}

impl TaskRun {
    /// v1 `isLiveRun`.
    pub fn live(&self) -> bool {
        matches!(self.state.as_str(), "running" | "waiting")
    }
}

/// Per-project send choices (v1 `RunComposer` `SendPrefs`,
/// persisted under `koko.tasks.send:local` keyed by project
/// id, `global` when none): tray picks ride the composer
/// and are saved only when a send settles, with the
/// resolved provider/permission written back (v1 `save`
/// after the daemon answers). `None` = unset, v1's absent
/// field; junk in the stored file reads as unset.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskSendPrefs {
    /// `(kind, instance)` provider pick.
    pub provider: Option<(String, String)>,
    pub model: Option<String>,
    pub effort: Option<String>,
    /// Permission wire word (`permissionMode`).
    pub permission: Option<String>,
    pub use_worktree: Option<bool>,
    pub base_branch: Option<String>,
}

impl TaskSendPrefs {
    /// Stored shape (v1 field names); unset fields omitted,
    /// as v1's JSON drops `undefined`.
    fn to_value(&self) -> serde_json::Value {
        let mut map = serde_json::Map::new();
        if let Some((kind, instance)) = &self.provider {
            map.insert(
                "provider".into(),
                serde_json::json!({ "kind": kind, "instance": instance }),
            );
        }
        if let Some(model) = &self.model {
            map.insert("model".into(), serde_json::json!(model));
        }
        if let Some(effort) = &self.effort {
            map.insert("effort".into(), serde_json::json!(effort));
        }
        if let Some(permission) = &self.permission {
            map.insert("permissionMode".into(), serde_json::json!(permission));
        }
        if let Some(worktree) = self.use_worktree {
            map.insert("useWorktree".into(), serde_json::json!(worktree));
        }
        if let Some(branch) = &self.base_branch {
            map.insert("baseBranch".into(), serde_json::json!(branch));
        }
        serde_json::Value::Object(map)
    }

    /// Tolerant read: wrong types/empty strings are unset,
    /// an unknown permission word is unset (never sent).
    fn from_value(value: &serde_json::Value) -> Self {
        let text = |key: &str| {
            value
                .get(key)
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|word| !word.is_empty())
                .map(str::to_owned)
        };
        let provider = value.get("provider").and_then(|provider| {
            let kind = provider
                .get("kind")
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|word| !word.is_empty())?;
            let instance = provider
                .get("instance")
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|word| !word.is_empty())
                .unwrap_or("default");
            Some((kind.to_owned(), instance.to_owned()))
        });
        Self {
            provider,
            model: text("model"),
            effort: text("effort"),
            permission: text("permissionMode")
                .filter(|word| crate::PERMISSION_WIRE.contains(&word.as_str())),
            use_worktree: value
                .get("useWorktree")
                .and_then(serde_json::Value::as_bool),
            base_branch: text("baseBranch"),
        }
    }
}

/// Saved send choices for one project key from
/// `task-send-prefs.json` under `root` (v1
/// `load(SEND_KEY, {})[key] ?? {}`): missing/unreadable/
/// junk is empty choices, never an error surface.
fn load_task_send_prefs(root: &std::path::Path, key: &str) -> TaskSendPrefs {
    let Ok(text) = std::fs::read_to_string(root.join("task-send-prefs.json")) else {
        return TaskSendPrefs::default();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return TaskSendPrefs::default();
    };
    value
        .get(key)
        .map_or_else(TaskSendPrefs::default, TaskSendPrefs::from_value)
}

/// Save one project's choices, keeping every other
/// project's entry (v1 spreads the loaded record).
fn save_task_send_prefs(
    root: &std::path::Path,
    key: &str,
    prefs: &TaskSendPrefs,
) -> std::io::Result<()> {
    let path = root.join("task-send-prefs.json");
    let mut record = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default();
    record.insert(key.to_owned(), prefs.to_value());
    std::fs::create_dir_all(root)?;
    std::fs::write(path, serde_json::Value::Object(record).to_string())
}

/// One live tasks call queued for the daemon client
/// (`task_outbox`, drained in `poll` like the settings
/// outbox). Each settles as a daemon event; nothing paints
/// as done before its settle (v1 `tasks/store.ts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskCall {
    /// `tasks.items.list` (retry / refresh); `all_machines`
    /// asks `machine: "all"` (v1 DisplayMenu "Tasks of all
    /// machines"), else this machine only.
    List { all_machines: bool },
    /// `tasks.items.create` from quick-add. Scope is the
    /// chip pick (`task_quick_project`, v1 QuickAdd):
    /// seeded from the filter/selected thread at open,
    /// changeable in the chip menu before submit.
    Create {
        title: String,
        project_id: Option<String>,
    },
    /// `tasks.items.update { id, status }` (user statuses).
    SetStatus { id: String, status: TaskStatus },
    /// `tasks.items.update { id, priority }`.
    SetPriority { id: String, priority: usize },
    /// `tasks.items.update { id, status, before_id }`
    /// (v1 drag drop): `before_id` is the manual-order
    /// neighbour it lands before, `None` sends null (end
    /// of group / Done / Canceled).
    Move {
        id: String,
        status: TaskStatus,
        before_id: Option<String>,
    },
    /// `tasks.items.update { id, title, expected_revision }`
    /// (in-place title edit, v1 autosave patch shape).
    SetTitle {
        id: String,
        title: String,
        expected_revision: i64,
    },
    /// `tasks.items.update { id, body, expected_revision }`
    /// (criterion toggle rewrites the checklist line;
    /// in-place description edit recomposes the body).
    SetBody {
        id: String,
        body: String,
        expected_revision: i64,
    },
    /// `tasks.items.delete { id }` (soft delete; Undo
    /// restores within the notice's life).
    Delete { id: String },
    /// `tasks.items.restore { id }` (delete Undo).
    Restore { id: String },
    /// `tasks.items.send` (v1 `RunComposer.send`, single
    /// task): provider/model/effort/permission/worktree are
    /// the tray picks resolved against the per-project send
    /// prefs, `prompt` is the typed instruction, notes ride
    /// as `note_ids`. The daemon adds the task mention +
    /// saved follow-up itself. `key` only names the settle
    /// notice ("{key} started"); `prefs_key`/`prefs` are the
    /// choices snapshot saved on settle (v1 saves after the
    /// daemon answers, never on pick or failure).
    Send {
        id: String,
        key: String,
        provider_kind: String,
        provider_instance: String,
        model: Option<String>,
        effort: Option<String>,
        permission_mode: String,
        use_worktree: bool,
        base_branch: Option<String>,
        project_id: Option<String>,
        prompt: String,
        note_ids: Vec<String>,
        prefs_key: String,
        prefs: TaskSendPrefs,
    },
    /// `tasks.items.followup { id, text }` (v1 follow-up
    /// kind): queued/sent to the latest run, or saved for
    /// the next run when no run can receive it.
    Followup {
        id: String,
        /// Latest run number, for the settle notice copy.
        run_number: u64,
        /// The run was live at send (Queued vs Sent copy).
        live: bool,
        /// `pending_followup` before sending; the settle
        /// compares to tell saved-for-next-run from sent.
        pending_before: Option<String>,
        text: String,
    },
    /// `tasks.items.send_batch` (v1 `RunComposer.send`,
    /// batch arm): `ids` in selection order, `combined`
    /// picks v1's `mode` (`combined` one run, else
    /// `separate` one run per task); the rest is the
    /// single-send common params.
    SendBatch {
        ids: Vec<String>,
        combined: bool,
        provider_kind: String,
        provider_instance: String,
        model: Option<String>,
        effort: Option<String>,
        permission_mode: String,
        use_worktree: bool,
        base_branch: Option<String>,
        project_id: Option<String>,
        prompt: String,
        note_ids: Vec<String>,
        prefs_key: String,
        prefs: TaskSendPrefs,
    },
}

/// A settled `tasks.items.send_batch` (v1 result):
/// started rows to upsert, skipped `(id, reason)` pairs
/// that stay selected (v1 `setTasks({selected: skipped})`).
#[derive(Debug, Clone, PartialEq)]
pub struct TaskBatchSettle {
    pub started: Vec<Task>,
    pub skipped: Vec<(String, String)>,
}

impl TaskCall {
    /// v1 problem action phrase for a failed settle
    /// ("Couldn't …"): store.ts/QuickAdd toast actions;
    /// create names the title, as v1 `add “{value}”`.
    fn action(&self) -> String {
        match self {
            Self::List { .. } => "load the tasks".to_owned(),
            Self::Create { title, .. } => format!("add “{title}”"),
            Self::SetStatus { .. }
            | Self::SetPriority { .. }
            | Self::Move { .. }
            | Self::SetTitle { .. }
            | Self::SetBody { .. } => "save the task".to_owned(),
            Self::Delete { .. } => "delete the task".to_owned(),
            Self::Restore { .. } => "restore the task".to_owned(),
            Self::Send { .. } => "send the task to an agent".to_owned(),
            Self::SendBatch { .. } => "send the tasks to an agent".to_owned(),
            Self::Followup { .. } => "send the follow-up".to_owned(),
        }
    }
}

/// The daemon's structured `data.problem` (v1 `Problem`
/// subset the tasks copy reads). A kind this client does
/// not know is dropped at parse (v1 `problemOf`), so the
/// legacy message sorting below words it instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskProblem {
    pub kind: String,
    pub subject: Option<String>,
    pub title: Option<String>,
    pub hint: Option<String>,
}

/// One failed tasks call, held whole so `data.problem`
/// survives to the page (v1 `asError`): the raw message
/// is detail only and never paints as-is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskFailure {
    pub message: String,
    /// JSON-RPC error code, when the daemon sent one
    /// (v1 `kindForCode` legacy sorting).
    pub code: Option<i64>,
    /// Boxed: the failure rides `Result` Err arms and
    /// clippy's large-err ceiling is load-bearing here.
    pub problem: Option<Box<TaskProblem>>,
}

impl From<String> for TaskFailure {
    fn from(message: String) -> Self {
        Self {
            message,
            code: None,
            problem: None,
        }
    }
}

impl From<&str> for TaskFailure {
    fn from(message: &str) -> Self {
        Self::from(message.to_owned())
    }
}

/// v1 `plainSentence`: the text when it already reads as
/// one plain sentence a person can act on, else `None`
/// (wire jargon, exit codes and paths stay detail-only).
/// Epoch milliseconds for update-run stamps (v1
/// `Date.now()`).
fn update_now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}

fn plain_sentence(text: &str) -> Option<String> {
    let t = text.trim();
    if t.is_empty() || t.len() > 240 || t.contains('\n') || !t.contains(char::is_whitespace) {
        return None;
    }
    let lower = t.to_lowercase();
    let jargon = [
        "rpccallerror",
        "invalid params",
        "method not found",
        "missing scope",
        "errno",
        "eperm",
        "eacces",
        "enoent",
        "panicked",
        "program not found",
        "exit code",
        "exit status",
    ];
    if lower.starts_with("not found:")
        || jargon.iter().any(|word| lower.contains(word))
        || lower.contains("os error ")
            && lower
                .split("os error ")
                .nth(1)
                .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        || lower.contains("(code ")
            && lower.split("(code ").nth(1).is_some_and(|rest| {
                rest.trim_start_matches('-')
                    .starts_with(|c: char| c.is_ascii_digit())
            })
    {
        return None;
    }
    // `^run \S+:` / `^\w*Error:` / dotted wire prefix
    // (`^[a-z_]+\.[a-z_.]+:`) / a Windows or home path.
    let first = t.split_whitespace().next().unwrap_or_default();
    let dotted = first.strip_suffix(':').is_some_and(|head| {
        head.contains('.')
            && head
                .chars()
                .all(|c| c.is_ascii_lowercase() || matches!(c, '_' | '.'))
    });
    if (lower.starts_with("run ")
        && first == "run"
        && t.split_whitespace()
            .nth(1)
            .is_some_and(|w| w.ends_with(':')))
        || first.ends_with("Error:")
        || dotted
        || t.contains(":\\")
        || t.contains("\\\\")
        || [
            "/Users/",
            "/home/",
            "/usr/",
            "/tmp/",
            "/var/",
            "/opt/",
            "/private/",
            "/etc/",
        ]
        .iter()
        .any(|path| t.contains(path))
    {
        return None;
    }
    Some(if t.ends_with(['.', '!', '?']) {
        t.to_owned()
    } else {
        format!("{t}.")
    })
}

/// v1 `toolLabel` for a `tool_missing`/`signed_out`
/// subject (the tools a task send can meet).
fn tool_label(subject: &str) -> &str {
    match subject {
        "gh" => "GitHub CLI",
        "git" => "Git",
        "tailscale" => "Tailscale",
        "node" | "npm" | "npx" => "Node.js",
        "claude" => "Claude Code",
        "codex" => "Codex",
        "opencode" => "OpenCode",
        "cursor" | "cursor-agent" => "Cursor",
        "agy" | "antigravity" => "Antigravity",
        "acp" => "The ACP agent",
        "grok" => "Grok Build",
        "muse" => "Muse Code",
        "pi" => "Pi",
        "omp" => "Oh My Pi",
        other => other,
    }
}

impl TaskFailure {
    /// The problem this failure is: the daemon's own, else
    /// v1 `legacyProblem` sorting (offline/busy/not-found/
    /// invalid/method/permission text, then the RPC code).
    /// This client's synthesized "connection lost …" is
    /// v1's `ConnectionClosedError` arm: offline.
    fn sorted(&self) -> TaskProblem {
        if let Some(problem) = &self.problem {
            return (**problem).clone();
        }
        let text = self.message.trim();
        let lower = text.to_lowercase();
        let (kind, subject): (&str, Option<String>) = if lower
            .starts_with("too many concurrent requests")
            || lower.starts_with("too many calls in flight")
        {
            ("conflict", Some("busy".to_owned()))
        } else if lower.contains("connection lost")
            || lower.contains("connection timed out")
            || lower.contains("connection closed")
            || lower.contains("connection refused")
            || lower.contains("network request failed")
            || lower.contains(" is offline")
            || lower.contains(" is paused")
        {
            // "{machine} is offline/paused" names it (v1).
            let machine = [" is offline", " is paused"].iter().find_map(|tail| {
                lower.find(tail).and_then(|at| {
                    let name = text[..at].trim();
                    (!name.is_empty() && name.len() <= 64).then(|| name.to_owned())
                })
            });
            ("offline", machine)
        } else if let Some(rest) = lower.strip_prefix("not found: ") {
            let subject = rest.split_whitespace().next().unwrap_or_default();
            (
                "not_found",
                (!subject.is_empty()).then(|| subject.to_owned()),
            )
        } else if lower.starts_with("invalid params:") {
            ("invalid_input", None)
        } else if lower.starts_with("method not found:") {
            ("update_needed", None)
        } else if lower.contains("permission denied")
            || lower.contains("operation not permitted")
            || lower.contains("access is denied")
            || lower.contains("eperm")
            || lower.contains("eacces")
        {
            ("permission", None)
        } else {
            // v1 `kindForCode`, else internal.
            let kind = match self.code {
                Some(-32700 | -32600 | -32602) => "invalid_input",
                Some(-32601) => "update_needed",
                Some(-32001 | -32002 | -32015) => "permission",
                Some(-32003) => "not_found",
                Some(-32004 | -32012 | -32014) => "conflict",
                _ => "internal",
            };
            (kind, None)
        };
        TaskProblem {
            kind: kind.to_owned(),
            subject,
            title: None,
            hint: None,
        }
    }

    /// v1 `describeProblem` headline + body for the kinds
    /// a tasks call can fail with (local machine only:
    /// federation/machine naming is owed with it).
    fn view(&self, action: &str) -> (String, String) {
        let problem = self.sorted();
        let plain = plain_sentence(&self.message);
        let subject = problem.subject.as_deref();
        let couldnt = format!("Couldn’t {action}");
        match problem.kind.as_str() {
            "tool_missing" => match subject {
                None => (
                    problem.title.unwrap_or(couldnt),
                    problem
                        .hint
                        .as_deref()
                        .and_then(plain_sentence)
                        .or(plain)
                        .unwrap_or_else(|| {
                            "A program Koko needs isn't installed on this computer. Install it, then try again.".to_owned()
                        }),
                ),
                Some(tool) => {
                    let label = tool_label(tool);
                    let why = match tool {
                        "gh" => "Koko uses your own GitHub sign-in through the GitHub CLI (gh). Install it once and every project can use it.".to_owned(),
                        "git" => "Koko uses Git for checkpoints, commits and worktrees.".to_owned(),
                        "tailscale" => "Koko links your computers through your own Tailscale network.".to_owned(),
                        "node" => "Install Node.js 20 or newer, then try again.".to_owned(),
                        _ => format!("{label} isn't installed on this computer, or Koko can't find it."),
                    };
                    (format!("Install {label} to {action}"), why)
                }
            },
            "signed_out" => {
                if subject == Some("gh") {
                    (
                        format!("Sign in to GitHub to {action}"),
                        "The GitHub CLI (gh) is installed but isn’t signed in. Koko uses your own GitHub sign-in through it.".to_owned(),
                    )
                } else {
                    (
                        subject.map_or_else(
                            || format!("Sign in to {action}"),
                            |tool| format!("{} is signed out", tool_label(tool)),
                        ),
                        plain.unwrap_or_else(|| "Sign in, then try again.".to_owned()),
                    )
                }
            }
            "permission" => (
                format!("Koko isn't allowed to {action}"),
                plain.unwrap_or_else(|| {
                    "This computer refused access. Check the permissions, then try again.".to_owned()
                }),
            ),
            "offline" => match subject {
                Some(machine) => (
                    format!("{machine} is offline"),
                    "Koko keeps trying. Make sure that computer is awake and online.".to_owned(),
                ),
                None => (
                    format!("Can't reach Koko to {action}"),
                    "Check the connection. Koko keeps trying.".to_owned(),
                ),
            },
            "conflict" if subject == Some("busy") => (
                couldnt,
                "Koko is busy with other work. Try again in a moment.".to_owned(),
            ),
            "conflict" => (
                couldnt,
                plain.unwrap_or_else(|| {
                    "Something changed at the same time. Refresh, then try again.".to_owned()
                }),
            ),
            "invalid_input" => (
                couldnt,
                plain.unwrap_or_else(|| {
                    "Koko didn't accept that. Check what you entered, then try again.".to_owned()
                }),
            ),
            "not_found" => (
                couldnt,
                match subject {
                    Some("terminal") => "This terminal has closed. Open a new one.".to_owned(),
                    Some("thread") => {
                        "This thread was deleted or moved. Refresh, then try again.".to_owned()
                    }
                    Some("project") => {
                        "This project was removed or moved. Refresh, then try again.".to_owned()
                    }
                    _ => plain.unwrap_or_else(|| {
                        "It may have been deleted or moved. Refresh, then try again.".to_owned()
                    }),
                },
            ),
            "update_needed" => (
                format!("Update Koko to {action}"),
                plain.unwrap_or_else(|| "This needs a newer Koko on this computer.".to_owned()),
            ),
            // internal, and any kind sorted above cannot make.
            _ => (
                couldnt,
                plain.unwrap_or_else(|| {
                    "Try again. If it keeps happening, copy the details and report them.".to_owned()
                }),
            ),
        }
    }

    /// v1 `problemSentence`: "{headline}. {body}" for the
    /// inline problem line, copy-details clause dropped.
    pub fn sentence(&self, action: &str) -> String {
        let (title, body) = self.view(action);
        let body = body
            .replace(
                " If it keeps happening, copy the details and report them.",
                "",
            )
            .trim()
            .to_owned();
        if body.is_empty() {
            title
        } else {
            format!("{title}. {body}")
        }
    }

    /// v1 `loadFailureCopy` description (title is the
    /// page's fixed "Couldn’t load tasks").
    pub fn load_desc(&self) -> String {
        let problem = self.sorted();
        if problem.kind == "conflict" && problem.subject.as_deref() == Some("busy") {
            return "Koko was busy with other requests. Try again in a moment.".to_owned();
        }
        if problem.kind == "offline" {
            return format!(
                "Koko can’t reach {}. Check that it’s on and connected, then try again.",
                problem.subject.as_deref().unwrap_or("this computer")
            );
        }
        if problem.kind == "internal" {
            return "Something went wrong. Try again in a moment.".to_owned();
        }
        self.view("load tasks").1
    }
}

/// Open task property menu (v1 `menu: 'status'|'priority'`,
/// `TaskMenus.tsx`): applies to the selection, else the
/// open/focused task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskMenu {
    Status,
    Priority,
}

/// Open batch-composer chip menu (v1 `BatchChips.tsx`
/// `TasksChip` / `BatchModeChip` PickerMenus).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskBatchChip {
    Tasks,
    Mode,
}

/// Batch run mode (v1 `BatchModeChip`): one agent per
/// task, or one agent for all tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskBatchMode {
    Separate,
    Combined,
}

impl TaskBatchMode {
    fn combined(self) -> bool {
        self == Self::Combined
    }
}

/// Detail in-place edit field (v1 `Content.tsx`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskEditField {
    Title,
    Description,
}

/// Priority labels (v1 `PRIORITY_LABEL`, menu order 0..=4).
const PRIORITY_LABELS: [&str; 5] = ["No priority", "Urgent", "High", "Medium", "Low"];

/// Tasks sidebar filter (v1 `TaskFilter` head rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TaskFilter {
    #[default]
    All,
    Inbox,
    Running,
    NeedsReview,
    Done,
    Global,
}

impl TaskFilter {
    const fn label(self) -> &'static str {
        match self {
            Self::All => "All tasks",
            Self::Inbox => "Inbox",
            Self::Running => "Running",
            Self::NeedsReview => "Needs review",
            Self::Done => "Recently done",
            Self::Global => "Global",
        }
    }

    fn matches(self, task: &Task) -> bool {
        match self {
            Self::All => true,
            Self::Inbox => task.status == TaskStatus::Inbox,
            Self::Running => task.status == TaskStatus::Running,
            Self::NeedsReview => task.status == TaskStatus::NeedsReview,
            Self::Done => task.status == TaskStatus::Done,
            Self::Global => task.project == "Global",
        }
    }
}

/// Tasks content layout (v1 `prefs.view`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TaskView {
    #[default]
    List,
    Board,
}

/// Tasks order inside a group/column (v1
/// `prefs.ordering`, DisplayMenu "Order by").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TaskOrdering {
    #[default]
    Manual,
    Priority,
    Updated,
}

impl TaskOrdering {
    /// v1 DisplayMenu label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Manual => "Manual",
            Self::Priority => "Priority",
            Self::Updated => "Last updated",
        }
    }

    /// Stored pref word (v1 `TaskOrdering`).
    const fn wire(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Priority => "priority",
            Self::Updated => "updated",
        }
    }

    /// v1 `readTaskPrefs` oneOf rule: junk keeps Manual.
    fn from_wire(word: &str) -> Self {
        match word {
            "priority" => Self::Priority,
            "updated" => Self::Updated,
            _ => Self::Manual,
        }
    }

    /// Display row cycle (menu order).
    const fn next(self) -> Self {
        match self {
            Self::Manual => Self::Priority,
            Self::Priority => Self::Updated,
            Self::Updated => Self::Manual,
        }
    }
}

/// One machine card: a `network.status` member live, or a
/// seeded scene row (second, offline machine so the card
/// states paint; seeded ids never reach the daemon because
/// snap runs start no client).
#[derive(Debug, Clone, PartialEq)]
pub struct Machine {
    pub id: String,
    pub name: String,
    pub detail: String,
    /// Card status word (Online/Offline/Paused/Link down).
    pub status: String,
    pub online: bool,
    pub local: bool,
    pub paused: bool,
    /// Reported version, for the Updates rows.
    pub version: Option<String>,
    /// Daemon update report (v1 `MachineCard.update`).
    pub update: Option<crate::update_run::DaemonUpdate>,
    /// `update.progress.v1` reported by this member.
    pub update_progress: bool,
    /// Reachable share of the last week (v1
    /// `MachineCard.online_ratio_7d`).
    pub online_ratio_7d: Option<f64>,
}

/// Modal dialog kinds (v1 `dialogs/Dialogs.tsx` subset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dialog {
    /// Confirm a destructive/settling action; `intent` is the
    /// daemon-shaped call recorded on confirm.
    Confirm {
        title: String,
        desc: String,
        action: String,
        intent: String,
        /// Task index to drop locally on confirm, if any.
        drop_task: Option<usize>,
        /// Thread to archive on confirm: flat index + daemon
        /// id (empty id = seeded row, removed locally).
        archive_thread: Option<(usize, String)>,
    },
    /// Remove a network member (v1 `RemoveDialog`):
    /// stolen checkbox + also-remove checkboxes over the
    /// other members; confirm sends `network.remove` and
    /// the dialog stays busy/error until it settles.
    RemoveMachine {
        /// Member to remove.
        machine_id: String,
        /// Its display name (title/desc).
        name: String,
        /// "This machine might be lost or stolen".
        stolen: bool,
        /// Ticked other-member ids, in tick order; the
        /// wire list is re-ordered to member order (v1
        /// filters `others` by the tick map).
        also_remove: Vec<String>,
    },
    /// Add a machine by code (`environments/Dialogs.tsx`).
    AddMachine,
    /// Add a machine over SSH (v1 `SshForm`): name +
    /// machine + advanced data directory; submit runs
    /// the connect step, install/pair legs stay owed.
    AddSshMachine {
        /// Advanced (data directory) section open.
        advanced: bool,
    },
    /// Snooze a thread (`dialogs/Snooze.tsx`): flat
    /// index + daemon id (empty = seeded row), so the
    /// menu's Custom\u{2026} targets its row, not the
    /// selection.
    Snooze {
        /// Flat thread index at open.
        idx: usize,
        /// Daemon thread id; empty for seeded rows.
        id: String,
    },
    /// Name a new space (v1 new-space entry; commit sends
    /// `spaces.create {name}` live, appends locally seeded).
    NewSpace,
    /// Edit a space (v1 `SpaceEditor` rename/recolor subset;
    /// commit sends `spaces.update`, delete opens
    /// [`Dialog::DeleteSpace`]). `color` is the picked
    /// swatch slug, seeded from the space.
    EditSpace {
        /// Space being edited.
        space_id: String,
        /// Picked swatch slug (v1 `SpaceColor`).
        color: String,
    },
    /// Confirm deleting a space (v1 `DeleteSpace`); confirm
    /// sends `spaces.delete` and folds `moved_to`.
    DeleteSpace {
        /// Space being deleted.
        space_id: String,
    },
    /// Move a project to another space (v1 project-menu
    /// `MoveToSpace` subset as a dialog; picking a row
    /// sends `spaces.place`).
    MoveProject {
        /// Project being moved (daemon id).
        project_id: String,
    },
    /// Add a workspace secret through the masked prompt
    /// (v1 `dialogs/AddSecret.tsx`, palette `secret-add`):
    /// exactly one of thread/project names the workspace
    /// (`SecretsWorkspace`); `project_name` paints the
    /// "For {name}." subtitle, empty when unknown.
    AddSecret {
        /// Thread whose workspace takes the secret.
        thread_id: Option<String>,
        /// Project whose workspace takes the secret.
        project_id: Option<String>,
        /// Owning project name for the subtitle.
        project_name: String,
    },
}

/// What `secrets.target` answered (v1
/// `SecretsTargetResult`): checked without a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretTarget {
    /// Env file the daemon resolved, workspace-relative.
    pub file: String,
    /// The key is already in the file; saving replaces it.
    pub replaces: bool,
    /// Git ignores the file (true outside a repository).
    pub ignored: bool,
    /// Git tracks the file, so it can never take a secret.
    pub tracked: bool,
    /// The file already exists.
    pub exists: bool,
}

/// A secret value in flight: never Debug-printed, logged,
/// or stored past the `secrets.add` call (v1 keeps it in a
/// ref, cleared on save/cancel/unmount).
#[derive(Clone, PartialEq, Eq)]
pub struct SecretValue(pub String);

impl std::fmt::Debug for SecretValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SecretValue(<redacted>)")
    }
}

/// The add-secret sheet's form (v1 `AddSecretSheet`
/// state). The value lives here only while the dialog is
/// open; closing clears the whole form.
#[derive(Clone)]
pub struct SecretForm {
    /// Variable name (uppercased as typed, v1 onChange).
    pub name: TextEdit,
    /// Env file, `.env` until edited.
    pub file: TextEdit,
    /// The masked value.
    pub value: TextEdit,
    /// Show/Hide toggle (v1 `revealed`).
    pub revealed: bool,
    /// A `secrets.add` is in flight (close/save disabled).
    pub busy: bool,
    /// Settled `secrets.target` for `check_key`, or its
    /// refusal line; `None` = unchecked (save blocked).
    pub check: Option<Result<SecretTarget, String>>,
    /// (name, trimmed file) `check` belongs to.
    pub check_key: Option<(String, String)>,
    /// Last seen (name, file) for the 200 ms debounce.
    seen: (String, String),
    /// When `seen` last changed (tick clock).
    seen_at: f64,
}

impl std::fmt::Debug for SecretForm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecretForm")
            .field("name", &self.name.text)
            .field("file", &self.file.text)
            .field("value", &SecretValue(String::new()))
            .field("revealed", &self.revealed)
            .field("busy", &self.busy)
            .finish_non_exhaustive()
    }
}

impl Default for SecretForm {
    fn default() -> Self {
        Self {
            name: TextEdit::default(),
            file: TextEdit::new(".env"),
            value: TextEdit::default(),
            revealed: false,
            busy: false,
            check: None,
            check_key: None,
            seen: (String::new(), ".env".to_owned()),
            seen_at: 0.0,
        }
    }
}

/// v1 `NAME_RULE`: `/^[A-Z_][A-Z0-9_]*$/`.
#[must_use]
pub fn secret_name_valid(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_uppercase() || c == '_')
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

impl SecretForm {
    /// v1 `blocked`: no settled check, a refused check, a
    /// tracked file, or a file git does not ignore yet.
    #[must_use]
    pub fn blocked(&self) -> bool {
        match &self.check {
            None | Some(Err(_)) => true,
            Some(Ok(target)) => target.tracked || !target.ignored,
        }
    }

    /// The guidance line under the fields (v1 `message`)
    /// and whether it paints red (v1 `failing`).
    #[must_use]
    pub fn message(&self) -> Option<(String, bool)> {
        if !secret_name_valid(&self.name.text) {
            return None;
        }
        let file = self.file.text.trim();
        match &self.check {
            None => None,
            Some(Err(reason)) => Some((reason.clone(), true)),
            Some(Ok(target)) if target.tracked => Some((
                format!("Git tracks {file}, so it can't hold a key. Choose another file."),
                true,
            )),
            Some(Ok(target)) if !target.ignored => Some((
                format!("Git doesn't ignore {file} yet. Add it to .gitignore, then save."),
                true,
            )),
            Some(Ok(target)) if target.replaces => Some((
                format!(
                    "{} already has {}. Saving replaces it.",
                    target.file, self.name.text
                ),
                false,
            )),
            Some(Ok(target)) => Some((
                format!("Saves to {}, which Git ignores.", target.file),
                false,
            )),
        }
    }

    /// Save enablement (v1: busy/valid/hasValue/blocked).
    #[must_use]
    pub fn can_save(&self) -> bool {
        !self.busy
            && secret_name_valid(&self.name.text)
            && !self.value.text.is_empty()
            && !self.blocked()
    }

    /// Primary button label (v1 busy/replaces/save copy).
    #[must_use]
    pub fn save_label(&self) -> &'static str {
        if self.busy {
            "Saving…"
        } else if matches!(&self.check, Some(Ok(target)) if target.replaces) {
            "Replace"
        } else {
            "Save securely"
        }
    }
}

/// One space (`spaces.list`/`spaces.create` subset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Space {
    /// Daemon space id (`local-space-N` for seeded creates).
    pub id: String,
    /// Display name.
    pub name: String,
    /// Swatch slug (v1 `SpaceColor`); unknown slugs paint
    /// blue, as v1 `SpaceLogo` does.
    pub color: String,
    /// The default space: renamable, never deletable
    /// (v1 `canDeleteSpace`). Older daemons omit it.
    pub is_default: bool,
}

/// Swatch slugs in v1 order (`SPACE_COLORS`): the order a
/// new space picks its default colour in.
pub const SPACE_COLORS: [&str; 8] = [
    "blue", "green", "purple", "pink", "teal", "amber", "red", "graphite",
];

/// Tile fill + ink per swatch (v1 `SWATCHES`, both themes).
#[must_use]
pub fn space_swatch(color: &str) -> (u32, u32) {
    match color {
        "green" => (0x0017_8A49, 0x00FF_FFFF),
        "purple" => (0x0073_46DB, 0x00FF_FFFF),
        "pink" => (0x00C9_3A75, 0x00FF_FFFF),
        "teal" => (0x000F_8A83, 0x00FF_FFFF),
        "amber" => (0x00E0_9A1A, 0x001F_1405),
        "red" => (0x00D2_3F33, 0x00FF_FFFF),
        "graphite" => (0x005B_6270, 0x00FF_FFFF),
        // Blue, and any colour this client does not know.
        _ => (0x002F_6FEB, 0x00FF_FFFF),
    }
}

/// The first swatch no space uses, else the next in
/// rotation (v1 `nextSpaceColor`).
#[must_use]
pub fn next_space_color(spaces: &[Space]) -> &'static str {
    SPACE_COLORS
        .iter()
        .find(|color| spaces.iter().all(|space| space.color != **color))
        .copied()
        .unwrap_or(SPACE_COLORS[spaces.len() % SPACE_COLORS.len()])
}

/// Tile text for a name (v1 `spaceInitials`): `Side
/// Projects` -> `SP`, `Work` -> `W`; words not starting
/// with a letter or number are skipped, empty when none
/// is left (the tile draws `?` then, v1 draws a star).
#[must_use]
pub fn space_initials(name: &str) -> String {
    name.trim()
        .split(|c: char| c.is_whitespace() || matches!(c, '-' | '_' | '.'))
        .filter_map(|word| word.chars().next())
        .filter(|c| c.is_alphanumeric())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

/// Where a deleted space's projects go (v1 `deleteTarget`):
/// the default space, when it is not the one deleted.
#[must_use]
pub fn space_delete_target<'a>(spaces: &'a [Space], id: &str) -> Option<&'a Space> {
    if spaces.len() < 2 || !spaces.iter().any(|space| space.id == id) {
        return None;
    }
    spaces
        .iter()
        .find(|space| space.is_default && space.id != id)
}

/// v1 `moveSpace` order: `id` swapped one place toward
/// `delta` (-1 up, 1 down); `None` at either end or for
/// an unknown id (v1 returns without a call).
#[must_use]
pub fn reordered_space_ids(spaces: &[Space], id: &str, delta: i32) -> Option<Vec<String>> {
    let from = spaces.iter().position(|sp| sp.id == id)?;
    let to = from.checked_add_signed(delta as isize)?;
    if to >= spaces.len() {
        return None;
    }
    let mut ids: Vec<String> = spaces.iter().map(|sp| sp.id.clone()).collect();
    ids.swap(from, to);
    Some(ids)
}

/// The chat one space last showed (v1 `spaceViews`,
/// `spaces/current.ts`): a thread by daemon id, or a
/// draft scoped to a project (`None` = free chat). A
/// space remembers its chat, never a page: switching
/// keeps the page and swaps the chat behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpaceView {
    /// Open thread (daemon id; seeded rows have none, so
    /// a seeded chat remembers as a free draft).
    Thread(String),
    /// New-chat draft, scoped to this project when set.
    Draft(Option<String>),
}

/// A palette-command daemon call queued for the client
/// (poll drains; offline settles named, never faked).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaletteCall {
    /// `threads.update {thread_id, settle: true}`.
    Settle {
        /// Thread to settle into Older/Settled.
        thread_id: String,
    },
    /// `threads.update {thread_id, snoozed_until}` (or
    /// `snooze_indefinitely: true` when `until` is None).
    Snooze {
        /// Thread to snooze.
        thread_id: String,
        /// RFC3339 deadline; None = indefinitely.
        until: Option<String>,
        /// Client clock reading the deadline was
        /// computed on (v1 `snooze_client_now`): the
        /// daemon shifts by the clock difference so
        /// a preset keeps its length under skew.
        /// None for indefinitely (and never on
        /// Wake/Undo, whose stored deadline returns
        /// exact).
        client_now: Option<String>,
    },
    /// `threads.update {thread_id, snoozed_until: null,
    /// snooze_indefinitely: false}` (v1 WAKE_PATCH).
    Wake {
        /// Thread to wake.
        thread_id: String,
    },
    /// `threads.archive {thread_id}` (v1 archiveThread;
    /// `seen_last_seq` omitted: the row model carries no
    /// per-thread seq, and the daemon treats it optional).
    Archive {
        /// Thread to archive.
        thread_id: String,
    },
    /// `threads.update {thread_id, title}` (v1 updateThread
    /// rename; there is no `threads.rename` RPC).
    Rename {
        /// Thread to rename.
        thread_id: String,
        /// New title, already painted optimistically.
        title: String,
        /// Title before the edit, restored on refusal.
        previous: String,
    },
    /// `threads.update {thread_id, tags}` (v1
    /// updateThread tags, #307).
    Tags {
        /// Thread being tagged.
        thread_id: String,
        /// New normalized tags, already painted.
        tags: Vec<String>,
        /// Tags before the edit, restored on refusal.
        previous: Vec<String>,
    },
    /// `threads.update {thread_id, pinned}` (v1
    /// togglePin); painted optimistically, refusal
    /// restores `previous`.
    Pin {
        /// Thread being pinned/unpinned.
        thread_id: String,
        /// New pinned state, already painted.
        pinned: bool,
        /// Pinned state before the toggle.
        previous: bool,
    },
    /// `threads.update {thread_id, move_out_of_older:
    /// true}` (v1 setThreadSettled reopen).
    Reopen {
        /// Thread leaving Settled.
        thread_id: String,
    },
    /// `projects.update {project_id, name}` (v1
    /// renameProject); optimistic, refusal restores
    /// `previous`.
    RenameProject {
        /// Project being renamed.
        project_id: String,
        /// New name, already painted.
        name: String,
        /// Name before the edit.
        previous: String,
    },
    /// `projects.remove {project_id}` (v1
    /// removeProject); the card drops on its settle,
    /// a refusal keeps it and names itself.
    RemoveProject {
        /// Project being removed.
        project_id: String,
        /// Its name, for the removed/refused notice.
        name: String,
    },
    /// `spaces.create {name}`.
    CreateSpace {
        /// Trimmed space name.
        name: String,
        /// Project to move into the new space once it
        /// exists (v1 editor `moveProject`, from
        /// MoveToSpace "New space…"); the move itself
        /// rides a follow-up `PlaceProject`.
        move_project: Option<String>,
    },
    /// `spaces.list {}` (rail refresh on dialog open).
    ListSpaces,
    /// `spaces.update {space_id, name, color}` (v1
    /// `updateSpace`; only changed fields are sent by the
    /// editor, both ride here for the fold's notice).
    UpdateSpace {
        /// Space being edited.
        space_id: String,
        /// New name (trimmed, non-empty).
        name: String,
        /// Picked swatch slug.
        color: String,
    },
    /// `spaces.delete {space_id}` (v1 `deleteSpace`); the
    /// settle folds `moved_to` over the projects.
    DeleteSpace {
        /// Space being deleted.
        space_id: String,
        /// Its name, for the deleted notice.
        name: String,
    },
    /// `spaces.reorder {space_ids}` (v1 `moveSpace`):
    /// the whole rail order after one Move up/down swap,
    /// painted optimistically; a refusal restores
    /// `previous`.
    ReorderSpaces {
        /// New order, daemon ids.
        space_ids: Vec<String>,
        /// Order before the swap, restored on refusal.
        previous: Vec<String>,
    },
    /// Move a project to a space (v1 `moveProjectToSpace`):
    /// `spaces.place {project, space_id}` when the self
    /// machine is known, else v1's own fallback
    /// `projects.update {project_id, space_id}`. Painted
    /// optimistically; a refusal rolls `previous` back.
    PlaceProject {
        /// Project being moved (daemon id).
        project_id: String,
        /// Its name, for the moved/refused notice.
        project_name: String,
        /// Group project (`kind: "group"` in the descriptor).
        group: bool,
        /// Self machine id when known (`spaces.place`
        /// descriptor); `None` takes the fallback call.
        machine_id: Option<String>,
        /// Target space id.
        space_id: String,
        /// Target space name, for the moved notice.
        space_name: String,
        /// Space before the move, restored on refusal.
        previous: Option<String>,
        /// Offer Undo on the moved notice (v1
        /// `moveProjectToSpace` `undo` option; the Undo
        /// move itself and the create-then-move pass
        /// false, so no Undo chains).
        offer_undo: bool,
    },
    /// `secrets.target` (v1 add-secret target check, no
    /// value): exactly one workspace id rides.
    SecretTarget {
        /// Thread workspace, when opened on a thread.
        thread_id: Option<String>,
        /// Project workspace, when opened on a project.
        project_id: Option<String>,
        /// Variable name being checked.
        env_key: String,
        /// Env file (trimmed).
        file: String,
    },
    /// `secrets.target` for the composer paste
    /// catcher (v1 `SecretNameForm` checks): same
    /// wire as `SecretTarget`, settled by the
    /// catcher's form in `crate` (main), never the
    /// add-secret sheet.
    SecretCatchTarget {
        /// Thread workspace, when opened on a thread.
        thread_id: Option<String>,
        /// Project workspace, when opened on a project.
        project_id: Option<String>,
        /// Variable name being checked.
        env_key: String,
        /// Env file (`.env.local` / `.env`).
        file: String,
    },
    /// `secrets.store` (v1 paste-catcher save): like
    /// `secrets.add` plus the `.gitignore` offer;
    /// the value is written by the daemon and never
    /// returned.
    SecretStore {
        /// Thread workspace, when opened on a thread.
        thread_id: Option<String>,
        /// Project workspace, when opened on a project.
        project_id: Option<String>,
        /// Variable name.
        env_key: String,
        /// The secret (redacted in Debug).
        value: SecretValue,
        /// Env file (`.env.local` / `.env`).
        file: String,
        /// Add the file to `.gitignore` first (v1
        /// `addIgnore`: settled check not ignored and
        /// not tracked).
        add_to_gitignore: bool,
    },
    /// `secrets.add` (v1 masked-prompt save; the value is
    /// written by the daemon and never returned).
    SecretAdd {
        /// Thread workspace, when opened on a thread.
        thread_id: Option<String>,
        /// Project workspace, when opened on a project.
        project_id: Option<String>,
        /// Variable name.
        env_key: String,
        /// The secret (redacted in Debug).
        value: SecretValue,
        /// Env file (trimmed).
        file: String,
    },
}

/// What a settled palette call answered: the spaces it
/// carried (create/update: the space, list/place: all,
/// thread calls: none) plus a delete's `moved_to`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PaletteOutcome {
    /// Answered spaces, daemon order.
    pub spaces: Vec<Space>,
    /// `spaces.delete` result: where its projects went.
    pub moved_to: Option<String>,
    /// `secrets.target` answer.
    pub secret_target: Option<SecretTarget>,
    /// `secrets.add` answer: (env_key, file, replaced).
    pub secret_saved: Option<(String, String, bool)>,
    /// `secrets.store` answer: (env_key, file,
    /// replaced, gitignore_updated).
    pub secret_stored: Option<(String, String, bool, bool)>,
}

impl From<Vec<Space>> for PaletteOutcome {
    fn from(spaces: Vec<Space>) -> Self {
        Self {
            spaces,
            moved_to: None,
            secret_target: None,
            secret_saved: None,
            secret_stored: None,
        }
    }
}

/// One back-stack surface (thread + page flags).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavEntry {
    /// Flat selected thread index.
    pub selected: usize,
    /// Rest page (Home/Tasks).
    pub page: Page,
    /// New-chat surface was showing.
    pub new_chat: bool,
    /// Settings was open.
    pub settings_open: bool,
    /// Schedules was open.
    pub schedules_open: bool,
}

/// A pane Close pane removed, for Reopen tab
/// (v1 `reopenTab`): the split's inactive thread
/// (with its orientation) or a dock tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClosedPane {
    /// Split pane holding this flat thread index.
    Split {
        /// Flat thread index the pane held.
        thread: usize,
        /// The split was stacked (split-down).
        down: bool,
    },
    /// A closed dock tab.
    Dock(crate::dock::Tab),
    /// The terminal pane was closed.
    Terminal,
}

/// R4 rest state, owned by `State`.
#[derive(Debug)]
pub struct Rest {
    pub page: Page,
    pub palette_open: bool,
    pub palette_query: TextEdit,
    pub palette_tab: PaletteTab,
    /// Highlighted palette row (v1 ↑↓/Enter target).
    pub palette_highlight: usize,
    /// Archived rows from `threads.search` (live only;
    /// seeded scenes never fetch and paint the local fold).
    archived: Load<Vec<ArchivedRow>>,
    /// Trimmed query `archived` belongs to / is loading.
    archived_key: Option<String>,
    pub machine_menu_open: bool,
    /// Settings select popover type-ahead (v1 kit
    /// Select `typed`): owner tag, prefix typed so
    /// far, and when the last key landed (epoch ms);
    /// keys within 500 ms extend the prefix.
    select_typed: (String, String, i64),
    pub find_open: bool,
    pub find_query: TextEdit,
    pub find_from: TextEdit,
    pub find_to: TextEdit,
    pub find_index: usize,
    /// Whole-history hits from `threads.find` (live only).
    find: Load<FindPage>,
    /// Criteria `find` belongs to / is loading:
    /// (thread, query, committed from, committed to).
    find_key: Option<(String, String, String, String)>,
    /// Thread the open find bar searches.
    find_thread: String,
    /// Committed inclusive days; invalid field text never
    /// commits (v1 `DateField`), it just paints invalid.
    find_from_day: String,
    find_to_day: String,
    /// Result rows drawn (v1 render cap, +50 per Show more).
    find_render_cap: usize,
    /// A further find page is loading (v1 `paging`).
    find_paging: bool,
    /// Query the settled page searched (v1 session
    /// `searched`): the transcript wash paints this, never
    /// the still-being-typed field. Empty until a page
    /// settles (or a date-only search settles).
    find_searched: String,
    /// The active match a jump reveals (v1 `FindTarget`),
    /// published on settle/select/step; generation bumps
    /// every publish so re-jumping scrolls again.
    find_target: Option<FindTarget>,
    find_generation: u64,
    /// The paging answer should land on its first new hit
    /// (v1 `selectNext` stepping past the loaded page).
    find_select_next: bool,
    /// Rank of the first loaded hit in the whole history
    /// (v1 `hitsOffset`): 0 except in a search-jump window
    /// and pages prepended before it.
    find_hits_offset: u64,
    /// The paging answer is the page before a jump window
    /// and should land on its last new hit (v1
    /// `selectPrev`); `find_replace` wraps forward from a
    /// jump window's end back to the first match overall.
    find_select_prev: bool,
    find_replace: bool,
    /// A cross-thread search jump still resolving its
    /// matched message through `threads.find` probes
    /// (v1 `pendingJumps`); newer navigation or criteria
    /// edits cancel it.
    find_jump: Option<FindJump>,
    /// A settled jump/step target still owes the transcript
    /// a scroll reveal (its turn may not be loaded yet when
    /// the probe lands; the poll retries).
    find_reveal: bool,
    /// Reader position last reported by the transcript
    /// scroll while the bar is closed: (thread, offset,
    /// at tail). Frozen into `find_restore` on open.
    find_reader: Option<(String, f32, bool)>,
    /// Turn reading seqs intersecting the transcript
    /// viewport right now, for `find_visible_thread`
    /// (v1 `setFindReadingPosition` readIndex): the
    /// smallest is where the reader is, so a first
    /// find jump goes forward from there. Live-only
    /// intersection reports feed it; seeded scenes
    /// never report and keep the tail default.
    find_visible_thread: String,
    find_visible: std::collections::BTreeSet<i64>,
    /// Where the reader was when the bar opened (v1
    /// `useFindJump` saved anchor, as offset + tail —
    /// the transcript is not a virtual list, so no row
    /// anchor readback): closing returns there unless
    /// the reader scrolled meanwhile (`find_moved`).
    find_restore: Option<(f32, bool)>,
    /// The reader wheel-scrolled while the bar is open
    /// (v1 `noteScroll`): closing then stays put.
    find_moved: bool,
    /// Transcript viewport height last reported by its
    /// scroll (0 until first report): a find jump places
    /// the match a third down it (v1 `useFindJump`).
    transcript_viewport_h: f32,
    /// Whether the live transcript stands scrolled up
    /// off its tail, by thread (v1 `atTail`): drives
    /// the scroll-to-bottom button. A report for
    /// another thread never shows it here.
    transcript_scrolled_up: Option<(String, TailGap)>,
    /// Search fetches the main poll drains into daemon
    /// commands (the dock's pending pattern).
    pending: Vec<SearchFetch>,
    // Debounce bookkeeping for tick() (frame-clock seconds).
    seen_palette_query: String,
    palette_query_at: f64,
    seen_palette_tab: PaletteTab,
    seen_find: (String, String, String),
    find_at: f64,
    /// Onboarding scene 0 hero, 1 agents, 2 projects,
    /// 3 style, 4 connect (v1 `flow.ts` SCENE_ORDER).
    pub onboard: Option<usize>,
    pub onboard_agent: usize,
    pub onboard_projects: Vec<bool>,
    pub onboard_permission: usize,
    /// Scenes left at least once (stepper checkmarks).
    pub onboard_visited: [bool; 5],
    /// Orbital Capture detail card target; None shows the
    /// default agent's card until Escape dismisses it.
    pub onboard_card: Option<usize>,
    pub onboard_card_dismissed: bool,
    /// Reduced-motion still (seeded reference paint).
    pub onboard_still: bool,
    /// Gargantua B-roll clock seconds / phase / tick.
    pub onboard_elapsed: f32,
    pub onboard_phase: f32,
    pub onboard_tick: usize,
    /// Projects import mode + style-scene local picks.
    pub onboard_import_mode: usize,
    pub onboard_writing: usize,
    /// "Open files in" pick (v1 `koko.files.editor`);
    /// None resolves the detected default at paint.
    pub onboard_editor: Option<String>,
    /// Onboarding backdrop Image… pick awaiting the
    /// file panel (v1 StyleScene `promptForPaths`);
    /// consumed by the shell loop, which imports the
    /// image into the background store.
    pub onboard_backdrop_image_pending: bool,
    /// Agent detection probed this run (v1
    /// `startDetection` once per run).
    pub onboard_detected: bool,
    /// Startup gate settled (opened, completed, or
    /// returning-user mark written); never re-opens.
    pub onboard_gate_done: bool,
    pub machines: Vec<Machine>,
    /// A `network.status` answer has landed (or the scene
    /// seeded its rows): the loading line hides.
    pub machines_loaded: bool,
    /// Live status has replaced the seeded/placeholder rows:
    /// live-only controls (self rename, pause) may paint.
    pub machines_live: bool,
    /// Assigned machine glyph letters by machine id (v1
    /// `record.glyph`): a machine keeps the letter it was
    /// first given, so a rename or a new machine never
    /// reshuffles the row badges. Persisted live to
    /// `machine-glyphs.json` (members are daemon-owned
    /// here, no client record store to save into).
    pub machine_glyphs: HashMap<String, String>,
    /// Where the letters persist; `None` until the live
    /// load arms it (seeded/tests write nothing).
    machine_glyphs_path: Option<std::path::PathBuf>,
    /// Outbox work waiting for away machines (v1
    /// `status.outbox.queued`): sidebar footer only.
    pub outbox_queued: u64,
    /// Network on/off from the last status (seeded: off, so
    /// the turn-on card paints as before).
    pub network_enabled: bool,
    /// Last machines failure, painted over the cached list.
    pub machines_problem: Option<String>,
    /// Tailnet machines that can be added/merged.
    pub found_machines: Vec<FoundRow>,
    /// Why nothing can be found (Tailscale missing/stopped).
    pub tailscale_note: Option<String>,
    /// Tailscale is not installed: the pane paints v1's
    /// couldn't-find-Tailscale card row (seeded scene state).
    pub tailscale_missing: bool,
    /// Raw Tailscale state from the last status (v1
    /// `status.tailscale`): the network-intro guide.
    pub tailscale_state: Option<TailscaleState>,
    /// The last `network.status` read failed (v1
    /// `statusFailed`): previous status may still show.
    pub network_status_failed: bool,
    /// This daemon has no network (method-not-found on
    /// the status read, v1 `unavailable`): the intro
    /// never shows for it.
    pub network_unavailable: bool,
    /// Shown pairing code for this machine + its endpoints.
    pub machine_code: Option<String>,
    pub machine_code_endpoints: Vec<String>,
    /// A machines mutation is in flight (single-flight).
    pub machines_busy: bool,
    /// The in-flight mutation is the dialog's join.
    pub join_busy: bool,
    /// Machines calls queued for the daemon client (poll
    /// drains; offline mutations settle named, v1/v2).
    pub machines_outbox: Vec<MachineAction>,
    /// Statuses `network.changed` delivered (v1 `pushes`):
    /// a `network.status` read queued before one is older
    /// than what it delivered and must not overwrite it.
    pub machines_pushes: u64,
    /// Push count at each queued `Refresh`, FIFO with its
    /// settle (v1 `seen = pushes` per read). The connect
    /// bootstrap read queues daemon-side, no stamp: it
    /// always applies.
    pub machines_refresh_stamps: VecDeque<u64>,
    /// Last `network.doctor` report; stays on the pane
    /// until the next Run check (v1).
    pub doctor_report: Option<DoctorReport>,
    /// A doctor check is in flight (Run check busy, v1).
    pub doctor_busy: bool,
    /// The update run (v1 `UpdateRunStore`): one row per
    /// machine the last Update-all / Retry touched,
    /// reconciled on every status fold and persisted to
    /// `machine-updates.json` (live only).
    pub update_run: Vec<UpdateRunRow>,
    /// Where the run persists; `None` until the live
    /// load arms it (seeded/tests write nothing).
    update_run_path: Option<std::path::PathBuf>,
    /// Refused update-all, shown as the Updates summary
    /// (v1 `error || summary`); cleared on the next run.
    pub update_error: Option<String>,
    /// An update-all is in flight (button busy, v1).
    pub update_busy: bool,
    /// `outbox.list` items (work waiting for a machine).
    pub outbox_items: Vec<OutboxItem>,
    /// Outbox item with a retry/cancel in flight (v1
    /// `busy === outbox:{id}`).
    pub outbox_busy: Option<String>,
    /// Automatic clipboard sharing as the daemon last
    /// reported it (`clipboard.status`); `None` until the
    /// first answer, switch disabled (v1 `on === null`).
    pub clipboard_auto: Option<bool>,
    /// A `network.allow.set` clipboard toggle is in
    /// flight (v1 `busy` disables the switch).
    pub clipboard_auto_busy: bool,
    /// Text Paste from… fetched, waiting for main to
    /// insert it into the composer draft (v1 inserts at
    /// the selection, feedback "Pasted text").
    pub clipboard_paste_pending: Option<String>,
    /// URL queued for the OS opener (v1 `openUrl`, e.g.
    /// Get Tailscale); main drains it each poll.
    pub open_url_pending: Option<String>,
    pub renaming_machine: Option<usize>,
    pub machine_name: TextEdit,
    /// "Name your machines" hint dismissed (v1
    /// `namesHintDismissed`, machine-names-hint.json);
    /// loaded live only, seeded scenes never paint it.
    pub names_hint_dismissed: bool,
    /// Where the dismissal persists; `None` until the
    /// live load arms it (seeded/tests write nothing).
    names_hint_path: Option<std::path::PathBuf>,
    /// Per-machine draft names in the hint, by member id
    /// (v1 `names` record); kept across status folds.
    pub name_hint_inputs: Vec<(String, TextEdit)>,
    /// Member whose hint Rename is in flight (v1 `busy`).
    pub name_hint_busy: Option<String>,
    pub terminal_open: bool,
    /// Live PTY sessions (`crate::terminal`).
    pub term: crate::terminal::Terminals,
    pub term_input: TextEdit,
    /// Focus is inside the terminal screen: root chords
    /// yield to the shell (v1 focused terminal).
    pub term_focused: bool,
    pub term_history_open: bool,
    /// History panel search field; `term.history_query`
    /// is the committed ask (120 ms debounce in `tick`).
    pub term_history_query: TextEdit,
    seen_term_history_query: String,
    term_history_query_at: f64,
    /// Right-click context menu at this window point
    /// (v1 `menuAt`), when open.
    pub term_menu: Option<(f32, f32)>,
    /// Highlighted context-menu row (v1 overlay
    /// `active`): none until pointer or key moves.
    pub term_menu_active: Option<usize>,
    /// Paste from… submenu open beside the context
    /// menu (v1 `MenuSub`, only with clipboard
    /// sources).
    pub term_paste_from_open: bool,
    /// Highlighted Paste from… source row.
    pub term_paste_active: Option<usize>,
    /// New-terminal menu open (v1 tabs-add menu:
    /// New terminal + Agent CLIs).
    pub term_cli_menu: bool,
    /// Highlighted new-terminal row, same rule.
    pub term_cli_active: Option<usize>,
    /// A selection that looks like it holds a secret
    /// (v1 `secretHold`): held, not staged, until
    /// the person says so.
    pub term_secret_hold: Option<TermSecretHold>,
    /// Explain/fix ask waiting on its history leg
    /// (v1 `stageAsk` await).
    pub term_ask_pending: Option<TermAsk>,
    /// Scrollback find bar open (v1 `search !== null`).
    pub term_find_open: bool,
    /// Find bar field (v1 `search` text).
    pub term_find_query: TextEdit,
    seen_term_find_query: String,
    /// Match row a keystroke search owes the pane a
    /// scroll to (v1 `find(v, false, -1)` scrolls on
    /// every keystroke; tick has no Tx, so the poll
    /// drains this like `find_reveal`).
    term_find_reveal: Option<usize>,
    /// Paint-window anchor over a long scrollback (v1
    /// virtual-list `windowStart`): session id + first
    /// mounted row, from the scroll offset. `None` (or a
    /// stale session) mounts head + tail.
    pub term_paint_anchor: Option<(String, usize)>,
    pub tasks: Vec<Task>,
    /// Scene rows (`seed_scene`): mutate locally, never dial.
    pub tasks_seeded: bool,
    /// A `tasks.items.list` has answered (v1 `loaded`).
    pub task_loaded: bool,
    /// A list call is out (Try again paints busy, v1).
    pub task_loading: bool,
    /// Last list failure line; with `task_loaded` false the
    /// page is v1's LoadFailure, else a problem line over
    /// the rows that stay painted.
    pub task_error: Option<TaskFailure>,
    /// Last mutation failure line (v1 toast, inline here:
    /// no toast surface in this app yet).
    pub task_problem: Option<String>,
    /// Soft-deleted task ids offering Undo (v1 toast
    /// action; a batch delete offers one Undo for all).
    pub task_deleted: Vec<String>,
    /// Selected task identities (v1 `selected` set; daemon
    /// id, seeded key): x / checkbox / Cmd+A / Shift range.
    pub task_selected: Vec<String>,
    /// Range-pick anchor identity (v1 `anchor`).
    pub task_anchor: Option<String>,
    /// Open status/priority menu (v1 `menu`).
    pub task_menu: Option<TaskMenu>,
    /// Quick-add create in flight (v1 `busy`).
    pub task_creating: bool,
    /// Live calls queued for the daemon client.
    pub task_outbox: Vec<TaskCall>,
    pub task_filter: TaskFilter,
    pub task_query: TextEdit,
    pub task_view: TaskView,
    pub task_open: Option<usize>,
    /// Keyboard-focused task index (v1 `focused`): j/k/↑↓
    /// move it, Enter opens it, S/P act on it. `None`
    /// until a key or row press focuses one, so seeded
    /// scenes paint unchanged.
    pub task_focused: Option<usize>,
    /// A tasks text field (search/quick-add/run draft)
    /// holds focus (v1 `isTaskTyping`): plain task keys
    /// yield to typing.
    pub task_typing: bool,
    pub task_quick_open: bool,
    pub task_quick: TextEdit,
    /// Quick-add scope pick (v1 QuickAdd `project` state):
    /// `None` = Global, else the project id the create
    /// lands in. Seeded at open by `open_quick_add`
    /// (v1 `quickAdd` home rule), then the chip's menu
    /// owns it until submit/cancel.
    pub task_quick_project: Option<String>,
    /// Scope chip menu open (v1 `task-quick-project` Menu).
    pub task_quick_scope_open: bool,
    pub task_display_open: bool,
    pub task_show_done: bool,
    /// v1 `prefs.showCanceled` (default false).
    pub task_show_canceled: bool,
    /// v1 `prefs.ordering` (default manual).
    pub task_ordering: TaskOrdering,
    /// v1 `prefs.showHints` (default true): the hints bar
    /// paints only while set. Device-local, persisted in
    /// `task-prefs.json` once live (seeded scenes keep the
    /// default and never read/write it).
    pub task_show_hints: bool,
    /// Stored hints pref folded (or set by hand) already;
    /// arms persistence, dock `md_prefs_loaded` pattern.
    task_hints_loaded: bool,
    /// v1 `allMachines` (DisplayMenu "Tasks of all
    /// machines", default off): the list read asks
    /// `machine: "all"` and merges every online member's
    /// tasks. Device-local, persisted beside the hints
    /// pref; only offered with more than one machine.
    pub task_all_machines: bool,
    /// Footer of the last merged read naming the machines
    /// left out (v1 `tasks-federation-footer`); `None`
    /// when the read was local or left nothing out.
    pub task_federation_footer: Option<String>,
    /// Run composer open on this task id (v1 `composer:
    /// [id]` from the detail); `None` = closed. The draft
    /// survives close/reopen for the same task (v1 draft
    /// key), a different task starts fresh.
    pub task_run_open: Option<String>,
    /// Batch run composer open on these task ids (v1
    /// `composer: ids`, length > 1 at open; removals may
    /// leave one and it stays a batch, never a follow-up).
    /// Empty = closed. Shares the draft/busy below.
    pub task_run_batch: Vec<String>,
    /// Open batch chip menu, if any (v1 PickerMenu open
    /// state per chip; one at a time here).
    pub task_batch_chip: Option<TaskBatchChip>,
    /// Tray project pick (v1 `projectId`): the single
    /// task's project, else the first project; empty = no
    /// project anywhere. Seeded at composer open, cycled
    /// by the project chip when a picked task is global.
    pub task_send_project: String,
    /// Tray choices for `task_send_project` (v1 `choices`):
    /// loaded from the per-project send prefs at open,
    /// mutated by the tray chips, saved on send settle.
    pub task_send_choices: TaskSendPrefs,
    /// List-row drag in flight (v1 `tasks/drag.tsx`).
    pub task_drag: Option<TaskDrag>,
    /// Identity whose release press a finished drag eats
    /// (v1 `suppressTaskClick`): the drop must not also
    /// open/pick the row it started on.
    pub task_drag_suppress: Option<String>,
    /// Batch mode (v1 `batchMode`, default `separate`):
    /// true = `combined`, one run for all tasks.
    pub task_run_combined: bool,
    /// Run composer prompt draft.
    pub task_run_draft: TextEdit,
    /// A send/followup is out (composer busy; draft kept
    /// until the settle, v1 composer send discipline).
    pub task_run_busy: bool,
    /// In-place detail edit buffers (v1 `TitleField` +
    /// `DescriptionEditor`): seeded from the open task by
    /// `sync_task_edit`, committed on blur/Enter/Escape
    /// (title Escape reverts). `task_edit_for` is the task
    /// identity they belong to; `task_edit_saved` is the
    /// last seeded/committed (title, description), so a
    /// buffer differing from it is dirty and an external
    /// change reseeds only a clean buffer (v1 autosave).
    pub task_title_edit: TextEdit,
    pub task_desc_edit: TextEdit,
    pub task_edit_for: Option<String>,
    pub task_edit_saved: (String, String),
    /// Which edit field holds focus, if either.
    pub task_edit_focus: Option<TaskEditField>,
    /// A content commit waited on an in-flight title/body
    /// call for the same task (v1 serialized queue): tick
    /// retries that field once the call settles, never
    /// per frame after a failure.
    pub task_edit_deferred: Option<TaskEditField>,
    /// Task id with a title/body update queued or in
    /// flight; cleared by its settle/failure.
    pub task_content_inflight: Option<String>,
    pub dialog: Option<Dialog>,
    pub dialog_input: TextEdit,
    /// Add-secret sheet form; reset on open and close so
    /// the value never outlives the dialog (v1).
    pub secret: SecretForm,
    /// Add-machine address field (v1 join needs code+address).
    pub dialog_address: TextEdit,
    /// Add-machine failure, painted inside the dialog.
    pub dialog_error: Option<String>,
    /// SSH-add data-directory field (advanced).
    pub dialog_data_dir: TextEdit,
    /// `~/.ssh/config` host aliases for suggestions.
    pub ssh_hosts: Vec<String>,
    /// An SSH connect probe is running.
    pub ssh_busy: bool,
    /// The connect step passed for the typed target.
    pub ssh_connected: bool,
    /// Probe settle slot the tick folds.
    pub ssh_result: std::sync::Arc<std::sync::Mutex<Option<Result<(), String>>>>,
    /// Flat thread index being renamed inline (v1 F2 row).
    pub rename_thread: Option<usize>,
    /// Daemon id of the rename target, captured at entry so
    /// a list refresh under the edit cannot retarget the
    /// commit onto another row. `None` = seeded row (the
    /// index is the identity, as archive's empty id).
    pub rename_id: Option<String>,
    pub rename_input: TextEdit,
    /// Flat thread index being tag-edited inline (v1
    /// `Tags…` row edit, #307); same identity capture
    /// as rename.
    pub tag_thread: Option<usize>,
    pub tag_id: Option<String>,
    pub tag_input: TextEdit,
    /// Open sidebar context menu (v1 thread/project
    /// `ContextMenu` at the pointer), when raised.
    pub sidebar_menu: Option<SidebarMenu>,
    /// Project index being renamed inline in its card
    /// header (v1 renameProject row edit).
    pub rename_project: Option<usize>,
    /// Daemon id of the project rename target, captured
    /// at entry like the thread rename's.
    pub rename_project_id: Option<String>,
    pub rename_project_input: TextEdit,
    /// Daemon-shaped intents recorded, in order. No daemon
    /// write is claimed for any of these.
    pub intents: Vec<String>,
    /// Back stack of opened threads/pages (Go back pops).
    pub nav_back: Vec<NavEntry>,
    /// Forward stack (Go forward pops; a fresh
    /// navigation clears it, v1 history).
    pub nav_forward: Vec<NavEntry>,
    /// Last closed pane/tab (Reopen tab restores).
    pub closed_pane: Option<ClosedPane>,
    /// Split panes as flat thread indices; empty = single
    /// pane, two = split right (active pane is the main
    /// content/composer, inactive paints its cached turns).
    pub panes: Vec<usize>,
    /// Which pane the main content shows (0 left, 1 right).
    pub active_pane: usize,
    /// Split orientation: false right, true down
    /// (v1 split-down).
    pub split_down: bool,
    /// Inactive pane's transcript, swapped on focus.
    pub split_cache: Vec<crate::transcript::Turn>,
    /// Spaces for the rail (daemon list/create, local seeded).
    pub spaces: Vec<Space>,
    /// Active space id (v1 `currentSpaceId`): the first
    /// space once the list lands, `None` only while no
    /// spaces are known (feature off / not loaded yet).
    pub active_space: Option<String>,
    /// Each space's remembered chat (v1 `spaceViews`),
    /// in first-remembered order; persisted beside the
    /// active space in `space-prefs.json`.
    pub space_views: Vec<(String, SpaceView)>,
    /// A `spaces.create` is in flight (dialog busy guard).
    pub space_busy: bool,
    /// Active-space prefs were loaded from disk (live
    /// only): only then do switches persist back, so
    /// seeded scenes/tests never write the real file.
    space_prefs_loaded: bool,
    /// Palette daemon calls queued for the client.
    pub palette_outbox: Vec<PaletteCall>,
    /// Quick-capture scope menu open (v1 Menu).
    pub quick_scope_open: bool,
    /// Toast-equivalent notice pill (copy/settle/space
    /// outcomes); press dismisses. No toast surface yet.
    pub notice: Option<String>,
    /// Undo offered on the moved notice (v1 toast
    /// action); paints only while `notice` still reads
    /// as the move it belongs to.
    pub notice_undo: Option<NoticeUndo>,
    /// Project the open new-space entry moves into the
    /// created space (v1 editor `moveProject`); cleared
    /// when the entry opens plain or the create settles.
    pub new_space_move: Option<String>,
}

/// The moved notice's Undo (v1 `SPACE_COPY.undo`):
/// pressing it moves the project back to its origin
/// space, with no Undo of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeUndo {
    /// Project that was moved.
    pub project_id: String,
    /// Space it came from (still known at settle).
    pub origin_space_id: String,
    /// The notice text this Undo belongs to.
    pub notice: String,
}

impl Default for Rest {
    fn default() -> Self {
        Self {
            page: Page::Home,
            palette_open: false,
            palette_query: TextEdit::default(),
            palette_tab: PaletteTab::Active,
            palette_highlight: 0,
            archived: Load::Idle,
            archived_key: None,
            machine_menu_open: false,
            select_typed: (String::new(), String::new(), 0),
            find_open: false,
            find_query: TextEdit::default(),
            find_from: TextEdit::default(),
            find_to: TextEdit::default(),
            find_index: 0,
            find: Load::Idle,
            find_key: None,
            find_thread: String::new(),
            find_from_day: String::new(),
            find_to_day: String::new(),
            find_render_cap: FIND_RENDER_PAGE,
            find_paging: false,
            find_searched: String::new(),
            find_target: None,
            find_generation: 0,
            find_select_next: false,
            find_hits_offset: 0,
            find_select_prev: false,
            find_replace: false,
            find_jump: None,
            find_reveal: false,
            find_reader: None,
            find_visible_thread: String::new(),
            find_visible: std::collections::BTreeSet::new(),
            find_restore: None,
            find_moved: false,
            transcript_viewport_h: 0.0,
            transcript_scrolled_up: None,
            pending: Vec::new(),
            seen_palette_query: String::new(),
            palette_query_at: 0.0,
            seen_palette_tab: PaletteTab::Active,
            seen_find: (String::new(), String::new(), String::new()),
            find_at: 0.0,
            onboard: None,
            onboard_agent: 1,
            onboard_projects: vec![true, true, false],
            onboard_permission: 0,
            onboard_visited: [false; 5],
            onboard_card: None,
            onboard_card_dismissed: false,
            onboard_still: false,
            onboard_elapsed: 0.0,
            onboard_phase: 0.0,
            onboard_tick: 0,
            onboard_import_mode: 0,
            onboard_writing: 0,
            onboard_editor: None,
            onboard_backdrop_image_pending: false,
            onboard_detected: false,
            onboard_gate_done: false,
            machines: Vec::new(),
            machines_loaded: false,
            machines_live: false,
            machine_glyphs: HashMap::new(),
            machine_glyphs_path: None,
            outbox_queued: 0,
            network_enabled: false,
            machines_problem: None,
            found_machines: Vec::new(),
            tailscale_note: None,
            tailscale_missing: false,
            tailscale_state: None,
            network_status_failed: false,
            network_unavailable: false,
            machine_code: None,
            machine_code_endpoints: Vec::new(),
            machines_busy: false,
            join_busy: false,
            machines_outbox: Vec::new(),
            machines_pushes: 0,
            machines_refresh_stamps: VecDeque::new(),
            doctor_report: None,
            doctor_busy: false,
            update_run: Vec::new(),
            update_run_path: None,
            update_error: None,
            update_busy: false,
            outbox_items: Vec::new(),
            outbox_busy: None,
            clipboard_auto: None,
            clipboard_auto_busy: false,
            clipboard_paste_pending: None,
            open_url_pending: None,
            renaming_machine: None,
            machine_name: TextEdit::default(),
            names_hint_dismissed: false,
            names_hint_path: None,
            name_hint_inputs: Vec::new(),
            name_hint_busy: None,
            terminal_open: false,
            term: crate::terminal::Terminals::default(),
            term_input: TextEdit::default(),
            term_focused: false,
            term_history_open: false,
            term_history_query: TextEdit::default(),
            seen_term_history_query: String::new(),
            term_history_query_at: 0.0,
            term_menu: None,
            term_menu_active: None,
            term_paste_from_open: false,
            term_paste_active: None,
            term_cli_menu: false,
            term_cli_active: None,
            term_secret_hold: None,
            term_ask_pending: None,
            term_find_open: false,
            term_find_query: TextEdit::default(),
            seen_term_find_query: String::new(),
            term_find_reveal: None,
            term_paint_anchor: None,
            tasks: Vec::new(),
            tasks_seeded: false,
            task_loaded: false,
            task_loading: false,
            task_error: None,
            task_problem: None,
            task_deleted: Vec::new(),
            task_selected: Vec::new(),
            task_anchor: None,
            task_menu: None,
            task_creating: false,
            task_outbox: Vec::new(),
            task_filter: TaskFilter::All,
            task_query: TextEdit::default(),
            task_view: TaskView::List,
            task_open: None,
            task_focused: None,
            task_typing: false,
            task_quick_open: false,
            task_quick: TextEdit::default(),
            task_quick_project: None,
            task_quick_scope_open: false,
            task_display_open: false,
            task_show_done: true,
            task_show_canceled: false,
            task_ordering: TaskOrdering::Manual,
            task_show_hints: true,
            task_hints_loaded: false,
            task_all_machines: false,
            task_federation_footer: None,
            task_run_open: None,
            task_run_batch: Vec::new(),
            task_batch_chip: None,
            task_send_project: String::new(),
            task_send_choices: TaskSendPrefs::default(),
            task_drag: None,
            task_drag_suppress: None,
            task_run_combined: false,
            task_run_draft: TextEdit::default(),
            task_run_busy: false,
            task_title_edit: TextEdit::default(),
            task_desc_edit: TextEdit::default(),
            task_edit_for: None,
            task_edit_saved: (String::new(), String::new()),
            task_edit_focus: None,
            task_edit_deferred: None,
            task_content_inflight: None,
            dialog: None,
            dialog_input: TextEdit::default(),
            secret: SecretForm::default(),
            dialog_address: TextEdit::default(),
            dialog_error: None,
            dialog_data_dir: TextEdit::default(),
            ssh_hosts: Vec::new(),
            ssh_busy: false,
            ssh_connected: false,
            ssh_result: std::sync::Arc::default(),
            rename_thread: None,
            rename_id: None,
            rename_input: TextEdit::default(),
            tag_thread: None,
            tag_id: None,
            tag_input: TextEdit::default(),
            sidebar_menu: None,
            rename_project: None,
            rename_project_id: None,
            rename_project_input: TextEdit::default(),
            intents: Vec::new(),
            nav_back: Vec::new(),
            nav_forward: Vec::new(),
            closed_pane: None,
            panes: Vec::new(),
            active_pane: 0,
            split_down: false,
            split_cache: Vec::new(),
            spaces: Vec::new(),
            active_space: None,
            space_views: Vec::new(),
            space_prefs_loaded: false,
            space_busy: false,
            palette_outbox: Vec::new(),
            quick_scope_open: false,
            notice: None,
            notice_undo: None,
            new_space_move: None,
        }
    }
}

/// How a queued find fetch settles (v1 `search` page
/// options): a fresh criteria search, a further page
/// (append, or prepend before a jump window), or the
/// wrap-forward replace back to the first page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FindPageMode {
    Fresh,
    Page,
    Replace,
}

/// Find stepping direction (v1 `stepFind` backwards flag).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Next match (⌘G / Enter / next button).
    Next,
    /// Previous match (⇧⌘G / previous button).
    Prev,
}

/// One pending archived-hit jump (v1 `jumpToSearchHit`
/// probing state): pages probed so far, the first page
/// (kept for the failure settle), and the binary-search
/// rank bounds once probing narrows to them.
#[derive(Debug)]
struct FindJump {
    thread_id: String,
    query: String,
    matched_seq: i64,
    matched_item_id: String,
    probes: usize,
    first: Option<FindPage>,
    binary: Option<(u64, u64)>,
    last_probed: bool,
}

/// v1 `jumpFailedToast` copy, on the notice pill (no toast
/// surface yet).
const JUMP_FAILED: &str = "Couldn't jump to the matched message \u{2014} the thread is open, \
    but that message could not be found. It may have been removed.";

/// Whether the Machines pane is on screen (v1
/// `useNetwork` surface scope): push re-reads only
/// while showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MachinesPane {
    /// Settings open on the Machines tab.
    Showing,
    /// Anywhere else: no discovery-ticking re-reads.
    Hidden,
}

impl Rest {
    pub(crate) fn intent(&mut self, call: String) {
        self.intents.push(call);
    }

    /// Open the palette fresh (v1 dialog mounts per open:
    /// Active tab, empty query, no machine scope).
    pub fn open_palette(&mut self) {
        self.palette_open = true;
        self.palette_query = TextEdit::default();
        self.palette_tab = PaletteTab::Active;
        self.palette_highlight = 0;
        self.machine_menu_open = false;
        self.seen_palette_query.clear();
        self.seen_palette_tab = PaletteTab::Active;
    }

    /// Close the palette, dropping its query (v1 unmount).
    pub fn close_palette(&mut self) {
        self.palette_open = false;
        self.palette_query = TextEdit::default();
        self.machine_menu_open = false;
    }

    /// Open find on `thread_id` (v1 `openFind`): the
    /// open bar's criteria carry to a new thread and
    /// re-search there at once; a closed bar starts
    /// empty, its session deleted on close (a switch
    /// with the bar open closes it instead — see
    /// `tick`).
    pub fn open_find(&mut self, thread_id: &str) {
        let was_open = self.find_open;
        if !thread_id.is_empty() && thread_id != self.find_thread {
            // Newer navigation cancels a pending jump for
            // another thread (v1 `cancelSearchJumpsExcept`).
            self.find_jump = None;
            self.find_thread = thread_id.to_owned();
            self.find_key = None;
            self.find = Load::Idle;
            self.find_index = 0;
            self.find_hits_offset = 0;
            self.find_render_cap = FIND_RENDER_PAGE;
            self.find_paging = false;
            self.find_searched.clear();
            self.find_target = None;
            self.find_reveal = false;
            // Carried criteria re-search on the new
            // thread at once, not after a fresh
            // debounce (v1 `openFind` searches
            // immediately); the next tick queues it.
            self.find_at = f64::NEG_INFINITY;
            // The saved position belongs to the old
            // thread's transcript; never restore it here.
            // (A closed bar switching threads freezes
            // below instead — first open included.)
            if was_open {
                self.find_restore = None;
                self.find_moved = false;
            }
        }
        if !was_open {
            // Opening freezes the reader position closing
            // returns to (v1 `useFindJump`); a re-press
            // while open keeps the first save. Only a
            // position reported for this thread counts.
            self.find_restore = self
                .find_reader
                .as_ref()
                .filter(|(thread, ..)| thread_id.is_empty() || thread.as_str() == thread_id)
                .map(|&(_, offset, tail)| (offset, tail));
            self.find_moved = false;
        }
        self.find_open = true;
        self.select_find_query();
    }

    /// Transcript scroll report (live only, from
    /// `on_scroll_offset_state`): while the bar is
    /// closed it tracks where the reader is; while open
    /// a hand scroll (wheel/drag/momentum, never a find
    /// jump's programmatic reveal) marks `find_moved`
    /// so closing stays put (v1 `noteScroll`).
    pub fn note_transcript_scroll(&mut self, thread_id: &str, pos: rune::ScrollPos) {
        if pos.viewport[1] > 0.0 {
            self.transcript_viewport_h = pos.viewport[1];
        }
        if self.find_open {
            if matches!(
                pos.source,
                rune::ScrollSource::Direct | rune::ScrollSource::Momentum
            ) {
                self.find_moved = true;
            }
        } else {
            let tail = pos.offset[1] >= pos.max[1] - 1.0;
            self.find_reader = Some((thread_id.to_owned(), pos.offset[1], tail));
        }
    }

    /// Tail-gap report from the transcript viewport
    /// (v1 `atTail`): true when the note changed the
    /// button's visibility, so the caller rebuilds
    /// only on the flip, never per scroll frame.
    pub fn note_transcript_tail_gap(&mut self, thread_id: &str, gap: TailGap) -> bool {
        let next = Some((thread_id.to_owned(), gap));
        let changed = self.transcript_scrolled_up != next;
        self.transcript_scrolled_up = next;
        changed
    }

    /// Whether `thread_id`'s transcript is scrolled up
    /// off the tail (v1 scroll-to-bottom visibility);
    /// no report yet means the tail it opens on.
    #[must_use]
    pub fn transcript_scrolled_up(&self, thread_id: &str) -> bool {
        matches!(
            &self.transcript_scrolled_up,
            Some((thread, TailGap::ScrolledUp)) if thread == thread_id
        )
    }

    /// A turn entered/left the transcript viewport
    /// (live intersection report): track the visible
    /// reading seqs for this thread only — a report
    /// for another thread starts its set fresh, so a
    /// stale set never aims a jump on this thread.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn note_turn_visible(&mut self, thread_id: &str, seq: i64, intersecting: bool) {
        if seq <= 0 {
            return;
        }
        if self.find_visible_thread != thread_id {
            self.find_visible_thread = thread_id.to_owned();
            self.find_visible.clear();
        }
        if intersecting {
            self.find_visible.insert(seq);
        } else {
            self.find_visible.remove(&seq);
        }
    }

    /// Where the reader is on `thread_id` (v1
    /// reading seq): the topmost visible turn's seq,
    /// or `None` before any report — the tail
    /// default in `first_index_from`.
    fn reading_seq(&self, thread_id: &str) -> Option<i64> {
        if self.find_visible_thread == thread_id {
            self.find_visible.iter().next().copied()
        } else {
            None
        }
    }

    /// Select the whole find query (v1 `focusGeneration`:
    /// ⌘F focuses the field and selects what it holds, so
    /// typing replaces the last query). Focus itself rides
    /// `Tx::focus` at the entry points that have one; the
    /// selection is the model's, so it is set here for
    /// every open, jump seeding included.
    fn select_find_query(&mut self) {
        self.find_query.anchor = 0;
        self.find_query.focus = self.find_query.text.len();
    }

    /// Close find; the session is deleted with it
    /// (v1 `closeFind`): criteria, results and target
    /// go, so the next open starts empty rather than
    /// repainting a stale page. Closing cancels a
    /// jump still probing (v1
    /// `cancelSearchJump`) and returns the transcript
    /// to where the reader was when the bar opened,
    /// unless they scrolled meanwhile (v1
    /// `useFindJump`: tail re-pins to the bottom, else
    /// the saved offset).
    pub fn close_find(&mut self, tx: &mut rune::Tx) {
        let restore = self.find_restore.take();
        let moved = self.find_moved;
        self.drop_find_session();
        if let Some((offset, tail)) = restore
            && !moved
        {
            if tail {
                tx.scroll_to_bottom_instant("transcript-scroll");
            } else {
                tx.scroll_to_y("transcript-scroll", offset);
            }
        }
    }

    /// Drop the find session without restoring the
    /// reader position: the bar's thread is no longer
    /// the pane's (v1 `useFindJump`: "The bar on
    /// another thread than the pane's closes"), so
    /// there is no transcript here to return to.
    /// Either way the session itself is deleted (v1
    /// `closeFind` clears its timer and request and
    /// drops the session): criteria, held page,
    /// index and target clear, and a queued find
    /// fetch never sends; an answer already in flight
    /// settles stale against the cleared key.
    fn drop_find_session(&mut self) {
        self.find_open = false;
        self.find_query = TextEdit::default();
        self.find_from = TextEdit::default();
        self.find_to = TextEdit::default();
        self.find_from_day.clear();
        self.find_to_day.clear();
        self.find_index = 0;
        self.find = Load::Idle;
        self.find_key = None;
        self.find_render_cap = FIND_RENDER_PAGE;
        self.find_paging = false;
        self.find_searched.clear();
        self.find_target = None;
        self.find_hits_offset = 0;
        self.find_select_next = false;
        self.find_select_prev = false;
        self.find_replace = false;
        self.find_jump = None;
        self.find_reveal = false;
        self.find_restore = None;
        self.find_moved = false;
        self.seen_find = (String::new(), String::new(), String::new());
        self.pending
            .retain(|queued| !matches!(queued, SearchFetch::Find { .. }));
    }

    /// Open a message-matched archived hit at its message
    /// (v1 `jumpToSearchHit`, #734): seed the find session
    /// with the search text and probe `threads.find` pages
    /// (first, then last, then binary search by seq, at
    /// most [`MAX_JUMP_PROBES`]) until the matched message
    /// resolves; `apply` drives the probing. A query the
    /// daemon matcher cannot take fails named at once,
    /// thread already open.
    pub fn jump_to_search_hit(&mut self, thread_id: &str, jump: SearchJumpTarget) {
        let query = jump.query.trim().to_owned();
        if query.is_empty() || query.contains(['\n', '\r']) || query.chars().count() > 1000 {
            self.notice = Some(JUMP_FAILED.to_owned());
            return;
        }
        self.find_thread = thread_id.to_owned();
        self.find_query = TextEdit::new(&query);
        self.find_from = TextEdit::default();
        self.find_to = TextEdit::default();
        self.find_from_day.clear();
        self.find_to_day.clear();
        self.seen_find = (query.clone(), String::new(), String::new());
        self.find = Load::Loading(None);
        self.find_key = Some((
            thread_id.to_owned(),
            query.clone(),
            String::new(),
            String::new(),
        ));
        self.find_index = 0;
        self.find_hits_offset = 0;
        self.find_render_cap = FIND_RENDER_PAGE;
        self.find_paging = false;
        self.find_searched.clear();
        self.find_target = None;
        self.find_reveal = false;
        // A cross-thread jump lands on another
        // transcript; no reader position to return to.
        self.find_restore = None;
        self.find_moved = false;
        self.find_open = true;
        self.select_find_query();
        self.find_jump = Some(FindJump {
            thread_id: thread_id.to_owned(),
            query: query.clone(),
            matched_seq: jump.matched_seq,
            matched_item_id: jump.matched_item_id,
            probes: 0,
            first: None,
            binary: None,
            last_probed: false,
        });
        self.queue(SearchFetch::Find {
            thread_id: thread_id.to_owned(),
            query,
            from: String::new(),
            to: String::new(),
            offset: 0,
        });
    }

    /// A settled target owes the transcript a reveal.
    pub fn find_reveal_pending(&self) -> bool {
        self.find_reveal
    }

    /// Reveal the settled target once its turn is loaded;
    /// false keeps it pending for the next poll (the
    /// thread's transcript may still be on its way).
    pub fn reveal_pending_find(
        &mut self,
        turns: &mut [crate::transcript::Turn],
        tx: &mut rune::Tx,
    ) -> bool {
        if !self.find_reveal {
            return false;
        }
        let Some(target) = self.find_target.clone() else {
            self.find_reveal = false;
            return false;
        };
        if crate::transcript::jump_to_target(tx, turns, &target, self.transcript_viewport_h) {
            self.find_reveal = false;
            true
        } else {
            false
        }
    }

    /// Scroll the terminal pane to the match a keystroke
    /// search found (v1 `scrollToItem` in `find`); the
    /// poll drains it because tick has no Tx. A closed
    /// bar drops the owed scroll.
    pub fn take_term_find_reveal(&mut self, tx: &mut rune::Tx) -> bool {
        let Some(index) = self.term_find_reveal.take() else {
            return false;
        };
        if !self.term_find_open {
            return false;
        }
        if let Some(session) = self.term.active_session() {
            let id = session.info.id.clone();
            self.term_paint_anchor =
                Some((id, index.saturating_sub(crate::terminal::PAINT_WINDOW / 4)));
        }
        tx.scroll_into_view_in("terminal-scroll", format!("terminal-line-{index}"));
        true
    }

    /// Fetches the main poll drains into daemon commands.
    pub fn take_pending(&mut self) -> Vec<SearchFetch> {
        std::mem::take(&mut self.pending)
    }

    fn queue(&mut self, fetch: SearchFetch) {
        // A newer fetch of the same surface supersedes a
        // queued one; it could only settle stale.
        self.pending.retain(|queued| !queued.same_kind(&fetch));
        self.pending.push(fetch);
    }

    /// Whether the palette wants archived rows now: the
    /// Archived/All tabs always, Active only with a query
    /// (for the tab counts), as v1 fetches.
    fn archived_wanted(&self) -> bool {
        self.palette_open
            && (self.palette_tab != PaletteTab::Active
                || !self.palette_query.text.trim().is_empty())
    }

    /// Committed find criteria, when they search for
    /// anything (v1 `hasFindCriteria` over query/days).
    fn find_criteria(&self) -> Option<(String, String, String)> {
        let query = self.find_query.text.clone();
        if query.is_empty() && self.find_from_day.is_empty() && self.find_to_day.is_empty() {
            None
        } else {
            Some((query, self.find_from_day.clone(), self.find_to_day.clone()))
        }
    }

    /// Debounced live inputs (v1 timers): palette archived
    /// search 180ms with a query (immediate browsing
    /// without), find 120ms. `live` is a daemon client
    /// existing; seeded scenes pass false and never fetch.
    /// `thread_id` is the open thread find searches.
    pub fn tick(&mut self, now: f64, live: Link, thread_id: &str) -> bool {
        let live = live == Link::Online;
        // SSH connect probe settle (v1 bootstrap
        // `connect` step): success paints the step and
        // names the owed install/pair legs, failure
        // paints v1's explain words inside the dialog.
        if self.ssh_busy {
            let settled = self.ssh_result.lock().ok().and_then(|mut slot| slot.take());
            if let Some(result) = settled {
                self.ssh_busy = false;
                match result {
                    Ok(()) => {
                        self.ssh_connected = true;
                        self.dialog_error = Some(
                            "Connected over SSH. Installing and pairing kokod over SSH is not in this build yet; add the machine by code instead."
                                .to_owned(),
                        );
                    }
                    Err(reason) => {
                        self.ssh_connected = false;
                        self.dialog_error = Some(reason);
                    }
                }
            }
        }
        let before = self.pending.len();
        // Palette: query edits reset the highlight (v1
        // onChange) even seeded, so ↑↓/Enter stay honest.
        if self.palette_query.text != self.seen_palette_query {
            self.seen_palette_query = self.palette_query.text.clone();
            self.palette_query_at = now;
            self.palette_highlight = 0;
        }
        let tab_changed = self.palette_tab != self.seen_palette_tab;
        if tab_changed {
            self.seen_palette_tab = self.palette_tab;
            self.palette_highlight = 0;
        }
        // Add-secret: v1 uppercases the name on change and
        // re-checks the target 200 ms after name/file settle
        // (`secrets.target`, no value). A criteria change
        // drops the settled check at once, so save can never
        // ride a check for another name/file (v1 keeps the
        // old guidance painted until the new answer lands;
        // the gate here is stricter, the copy identical).
        if let Some(Dialog::AddSecret {
            thread_id,
            project_id,
            ..
        }) = self.dialog.clone()
        {
            let upper = self.secret.name.text.to_uppercase();
            if upper != self.secret.name.text {
                self.secret.name.text = upper;
            }
            let seen = (self.secret.name.text.clone(), self.secret.file.text.clone());
            if seen != self.secret.seen {
                self.secret.seen = seen;
                self.secret.seen_at = now;
                self.secret.check = None;
                self.secret.check_key = None;
            }
            let key = (
                self.secret.name.text.clone(),
                self.secret.file.text.trim().to_owned(),
            );
            if live
                && secret_name_valid(&key.0)
                && !key.1.is_empty()
                && self.secret.check_key.as_ref() != Some(&key)
                && now - self.secret.seen_at >= 0.2
            {
                self.secret.check_key = Some(key.clone());
                self.palette_outbox.push(PaletteCall::SecretTarget {
                    thread_id,
                    project_id,
                    env_key: key.0,
                    file: key.1,
                });
            }
        }
        if live && self.archived_wanted() {
            let query = self.palette_query.text.trim().to_owned();
            // A failed search retries on the next tab switch
            // or keystroke (v1 leaves it uncached), never in
            // a frame loop.
            let retry = tab_changed && self.archived.error().is_some();
            if self.archived_key.as_deref() != Some(query.as_str()) || retry {
                let wait = if query.is_empty() {
                    0.0
                } else {
                    PALETTE_DEBOUNCE
                };
                if retry || now - self.palette_query_at >= wait {
                    self.archived.begin();
                    self.archived_key = Some(query.clone());
                    self.queue(SearchFetch::Archived { query });
                }
            }
        }
        // Find: invalid day text never commits.
        for (field, committed) in [
            (&self.find_from.text, &mut self.find_from_day),
            (&self.find_to.text, &mut self.find_to_day),
        ] {
            if field.is_empty() || find_day(field).is_some() {
                committed.clone_from(field);
            }
        }
        // The bar on another thread than the pane's
        // closes (v1 `useFindJump`); it does not follow
        // the reader to the new thread re-searching.
        let mut find_closed = false;
        if self.find_open && !thread_id.is_empty() && thread_id != self.find_thread {
            self.drop_find_session();
            find_closed = true;
        }
        let seen = (
            self.find_query.text.clone(),
            self.find_from_day.clone(),
            self.find_to_day.clone(),
        );
        if seen != self.seen_find {
            // Editing the criteria supersedes a jump still
            // resolving (v1 `criteriaChanged`).
            self.find_jump = None;
            self.find_reveal = false;
            self.seen_find = seen;
            self.find_at = now;
            self.find_render_cap = FIND_RENDER_PAGE;
            if self.find_criteria().is_none() {
                // Nothing left to search for: clear (v1
                // `cleared`), in-flight answers go stale.
                self.find = Load::Idle;
                self.find_key = None;
                self.find_index = 0;
                self.find_hits_offset = 0;
                self.find_paging = false;
                self.find_searched.clear();
                self.find_target = None;
            }
        } else if live && self.find_open && now - self.find_at >= FIND_DEBOUNCE {
            self.queue_find(0);
        }
        // Terminal history search: v1 re-asks on query
        // change, debounced 120 ms. The ask queues on the
        // terminal outbox, not `pending`.
        let mut history_asked = false;
        if self.term_history_open {
            if self.term_history_query.text != self.seen_term_history_query {
                self.seen_term_history_query = self.term_history_query.text.clone();
                self.term_history_query_at = now;
            } else if self.term.history_query != self.seen_term_history_query
                && now - self.term_history_query_at >= 0.12
            {
                let query = self.seen_term_history_query.clone();
                self.term.set_history_query(&query);
                history_asked = true;
            }
        }
        // Terminal scrollback find: v1 re-searches on every
        // keystroke from the top (`find(v, false, -1)`) and
        // scrolls the match into view. Tick has no Tx, so
        // the match moves here and the scroll is owed to
        // the poll (`take_term_find_reveal`); no match /
        // empty query scrolls nothing (v1 `setMatch(-1)`).
        let mut find_changed = false;
        if self.term_find_open && self.term_find_query.text != self.seen_term_find_query {
            self.seen_term_find_query = self.term_find_query.text.clone();
            let query = self.seen_term_find_query.clone();
            self.term_find_reveal = self.term.active_session_mut().and_then(|session| {
                session.find_in_scrollback(&query, crate::terminal::FindDir::Forward, None)
            });
            find_changed = true;
        }
        // Detail edit buffers seed/refresh + deferred
        // content commits flush (v1 autosave queue).
        let task_edit_changed = self.sync_task_edit();
        let sync_changed = self.term.tick_sync();
        // Cursor blink (v1 600 ms interval): local
        // paint, ticks even offline/seeded-off.
        let blink_changed = self.term.tick_blink(now);
        self.pending.len() != before
            || find_closed
            || history_asked
            || find_changed
            || task_edit_changed
            || sync_changed
            || blink_changed
    }

    /// Queue the current find criteria unless that exact
    /// search already settled or is in flight. `offset`
    /// pages append (or prepend before a jump window);
    /// 0 replaces.
    fn queue_find(&mut self, offset: u64) {
        self.queue_find_page(
            offset,
            if offset > 0 {
                FindPageMode::Page
            } else {
                FindPageMode::Fresh
            },
        );
    }

    /// [`Self::queue_find`] with v1's wrap-forward
    /// `replace`: offset 0 re-reads the first page even
    /// though the criteria already settled in a jump
    /// window.
    fn queue_find_page(&mut self, offset: u64, mode: FindPageMode) {
        if self.find_thread.is_empty() {
            return;
        }
        let Some((query, from, to)) = self.find_criteria() else {
            return;
        };
        let key = (
            self.find_thread.clone(),
            query.clone(),
            from.clone(),
            to.clone(),
        );
        if mode == FindPageMode::Fresh {
            // Settled, in flight, or failed for these exact
            // criteria: no requeue (a failure retries on
            // criteria change or step, v1, never per frame).
            if self.find_key.as_ref() == Some(&key) {
                return;
            }
            self.find.begin();
            self.find_key = Some(key);
        } else {
            if self.find_paging {
                return;
            }
            self.find_paging = true;
            self.find_replace = mode == FindPageMode::Replace;
        }
        self.queue(SearchFetch::Find {
            thread_id: self.find_thread.clone(),
            query,
            from,
            to,
            offset,
        });
    }

    /// A debounce is still pending: poll must keep ticking
    /// until it fires.
    pub fn needs_tick(&self, live: Link) -> bool {
        // The add-secret sheet ticks while open even
        // offline: name uppercasing rides `tick` (the
        // target check itself queues only when live).
        if matches!(self.dialog, Some(Dialog::AddSecret { .. })) || self.ssh_busy {
            return true;
        }
        // Local paint timers tick even offline: the
        // sync hold release and the cursor blink.
        let local = self.term.sync_held() || self.term.blink_active();
        if live != Link::Online {
            return local;
        }
        let palette = self.archived_wanted()
            && self.archived_key.as_deref() != Some(self.palette_query.text.trim());
        let find = self.find_open
            && self.find_criteria().is_some_and(|(query, from, to)| {
                self.find_key.as_ref() != Some(&(self.find_thread.clone(), query, from, to))
            });
        palette || find || local
    }

    /// Folds one settled search fetch into surface state.
    /// Stale answers (query/criteria/thread moved on) are
    /// dropped, as v1's request-id guard drops them.
    pub fn apply(&mut self, fetch: &SearchFetch, result: Result<SearchData, String>) {
        // A pending search jump owns find settles for its
        // thread+query until it resolves or fails (v1
        // probing); anything else is the plain find fold.
        if let SearchFetch::Find {
            thread_id,
            query,
            from,
            to,
            offset,
        } = fetch
            && from.is_empty()
            && to.is_empty()
            && self
                .find_jump
                .as_ref()
                .is_some_and(|jump| jump.thread_id == *thread_id && jump.query == *query)
        {
            match result {
                Ok(SearchData::Find(page)) => self.apply_jump_page(*offset, page),
                Err(reason) => self.fail_jump(Some(reason)),
                Ok(SearchData::Archived(_)) => {}
            }
            return;
        }
        match (fetch, result) {
            (SearchFetch::Archived { query }, Ok(SearchData::Archived(rows)))
                if self.archived_key.as_deref() == Some(query.as_str()) =>
            {
                self.archived = Load::Ready(rows);
            }
            (SearchFetch::Archived { query }, Err(reason))
                if self.archived_key.as_deref() == Some(query.as_str()) =>
            {
                self.archived.fail(reason);
            }
            (
                SearchFetch::Find {
                    thread_id,
                    query,
                    from,
                    to,
                    offset,
                },
                Ok(SearchData::Find(page)),
            ) if self.find_key.as_ref()
                == Some(&(thread_id.clone(), query.clone(), from.clone(), to.clone())) =>
            {
                self.find_paging = false;
                if self.find_replace {
                    // Wrap forward from a jump window's end:
                    // the first page again, first match
                    // active (v1 `replace`).
                    self.find_replace = false;
                    self.find_hits_offset = 0;
                    self.find_index = 0;
                    self.find_searched.clone_from(query);
                    self.find = Load::Ready(page);
                    self.publish_find_target();
                    self.find_reveal = self.find_target.is_some();
                } else if *offset == 0 && self.find_hits_offset == 0 {
                    // First jump lands at/after the reading
                    // row (v1 `firstIndexFrom` over the
                    // reading seq); before any viewport
                    // report the tail default applies.
                    self.find_hits_offset = 0;
                    let reading = self.reading_seq(thread_id);
                    self.find_index = first_index_from(&page.hits, reading).unwrap_or(0);
                    self.find_searched.clone_from(query);
                    self.find = Load::Ready(page);
                    self.publish_find_target();
                    // v1 publishes the target on settle and
                    // the transcript scrolls to it
                    // (`useFindJump`), first page included.
                    self.find_reveal = self.find_target.is_some();
                } else if *offset < self.find_hits_offset {
                    // The page before a jump window: prepend
                    // only the part that precedes it (v1).
                    let gap = usize::try_from(self.find_hits_offset - offset).unwrap_or(usize::MAX);
                    if let Load::Ready(current) = &mut self.find {
                        let take = gap.min(page.hits.len());
                        let mut hits: Vec<FindHit> = page.hits.into_iter().take(gap).collect();
                        hits.append(&mut current.hits);
                        current.hits = hits;
                        if page.total.is_some() {
                            current.total = page.total;
                        }
                        // v1 lands on `gap - 1` (its page is
                        // full); clamp to the hits actually
                        // prepended on a short page.
                        self.find_index = if self.find_select_prev && take > 0 {
                            take - 1
                        } else {
                            self.find_index + take
                        };
                    }
                    self.find_hits_offset = *offset;
                    let landed = self.find_select_prev;
                    self.find_select_prev = false;
                    if landed {
                        self.publish_find_target();
                        self.find_reveal = self.find_target.is_some();
                    }
                } else if let Load::Ready(current) = &mut self.find {
                    // Append the next page; the total the
                    // daemon just counted wins (v1 paging).
                    if self.find_select_next && !page.hits.is_empty() {
                        self.find_index = current.hits.len();
                    }
                    let landed = self.find_select_next;
                    self.find_select_next = false;
                    current.hits.extend(page.hits);
                    current.truncated = page.truncated;
                    if page.total.is_some() {
                        current.total = page.total;
                    }
                    if landed {
                        self.publish_find_target();
                        self.find_reveal = self.find_target.is_some();
                    }
                }
            }
            (
                SearchFetch::Find {
                    thread_id,
                    query,
                    from,
                    to,
                    offset,
                },
                Err(reason),
            ) if self.find_key.as_ref()
                == Some(&(thread_id.clone(), query.clone(), from.clone(), to.clone())) =>
            {
                self.find_paging = false;
                self.find_select_next = false;
                self.find_select_prev = false;
                self.find_replace = false;
                // A failed further page keeps the results
                // already shown (v1); a failed search names
                // itself in the count.
                if *offset == 0 && self.find_hits_offset == 0 {
                    self.find_searched.clear();
                    self.find_target = None;
                    self.find.fail(reason);
                }
            }
            _ => {}
        }
    }

    /// One probe page of a pending search jump settled
    /// (v1 `jumpToSearchHit` loop): resolve the matched
    /// message in it, probe the next page (last page
    /// first, then binary search by seq; an uncounting
    /// daemon walks forward), or fail named keeping the
    /// first page. Bounded by [`MAX_JUMP_PROBES`] pages.
    fn apply_jump_page(&mut self, offset: u64, page: FindPage) {
        let Some(mut jump) = self.find_jump.take() else {
            return;
        };
        jump.probes += 1;
        if offset == 0 && jump.first.is_none() {
            jump.first = Some(page.clone());
        }
        if let Some(index) = resolve_search_hit(&page.hits, jump.matched_seq, &jump.matched_item_id)
        {
            self.find_hits_offset = offset;
            self.find_index = index;
            self.find_searched.clone_from(&jump.query);
            self.find = Load::Ready(page);
            self.publish_find_target();
            self.find_reveal = self.find_target.is_some();
            return;
        }
        let next = self.jump_next_probe(&mut jump, offset, &page);
        match next {
            Some(next_offset) if jump.probes < MAX_JUMP_PROBES => {
                let fetch = SearchFetch::Find {
                    thread_id: jump.thread_id.clone(),
                    query: jump.query.clone(),
                    from: String::new(),
                    to: String::new(),
                    offset: next_offset,
                };
                self.find_jump = Some(jump);
                self.queue(fetch);
            }
            _ => {
                self.find_jump = Some(jump);
                self.fail_jump(None);
            }
        }
    }

    /// The next probe offset for a jump page that did not
    /// resolve, or `None` when probing is done (v1 order:
    /// no more pages, the message's page already read, or
    /// the binary bounds closed).
    fn jump_next_probe(&self, jump: &mut FindJump, offset: u64, page: &FindPage) -> Option<u64> {
        if let Some((lo, hi)) = jump.binary {
            // Binary search between the ruled-out ranks.
            if page.hits.is_empty() {
                return None;
            }
            let (lo, hi) = match search_hit_page_direction(&page.hits, jump.matched_seq) {
                // v1: `lo = max(lo + 1, offset + hits.length)`
                // keeps the bound moving on a short page.
                SearchHitPage::Later => (
                    (lo + 1).max(offset + u64::try_from(page.hits.len()).unwrap_or(u64::MAX)),
                    hi,
                ),
                SearchHitPage::Earlier => (lo, offset),
                SearchHitPage::Here => return None,
            };
            jump.binary = Some((lo, hi));
            if lo >= hi {
                return None;
            }
            return Some(lo + (hi - lo) / 2);
        }
        if !page.truncated {
            return None;
        }
        let Some(total) = page.total else {
            // An older daemon does not count: walk forward,
            // still bounded by the probe cap.
            if page.hits.is_empty() {
                return None;
            }
            return Some(offset + u64::try_from(page.hits.len()).unwrap_or(u64::MAX));
        };
        // Narrow from the page just read, then probe the
        // last page first (the snippet is the newest
        // matching message, so it is the likeliest holder).
        let (low, high) = match search_hit_page_direction(&page.hits, jump.matched_seq) {
            SearchHitPage::Later => (
                offset + u64::try_from(page.hits.len()).unwrap_or(u64::MAX),
                total,
            ),
            SearchHitPage::Earlier => (0, offset),
            SearchHitPage::Here => return None,
        };
        if !jump.last_probed
            && search_hit_page_direction(&page.hits, jump.matched_seq) == SearchHitPage::Later
        {
            jump.last_probed = true;
            let last = low.max(total.saturating_sub(FIND_LIMIT));
            if last <= offset {
                return None;
            }
            return Some(last);
        }
        jump.binary = Some((low, high));
        if low >= high {
            return None;
        }
        Some(low + (high - low) / 2)
    }

    /// A jump that could not resolve (or whose probe
    /// failed): the thread stays open, the first page
    /// paints with no active match, and the failure names
    /// itself (v1 settle + `jumpFailedToast`). A probe
    /// error before any page paints as the find failure.
    fn fail_jump(&mut self, reason: Option<String>) {
        let Some(jump) = self.find_jump.take() else {
            return;
        };
        self.find_searched.clone_from(&jump.query);
        self.find_hits_offset = 0;
        self.find_index = 0;
        self.find_target = None;
        self.find_reveal = false;
        match (jump.first, reason) {
            (Some(first), _) => self.find = Load::Ready(first),
            (None, Some(reason)) => self.find.fail(reason),
            (None, None) => self.find = Load::Ready(FindPage::default()),
        }
        self.notice = Some(JUMP_FAILED.to_owned());
    }

    /// Publish the active match for `find_index` (v1
    /// `targetOf` on select/step/settle).
    fn publish_find_target(&mut self) {
        self.find_generation += 1;
        let generation = self.find_generation;
        self.find_target = self
            .find
            .data()
            .and_then(|page| target_of(&page.hits, self.find_index, generation));
    }

    /// Pick a result row (v1 `selectFind`): index + target.
    pub fn select_find(&mut self, index: usize) {
        self.find_index = index;
        self.publish_find_target();
    }

    /// What the transcript paints for the open bar: the
    /// settled searched query + exact target once a page
    /// landed with hits (v1 wash only then); before that
    /// the seeded local fold (typed query, index-th
    /// rendered occurrence); a live search still in flight
    /// paints nothing rather than washing an unsearched
    /// query.
    pub fn find_mark(&self) -> Option<crate::transcript::FindMark> {
        if !self.find_open {
            return None;
        }
        if self.find_target.is_some() && !self.find_searched.is_empty() {
            return Some(crate::transcript::FindMark {
                query: self.find_searched.clone(),
                target: self.find_target.clone(),
                local_index: None,
            });
        }
        if self.find.data().is_none() && !self.find_query.text.is_empty() {
            return Some(crate::transcript::FindMark {
                query: self.find_query.text.clone(),
                target: None,
                local_index: Some(self.find_index),
            });
        }
        None
    }

    /// Step the find index (v1 `stepFind`): no criteria
    /// steps nothing; criteria not searched yet (or a
    /// failed search) search now instead of stepping the
    /// stale page a refresh/failure kept painted; past
    /// the loaded page the next hit loads with its page
    /// instead of wrapping. Seeded (no thread) steps the
    /// local fold by `local_hits`. Returns whether a new
    /// match landed and owes the transcript a reveal —
    /// a queued search/page reveals on its settle, never
    /// by re-scrolling the previous target.
    pub fn step_find(&mut self, step: Step, local_hits: usize) -> bool {
        let backwards = step == Step::Prev;
        let Some((query, from, to)) = self.find_criteria() else {
            return false;
        };
        let searched_current =
            self.find_key.as_ref() == Some(&(self.find_thread.clone(), query, from, to));
        if !searched_current || self.find.error().is_some() {
            if self.find_thread.is_empty() {
                // Seeded scene: no daemon to search, the
                // local fold is the result set.
                if local_hits == 0 {
                    return false;
                }
                self.find_index = step_index(
                    Some(self.find_index),
                    local_hits,
                    if backwards {
                        FindStep::Prev
                    } else {
                        FindStep::Next
                    },
                )
                .unwrap_or(0);
                self.find_target = None;
                return true;
            }
            // Search now, past the debounce (v1 clears its
            // timer); a failed search retries even though
            // its criteria already settled once.
            self.find_key = None;
            self.queue_find(0);
            return false;
        }
        if self.find.loading() {
            // These criteria are already searching; the
            // settle publishes the first jump. Stepping
            // would walk the previous page kept painted.
            return false;
        }
        let Some(page) = self.find.data() else {
            if local_hits > 0 {
                self.find_index = step_index(
                    Some(self.find_index),
                    local_hits,
                    if backwards {
                        FindStep::Prev
                    } else {
                        FindStep::Next
                    },
                )
                .unwrap_or(0);
                self.find_target = None;
                return true;
            }
            self.queue_find(0);
            return false;
        };
        let hits = page.hits.len();
        let truncated = page.truncated;
        if hits == 0 {
            return false;
        }
        if !backwards && self.find_index >= hits - 1 && truncated && !self.find_paging {
            let offset = self.find_hits_offset + u64::try_from(hits).unwrap_or(u64::MAX);
            self.find_select_next = true;
            self.queue_find(offset);
            self.find_index = hits - 1;
            return false;
        }
        // Before a jump window, the previous hit comes in
        // with its page (v1 `selectPrev`).
        if backwards && self.find_index == 0 && self.find_hits_offset > 0 && !self.find_paging {
            self.find_select_prev = true;
            self.queue_find_page(
                self.find_hits_offset.saturating_sub(FIND_LIMIT),
                FindPageMode::Page,
            );
            return false;
        }
        // Wrapping forward from a jump window's end goes
        // to the first match overall (v1 `replace`).
        if !backwards
            && self.find_index >= hits - 1
            && !truncated
            && self.find_hits_offset > 0
            && !self.find_paging
        {
            self.queue_find_page(0, FindPageMode::Replace);
            return false;
        }
        self.find_index = step_index(
            Some(self.find_index),
            hits,
            if backwards {
                FindStep::Prev
            } else {
                FindStep::Next
            },
        )
        .unwrap_or(0);
        self.publish_find_target();
        true
    }
    /// Queues one machines call for the daemon client.
    /// Mutations are single-flight: a second press while one
    /// flies is dropped, never a twin join/remove (v1/v2).
    /// Returns false when dropped. The intent log records the
    /// method only — never a pairing code.
    pub fn queue_machine(&mut self, action: MachineAction) -> bool {
        if action.is_mutation() {
            if self.machines_busy {
                return false;
            }
            self.machines_busy = true;
            self.join_busy = matches!(action, MachineAction::Join { .. });
            self.doctor_busy = matches!(action, MachineAction::Doctor);
            self.update_busy = matches!(
                action,
                MachineAction::UpdateAll | MachineAction::RetryUpdate { .. }
            );
            if matches!(action, MachineAction::UpdateAll) {
                // v1 run(): the old error clears first, and
                // every member reads Checking before the
                // request (`updateRuns.begin`).
                self.update_error = None;
                let machines = self.update_machines();
                crate::update_run::begin_update(&mut self.update_run, &machines, update_now_ms());
                self.persist_update_run();
            }
            if let MachineAction::RetryUpdate { machine_id } = &action {
                // v1 retryMachineUpdate begins just that
                // machine; an unlisted id still gets its
                // row under its own name.
                let machines: Vec<UpdateMachine> = self
                    .update_machines()
                    .into_iter()
                    .filter(|machine| &machine.id == machine_id)
                    .collect();
                let machines = if machines.is_empty() {
                    vec![UpdateMachine {
                        id: machine_id.clone(),
                        name: machine_id.clone(),
                        version: None,
                        offline: false,
                        update: None,
                        progress_feature: false,
                    }]
                } else {
                    machines
                };
                crate::update_run::begin_update(&mut self.update_run, &machines, update_now_ms());
                self.persist_update_run();
            }
            self.clipboard_auto_busy = matches!(action, MachineAction::SetClipboardAuto { .. });
            self.outbox_busy = match &action {
                MachineAction::OutboxRetry { id } | MachineAction::OutboxCancel { id } => {
                    Some(id.clone())
                }
                _ => None,
            };
        }
        if matches!(action, MachineAction::Refresh) {
            self.machines_refresh_stamps.push_back(self.machines_pushes);
        }
        self.intent(action.method().to_owned());
        self.machines_outbox.push(action);
        true
    }

    /// Queue a push-driven re-read, coalesced with one
    /// already waiting to drain (v1 200ms debounce +
    /// fold-into-rerun, approximated at queue grain: a
    /// burst of pushes is one read, sent after them all).
    fn queue_machine_read(&mut self, action: MachineAction) {
        if !self.machines_outbox.contains(&action) {
            self.queue_machine(action);
        }
    }

    /// `network.changed` / `network.machine.changed` push
    /// (v1 `useNetwork`): a whole status applies as-is —
    /// no re-read, shown code/doctor/outbox/update rows
    /// stand (v1 emits only status + cleared error) —
    /// and counts as a push so an older queued read
    /// cannot overwrite it. No status (older daemon,
    /// machine-changed): re-read, but only while the
    /// Machines surface shows, so a closed pane never
    /// ticks daemon discovery (v1 surface-scoped effect).
    pub fn network_changed(&mut self, status: Option<NetworkStatus>, pane: MachinesPane) {
        match status {
            Some(status) => {
                self.machines_pushes += 1;
                self.fold_network_status(status);
            }
            None if pane == MachinesPane::Showing => {
                self.queue_machine_read(MachineAction::Refresh)
            }
            None => {}
        }
    }

    /// `outbox.changed` push (v1 `useNetwork`): while the
    /// Machines surface shows, re-read status + outbox
    /// (v1 `soon()` + `outboxSoon()`); closed, nothing —
    /// pane entry re-reads both. The composer
    /// pending-send consumer (v1 `watchOutbox`) is owed
    /// with the merged-list model.
    pub fn outbox_changed(&mut self, pane: MachinesPane) {
        if pane == MachinesPane::Showing {
            self.queue_machine_read(MachineAction::Refresh);
            self.queue_machine_read(MachineAction::OutboxList);
        }
    }

    /// Fold one whole network status into the pane cache
    /// (status answer or `network.changed` push).
    fn fold_network_status(&mut self, status: NetworkStatus) {
        self.machines = status
            .machines
            .into_iter()
            .map(|row| Machine {
                id: row.id,
                name: row.name,
                detail: row.detail,
                status: row.status,
                online: row.online,
                local: row.local,
                paused: row.paused,
                version: row.version,
                update: row.update,
                update_progress: row.update_progress,
                online_ratio_7d: row.online_ratio_7d,
            })
            .collect();
        self.assign_machine_glyphs();
        // v1 emit(): every status reconciles the update
        // run against the members' reports.
        let machines = self.update_machines();
        crate::update_run::reconcile_updates(&mut self.update_run, &machines, update_now_ms());
        self.persist_update_run();
        self.found_machines = status.found;
        self.tailscale_note = status.tailscale_note;
        self.tailscale_missing = status.tailscale_missing;
        self.tailscale_state = status.tailscale;
        self.network_status_failed = false;
        self.network_unavailable = false;
        self.network_enabled = status.enabled;
        self.outbox_queued = status.outbox_queued;
        self.machines_loaded = true;
        self.machines_live = true;
        self.machines_problem = None;
    }

    /// A queued machines call dropped unsent (offline /
    /// client stopped): keep refresh stamps FIFO-aligned
    /// with the settles that will arrive. Silent, like
    /// the dropped refresh itself.
    pub fn drop_machine_call(&mut self, action: &MachineAction) {
        if matches!(action, MachineAction::Refresh) {
            self.machines_refresh_stamps.pop_front();
        }
    }

    /// Member facts for the update-run model (v1
    /// `MachineCard` subset). Offline is the presence
    /// word only: a paused/link-down member still
    /// reconciles, as in v1.
    fn update_machines(&self) -> Vec<UpdateMachine> {
        self.machines
            .iter()
            .map(|machine| UpdateMachine {
                id: machine.id.clone(),
                name: machine.name.clone(),
                version: machine.version.clone(),
                offline: machine.status == "Offline",
                update: machine.update.clone(),
                progress_feature: machine.update_progress,
            })
            .collect()
    }

    /// Live load of the persisted update run (v1
    /// `updateRuns.hydrate` from `machine-updates.json`);
    /// arms the write path. A damaged or stale file
    /// restores empty (v1), never a guessed run.
    pub fn load_update_run(&mut self) {
        let path = crate::bundle::app_root().join("machine-updates.json");
        self.load_update_run_from(path);
    }

    fn load_update_run_from(&mut self, path: std::path::PathBuf) {
        let text = std::fs::read_to_string(&path).ok();
        self.update_run = crate::update_run::restore_update_run(text.as_deref(), update_now_ms());
        self.update_run_path = Some(path);
    }

    /// Persist the run (v1 store write). A failed write
    /// is silent and the next change retries (v1); the
    /// in-memory run stands either way.
    fn persist_update_run(&self) {
        let Some(path) = &self.update_run_path else {
            return;
        };
        if let Some(parent) = path.parent() {
            drop(std::fs::create_dir_all(parent));
        }
        drop(std::fs::write(
            path,
            crate::update_run::save_update_run(&self.update_run),
        ));
    }

    /// Updates-section rows (v1 Machines.tsx `Updates`):
    /// the run row while it stands (a restarting machine
    /// shows even offline), else the pre-run Offline /
    /// Ready to update / Check for updates row. A settled
    /// row's version follows the card's newer report.
    pub fn update_paint_rows(&self) -> Vec<UpdateRunRow> {
        let latest = self
            .machines
            .iter()
            .find(|m| m.local)
            .and_then(|m| m.version.as_deref());
        self.machines
            .iter()
            .map(|machine| {
                let held = self
                    .update_run
                    .iter()
                    .find(|row| row.machine_id == machine.id);
                if let Some(row) = held
                    && (machine.online || row.phase == UpdatePhase::Restarting)
                {
                    let mut row = row.clone();
                    if let Some(version) = &machine.version
                        && &row.current_version != version
                        && !row.phase.is_updating()
                    {
                        row.current_version = version.clone();
                    }
                    return row;
                }
                UpdateRunRow {
                    machine_id: machine.id.clone(),
                    name: machine.name.clone(),
                    phase: UpdatePhase::Skipped,
                    current_version: machine.version.clone().unwrap_or_default(),
                    target_version: None,
                    update_id: None,
                    previous_id: None,
                    started_at: 0,
                    text: if !machine.online {
                        "Offline".to_owned()
                    } else if !machine.local
                        && crate::machines_rpc::is_behind(machine.version.as_deref(), latest)
                    {
                        "Ready to update".to_owned()
                    } else {
                        "Check for updates".to_owned()
                    },
                    progress: None,
                }
            })
            .collect()
    }

    /// Whether any painted row came from the run (v1
    /// `hasRun`): the summary then speaks the run, not
    /// the behind count.
    pub fn update_has_run(&self) -> bool {
        self.machines.iter().any(|machine| {
            self.update_run.iter().any(|row| {
                row.machine_id == machine.id
                    && (machine.online || row.phase == UpdatePhase::Restarting)
            })
        })
    }

    /// Members worth renaming (v1 `unnamedMachines`):
    /// every member is renamable here (`canRename:
    /// row.member`), so the filter is the generated-name
    /// test on the card name. Live + network-on only at
    /// paint (v1 paints it above the Machines list, never
    /// on the network-off branch).
    pub fn unnamed_machines(&self) -> Vec<&Machine> {
        if self.names_hint_dismissed {
            return Vec::new();
        }
        self.machines
            .iter()
            .filter(|m| crate::machines_rpc::looks_generated_name(&m.name))
            .collect()
    }

    /// Draft field for one hint row, created on first edit.
    pub fn name_hint_input_mut(&mut self, id: &str) -> &mut TextEdit {
        if !self.name_hint_inputs.iter().any(|(key, _)| key == id) {
            self.name_hint_inputs
                .push((id.to_owned(), TextEdit::default()));
        }
        let pos = self
            .name_hint_inputs
            .iter()
            .position(|(key, _)| key == id)
            .unwrap_or(0);
        &mut self.name_hint_inputs[pos].1
    }

    /// Hint Rename (v1 `save`): trimmed, blank is a no-op,
    /// queues the same `network.rename` as the card; the
    /// fresh status renames the card and the row leaves
    /// the hint. A dropped single-flight press leaves no
    /// busy mark. Refusal settles on the pane problem
    /// (v1 toast; no toast surface here).
    pub fn save_name_hint(&mut self, id: &str) -> bool {
        let name = self
            .name_hint_inputs
            .iter()
            .find(|(key, _)| key == id)
            .map(|(_, edit)| edit.text.trim().to_owned())
            .unwrap_or_default();
        if name.is_empty()
            || !self.queue_machine(MachineAction::Rename {
                machine_id: id.to_owned(),
                name,
            })
        {
            return false;
        }
        self.name_hint_busy = Some(id.to_owned());
        true
    }

    /// Give every member without a letter its first free
    /// candidate and persist the fresh ones (v1
    /// `MachineSet.glyphs()`: assigned letters stand
    /// across renames, new machines take the first free
    /// candidate of their name in id order). Letters of
    /// machines absent from this status stay assigned:
    /// a transient omission must not free a letter and
    /// reshuffle the rest (v1 frees it with the removed
    /// record; named deviation).
    fn assign_machine_glyphs(&mut self) {
        let machines: Vec<(&str, &str)> = self
            .machines
            .iter()
            .map(|machine| (machine.id.as_str(), machine.name.as_str()))
            .collect();
        let (_, fresh) = crate::merged::machine_glyphs(&machines, &self.machine_glyphs);
        if fresh.is_empty() {
            return;
        }
        self.machine_glyphs.extend(fresh);
        self.persist_machine_glyphs();
    }

    /// Live load of the assigned glyph letters; arms
    /// the write path. Missing/damaged = none assigned
    /// (fresh letters are given on the next status).
    pub fn load_machine_glyphs(&mut self) {
        let path = crate::bundle::app_root().join("machine-glyphs.json");
        self.load_machine_glyphs_from(path);
    }

    fn load_machine_glyphs_from(&mut self, path: std::path::PathBuf) {
        if let Ok(text) = std::fs::read_to_string(&path)
            && let Ok(value) = serde_json::from_str::<serde_json::Value>(&text)
            && let Some(map) = value.as_object()
        {
            self.machine_glyphs = map
                .iter()
                .filter_map(|(id, letter)| {
                    let letter = letter.as_str()?.trim();
                    (!id.is_empty() && !letter.is_empty()).then(|| (id.clone(), letter.to_owned()))
                })
                .collect();
        }
        self.machine_glyphs_path = Some(path);
    }

    /// Persist the assigned letters (v1 record save). A
    /// failed write is silent and the next fresh letter
    /// retries; the in-memory letters stand either way.
    fn persist_machine_glyphs(&self) {
        let Some(path) = &self.machine_glyphs_path else {
            return;
        };
        if let Some(parent) = path.parent() {
            drop(std::fs::create_dir_all(parent));
        }
        let sorted: std::collections::BTreeMap<&String, &String> =
            self.machine_glyphs.iter().collect();
        if let Ok(text) = serde_json::to_string(&sorted) {
            drop(std::fs::write(path, text));
        }
    }

    /// Live load of the dismissal (v1
    /// `namesHintDismissed(configDir())`); arms the write
    /// path. Missing/unreadable = not dismissed.
    pub fn load_names_hint(&mut self) {
        let path = crate::bundle::app_root().join("machine-names-hint.json");
        self.load_names_hint_from(path);
    }

    fn load_names_hint_from(&mut self, path: std::path::PathBuf) {
        if let Ok(text) = std::fs::read_to_string(&path)
            && let Ok(value) = serde_json::from_str::<serde_json::Value>(&text)
            && value.get("dismissed").and_then(serde_json::Value::as_bool) == Some(true)
        {
            self.names_hint_dismissed = true;
        }
        self.names_hint_path = Some(path);
    }

    /// "Not now" (v1 `dismiss`): hide now, remember it in
    /// `machine-names-hint.json` beside the other device
    /// prefs. A failed write keeps the choice this run
    /// and names itself (v1 silently re-shows next time;
    /// naming it is this app's settle discipline).
    pub fn dismiss_names_hint(&mut self) {
        self.names_hint_dismissed = true;
        let Some(path) = self.names_hint_path.clone() else {
            return;
        };
        let saved = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| {
                std::fs::write(&path, serde_json::json!({ "dismissed": true }).to_string())
            });
        if let Err(err) = saved {
            self.machines_problem = Some(format!("Couldn’t save the names hint choice: {err}"));
        }
    }

    /// Confirm in the remove dialog (v1 `RemoveDialog`
    /// `remove`): queue `network.remove` with the stolen
    /// flag and the ticked others in member order (v1
    /// filters `others` by its tick map). Live, the dialog
    /// stays open busy until the settle closes it or names
    /// the error inside it; seeded/offline, the rows drop
    /// locally and it closes at once. False when the
    /// single-flight guard drops the press.
    pub fn confirm_remove_machine(&mut self) -> bool {
        let Some(Dialog::RemoveMachine {
            machine_id,
            stolen,
            also_remove,
            ..
        }) = self.dialog.clone()
        else {
            return false;
        };
        let also_remove: Vec<String> = self
            .machines
            .iter()
            .filter(|m| m.id != machine_id && also_remove.contains(&m.id))
            .map(|m| m.id.clone())
            .collect();
        if !self.queue_machine(MachineAction::Remove {
            machine_id: machine_id.clone(),
            stolen,
            also_remove: also_remove.clone(),
        }) {
            return false;
        }
        self.dialog_error = None;
        if !self.machines_live {
            self.machines
                .retain(|m| m.id != machine_id && !also_remove.contains(&m.id));
            self.dialog = None;
        }
        true
    }

    /// Folds one settled machines call. A status answer
    /// replaces the list (and clears any shown code, v1/v2);
    /// an unreadable/refused answer keeps the cache under the
    /// problem line. Only the join's own settle closes the
    /// dialog or clears its guard.
    pub fn apply_machines(
        &mut self,
        action: &MachineAction,
        result: Result<MachineOutcome, String>,
    ) {
        if action.is_mutation() {
            self.machines_busy = false;
        }
        if matches!(action, MachineAction::Join { .. }) {
            self.join_busy = false;
        }
        if matches!(action, MachineAction::Doctor) {
            self.doctor_busy = false;
        }
        if matches!(
            action,
            MachineAction::UpdateAll | MachineAction::RetryUpdate { .. }
        ) {
            self.update_busy = false;
        }
        if matches!(action, MachineAction::Rename { .. }) {
            self.name_hint_busy = None;
        }
        if matches!(action, MachineAction::SetClipboardAuto { .. }) {
            self.clipboard_auto_busy = false;
        }
        if matches!(
            action,
            MachineAction::OutboxRetry { .. } | MachineAction::OutboxCancel { .. }
        ) {
            self.outbox_busy = None;
        }
        // v1 refreshNetwork: a read queued before a push
        // answers older than the push; its status drops
        // (its error still names, below). Mutation answers
        // always apply: they are the newest act's result.
        let stale_read = matches!(action, MachineAction::Refresh)
            && self
                .machines_refresh_stamps
                .pop_front()
                .is_some_and(|seen| seen != self.machines_pushes);
        match result {
            Ok(MachineOutcome::Status(status)) if !stale_read => {
                self.fold_network_status(*status);
                self.machine_code = None;
                self.machine_code_endpoints.clear();
                if matches!(action, MachineAction::Join { .. }) {
                    self.dialog = None;
                    self.dialog_input = TextEdit::default();
                    self.dialog_address = TextEdit::default();
                    self.dialog_error = None;
                }
                if matches!(action, MachineAction::Remove { .. })
                    && matches!(self.dialog, Some(Dialog::RemoveMachine { .. }))
                {
                    self.dialog = None;
                    self.dialog_error = None;
                }
            }
            Ok(MachineOutcome::Status(_)) => {
                // Stale read dropped whole: the push it
                // predates stands, code included.
            }
            Ok(MachineOutcome::Code { code, endpoints }) => {
                self.machine_code = Some(code);
                self.machine_code_endpoints = endpoints;
                self.machines_problem = None;
            }
            Ok(MachineOutcome::Doctor(report)) => {
                self.doctor_report = Some(*report);
                self.machines_problem = None;
            }
            Ok(MachineOutcome::UpdateAll(result)) => {
                // v1 updateRuns.accept: started legacy
                // members read one-shot, skips explain.
                let machines = self.update_machines();
                crate::update_run::accept_updates(&mut self.update_run, &result, &machines);
                self.persist_update_run();
                self.update_error = None;
                self.machines_problem = None;
            }
            Ok(MachineOutcome::RetryUpdate(report)) => {
                // v1 retryMachineUpdate reconciles that
                // machine with the answer as its report.
                if let MachineAction::RetryUpdate { machine_id } = action {
                    let machines: Vec<UpdateMachine> = self
                        .update_machines()
                        .into_iter()
                        .filter(|machine| &machine.id == machine_id)
                        .map(|mut machine| {
                            machine.update = Some((*report).clone());
                            machine
                        })
                        .collect();
                    crate::update_run::reconcile_updates(
                        &mut self.update_run,
                        &machines,
                        update_now_ms(),
                    );
                    self.persist_update_run();
                }
                self.machines_problem = None;
            }
            Ok(MachineOutcome::Outbox(items)) => {
                self.outbox_items = items;
            }
            Ok(MachineOutcome::ClipboardAuto(on)) => {
                self.clipboard_auto = Some(on);
            }
            Ok(MachineOutcome::ClipboardAutoSettled) => {
                // v1 flips the switch only on success.
                if let MachineAction::SetClipboardAuto { allowed, .. } = action {
                    self.clipboard_auto = Some(*allowed);
                }
                self.machines_problem = None;
            }
            Ok(MachineOutcome::ClipboardSent { stored, bytes }) => {
                // v1 success toast, on the notice pill.
                if let MachineAction::ClipboardSend { name, .. } = action {
                    let (title, desc) =
                        crate::machines_rpc::clipboard_sent_notice(name, &stored, bytes);
                    self.notice = Some(format!("{title} · {desc}"));
                }
            }
            Ok(MachineOutcome::ClipboardText(text)) => {
                if text.is_empty() {
                    // v1 info toast; nothing inserts.
                    if let MachineAction::ClipboardPaste { name, .. } = action {
                        self.notice = Some(format!(
                            "{name} has nothing to paste · Its clipboard has no text."
                        ));
                    }
                } else if let MachineAction::ClipboardPaste {
                    terminal_id: Some(terminal_id),
                    ..
                } = action
                {
                    // Terminal Paste from… (v1 pasteFrom):
                    // same paste bytes as local Paste,
                    // into the session the menu opened on.
                    let mode = if self.term.bracketed_paste_of(terminal_id) {
                        crate::terminal::Paste::Bracketed
                    } else {
                        crate::terminal::Paste::Plain
                    };
                    let bytes = crate::terminal::paste_bytes(&text, mode);
                    self.term.send_raw_to(terminal_id, &bytes);
                } else {
                    self.clipboard_paste_pending = Some(text);
                }
            }
            Ok(MachineOutcome::OutboxSettled(_)) => {
                self.machines_problem = None;
                // v1 re-reads the list after retry/cancel.
                self.machines_outbox.push(MachineAction::OutboxList);
            }
            Err(reason) => {
                if matches!(action, MachineAction::Refresh) {
                    // v1 `refreshNetwork` catch: previous
                    // status may still show; method-not-
                    // found is a daemon without the
                    // network (`unavailable`).
                    self.network_status_failed = true;
                    let lower = reason.to_lowercase();
                    if lower.starts_with("method not found") || lower.contains("-32601") {
                        self.network_unavailable = true;
                    }
                }
                if matches!(action, MachineAction::Join { .. })
                    || (matches!(action, MachineAction::Remove { .. })
                        && matches!(self.dialog, Some(Dialog::RemoveMachine { .. })))
                {
                    // v1 keeps the dialog open with the error
                    // inside it (join + remove).
                    self.dialog_error = Some(reason);
                } else if matches!(action, MachineAction::ClipboardStatus) {
                    // v1 `readClipboardAuto` catch: a daemon
                    // without the clipboard reads as off.
                    self.clipboard_auto = Some(false);
                } else if let MachineAction::ClipboardSend { name, .. } = action {
                    // v1 error toast, not the pane problem.
                    self.notice = Some(format!("Unable to send the clipboard to {name}: {reason}"));
                } else if let MachineAction::ClipboardPaste { name, .. } = action {
                    self.notice = Some(format!("Unable to paste from {name}: {reason}"));
                } else if matches!(action, MachineAction::UpdateAll) {
                    // v1: the Updates summary line, not
                    // the pane problem; checking rows fail
                    // actionable (`updateRuns.fail`).
                    let ids: Vec<String> = self.machines.iter().map(|m| m.id.clone()).collect();
                    crate::update_run::fail_updates(&mut self.update_run, &ids);
                    self.persist_update_run();
                    self.update_error = Some(reason);
                } else if let MachineAction::RetryUpdate { machine_id } = action {
                    // v1 toastProblem on the retry; the row
                    // fails actionable.
                    crate::update_run::fail_updates(
                        &mut self.update_run,
                        std::slice::from_ref(machine_id),
                    );
                    self.persist_update_run();
                    self.notice = Some(format!("Unable to retry the update: {reason}"));
                } else if matches!(action, MachineAction::OutboxList) {
                    // v1 `loadOutbox` catch: a daemon without
                    // the outbox paints nothing waiting; the
                    // cached list stands, no problem line.
                } else {
                    self.machines_problem = Some(reason);
                }
            }
        }
    }

    /// Seeded scene data, clearly scene-only: tasks across the
    /// v1 statuses, a second offline machine, a shell session.
    pub fn seed_scene(&mut self) {
        let task = |key: &str,
                    title: &str,
                    status: TaskStatus,
                    priority: usize,
                    project: &str,
                    when: &str| Task {
            id: String::new(),
            key: key.to_owned(),
            title: title.to_owned(),
            status,
            priority,
            project_id: String::new(),
            project: project.to_owned(),
            when: when.to_owned(),
            body: String::new(),
            criteria: Vec::new(),
            revision: 0,
            rank: 0.0,
            created_at: String::new(),
            updated_at: String::new(),
            status_changed_at: String::new(),
            note_ids: Vec::new(),
            source_note_id: None,
            pending_followup: None,
            run: None,
        };
        self.tasks_seeded = true;
        self.tasks = vec![
            task(
                "ALP-14",
                "Backfill rollout order for the nullable column",
                TaskStatus::Running,
                2,
                "Alpha Service",
                "2w",
            ),
            task(
                "ALP-13",
                "Review the webhook retry diff",
                TaskStatus::NeedsReview,
                1,
                "Alpha Service",
                "2w",
            ),
            task(
                "BET-7",
                "Offline queue drains twice after rotation",
                TaskStatus::Todo,
                2,
                "Beta Mobile",
                "2w",
            ),
            task(
                "BET-6",
                "Photo picker crash on large libraries",
                TaskStatus::Todo,
                3,
                "Beta Mobile",
                "2w",
            ),
            task(
                "GAM-3",
                "Spike: on-device summarization budget",
                TaskStatus::Inbox,
                0,
                "Gamma Experiments With A Long Project Name",
                "2w",
            ),
            task(
                "ALP-11",
                "Pin the p99 dashboard link in the runbook",
                TaskStatus::Done,
                4,
                "Alpha Service",
                "2w",
            ),
        ];
        if let Some(first) = self.tasks.first_mut() {
            first.body = "Start with the nullable column, then the compare-and-swap, and only then the backfill, so every step can be rolled back on its own.".to_owned();
            first.criteria = vec![
                ("Nullable column ships behind the flag".to_owned(), true),
                (
                    "Compare-and-swap lands with the regression test".to_owned(),
                    true,
                ),
                ("Backfill runs in batches of 5k".to_owned(), false),
            ];
        }
        // Seeded ranks keep the painted order under manual
        // ordering (rank, then key): BET-7 before BET-6.
        for (i, task) in self.tasks.iter_mut().enumerate() {
            task.rank = (f64::from(u32::try_from(i).unwrap_or(u32::MAX)) + 1.0) * 1024.0;
        }
        self.machines = vec![
            Machine {
                id: "seed-self".to_owned(),
                name: "This computer".to_owned(),
                detail: "Running Koko".to_owned(),
                status: "Online".to_owned(),
                online: true,
                local: true,
                paused: false,
                version: None,
                update: None,
                update_progress: false,
                online_ratio_7d: None,
            },
            Machine {
                id: "seed-studio".to_owned(),
                name: "Studio Mac".to_owned(),
                detail: "Offline · last seen 2h ago".to_owned(),
                status: "Offline".to_owned(),
                online: false,
                local: false,
                paused: false,
                version: None,
                update: None,
                update_progress: false,
                online_ratio_7d: None,
            },
        ];
        self.machines_loaded = true;
        self.term.seed(vec![
            "grope@this-computer alpha-service % git status --short".to_owned(),
            " M src/payments/webhook.rs".to_owned(),
            " M tests/webhook_retry.rs".to_owned(),
            "grope@this-computer alpha-service % cargo test webhook".to_owned(),
            "running 14 tests".to_owned(),
            "test result: ok. 14 passed; 0 failed; finished in 1.82s".to_owned(),
        ]);
    }

    /// Seeded find page for the find scene: the two
    /// `threads.find` hits the r5 fakedaemon seed serves
    /// v1 for `compare-and-swap` (xtask `seed_r5`), so the
    /// scene paints the ref rows instead of folding the
    /// seeded transcript (three local matches, no dates).
    /// Scene-only, like `seed_scene`; editing the query
    /// drops back to the local fold.
    pub fn seed_find(&mut self) {
        let hit = |seq: i64, snippet: &str, at: &str| FindHit {
            seq,
            item_id: None,
            part: "message".to_owned(),
            snippet: snippet.to_owned(),
            role: Some("assistant".to_owned()),
            at: Some(at.to_owned()),
        };
        self.find = Load::Ready(FindPage {
            hits: vec![
                hit(
                    41,
                    "Make order apply a compare-and-swap on the row version",
                    "2026-12-09T09:14:00Z",
                ),
                hit(
                    43,
                    "the compare-and-swap is what makes the retry safe",
                    "2026-12-09T09:15:00Z",
                ),
            ],
            truncated: false,
            total: Some(2),
        });
        self.find_key = Some((
            self.find_thread.clone(),
            "compare-and-swap".to_owned(),
            String::new(),
            String::new(),
        ));
        self.find_searched = "compare-and-swap".to_owned();
        self.publish_find_target();
    }

    /// Queues a list re-read (Try again / problem retry),
    /// deduped while one is already queued or out. A failed
    /// first load keeps its error until the answer lands, so
    /// Try again paints busy instead of flashing back to
    /// "Loading tasks…" (v1 `refreshTasks`).
    pub fn queue_task_list(&mut self) {
        if self.tasks_seeded || self.task_loading {
            return;
        }
        if self.task_loaded {
            self.task_error = None;
        }
        self.task_loading = true;
        self.task_outbox.push(TaskCall::List {
            all_machines: self.task_all_machines,
        });
    }

    /// Folds the stored hints pref once, on first live
    /// proof (a list answer or its failure): v1 reads
    /// `koko.tasks.prefs:local` at startup, but this file
    /// cannot hook startup (main-owned), and seeded scenes
    /// must keep the default. Missing/unreadable = default
    /// true, never an error surface (v1 persist load).
    fn load_task_hints_once(&mut self) {
        if self.task_hints_loaded || self.tasks_seeded {
            return;
        }
        self.task_hints_loaded = true;
        let path = crate::bundle::app_root().join("task-prefs.json");
        if let Ok(text) = std::fs::read_to_string(path)
            && let Ok(value) = serde_json::from_str::<serde_json::Value>(&text)
        {
            if let Some(show) = task_hints_pref(&value) {
                self.task_show_hints = show;
            }
            // v1 `koko.tasks.allMachines`, read at startup
            // there; here the first list answer folds it
            // and `apply_task_list` re-reads merged.
            if let Some(all) = value
                .get("allMachines")
                .and_then(serde_json::Value::as_bool)
            {
                self.task_all_machines = all;
            }
            // v1 `readTaskPrefs`: ordering oneOf, flags only
            // real booleans, junk keeps the default.
            if let Some(word) = value.get("ordering").and_then(serde_json::Value::as_str) {
                self.task_ordering = TaskOrdering::from_wire(word);
            }
            if let Some(show) = value.get("showDone").and_then(serde_json::Value::as_bool) {
                self.task_show_done = show;
            }
            if let Some(show) = value
                .get("showCanceled")
                .and_then(serde_json::Value::as_bool)
            {
                self.task_show_canceled = show;
            }
        }
    }

    /// v1 `setAllMachines`: persist, close the open task
    /// and clear the selection (ids are per-machine), and
    /// re-read the list merged or local.
    pub fn set_task_all_machines(&mut self, on: crate::settings::On) {
        let on = on == crate::settings::On::Yes;
        if self.task_all_machines == on {
            return;
        }
        self.task_all_machines = on;
        self.task_open = None;
        self.task_selected.clear();
        self.task_anchor = None;
        if !on {
            self.task_federation_footer = None;
        }
        self.persist_task_prefs();
        // A list already out was read the old way; queue
        // the re-read behind it rather than deduping away.
        self.task_loading = false;
        self.queue_task_list();
    }

    /// v1 `prefs({ showHints: false })` (Hide hints).
    pub fn hide_task_hints(&mut self) {
        self.task_show_hints = false;
        self.persist_task_prefs();
    }

    /// v1 DisplayMenu "Order by" pick (the inline row
    /// cycles in menu order, the stand-in pattern here).
    pub fn cycle_task_ordering(&mut self) {
        self.task_ordering = self.task_ordering.next();
        self.persist_task_prefs();
    }

    /// v1 DisplayMenu "Show done" toggle.
    pub fn toggle_task_show_done(&mut self) {
        self.task_show_done = !self.task_show_done;
        self.persist_task_prefs();
    }

    /// v1 DisplayMenu "Show canceled" toggle.
    pub fn toggle_task_show_canceled(&mut self) {
        self.task_show_canceled = !self.task_show_canceled;
        self.persist_task_prefs();
    }

    /// v1 DisplayMenu "Show keyboard hints" toggle.
    pub fn toggle_task_hints(&mut self) {
        self.task_show_hints = !self.task_show_hints;
        self.persist_task_prefs();
    }

    /// Paint already flipped; persist device-locally
    /// (never a daemon call). A failed write keeps the
    /// choice this run and names itself in the problem
    /// line instead of pretending it stuck.
    fn persist_task_prefs(&mut self) {
        if self.tasks_seeded {
            return;
        }
        let show = self.task_show_hints;
        let all = self.task_all_machines;
        let ordering = self.task_ordering.wire();
        let done = self.task_show_done;
        let canceled = self.task_show_canceled;
        // A hand-set choice wins over a stored one a later
        // list answer would fold.
        self.task_hints_loaded = true;
        let root = crate::bundle::app_root();
        let saved = std::fs::create_dir_all(&root).and_then(|()| {
            std::fs::write(
                root.join("task-prefs.json"),
                serde_json::json!({
                    "showHints": show,
                    "allMachines": all,
                    "ordering": ordering,
                    "showDone": done,
                    "showCanceled": canceled,
                })
                .to_string(),
            )
        });
        if let Err(err) = saved {
            self.task_problem = Some(format!("Couldn’t save the task preferences: {err}"));
        }
    }

    /// A send settled: persist its choices snapshot under
    /// its project key (v1 `save(SEND_KEY, …)` after the
    /// answer). Seeded scenes never write; a failed write
    /// names itself instead of pretending it stuck.
    fn save_send_prefs(&mut self, key: &str, prefs: &TaskSendPrefs) {
        if self.tasks_seeded {
            return;
        }
        if let Err(err) = save_task_send_prefs(&crate::bundle::app_root(), key, prefs) {
            self.task_problem = Some(format!("Couldn’t save the send choices: {err}"));
        }
    }

    /// The open task's id, so a replace/upsert keeps the
    /// detail on the same task across reordering.
    fn open_task_id(&self) -> Option<String> {
        self.task_open
            .and_then(|i| self.tasks.get(i))
            .map(|task| task.id.clone())
            .filter(|id| !id.is_empty())
    }

    fn reopen(&mut self, id: Option<String>) {
        if let Some(id) = id {
            self.task_open = self.tasks.iter().position(|task| task.id == id);
        }
    }

    /// Selection identities that no longer name a row drop
    /// (v1 prunes `selected` to tasks still shown/known).
    fn prune_task_selection(&mut self) {
        let known: Vec<String> = self.tasks.iter().map(task_ident).collect();
        self.task_selected.retain(|sel| known.contains(sel));
        if self
            .task_anchor
            .as_ref()
            .is_some_and(|anchor| !known.contains(anchor))
        {
            self.task_anchor = None;
        }
    }

    /// `tasks.items.list` answered: replace (v1). Paint
    /// order inside a group is `visible_tasks` sorting by
    /// the ordering pref, never vec order, so an external
    /// reorder folded by `tasks.items.changed` repaints
    /// in its new slot (v1 re-sorts every render).
    pub fn apply_task_list(&mut self, tasks: Vec<Task>, footer: Option<String>) {
        let prefs_were_loaded = self.task_hints_loaded;
        self.load_task_hints_once();
        let open = self.open_task_id();
        self.tasks = tasks;
        self.prune_task_selection();
        self.task_loaded = true;
        self.task_loading = false;
        self.task_error = None;
        self.task_federation_footer = if self.task_all_machines { footer } else { None };
        self.reopen(open);
        // The stored all-machines pref folded on this first
        // answer, after the connect read already went out
        // local: re-read merged once (v1 reads the pref
        // before its first refresh).
        if !prefs_were_loaded && self.task_all_machines && !self.tasks_seeded {
            self.queue_task_list();
        }
    }

    /// One task upsert (create/update/restore settle, v1
    /// `upsert`): a stale answer never overwrites a fresher
    /// row (revision, then `updated_at`).
    pub fn apply_task(&mut self, task: Task) {
        if let Some(old) = self.tasks.iter_mut().find(|row| row.id == task.id) {
            if old.revision > task.revision
                || (old.revision == task.revision && old.updated_at > task.updated_at)
            {
                return;
            }
            *old = task;
        } else {
            self.tasks.push(task);
        }
    }

    /// `tasks.items.changed` fold (v1 `change`): upsert or
    /// delete, same freshness guard (`>=` on the tiebreak,
    /// as v1's notification fold).
    pub fn apply_task_changed(&mut self, task: Option<Task>, deleted_id: Option<String>) {
        if self.tasks_seeded {
            return;
        }
        if let Some(id) = deleted_id {
            let open = self.open_task_id();
            self.tasks.retain(|row| row.id != id);
            self.task_selected.retain(|sel| sel != &id);
            if open.as_deref() == Some(id.as_str()) {
                self.task_open = None;
            } else {
                self.reopen(open);
            }
        }
        if let Some(task) = task {
            match self.tasks.iter_mut().find(|row| row.id == task.id) {
                Some(old)
                    if task.revision > old.revision
                        || (task.revision == old.revision && task.updated_at >= old.updated_at) =>
                {
                    *old = task;
                }
                Some(_) => {}
                None => self.tasks.push(task),
            }
        }
    }

    /// Move one row in the vec to its dropped slot: before
    /// the named neighbour, else after the last row of the
    /// target status, else the end. Open/focused indices
    /// follow their task across the move.
    fn reposition_task(&mut self, ident: &str, status: TaskStatus, before: Option<&str>) {
        let Some(from) = self.tasks.iter().position(|t| task_ident(t) == ident) else {
            return;
        };
        let open = self
            .task_open
            .and_then(|i| self.tasks.get(i))
            .map(task_ident);
        let focused = self
            .task_focused
            .and_then(|i| self.tasks.get(i))
            .map(task_ident);
        let mut row = self.tasks.remove(from);
        row.status = status;
        if self.tasks_seeded {
            // Paint sorts by rank (v1), so a seeded move
            // must land a rank in the slot too (v1
            // placeAt/rankBetween); live rows keep the
            // daemon's answered rank.
            let mut group: Vec<&Task> = self.tasks.iter().filter(|t| t.status == status).collect();
            group.sort_by(|a, b| task_order_cmp(a, b, TaskOrdering::Manual));
            let slot = before
                .and_then(|b| group.iter().position(|t| task_ident(t) == b))
                .unwrap_or(group.len());
            let previous = slot.checked_sub(1).and_then(|i| group.get(i));
            let next = group.get(slot);
            row.rank = match (previous, next) {
                (None, None) => 0.0,
                (None, Some(next)) => next.rank - 1024.0,
                (Some(previous), None) => previous.rank + 1024.0,
                (Some(previous), Some(next)) => (previous.rank + next.rank) / 2.0,
            };
        }
        let at = before
            .and_then(|b| self.tasks.iter().position(|t| task_ident(t) == b))
            .or_else(|| {
                self.tasks
                    .iter()
                    .rposition(|t| t.status == status)
                    .map(|i| i + 1)
            })
            .unwrap_or(self.tasks.len());
        self.tasks.insert(at, row);
        if let Some(open) = open {
            self.task_open = self.tasks.iter().position(|t| task_ident(t) == open);
        }
        if let Some(focused) = focused {
            self.task_focused = self.tasks.iter().position(|t| task_ident(t) == focused);
        }
    }

    /// A queued call settled ok. Create clears+closes
    /// quick-add (v1 submit); delete drops the row and
    /// offers Undo; restore upserts via `apply_task` first.
    pub fn apply_task_settled(
        &mut self,
        call: &TaskCall,
        task: Option<Task>,
        batch: Option<TaskBatchSettle>,
    ) {
        match call {
            TaskCall::List { .. } => {
                // Rows arrive via apply_task_list; a bare
                // settle only clears the busy flag.
                self.task_loading = false;
            }
            TaskCall::Create { .. } => {
                self.task_creating = false;
                if let Some(task) = task {
                    self.apply_task(task);
                }
                self.task_quick = TextEdit::default();
                self.task_quick_open = false;
                self.task_quick_scope_open = false;
                self.task_problem = None;
            }
            TaskCall::SetStatus { .. }
            | TaskCall::SetPriority { .. }
            | TaskCall::SetTitle { .. }
            | TaskCall::SetBody { .. }
            | TaskCall::Restore { .. } => {
                self.clear_content_inflight(call);
                if let Some(task) = task {
                    self.apply_task(task);
                }
                self.task_problem = None;
                if let TaskCall::Restore { id } = call {
                    self.task_deleted.retain(|gone| gone != id);
                }
            }
            TaskCall::Move {
                id,
                status,
                before_id,
            } => {
                // The answered row carries the new rank;
                // the vec repositions to match, since paint
                // order inside a group is vec order here
                // (v1 re-sorts by rank every render).
                if let Some(task) = task {
                    self.apply_task(task);
                }
                self.reposition_task(id, *status, before_id.as_deref());
                self.task_problem = None;
            }
            TaskCall::Delete { id } => {
                let open = self.open_task_id();
                self.tasks.retain(|row| row.id != *id);
                if open.as_deref() == Some(id.as_str()) {
                    self.task_open = None;
                } else {
                    self.reopen(open);
                }
                self.task_selected.retain(|sel| sel != id);
                if !self.task_deleted.contains(id) {
                    self.task_deleted.push(id.clone());
                }
                self.task_problem = None;
            }
            TaskCall::Send {
                key,
                prefs_key,
                prefs,
                ..
            } => {
                // v1: upsert, toast "{key} started" (its Open
                // action is owed — no toast surface here),
                // composer closes, draft clears.
                if let Some(task) = task {
                    self.apply_task(task);
                }
                self.task_run_busy = false;
                self.task_run_open = None;
                self.task_run_draft = TextEdit::default();
                self.task_problem = None;
                // After the clear, so a failed save names
                // itself instead of being wiped by settle.
                self.save_send_prefs(prefs_key, prefs);
                self.notice = Some(format!("{key} started"));
            }
            TaskCall::SendBatch {
                prefs_key, prefs, ..
            } => {
                // v1: upsert each started row, toast
                // "{n} tasks started" with the skipped
                // reasons as its description, selection
                // becomes the skipped ids, composer closes.
                // (Toast Open action owed, as single send.)
                let settle = batch.unwrap_or(TaskBatchSettle {
                    started: Vec::new(),
                    skipped: Vec::new(),
                });
                let skipped: Vec<String> = settle
                    .skipped
                    .iter()
                    .map(|(id, reason)| {
                        let key = self
                            .tasks
                            .iter()
                            .find(|row| &row.id == id)
                            .map_or(id.as_str(), |row| row.key.as_str());
                        format!("{key}: {reason}")
                    })
                    .collect();
                let started = settle.started.len();
                for task in settle.started {
                    self.apply_task(task);
                }
                self.task_selected = settle.skipped.iter().map(|(id, _)| id.clone()).collect();
                self.task_run_busy = false;
                self.task_run_batch.clear();
                self.task_batch_chip = None;
                self.task_run_combined = false;
                self.task_run_draft = TextEdit::default();
                self.task_problem = None;
                self.save_send_prefs(prefs_key, prefs);
                self.notice = Some(if skipped.is_empty() {
                    format!("{started} tasks started")
                } else {
                    format!("{started} tasks started · {}", skipped.join("; "))
                });
            }
            TaskCall::Followup {
                run_number,
                live,
                pending_before,
                ..
            } => {
                // v1 toast copy keys off `sent_to`, which the
                // settle seam (Option<Task>) cannot carry
                // without touching main.rs; a saved follow-up
                // is exactly the answer whose
                // `pending_followup` grew past what the call
                // saw before sending.
                let saved = task.as_ref().is_some_and(|task| {
                    task.pending_followup.as_deref() != pending_before.as_deref()
                        && task
                            .pending_followup
                            .as_deref()
                            .is_some_and(|text| !text.trim().is_empty())
                });
                if let Some(task) = task {
                    self.apply_task(task);
                }
                self.task_run_busy = false;
                self.task_run_open = None;
                self.task_run_draft = TextEdit::default();
                self.task_problem = None;
                self.notice = Some(if saved {
                    "Saved for the next run".to_owned()
                } else if *live {
                    format!("Queued for Run {run_number}")
                } else {
                    format!("Sent to Run {run_number}")
                });
            }
        }
    }

    /// A queued call failed: nothing painted as done. List
    /// keeps prior rows (problem line) or the LoadFailure
    /// state; create keeps the quick-add draft (v1 restores
    /// the title); mutations name the failure inline.
    pub fn apply_task_failed(&mut self, call: &TaskCall, failure: TaskFailure) {
        // A failed title/body save keeps the typed edits
        // (v1 autosave): the saved snapshot falls back to
        // the row's values, so the buffers read dirty again
        // and the next blur/Enter retries; no auto-retry.
        if matches!(call, TaskCall::SetTitle { .. } | TaskCall::SetBody { .. }) {
            self.clear_content_inflight(call);
            if let Some(task) = self.task_edit_index().and_then(|i| self.tasks.get(i)) {
                self.task_edit_saved = (task.title.clone(), split_criteria(&task.body).0);
            }
        }
        match call {
            TaskCall::List { .. } => {
                self.load_task_hints_once();
                self.task_loading = false;
                self.task_error = Some(failure);
            }
            TaskCall::Create { .. } => {
                self.task_creating = false;
                self.task_problem = Some(failure.sentence(&call.action()));
            }
            TaskCall::Send { .. } | TaskCall::SendBatch { .. } | TaskCall::Followup { .. } => {
                // Composer stays open with its draft (v1 send
                // failure keeps the typed prompt).
                self.task_run_busy = false;
                self.task_problem = Some(failure.sentence(&call.action()));
            }
            _ => {
                self.task_problem = Some(failure.sentence(&call.action()));
            }
        }
    }

    /// Clear the content in-flight mark a settled/failed
    /// title/body call held.
    fn clear_content_inflight(&mut self, call: &TaskCall) {
        let id = match call {
            TaskCall::SetTitle { id, .. } | TaskCall::SetBody { id, .. } => Some(id.as_str()),
            _ => None,
        };
        if id.is_some() && self.task_content_inflight.as_deref() == id {
            self.task_content_inflight = None;
        }
    }

    /// Seed/refresh the detail edit buffers from the open
    /// task (tick): a newly opened task seeds both fields,
    /// an external change reseeds a clean buffer (the
    /// description not while it is being typed in, v1),
    /// and a deferred field commits once the in-flight
    /// content call has settled and focus has left.
    /// Row the edit buffers belong to, open or not (a
    /// deferred commit flushes after the detail closes,
    /// v1 autosave flush on unmount).
    fn task_edit_index(&self) -> Option<usize> {
        let ident = self.task_edit_for.as_deref()?;
        self.tasks.iter().position(|task| task_ident(task) == ident)
    }

    pub fn sync_task_edit(&mut self) -> bool {
        let Some(task) = self.task_open.and_then(|i| self.tasks.get(i)) else {
            self.task_edit_focus = None;
            if self.task_content_inflight.is_none()
                && let Some(field) = self.task_edit_deferred.take()
            {
                self.commit_task_field(field);
                return true;
            }
            // A dirty buffer is an in-memory draft: it
            // survives closing and reseeds nothing on
            // reopen (persisted draft owed, docs/tasks-r50).
            let dirty = self.task_title_edit.text != self.task_edit_saved.0
                || self.task_desc_edit.text != self.task_edit_saved.1;
            if self.task_edit_deferred.is_none() && !dirty && self.task_edit_for.is_some() {
                self.task_edit_for = None;
                return true;
            }
            return false;
        };
        let ident = task_ident(task);
        let title = task.title.clone();
        let desc = split_criteria(&task.body).0;
        if self.task_edit_for.as_deref() != Some(ident.as_str()) {
            self.task_title_edit = TextEdit::new(&title);
            self.task_desc_edit = TextEdit::new(&desc);
            self.task_edit_saved = (title, desc);
            self.task_edit_for = Some(ident);
            self.task_edit_focus = None;
            self.task_edit_deferred = None;
            return true;
        }
        let mut changed = false;
        if self.task_title_edit.text == self.task_edit_saved.0 && title != self.task_edit_saved.0 {
            self.task_title_edit = TextEdit::new(&title);
            self.task_edit_saved.0 = title;
            changed = true;
        }
        if self.task_edit_focus != Some(TaskEditField::Description)
            && self.task_desc_edit.text == self.task_edit_saved.1
            && desc != self.task_edit_saved.1
        {
            self.task_desc_edit = TextEdit::new(&desc);
            self.task_edit_saved.1 = desc;
            changed = true;
        }
        if self.task_content_inflight.is_none()
            && self.task_edit_focus.is_none()
            && let Some(field) = self.task_edit_deferred.take()
        {
            self.commit_task_field(field);
            changed = true;
        }
        changed
    }

    /// Commit both edit fields (blur / title Enter, v1
    /// flush): title first, one revision-guarded call at
    /// a time, the other field deferred behind it.
    pub fn commit_task_edit(&mut self) {
        self.commit_task_field(TaskEditField::Title);
        self.commit_task_field(TaskEditField::Description);
    }

    /// Title Escape (v1 `TitleField`): the saved title
    /// comes back, nothing is sent.
    pub fn revert_task_title(&mut self) {
        self.task_title_edit = TextEdit::new(&self.task_edit_saved.0);
    }

    fn commit_task_field(&mut self, field: TaskEditField) {
        let Some(i) = self.task_edit_index() else {
            return;
        };
        let title = normalize_task_title(&self.task_title_edit.text);
        if field == TaskEditField::Title && title != self.task_title_edit.text {
            self.task_title_edit = TextEdit::new(&title);
        }
        let desc = self.task_desc_edit.text.clone();
        let body = compose_task_body(&desc, &self.tasks[i].criteria);
        let saved_body = compose_task_body(&self.task_edit_saved.1, &self.tasks[i].criteria);
        let dirty = match field {
            TaskEditField::Title => title != self.task_edit_saved.0,
            TaskEditField::Description => body != saved_body,
        };
        if !dirty {
            return;
        }
        if self.tasks_seeded || self.tasks[i].id.is_empty() {
            match field {
                TaskEditField::Title => {
                    self.tasks[i].title.clone_from(&title);
                    self.task_edit_saved.0 = title;
                }
                TaskEditField::Description => {
                    self.tasks[i].criteria = split_criteria(&body).1;
                    self.tasks[i].body = body;
                    self.task_edit_saved.1 = desc;
                }
            }
            return;
        }
        let id = self.tasks[i].id.clone();
        if self.task_content_inflight.as_deref() == Some(id.as_str()) {
            self.task_edit_deferred = Some(field);
            return;
        }
        let expected_revision = self.tasks[i].revision;
        self.task_problem = None;
        self.task_content_inflight = Some(id.clone());
        match field {
            TaskEditField::Title => {
                self.task_edit_saved.0.clone_from(&title);
                self.task_outbox.push(TaskCall::SetTitle {
                    id,
                    title,
                    expected_revision,
                });
            }
            TaskEditField::Description => {
                self.task_edit_saved.1 = desc;
                self.task_outbox.push(TaskCall::SetBody {
                    id,
                    body,
                    expected_revision,
                });
            }
        }
    }
}

/// Stored `showHints` (v1 `readTaskPrefs` flag rule): only
/// a real boolean counts, anything else keeps the default.
fn task_hints_pref(value: &serde_json::Value) -> Option<bool> {
    value.get("showHints").and_then(serde_json::Value::as_bool)
}

/// One checklist line of a task body (v1 acceptance
/// criteria): `- [ ] text` / `- [x] text`, indent allowed.
fn criterion_line(line: &str) -> Option<(bool, &str)> {
    let rest = line.trim_start().strip_prefix("- [")?;
    let (done, rest) = match rest.strip_prefix(" ] ") {
        Some(rest) => (false, rest),
        None => (
            true,
            rest.strip_prefix("x] ")
                .or_else(|| rest.strip_prefix("X] "))?,
        ),
    };
    Some((done, rest.trim()))
}

/// Splits a live task body into prose + criteria for the
/// detail paint (seeded rows carry them pre-split).
pub fn split_criteria(body: &str) -> (String, Vec<(String, bool)>) {
    let mut prose: Vec<&str> = Vec::new();
    let mut criteria = Vec::new();
    for line in body.lines() {
        match criterion_line(line) {
            Some((done, text)) => criteria.push((text.to_owned(), done)),
            None => prose.push(line),
        }
    }
    (prose.join("\n").trim().to_owned(), criteria)
}

/// Body recomposed from an edited description + the
/// criteria (v1 `composeTaskBody`, minus criterion
/// `extra` lines this client does not model): trimmed
/// prose, blank line, checklist, trailing newline; empty
/// criteria drop, an empty body stays empty.
pub fn compose_task_body(description: &str, criteria: &[(String, bool)]) -> String {
    let mut parts: Vec<String> = Vec::new();
    let text = description.trim();
    if !text.is_empty() {
        parts.push(text.to_owned());
    }
    let items: Vec<String> = criteria
        .iter()
        .filter(|(text, _)| !text.trim().is_empty())
        .map(|(text, done)| format!("- [{}] {}", if *done { "x" } else { " " }, text.trim()))
        .collect();
    if !items.is_empty() {
        parts.push(items.join("\n"));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!("{}\n", parts.join("\n\n"))
    }
}

/// Title as committed (v1 `TitleField` commit): every
/// whitespace run collapses to one space, ends trimmed.
pub fn normalize_task_title(title: &str) -> String {
    title.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Body with the `index`-th criterion flipped, for the
/// revision-guarded update. `None` when it does not exist.
pub fn toggle_criterion(body: &str, index: usize) -> Option<String> {
    let mut seen = 0;
    let mut out: Vec<String> = Vec::new();
    for line in body.lines() {
        match criterion_line(line) {
            Some((done, text)) if seen == index => {
                seen += 1;
                out.push(format!("- [{}] {text}", if done { " " } else { "x" }));
            }
            Some(_) => {
                seen += 1;
                out.push(line.to_owned());
            }
            None => out.push(line.to_owned()),
        }
    }
    (seen > index).then(|| out.join("\n"))
}

/// RFC 3339 to epoch seconds (the daemon's timestamps);
/// `None` on anything else, never a guessed date.
pub(crate) fn rfc3339_secs(iso: &str) -> Option<i64> {
    let bytes = iso.as_bytes();
    if bytes.len() < 20 || bytes[4] != b'-' || bytes[7] != b'-' || bytes[10] != b'T' {
        return None;
    }
    let num = |from: usize, len: usize| -> Option<i64> { iso.get(from..from + len)?.parse().ok() };
    let (year, month, day) = (num(0, 4)?, num(5, 2)?, num(8, 2)?);
    let (hour, minute, second) = (num(11, 2)?, num(14, 2)?, num(17, 2)?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 {
        return None;
    }
    // Zone: `Z`, or `±HH:MM` after optional fractional secs.
    let tail = &iso[19..];
    let offset = if tail == "Z" || tail.starts_with(".") && tail.ends_with('Z') {
        0
    } else {
        let zone = tail.rfind(['+', '-'])?;
        let (sign, zone) = if tail.as_bytes()[zone] == b'-' {
            (-1, &tail[zone + 1..])
        } else {
            (1, &tail[zone + 1..])
        };
        let (zh, zm) = zone.split_once(':')?;
        sign * (zh.parse::<i64>().ok()? * 3600 + zm.parse::<i64>().ok()? * 60)
    };
    // Days from civil (Howard Hinnant's algorithm).
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + hour * 3600 + minute * 60 + second - offset)
}

/// v1 `relativeTime(created_at)`: now / Nm / Nh / Nd / Nw,
/// then a short date. Unparseable paints empty (v1).
pub fn relative_when(created_at: &str, now_secs: i64) -> String {
    let Some(at) = rfc3339_secs(created_at) else {
        return String::new();
    };
    let secs = (now_secs - at).max(0);
    if secs < 45 {
        return "now".to_owned();
    }
    let minutes = (secs + 30) / 60;
    if minutes < 60 {
        return format!("{minutes}m");
    }
    let hours = (minutes + 30) / 60;
    if hours < 24 {
        return format!("{hours}h");
    }
    let days = (hours + 12) / 24;
    if days < 7 {
        return format!("{days}d");
    }
    let weeks = (days + 3) / 7;
    if weeks < 5 {
        return format!("{weeks}w");
    }
    // v1 falls back to a locale short date ("Dec 23"); the
    // month/day are already in the wire string.
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let month: usize = created_at
        .get(5..7)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let day: u32 = created_at
        .get(8..10)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    format!("{} {day}", MONTHS[(month - 1).min(11)])
}

/// Small secondary button (v1 kit Button sm).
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
        .press_fill(t.wash(0.12))
        .on_press(on_press)
        .child(label(text, 13.0, 500.0, t.text))
}

/// Primary button (v1 kit Button primary: ink fill).
fn primary(key: &str, text: &str, t: Tokens, on_press: impl Fn(&mut State) + 'static) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(32.0)
        .items_center()
        .px(14.0)
        .radius(8.0)
        .fill(t.text)
        .hover(t.dim(0.85))
        .on_press(on_press)
        .child(label(text, 13.5, 500.0, t.composer))
}

/// Ghost button (v1 kit Button ghost).
pub(crate) fn ghost(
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
        .px(10.0)
        .radius(7.0)
        .hover(t.wash(0.05))
        .on_press(on_press)
        .child(label(text, 13.0, 400.0, t.dim(0.8)))
}

/// History panel toggle state (Failures on/off; the
/// scope button is never on, its label carries the state).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HistoryToggle {
    On,
    Off,
}

/// History panel toggle (v1 kit Button sm; Failures is
/// primary while on, ghost otherwise).
fn history_btn(
    key: &str,
    text: &str,
    toggle: HistoryToggle,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let on = toggle == HistoryToggle::On;
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .a11y_selected(on)
        .h(28.0)
        .items_center()
        .px(10.0)
        .radius(7.0)
        .fill(if on { t.wash(0.09) } else { Color::TRANSPARENT })
        .hover(t.wash(0.05))
        .on_press(on_press)
        .child(label(
            text,
            13.0,
            400.0,
            if on { t.text } else { t.dim(0.8) },
        ))
}

/// 24px icon button, glyph 15 (kit sm).
fn icon_btn(
    key: &str,
    glyph: &'static Icon,
    name: &str,
    t: Tokens,
    color: Color,
    disc: Option<Color>,
    on_press: impl Fn(&mut State, &mut rune::Tx) + 'static,
) -> El {
    let btn = el()
        .key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .size(24.0, 24.0)
        .radius(6.0)
        .center()
        .hover(t.wash(0.05))
        .press_fill(t.wash(0.08))
        .on_press(on_press);
    match disc {
        // v1 find close: white glyph on a 12px pink disc
        // (b482d8f ref: disc x1230-1241, y70-81).
        Some(fill) => btn.child(
            el().size(12.0, 12.0)
                .radius(6.0)
                .center()
                .fill(fill)
                .child(icon(glyph, 7.0).color(color)),
        ),
        None => btn.child(icon(glyph, 15.0).color(color)),
    }
}

/// Find-bar icon button (v1 kit IconButton md): 28 square,
/// radius 9, glyph 16, ghost hover/press ink washes.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1 IconButton disabled flag; an enum would only rename it"
)]
fn find_btn(
    key: &str,
    glyph: &'static Icon,
    name: &str,
    t: Tokens,
    color: Color,
    disabled: bool,
    on_press: impl Fn(&mut State, &mut rune::Tx) + 'static,
) -> El {
    el().key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .disabled(disabled)
        .size(28.0, 28.0)
        .radius(9.0)
        .center()
        .hover(t.wash(0.06))
        .press_fill(t.wash(0.09))
        .on_press(on_press)
        .child(icon(glyph, 16.0).color(color))
}

/// Keyboard cap (v1 kit Kbd): 18 tall, radius 5, 11px.
/// No fill in the 49fe014 refs (tasks hint row and the
/// onboarding Enter cap paint the surface through),
/// hairline border only, like `palette_kbd`.
fn kbd(keys: &[&str], t: Tokens) -> El {
    let mut row_ = row().items_center().gap(3.0);
    for key in keys {
        row_ = row_.child(
            el().h(18.0)
                .px(5.0)
                .center()
                .radius(5.0)
                .border(1.0, t.wash(0.10))
                .child(label(key, 11.0, 500.0, t.dim(0.65))),
        );
    }
    row_
}

/// Segmented control (v1 kit Segmented sm, neutral).
pub(crate) fn segmented(
    key: &str,
    options: &[String],
    active: usize,
    t: Tokens,
    pick: fn(&mut State, usize),
) -> El {
    let mut row_ = row()
        .key(key.to_owned())
        .h(26.0)
        .items_center()
        .gap(2.0)
        .padding(2.0)
        .radius(8.0)
        .fill(t.wash(0.05));
    for (i, name) in options.iter().enumerate() {
        let on = i == active;
        row_ = row_.child(
            row()
                .key(format!("{key}-{i}"))
                .role("button")
                .label(name.clone())
                .a11y_selected(on)
                .h(22.0)
                .items_center()
                .px(9.0)
                .radius(6.0)
                .fill(if on { t.composer } else { Color::TRANSPARENT })
                .shadow(if on { 1.0 } else { 0.0 }, 3.0, Color::BLACK.alpha(0.04))
                .hover(t.wash(0.04))
                .on_press(move |s: &mut State| pick(s, i))
                .child(label(
                    name,
                    12.5,
                    if on { 500.0 } else { 400.0 },
                    if on { t.text } else { t.dim(0.65) },
                )),
        );
    }
    row_
}

/// v1 `PALETTE_THREAD_BROWSE_LIMIT` (9d88482): with no
/// query the palette lists this many active threads; a
/// typed query searches the full active list.
const PALETTE_THREAD_BROWSE_LIMIT: usize = 40;

/// One palette row: group, label, meta, action kind.
struct PaletteItem {
    group: &'static str,
    label: String,
    /// Search text beyond the label (v1 keywords): for
    /// thread rows title + project name, so a keyword-only
    /// thread match is a project-name match; other groups
    /// carry their label. See docs/palette-042.md.
    keywords: String,
    /// Label byte ranges to highlight, from the label
    /// match only (never keywords); empty for a
    /// project-only match or an empty query.
    highlights: Vec<(usize, usize)>,
    meta: String,
    /// Last activity (wire `updated_at`, ISO; empty when
    /// the row has none): v1 newest-first ordering within
    /// ranking tiers and the All-tab activity mix
    /// (`byPaletteActivity`). ISO strings sort as time.
    updated_at: String,
    /// Shortcut caps (Suggested commands); empty = meta text.
    keys: &'static [&'static str],
    glyph: &'static Icon,
    color: u32,
    /// Thread id for thread rows: a Pal-owned thread
    /// wears the Pal avatar instead of the glyph (v1
    /// `useThreadPalAvatar` in `Palette.tsx`); empty
    /// for every other row.
    thread_id: String,
    action: PaletteAction,
}

#[derive(Clone)]
enum PaletteAction {
    ResumeSession,
    SplitRight,
    GoBack,
    SettleThread,
    MarkUnread,
    NextAttention,
    CopySurface,
    NewSpace,
    /// Add a secret to this workspace (v1 `secret-add`).
    AddSecret,
    /// Switch the active space (v1 palette `switchTo`).
    SwitchSpace(String),
    /// Edit the active space (v1 palette `paletteRename`).
    RenameSpace,
    NewChat,
    OpenTasks,
    NewTask,
    ToggleDock,
    OpenTerminal,
    FindInThread,
    RenameThread,
    TagThread,
    ArchiveThread,
    SnoozeThread,
    WakeThread,
    OpenSettings,
    OpenMachines,
    ReplayWelcome,
    MigrateThread,
    Thread(usize),
    /// Archived thread by daemon id (viewing it never
    /// un-archives it, v1); a message-matched hit carries
    /// its jump target (v1 `searchJumpTarget`), a title
    /// hit opens plainly.
    ArchivedThread(String, Option<SearchJumpTarget>),
    Project(usize),
    Task(usize),
    NewNote,
    CaptureNote,
    OpenNotes,
    /// One palette note row (v1 `note:{id}` -> openNote).
    Note {
        id: String,
        title: String,
    },
    ToggleTheme,
    /// Apply a color theme by catalog id for the current
    /// variant (v1 palette `theme-preset:{variant}:{id}`).
    SelectTheme(&'static str),
    /// Clear the current variant's backdrop (v1 palette
    /// `background-clear`, only listed while one is set).
    ClearBackground,
}

/// Accent-fold one char into `out`, lowercased (v1
/// `searchText.ts` folding, docs/palette-042.md): Latin
/// diacritics drop to their base letter, combining marks
/// drop, and the ligatures v1 folds expand. Deliberately
/// palette-local: `search_rpc::find_ranges` keeps its
/// documented lowercase-only find-bar semantics.
fn fold_palette_char(ch: char, out: &mut String) {
    const BASES: [(&str, &str); 17] = [
        ("a", "àáâãäåāăąǎȁȃạảấầẩẫậắằẳẵặ"),
        ("c", "çćĉċč"),
        ("d", "ďđð"),
        ("e", "èéêëēĕėęěȅȇẹẻẽếềểễệ"),
        ("g", "ĝğġģ"),
        ("h", "ĥħ"),
        ("i", "ìíîïĩīĭįıǐȉȋịỉ"),
        ("j", "ĵ"),
        ("k", "ķ"),
        ("l", "ĺļľŀł"),
        ("n", "ñńņňŉŋ"),
        ("o", "òóôõöøōŏőǒȍȏọỏốồổỗộớờởỡợơ"),
        ("r", "ŕŗř"),
        ("s", "śŝşšșſ"),
        ("t", "ţťŧț"),
        ("u", "ùúûüũūŭůűųǔȕȗụủứừửữựư"),
        ("y", "ýÿŷỳỵỷỹ"),
    ];
    for lower in ch.to_lowercase() {
        match lower {
            '\u{300}'..='\u{36f}' => {}
            'æ' => out.push_str("ae"),
            'œ' => out.push_str("oe"),
            'ß' => out.push_str("ss"),
            'þ' => out.push_str("th"),
            'ź' | 'ż' | 'ž' => out.push('z'),
            _ => match BASES.iter().find(|(_, from)| from.contains(lower)) {
                Some((base, _)) => out.push_str(base),
                None => out.push(lower),
            },
        }
    }
}

/// Accent-folded, lowercased search form of `text`.
fn fold_palette(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    for ch in text.chars() {
        fold_palette_char(ch, &mut folded);
    }
    folded
}

/// The prepared palette query: exact-accent (lowercase
/// only) and accent-folded forms, both trimmed.
struct PaletteQuery {
    exact: String,
    folded: String,
}

impl PaletteQuery {
    fn new(raw: &str) -> Self {
        let raw = raw.trim();
        Self {
            exact: raw.to_lowercase(),
            folded: fold_palette(raw),
        }
    }

    fn is_empty(&self) -> bool {
        self.exact.is_empty()
    }

    /// Ranking tier of one row, or `None` for no match
    /// (v1 `paletteSearch.ts`, 9d88482). Threads rank in
    /// four tiers — exact-accent label, exact-accent
    /// keyword-only (the project name), folded-only
    /// label, folded-only keyword-only; every other
    /// group keeps one tier for label and keyword
    /// matches. An empty query matches everything at
    /// tier 0 (browse order is the caller's).
    fn tier(&self, label: &str, keywords: &str, group: &str) -> Option<u8> {
        if self.is_empty() {
            return Some(0);
        }
        let label_exact = label.to_lowercase().contains(&self.exact);
        let keywords_exact = keywords.to_lowercase().contains(&self.exact);
        if group != "Threads" {
            return (label_exact
                || keywords_exact
                || fold_palette(label).contains(&self.folded)
                || fold_palette(keywords).contains(&self.folded))
            .then_some(0);
        }
        if label_exact {
            Some(0)
        } else if keywords_exact {
            Some(1)
        } else if fold_palette(label).contains(&self.folded) {
            Some(2)
        } else if fold_palette(keywords).contains(&self.folded) {
            Some(3)
        } else {
            None
        }
    }

    /// Highlight byte ranges in `label`, from the label
    /// match only: exact-accent ranges when the label
    /// matches exactly (keywords are not consulted
    /// then), else folded ranges, else none — a
    /// project-only match highlights nothing.
    fn label_ranges(&self, label: &str) -> Vec<(usize, usize)> {
        if self.is_empty() {
            return Vec::new();
        }
        let exact = palette_ranges(label, &self.exact, PaletteForm::Exact);
        let ranges = if exact.is_empty() {
            palette_ranges(label, &self.folded, PaletteForm::Folded)
        } else {
            exact
        };
        // A decomposed accent's combining marks ride the
        // range they follow, never a plain segment.
        ranges
            .into_iter()
            .map(|(start, mut end)| {
                while label[end..]
                    .chars()
                    .next()
                    .is_some_and(|ch| ('\u{300}'..='\u{36f}').contains(&ch))
                {
                    end += label[end..].chars().next().map_or(0, char::len_utf8);
                }
                (start, end)
            })
            .collect()
    }
}

/// Which search form a label range is matched in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PaletteForm {
    Exact,
    Folded,
}

/// Non-overlapping byte ranges of `needle` (already
/// exact- or folded-form) in `label`, transforming the
/// label the same way and mapping matches back to
/// original bytes. A match touching part of a char's
/// expansion (ß -> ss) highlights the whole char, and a
/// decomposed accent's combining marks ride along.
fn palette_ranges(label: &str, needle: &str, form: PaletteForm) -> Vec<(usize, usize)> {
    if needle.is_empty() {
        return Vec::new();
    }
    let mut haystack = String::new();
    // (transformed start, transformed end, original
    // start, original end) per transformed char.
    let mut map: Vec<(usize, usize, usize, usize)> = Vec::new();
    for (at, ch) in label.char_indices() {
        let mut piece = String::new();
        if form == PaletteForm::Folded {
            fold_palette_char(ch, &mut piece);
        } else {
            piece.extend(ch.to_lowercase());
        }
        if piece.is_empty() {
            // A dropped combining mark belongs to the
            // char before it for highlight purposes.
            if let Some(last) = map.last_mut() {
                last.3 = at + ch.len_utf8();
            }
            continue;
        }
        for part in piece.chars() {
            let start = haystack.len();
            haystack.push(part);
            map.push((start, haystack.len(), at, at + ch.len_utf8()));
        }
    }
    let mut ranges = Vec::new();
    let mut from = 0;
    while let Some(rel) = haystack[from..].find(needle) {
        let start = from + rel;
        let end = start + needle.len();
        let first = map
            .iter()
            .find(|(lo, hi, _, _)| *lo <= start && start < *hi);
        let last = map.iter().find(|(lo, hi, _, _)| *lo < end && end <= *hi);
        if let (Some((_, _, orig_start, _)), Some((_, _, _, orig_end))) = (first, last) {
            ranges.push((*orig_start, *orig_end));
        }
        from = end;
    }
    ranges
}

/// One built row with its ranking tier, or `None` when
/// the query does not match it.
fn palette_ranked(query: &PaletteQuery, item: PaletteItem) -> Option<(u8, PaletteItem)> {
    query
        .tier(&item.label, &item.keywords, item.group)
        .map(|tier| (tier, item))
}

fn palette_items(s: &State) -> Vec<PaletteItem> {
    let query = PaletteQuery::new(&s.rest.palette_query.text);
    let mut items = Vec::new();
    // v1 Suggested order (b482d8f ref): the first ten rows
    // paint above the fold, the rest scroll. Caps spell
    // Ctrl (Windows/Linux, the ref); palette_kbd swaps in
    // ⌘ on macOS, as v1 `platform/keys.ts`.
    let suggested: [(
        &str,
        &'static [&'static str],
        &'static Icon,
        u32,
        PaletteAction,
    ); 23] = [
        (
            "Resume session",
            &[],
            &HISTORY,
            0x0070_B8F3,
            PaletteAction::ResumeSession,
        ),
        (
            "New thread",
            &["Ctrl", "N"],
            &CHAT_PLUS,
            0x00FC_A3C2,
            PaletteAction::NewChat,
        ),
        (
            "Toggle right sidebar",
            &["Ctrl", "J"],
            &PANEL_R,
            0x0070_B8F3,
            PaletteAction::ToggleDock,
        ),
        (
            "Split right",
            &["Ctrl", "\\"],
            &SPLIT,
            0x0070_B8F3,
            PaletteAction::SplitRight,
        ),
        (
            "Go back",
            &["Alt", "\u{2190}"],
            &UNDO,
            0x0070_B8F3,
            PaletteAction::GoBack,
        ),
        (
            "Settle thread",
            &[],
            &CHECK_CIRCLE,
            0x007B_D39C,
            PaletteAction::SettleThread,
        ),
        (
            // Beside Settle (#1490); label/glyph/caps flip
            // to Wake in palette_items when snoozed.
            "Snooze thread",
            &["Ctrl", "Shift", "Z"],
            &MOON,
            0x0070_B8F3,
            PaletteAction::SnoozeThread,
        ),
        (
            "Mark thread unread",
            &["Ctrl", "Shift", "U"],
            &MAIL,
            0x00FC_7E92,
            PaletteAction::MarkUnread,
        ),
        (
            "Next thread needing attention",
            &["Ctrl", "Shift", "A"],
            &FLAG,
            0x00FC_A3C1,
            PaletteAction::NextAttention,
        ),
        (
            "Copy link or path of this surface",
            &["Ctrl", "Shift", "C"],
            &COPY,
            0x0070_B8F3,
            PaletteAction::CopySurface,
        ),
        (
            "New space\u{2026}",
            &[],
            &PLUS,
            0x0070_B8F3,
            PaletteAction::NewSpace,
        ),
        // v1 `secret-add`, after the space commands and
        // before project-add; skipped when no workspace
        // is selected (v1 selectedId/secretProjectId).
        (
            "Add a secret to this workspace",
            &[],
            &KEY,
            0x00E8_C468,
            PaletteAction::AddSecret,
        ),
        (
            "Find in thread",
            &["Ctrl", "F"],
            &SEARCH,
            0x00FA_CE63,
            PaletteAction::FindInThread,
        ),
        (
            "Open terminal",
            &[],
            &TERM,
            0x0079_D29C,
            PaletteAction::OpenTerminal,
        ),
        (
            "Rename thread",
            &["F2"],
            &PENCIL,
            0x0070_B8F3,
            PaletteAction::RenameThread,
        ),
        (
            "Tags\u{2026}",
            &[],
            &crate::projects::TAG,
            0x0070_B8F3,
            PaletteAction::TagThread,
        ),
        (
            "Archive thread\u{2026}",
            &[],
            &ARCHIVE,
            0x0083_BEEE,
            PaletteAction::ArchiveThread,
        ),
        (
            "Open Tasks",
            &[],
            &TASKS,
            0x0069_AFEC,
            PaletteAction::OpenTasks,
        ),
        ("New task", &[], &PLUS, 0x007B_D39C, PaletteAction::NewTask),
        (
            "Machines",
            &[],
            &SERVER,
            0x0070_B8F3,
            PaletteAction::OpenMachines,
        ),
        (
            "Settings",
            &[],
            &GEAR,
            0x0070_B8F3,
            PaletteAction::OpenSettings,
        ),
        (
            "Replay welcome",
            &[],
            &FEATHER,
            0x00F8_CC60,
            PaletteAction::ReplayWelcome,
        ),
        (
            "Migrate thread to project\u{2026}",
            &[],
            &FOLDER,
            0x00FE_C844,
            PaletteAction::MigrateThread,
        ),
    ];
    // The Archived tab lists archived threads only (v1);
    // Suggested/Tasks/Projects ride Active and All.
    let archived_tab = s.rest.palette_tab == PaletteTab::Archived;
    for (name, keys, glyph, color, action) in suggested {
        // Snooze/wake row (#1490): one Suggested row beside
        // Settle, flipping by the open thread's snoozed
        // state; archived/new-chat surfaces get no row,
        // running threads keep it. Wake carries no caps.
        let (name, keys, glyph, action) = if matches!(action, PaletteAction::SnoozeThread) {
            if s.new_chat || s.thread_at(s.selected).is_none() {
                continue;
            }
            if s.thread_at(s.selected).is_some_and(|th| th.snoozed) {
                ("Wake thread", &[][..], &ALARM, PaletteAction::WakeThread)
            } else {
                (name, keys, glyph, action)
            }
        } else {
            (name, keys, glyph, action)
        };
        // v1 `secret-add` paints only with a workspace
        // (selected thread, or a draft project).
        if matches!(action, PaletteAction::AddSecret) && secret_workspace(s).is_none() {
            continue;
        }
        let item = PaletteItem {
            group: "Suggested",
            label: name.to_owned(),
            // v1 keywords for secret-add; other Suggested
            // rows search by label (existing subset rule).
            keywords: if matches!(action, PaletteAction::AddSecret) {
                "add secret api key token password credential env store private".to_owned()
            } else {
                name.to_owned()
            },
            highlights: query.label_ranges(name),
            meta: String::new(),
            updated_at: String::new(),
            keys,
            glyph,
            color,
            thread_id: String::new(),
            action,
        };
        if !archived_tab && let Some((_, item)) = palette_ranked(&query, item) {
            items.push(item);
        }
    }
    // Threads (v1 `Palette.tsx` 62b5248): active rows sort
    // newest first (`updated_at` desc, stable) BEFORE the
    // tier ranking, so input order inside a tier is
    // newest-first and the browse slice is the 40 most
    // recent; a query ranks the full list. Archived rows
    // arrive daemon-matched, already newest-first
    // (`mergeArchivedPaletteThreads`, search_rpc). The
    // All tab mixes both statuses by activity
    // (`byPaletteActivity`), browsing bounded like each
    // status alone; other groups keep v1 order
    // Suggested / Threads / Notes / Tasks / Projects /
    // Themes and ride Active + All only.
    let mut thread_rows: Vec<PaletteItem> = Vec::new();
    if s.rest.palette_tab != PaletteTab::Archived {
        let mut active: Vec<PaletteItem> = Vec::new();
        let mut idx = 0;
        for p in &s.projects {
            for th in &p.threads {
                // Another space's threads stay out (v1
                // palette `inSpace`); the flat index still
                // advances past them.
                if s.project_in_space(p) {
                    active.push(PaletteItem {
                        group: "Threads",
                        label: th.title.clone(),
                        highlights: query.label_ranges(&th.title),
                        keywords: format!("{} {}", th.title, p.name),
                        meta: p.name.clone(),
                        updated_at: th.updated_at.clone(),
                        keys: &[],
                        glyph: &MARK,
                        color: 0x00D9_7757,
                        thread_id: th.id.clone(),
                        action: PaletteAction::Thread(idx),
                    });
                }
                idx += 1;
            }
        }
        for th in &s.recents {
            // Recents are free chats: no project name, so
            // keywords are the title alone (meta "Recents"
            // is a section label, not a project).
            active.push(PaletteItem {
                group: "Threads",
                label: th.title.clone(),
                highlights: query.label_ranges(&th.title),
                keywords: th.title.clone(),
                meta: "Recents".to_owned(),
                updated_at: th.updated_at.clone(),
                keys: &[],
                glyph: &MARK,
                color: 0x00D9_7757,
                thread_id: th.id.clone(),
                action: PaletteAction::Thread(idx),
            });
            idx += 1;
        }
        // Stable: equal timestamps keep sidebar order;
        // seeded rows (empty `updated_at`) keep theirs, so
        // the seeded palette snap is unchanged.
        active.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        if query.is_empty() && s.rest.palette_tab == PaletteTab::Active {
            active.truncate(PALETTE_THREAD_BROWSE_LIMIT);
        }
        let mut ranked: Vec<(u8, PaletteItem)> = active
            .into_iter()
            .filter_map(|item| palette_ranked(&query, item))
            .collect();
        // Stable sort: newest-first holds inside a tier.
        ranked.sort_by_key(|(tier, _)| *tier);
        thread_rows = ranked.into_iter().map(|(_, item)| item).collect();
    }
    let mut archived_rows: Vec<PaletteItem> = Vec::new();
    if s.rest.palette_tab != PaletteTab::Active {
        // Daemon-matched rows skip the label filter (v1:
        // titles and messages matched daemon-side); rows
        // for another query never paint (stale-drop).
        // Ranking leaves them untouched; they only gain
        // label highlight ranges (v1).
        let loaded = s.rest.archived_key.as_deref() == Some(s.rest.palette_query.text.trim());
        if loaded && let Some(rows) = s.rest.archived.data() {
            for row in rows {
                // Another space's archived threads stay out
                // (v1 palette `inSpace`).
                if !s.project_id_in_space(&row.project_id) {
                    continue;
                }
                let meta = if row.project_id == crate::daemon::FREE_CHAT_PROJECT_ID {
                    "Free chat".to_owned()
                } else {
                    s.projects
                        .iter()
                        .find(|p| p.id == row.project_id)
                        .map_or_else(String::new, |p| p.name.clone())
                };
                let label = if row.title.is_empty() {
                    "Untitled".to_owned()
                } else {
                    row.title.clone()
                };
                archived_rows.push(PaletteItem {
                    group: "Threads",
                    highlights: query.label_ranges(&label),
                    keywords: format!("{label} {meta}"),
                    label,
                    meta,
                    updated_at: row.updated_at.clone(),
                    keys: &[],
                    glyph: &ARCHIVE,
                    color: 0x0083_BEEE,
                    thread_id: row.id.clone(),
                    action: PaletteAction::ArchivedThread(
                        row.id.clone(),
                        row.jump_target(&s.rest.palette_query.text),
                    ),
                });
            }
        }
    }
    match s.rest.palette_tab {
        PaletteTab::Active => items.extend(thread_rows),
        PaletteTab::Archived => items.extend(archived_rows),
        PaletteTab::All => {
            // Both statuses in one Threads group, mixed by
            // activity (v1 `byPaletteActivity`, stable:
            // ties keep active-then-archived input order).
            let mut mixed = thread_rows;
            mixed.extend(archived_rows);
            mixed.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
            if query.is_empty() {
                mixed.truncate(PALETTE_THREAD_BROWSE_LIMIT);
            }
            items.extend(mixed);
        }
    }
    if !archived_tab {
        // Notes (v1 noteItems): the three commands, then
        // note rows newest-first (50) from the dock's
        // loaded list (ensure_notes on palette open).
        let notes: [(
            &str,
            &str,
            &'static [&'static str],
            &'static Icon,
            PaletteAction,
        ); 3] = [
            (
                "New note",
                "new note create write notes",
                &[],
                &PLUS,
                PaletteAction::NewNote,
            ),
            (
                "Capture note\u{2026}",
                "quick note capture jot write notes",
                &["Ctrl", "Shift", "N"],
                &PENCIL,
                PaletteAction::CaptureNote,
            ),
            (
                "Open Notes",
                "notes open list pages",
                &[],
                &NOTE,
                PaletteAction::OpenNotes,
            ),
        ];
        for (name, keywords, keys, glyph, action) in notes {
            let item = PaletteItem {
                group: "Notes",
                label: name.to_owned(),
                keywords: keywords.to_owned(),
                highlights: query.label_ranges(name),
                meta: String::new(),
                updated_at: String::new(),
                keys,
                glyph,
                color: 0x00FF_C740,
                thread_id: String::new(),
                action,
            };
            if let Some((_, item)) = palette_ranked(&query, item) {
                items.push(item);
            }
        }
        // Note rows (v1 noteItems): not deleted, in-space,
        // newest first, 50 bounded; keywords title+preview.
        let mut note_rows: Vec<PaletteItem> = s
            .dock
            .notes_rows()
            .iter()
            .filter(|note| {
                !note.deleted && s.project_id_in_space(note.project_id.as_deref().unwrap_or(""))
            })
            .map(|note| {
                let label = if note.title.is_empty() {
                    "Untitled".to_owned()
                } else {
                    note.title.clone()
                };
                PaletteItem {
                    group: "Notes",
                    highlights: query.label_ranges(&label),
                    keywords: format!("{} {}", note.title, note.preview),
                    label,
                    meta: String::new(),
                    updated_at: note.updated_at.clone(),
                    keys: &[],
                    glyph: &NOTE,
                    color: 0x00FF_C740,
                    thread_id: String::new(),
                    action: PaletteAction::Note {
                        id: note.id.clone(),
                        title: note.title.clone(),
                    },
                }
            })
            .collect();
        note_rows.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        note_rows.truncate(50);
        for item in note_rows {
            if let Some((_, item)) = palette_ranked(&query, item) {
                items.push(item);
            }
        }
        // Tasks (v1 taskItems rows): newest first, 50
        // bounded, keywords key + spaced key + status
        // label. The New/Open task commands stay in
        // Suggested here (curated order, palette-042).
        let mut tasks: Vec<PaletteItem> = s
            .rest
            .tasks
            .iter()
            .enumerate()
            // Another space's tasks stay out (v1 palette
            // `inSpace`); global/unknown always show.
            .filter(|(_, task)| s.project_id_in_space(&task.project_id))
            .map(|(i, task)| PaletteItem {
                group: "Tasks",
                label: task.title.clone(),
                keywords: format!(
                    "{} {} {}",
                    task.key,
                    task.key.replace('-', " "),
                    task.status.label()
                ),
                highlights: query.label_ranges(&task.title),
                meta: task.key.clone(),
                updated_at: task.updated_at.clone(),
                keys: &[],
                glyph: &TASKS,
                color: 0x0069_AFEC,
                thread_id: String::new(),
                action: PaletteAction::Task(i),
            })
            .collect();
        tasks.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        tasks.truncate(50);
        for item in tasks {
            if let Some((_, item)) = palette_ranked(&query, item) {
                items.push(item);
            }
        }
        for (i, p) in s.projects.iter().enumerate() {
            // Another space's projects stay out (v1
            // palette `inSpace`).
            if !s.project_in_space(p) {
                continue;
            }
            let item = PaletteItem {
                group: "Projects",
                label: p.name.clone(),
                keywords: p.name.clone(),
                highlights: query.label_ranges(&p.name),
                meta: format!("{} threads", p.threads.len()),
                updated_at: String::new(),
                keys: &[],
                glyph: &FOLDER,
                color: 0x00FE_C844,
                thread_id: String::new(),
                action: PaletteAction::Project(i),
            };
            if let Some((_, item)) = palette_ranked(&query, item) {
                items.push(item);
            }
        }
        // Spaces (v1 palette switch rows + Rename space…):
        // one Switch row per other space, rename for the
        // active one. No spaces known = no rows, so seeded
        // palette scenes stay byte-identical.
        if s.rest.spaces.len() >= 2 {
            for space in &s.rest.spaces {
                if s.rest.active_space.as_deref() == Some(space.id.as_str()) {
                    continue;
                }
                let label = format!("Switch to {}", space.name);
                let item = PaletteItem {
                    group: "Spaces",
                    keywords: format!("space switch {}", space.name),
                    highlights: query.label_ranges(&label),
                    label,
                    meta: String::new(),
                    updated_at: String::new(),
                    keys: &[],
                    glyph: &PLUS,
                    color: space_swatch(&space.color).0,
                    thread_id: String::new(),
                    action: PaletteAction::SwitchSpace(space.id.clone()),
                };
                if let Some((_, item)) = palette_ranked(&query, item) {
                    items.push(item);
                }
            }
        }
        if let Some(active) = s
            .rest
            .active_space
            .as_ref()
            .and_then(|id| s.rest.spaces.iter().find(|sp| &sp.id == id))
        {
            let item = PaletteItem {
                group: "Spaces",
                label: "Rename space…".to_owned(),
                keywords: format!("space rename edit colour color {}", active.name),
                highlights: query.label_ranges("Rename space…"),
                meta: active.name.clone(),
                updated_at: String::new(),
                keys: &[],
                glyph: &PENCIL,
                color: space_swatch(&active.color).0,
                thread_id: String::new(),
                action: PaletteAction::RenameSpace,
            };
            if let Some((_, item)) = palette_ranked(&query, item) {
                items.push(item);
            }
        }
        // Themes (v1 themeItems at 8b581ff): toggle row
        // first (meta naming the destination variant, sun
        // in dark / moon in light), then one `Theme: {name}`
        // row per catalog theme for the current variant,
        // then Clear background while a backdrop is set.
        // v1's Live background row waits for the live
        // backdrop slice — omitted, never a dead item.
        let dark = s.mode == crate::Mode::Dark;
        let variant = if dark {
            crate::theme::Variant::Dark
        } else {
            crate::theme::Variant::Light
        };
        let item = PaletteItem {
            group: "Themes",
            label: "Toggle theme".to_owned(),
            keywords: "theme dark light appearance switch mode toggle".to_owned(),
            highlights: query.label_ranges("Toggle theme"),
            meta: if dark {
                "Switch to light".to_owned()
            } else {
                "Switch to dark".to_owned()
            },
            updated_at: String::new(),
            keys: &[],
            glyph: if dark { &SUN } else { &MOON },
            color: 0x00FA_CE63,
            thread_id: String::new(),
            action: PaletteAction::ToggleTheme,
        };
        if let Some((_, item)) = palette_ranked(&query, item) {
            items.push(item);
        }
        let active_id = s.settings.theme_studio.active(variant).id;
        for def in crate::theme::list(variant) {
            let label = format!("Theme: {}", def.name);
            let item = PaletteItem {
                group: "Themes",
                keywords: format!(
                    "theme color palette {} {} {}",
                    def.name,
                    def.id,
                    def.category.id()
                ),
                highlights: query.label_ranges(&label),
                label,
                meta: if def.id == active_id {
                    "Active".to_owned()
                } else {
                    String::new()
                },
                updated_at: String::new(),
                keys: &[],
                glyph: &SWATCH,
                color: def.accent,
                thread_id: String::new(),
                action: PaletteAction::SelectTheme(def.id),
            };
            if let Some((_, item)) = palette_ranked(&query, item) {
                items.push(item);
            }
        }
        if s.settings.theme_studio.background_kind(variant).is_some() {
            let item = PaletteItem {
                group: "Themes",
                label: "Clear background".to_owned(),
                keywords: "background clear remove solid none wallpaper live".to_owned(),
                highlights: query.label_ranges("Clear background"),
                meta: String::new(),
                updated_at: String::new(),
                keys: &[],
                glyph: &SWATCH,
                color: 0x009A_9AA0,
                thread_id: String::new(),
                action: PaletteAction::ClearBackground,
            };
            if let Some((_, item)) = palette_ranked(&query, item) {
                items.push(item);
            }
        }
    }
    items
}

/// Fold one settled palette daemon call. `Ok` carries the
/// spaces the call answered (create: the new space, list:
/// all spaces, settle: none). Errors name themselves in the
/// dialog (create) or the notice pill; nothing is faked.
impl Rest {
    pub fn apply_palette(&mut self, call: &PaletteCall, result: Result<PaletteOutcome, String>) {
        match (call, result) {
            (PaletteCall::Settle { .. }, Ok(_)) => {
                self.notice = Some("Thread settled.".to_owned());
            }
            (PaletteCall::Settle { .. }, Err(reason)) => {
                self.notice = Some(format!("Settle failed: {reason}"));
            }
            (PaletteCall::Snooze { .. }, Ok(_)) => {
                self.notice = Some("Thread snoozed.".to_owned());
            }
            (PaletteCall::Snooze { .. }, Err(reason)) => {
                self.notice = Some(format!("Snooze failed: {reason}"));
            }
            (PaletteCall::Wake { .. }, Ok(_)) => {
                self.notice = Some("Thread woken.".to_owned());
            }
            (PaletteCall::Wake { .. }, Err(reason)) => {
                self.notice = Some(format!("Wake failed: {reason}"));
            }
            (PaletteCall::Archive { .. }, Ok(_)) => {
                // The Archived tab must refetch: its cached
                // rows predate this archive.
                self.archived = Load::Idle;
                self.archived_key = None;
                self.notice = Some("Thread archived.".to_owned());
            }
            (PaletteCall::Archive { .. }, Err(reason)) => {
                self.notice = Some(format!("Archive failed: {reason}"));
            }
            // v1 rename is silent on success; the optimistic
            // title already paints, refusal rolls it back in
            // main's Palette fold and names itself here.
            (PaletteCall::Rename { .. }, Ok(_)) => {}
            (PaletteCall::Rename { .. }, Err(reason)) => {
                self.notice = Some(format!("Rename failed: {reason}"));
            }
            // Same silent-success shape as rename (v1
            // `toastProblem` only on refusal).
            (PaletteCall::Tags { .. }, Ok(_)) => {}
            (PaletteCall::Tags { .. }, Err(reason)) => {
                self.notice = Some(format!("Tags failed: {reason}"));
            }
            // v1 pin/unpin toasts with Undo; the notice
            // pill names it, Undo owed with toast actions.
            (PaletteCall::Pin { pinned, .. }, Ok(_)) => {
                self.notice = Some(
                    if *pinned {
                        "Thread pinned"
                    } else {
                        "Thread unpinned"
                    }
                    .to_owned(),
                );
            }
            (PaletteCall::Pin { pinned, .. }, Err(reason)) => {
                self.notice = Some(format!(
                    "{} failed: {reason}",
                    if *pinned { "Pin" } else { "Unpin" }
                ));
            }
            (PaletteCall::Reopen { .. }, Ok(_)) => {
                self.notice = Some("Thread reopened.".to_owned());
            }
            (PaletteCall::Reopen { .. }, Err(reason)) => {
                self.notice = Some(format!("Reopen failed: {reason}"));
            }
            (PaletteCall::RenameProject { .. }, Ok(_)) => {}
            (PaletteCall::RenameProject { .. }, Err(reason)) => {
                self.notice = Some(format!("Rename project failed: {reason}"));
            }
            (PaletteCall::RemoveProject { name, .. }, Ok(_)) => {
                self.notice = Some(format!("Removed {name}"));
            }
            (PaletteCall::RemoveProject { name, .. }, Err(reason)) => {
                self.notice = Some(format!("Remove {name} failed: {reason}"));
            }
            (PaletteCall::CreateSpace { name, move_project }, Ok(outcome)) => {
                self.space_busy = false;
                let created = outcome.spaces.into_iter().next().unwrap_or(Space {
                    id: format!("space-{}", self.spaces.len() + 1),
                    name: name.clone(),
                    color: next_space_color(&self.spaces).to_owned(),
                    is_default: false,
                });
                self.set_active_space(Some(created.id.clone()));
                if let Some(existing) = self.spaces.iter_mut().find(|sp| sp.id == created.id) {
                    *existing = created;
                } else {
                    self.spaces.push(created);
                }
                if self.dialog == Some(Dialog::NewSpace) {
                    self.dialog = None;
                    self.dialog_error = None;
                }
                self.new_space_move = None;
                // v1 create-then-move toasts only the move
                // (the follow-up place settle); a plain
                // create keeps this client's created line.
                if move_project.is_none() {
                    self.notice = Some(format!("Space “{name}” created."));
                }
            }
            (PaletteCall::CreateSpace { .. }, Err(reason)) => {
                self.space_busy = false;
                self.dialog_error = Some(reason);
            }
            (PaletteCall::ListSpaces, Ok(outcome)) => {
                let spaces = outcome.spaces;
                // The daemon list is the truth; a locally
                // created seeded space only exists with no
                // client, so it never meets this fold. The
                // active space survives while it exists;
                // otherwise the first space scopes the app
                // (v1 `currentSpaceId` — no all-spaces state
                // once spaces exist, none = feature off).
                self.spaces = spaces;
                self.space_views
                    .retain(|(id, _)| self.spaces.iter().any(|sp| &sp.id == id));
                if self
                    .active_space
                    .as_ref()
                    .is_none_or(|id| !self.spaces.iter().any(|sp| &sp.id == id))
                {
                    // v1 `reconcile` writes the fallback back
                    // so it persists; `set_active_space` does.
                    let first = self.spaces.first().map(|sp| sp.id.clone());
                    self.set_active_space(first);
                }
            }
            (PaletteCall::ListSpaces, Err(reason)) => {
                self.notice = Some(format!("Spaces failed to load: {reason}"));
            }
            (PaletteCall::UpdateSpace { space_id, .. }, Ok(outcome)) => {
                self.space_busy = false;
                // The daemon's row is the truth (v1
                // `updateSpace` adopts the answer).
                if let Some(updated) = outcome.spaces.into_iter().next()
                    && let Some(existing) = self.spaces.iter_mut().find(|sp| sp.id == updated.id)
                {
                    *existing = updated;
                }
                if matches!(&self.dialog, Some(Dialog::EditSpace { space_id: open, .. }) if open == space_id)
                {
                    self.dialog = None;
                    self.dialog_error = None;
                }
            }
            (PaletteCall::UpdateSpace { .. }, Err(reason)) => {
                self.space_busy = false;
                // v1 editor keeps the popover open with the
                // error inline; nothing was renamed.
                self.dialog_error = Some(reason);
            }
            (PaletteCall::DeleteSpace { space_id, name }, Ok(outcome)) => {
                self.space_busy = false;
                self.spaces.retain(|sp| &sp.id != space_id);
                self.space_views.retain(|(id, _)| id != space_id);
                // The projects' `space_id` fold to
                // `moved_to` lives in main's Palette fold
                // (projects are State's); here the active
                // space settles on it (v1 `DeleteSpace`).
                if self.active_space.as_deref() == Some(space_id.as_str()) {
                    let moved = outcome
                        .moved_to
                        .filter(|id| self.spaces.iter().any(|sp| &sp.id == id))
                        .or_else(|| self.spaces.first().map(|sp| sp.id.clone()));
                    self.set_active_space(moved);
                }
                if matches!(&self.dialog, Some(Dialog::DeleteSpace { space_id: open }) if open == space_id)
                {
                    self.dialog = None;
                    self.dialog_error = None;
                }
                self.notice = Some(format!("Deleted {name}"));
            }
            (PaletteCall::DeleteSpace { .. }, Err(reason)) => {
                self.space_busy = false;
                self.dialog = None;
                self.notice = Some(format!(
                    "Unable to delete the space. Check the connection and try again. ({reason})"
                ));
            }
            (PaletteCall::ReorderSpaces { .. }, Ok(outcome)) => {
                self.space_busy = false;
                // v1 `moveSpace` adopts the answered list.
                if !outcome.spaces.is_empty() {
                    self.spaces = outcome.spaces;
                }
            }
            (PaletteCall::ReorderSpaces { previous, .. }, Err(reason)) => {
                self.space_busy = false;
                // The optimistic swap rolls back to the
                // order before it; spaces created/removed
                // since keep their rows at the end.
                let mut restored: Vec<Space> = previous
                    .iter()
                    .filter_map(|id| self.spaces.iter().find(|sp| &sp.id == id).cloned())
                    .collect();
                for space in &self.spaces {
                    if !previous.contains(&space.id) {
                        restored.push(space.clone());
                    }
                }
                self.spaces = restored;
                self.dialog_error = Some(format!("Unable to reorder spaces. ({reason})"));
                self.notice = Some(format!("Move space failed: {reason}"));
            }
            (
                PaletteCall::PlaceProject {
                    project_id,
                    project_name,
                    space_name,
                    previous,
                    offer_undo,
                    ..
                },
                Ok(outcome),
            ) => {
                // `spaces.place` answers the whole list;
                // adopt it, active space untouched. The
                // fallback `projects.update` answers the
                // project, carrying no spaces.
                if !outcome.spaces.is_empty() {
                    self.spaces = outcome.spaces;
                }
                let notice = format!("Moved {project_name} to {space_name}");
                // v1 offers Undo only when the origin space
                // still exists to move back to.
                self.notice_undo = previous
                    .clone()
                    .filter(|origin| *offer_undo && self.spaces.iter().any(|sp| &sp.id == origin))
                    .map(|origin_space_id| NoticeUndo {
                        project_id: project_id.clone(),
                        origin_space_id,
                        notice: notice.clone(),
                    });
                self.notice = Some(notice);
            }
            (PaletteCall::PlaceProject { project_name, .. }, Err(_reason)) => {
                // v1 `moveFailure` toast; main's fold rolls
                // the optimistic placement back.
                self.notice_undo = None;
                self.notice = Some(format!(
                    "Unable to move {project_name}. Check the connection and try again."
                ));
            }
            (PaletteCall::SecretTarget { env_key, file, .. }, Ok(outcome)) => {
                // Stale answers (name/file moved on, dialog
                // closed) drop, as v1's alive guard drops them.
                if matches!(self.dialog, Some(Dialog::AddSecret { .. }))
                    && self.secret.check_key.as_ref() == Some(&(env_key.clone(), file.clone()))
                {
                    self.secret.check = outcome.secret_target.map(Ok);
                    if self.secret.check.is_none() {
                        self.secret.check_key = None;
                    }
                }
            }
            (PaletteCall::SecretTarget { env_key, file, .. }, Err(reason)) => {
                if matches!(self.dialog, Some(Dialog::AddSecret { .. }))
                    && self.secret.check_key.as_ref() == Some(&(env_key.clone(), file.clone()))
                {
                    // v1: problemLine "check that file"; the
                    // daemon's reason names itself here.
                    self.secret.check = Some(Err(reason));
                }
            }
            // Paste-catcher calls settle in main
            // (`apply_secret_catch_palette`), which
            // owns the draft the store rewrites; the
            // sheet fold never sees them.
            (PaletteCall::SecretCatchTarget { .. } | PaletteCall::SecretStore { .. }, _) => {}
            (PaletteCall::SecretAdd { .. }, Ok(outcome)) => {
                self.secret = SecretForm::default();
                if matches!(self.dialog, Some(Dialog::AddSecret { .. })) {
                    self.dialog = None;
                    self.dialog_error = None;
                }
                // v1 toast.success; the notice pill is this
                // client's toast surface (description rides
                // as a second sentence).
                self.notice = outcome.secret_saved.map(|(env_key, file, replaced)| {
                    if replaced {
                        format!("Saved {env_key} to {file}. It replaced the current value.")
                    } else {
                        format!("Saved {env_key} to {file}")
                    }
                });
            }
            (PaletteCall::SecretAdd { .. }, Err(reason)) => {
                // v1 keeps the sheet open with the refusal
                // inline; the value stays for a retry.
                self.secret.busy = false;
                self.dialog_error = Some(reason);
            }
        }
    }
}

/// Open the add-secret sheet (palette `secret-add`):
/// the selected thread's workspace, or the new-chat
/// draft's project (v1 `selectedId`/`secretProjectId`).
/// `None` when neither names a workspace (no row paints).
pub(crate) fn secret_workspace(s: &State) -> Option<Dialog> {
    if !s.new_chat {
        let mut index = 0;
        for project in &s.projects {
            for thread in &project.threads {
                if index == s.selected {
                    return Some(Dialog::AddSecret {
                        thread_id: Some(thread.id.clone()),
                        project_id: None,
                        project_name: project.name.clone(),
                    });
                }
                index += 1;
            }
        }
        for thread in &s.recents {
            if index == s.selected {
                // Free chat: v1 still opens on the thread;
                // the daemon resolves its workspace, and no
                // project name paints.
                return Some(Dialog::AddSecret {
                    thread_id: Some(thread.id.clone()),
                    project_id: None,
                    project_name: String::new(),
                });
            }
            index += 1;
        }
        return None;
    }
    // New chat: v1 opens on the draft's project
    // (`secretProjectId`); this client carries no
    // draft-project state yet, so no row paints there —
    // the same null v1 gives a free-chat draft.
    None
}

/// The paste catcher's workspace (v1
/// `SecretWorkspace`): the open thread, else the
/// draft's project — the same resolution as the
/// add-secret sheet, ids only. `None` paints
/// "Open a project to store it privately".
pub(crate) fn secret_workspace_ids(s: &State) -> Option<(Option<String>, Option<String>)> {
    match secret_workspace(s)? {
        Dialog::AddSecret {
            thread_id,
            project_id,
            ..
        } => Some((thread_id, project_id)),
        _ => None,
    }
}

/// Open the sheet with a fresh form (v1 mount state).
pub(crate) fn open_add_secret(s: &mut State) {
    if let Some(dialog) = secret_workspace(s) {
        s.rest.secret = SecretForm::default();
        s.rest.dialog_error = None;
        s.rest.dialog = Some(dialog);
    }
}

/// Close the sheet, clearing the value (v1 unmount);
/// a save in flight refuses close (v1 busy guard).
pub(crate) fn close_add_secret(s: &mut State) {
    if s.rest.secret.busy {
        return;
    }
    s.rest.secret = SecretForm::default();
    s.rest.dialog = None;
    s.rest.dialog_error = None;
}

/// Close the open dialog as its Cancel button does (v1
/// kit AlertDialog/Sheet: Escape closes at once, a
/// backdrop press does not close an alert dialog).
/// Busy guards mirror each Cancel: a join/space/secret
/// write in flight refuses close; other kinds close
/// freely. Returns true when a dialog was open (the
/// key is consumed even when the guard refuses).
pub(crate) fn close_dialog(s: &mut State) -> bool {
    let busy = match &s.rest.dialog {
        None => return false,
        Some(Dialog::AddMachine) => s.rest.join_busy,
        Some(Dialog::AddSshMachine { .. }) => s.rest.ssh_busy,
        Some(Dialog::NewSpace | Dialog::EditSpace { .. } | Dialog::DeleteSpace { .. }) => {
            s.rest.space_busy
        }
        Some(Dialog::AddSecret { .. }) => {
            close_add_secret(s);
            return true;
        }
        Some(_) => false,
    };
    if !busy {
        if matches!(s.rest.dialog, Some(Dialog::NewSpace)) {
            s.rest.new_space_move = None;
        }
        s.rest.dialog = None;
        s.rest.dialog_error = None;
    }
    true
}

/// Commit the sheet: v1 `save` gates (busy/valid/value/
/// blocked), then `secrets.add` rides the palette outbox;
/// the settle closes + notices, a refusal stays inline.
pub(crate) fn commit_add_secret(s: &mut State) {
    let Some(Dialog::AddSecret {
        thread_id,
        project_id,
        ..
    }) = s.rest.dialog.clone()
    else {
        return;
    };
    if !s.rest.secret.can_save() {
        return;
    }
    s.rest.secret.busy = true;
    s.rest.dialog_error = None;
    let call = PaletteCall::SecretAdd {
        thread_id,
        project_id,
        env_key: s.rest.secret.name.text.clone(),
        value: SecretValue(s.rest.secret.value.text.clone()),
        file: s.rest.secret.file.text.trim().to_owned(),
    };
    s.rest.palette_outbox.push(call);
}

/// Open the new-space name entry (palette + rail plus).
/// Live, the rail list refreshes from `spaces.list` first.
pub(crate) fn open_new_space(s: &mut State) {
    s.rest.new_space_move = None;
    s.rest.dialog = Some(Dialog::NewSpace);
    s.rest.dialog_input = TextEdit::default();
    s.rest.dialog_error = None;
    if s.client.is_some() {
        s.rest.palette_outbox.push(PaletteCall::ListSpaces);
    }
}

/// Open the new-space entry from MoveToSpace
/// "New space…" (v1 `openSpaceEditor` with
/// `moveProject`): creating moves the project in and
/// switches to the new space.
pub(crate) fn open_new_space_for_move(s: &mut State, project_id: &str) {
    open_new_space(s);
    s.rest.new_space_move = Some(project_id.to_owned());
}

/// Commit the new-space entry: empty name is a no-op with
/// the error named; live sends `spaces.create` (busy until
/// its settle), seeded/no-client appends locally and makes
/// it active, exactly as seeded tasks mutate locally.
pub(crate) fn commit_new_space(s: &mut State) {
    if s.rest.space_busy {
        return;
    }
    let name = s.rest.dialog_input.text.trim().to_owned();
    if name.is_empty() {
        s.rest.dialog_error = Some("Enter a space name.".to_owned());
        return;
    }
    s.rest.dialog_error = None;
    if s.client.is_some() {
        s.rest.space_busy = true;
        let move_project = s.rest.new_space_move.clone();
        s.rest
            .palette_outbox
            .push(PaletteCall::CreateSpace { name, move_project });
        return;
    }
    let mut n = s.rest.spaces.len() + 1;
    while s
        .rest
        .spaces
        .iter()
        .any(|sp| sp.id == format!("local-space-{n}"))
    {
        n += 1;
    }
    let space = Space {
        id: format!("local-space-{n}"),
        name: name.clone(),
        color: next_space_color(&s.rest.spaces).to_owned(),
        is_default: false,
    };
    let id = space.id.clone();
    let previous = s.rest.active_space.clone();
    s.rest.spaces.push(space);
    s.rest.set_active_space(Some(id.clone()));
    s.rest.dialog = None;
    // Seeded create-then-move (v1 editor): the project
    // lands in the new space, notice is the move's.
    let moved = s.rest.new_space_move.take().and_then(|pid| {
        s.projects.iter_mut().find(|p| p.id == pid).map(|p| {
            p.space_id = Some(id);
            p.name.clone()
        })
    });
    s.rest.notice = Some(match moved {
        Some(project) => format!("Moved {project} to {name}"),
        None => format!("Space “{name}” created."),
    });
    // Creating switches to the new space (v1 editor
    // `switchSpace`, after the move).
    settle_space_chat(s, previous, SpaceSettle::Switch);
}

/// Device-local active-space file (`space-prefs.json`
/// beside `usage-prefs.json`, own KokoRune root, never
/// v1's `~/.koko`): v1 persists `spaceId` in its shell
/// persist; the key spelling is ours, the behaviour v1's
/// (persisted id scopes while `spaces.list` is in flight,
/// a stale id falls back to the first space and the
/// fallback is written back).
fn space_prefs_path() -> Option<std::path::PathBuf> {
    crate::bundle::data_dir()
        .parent()
        .map(|root| root.join("space-prefs.json"))
}

/// Tolerant read: a missing/blank/non-string id is none;
/// remembered chats (`space-views`, v1 `spaceViews`) keep
/// only well-formed thread/draft entries, first per space.
fn space_prefs_parse(value: &serde_json::Value) -> (Option<String>, Vec<(String, SpaceView)>) {
    let id = value
        .get("space-id")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_owned);
    let mut views: Vec<(String, SpaceView)> = Vec::new();
    if let Some(map) = value
        .get("space-views")
        .and_then(serde_json::Value::as_object)
    {
        for (space_id, entry) in map {
            let space_id = space_id.trim();
            if space_id.is_empty() || views.iter().any(|(id, _)| id == space_id) {
                continue;
            }
            let text = |key: &str| {
                entry
                    .get(key)
                    .and_then(serde_json::Value::as_str)
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                    .map(str::to_owned)
            };
            let view = match entry.get("kind").and_then(serde_json::Value::as_str) {
                Some("thread") => text("id").map(SpaceView::Thread),
                Some("draft") => Some(SpaceView::Draft(text("project-id"))),
                _ => None,
            };
            if let Some(view) = view {
                views.push((space_id.to_owned(), view));
            }
        }
    }
    (id, views)
}

fn load_space_prefs_from(path: &std::path::Path) -> (Option<String>, Vec<(String, SpaceView)>) {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .map_or((None, Vec::new()), |value| space_prefs_parse(&value))
}

fn save_space_prefs_to(
    path: &std::path::Path,
    id: Option<&str>,
    views: &[(String, SpaceView)],
) -> Result<(), String> {
    if let Some(root) = path.parent() {
        std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    }
    let views: serde_json::Map<String, serde_json::Value> = views
        .iter()
        .map(|(space_id, view)| {
            let entry = match view {
                SpaceView::Thread(thread_id) => {
                    serde_json::json!({ "kind": "thread", "id": thread_id })
                }
                SpaceView::Draft(project_id) => {
                    serde_json::json!({ "kind": "draft", "project-id": project_id })
                }
            };
            (space_id.clone(), entry)
        })
        .collect();
    let doc = serde_json::json!({ "space-id": id, "space-views": views });
    std::fs::write(path, doc.to_string()).map_err(|e| e.to_string())
}

impl Rest {
    /// Adopts the persisted active space at live startup
    /// (shell setup; seeded scenes never load it, so snaps
    /// keep no active space) and arms persistence.
    pub fn load_active_space(&mut self) {
        self.space_prefs_loaded = true;
        if let Some(path) = space_prefs_path() {
            let (active, views) = load_space_prefs_from(&path);
            self.active_space = active;
            self.space_views = views;
        }
    }

    /// Makes `id` the active space and persists it once
    /// loaded live; a failed write is named in the notice
    /// (the switch still holds this run), never faked
    /// stuck. Seeded/test state writes nothing.
    pub fn set_active_space(&mut self, id: Option<String>) {
        if self.active_space == id {
            return;
        }
        self.active_space = id;
        self.save_space_prefs();
    }

    /// Persists active space + remembered chats once
    /// loaded live; a failed write is named in the
    /// notice (the switch still holds this run), never
    /// faked stuck. Seeded/test state writes nothing.
    fn save_space_prefs(&mut self) {
        if self.space_prefs_loaded
            && let Some(path) = space_prefs_path()
            && let Err(reason) =
                save_space_prefs_to(&path, self.active_space.as_deref(), &self.space_views)
        {
            self.notice = Some(format!("Active space not saved: {reason}"));
        }
    }

    /// Remember `view` as `space_id`'s chat (v1
    /// `spaceViews` write in `reconcile`/`switchSpace`),
    /// persisted with the active space.
    fn remember_space_view(&mut self, space_id: &str, view: SpaceView) {
        if let Some((_, held)) = self.space_views.iter_mut().find(|(id, _)| id == space_id) {
            if *held == view {
                return;
            }
            *held = view;
        } else {
            self.space_views.push((space_id.to_owned(), view));
        }
        self.save_space_prefs();
    }
}

/// The chat behind any page (v1 `chatEntry`): the open
/// thread, else the draft with its project scope.
fn chat_view(s: &State) -> SpaceView {
    if s.new_chat {
        return SpaceView::Draft(s.draft_project.clone());
    }
    match s.thread_at(s.selected) {
        Some(th) if !th.id.is_empty() => SpaceView::Thread(th.id.clone()),
        _ => SpaceView::Draft(None),
    }
}

/// The space the open chat lives in, when known (v1
/// `entryProject` + `spaceOfProject`): free chat, recents
/// and unloaded projects name none.
fn chat_space(s: &State) -> Option<String> {
    let project_id = match chat_view(s) {
        SpaceView::Draft(project_id) => project_id?,
        SpaceView::Thread(thread_id) => s
            .projects
            .iter()
            .find(|p| p.threads.iter().any(|th| th.id == thread_id))
            .map(|p| p.id.clone())?,
    };
    s.projects
        .iter()
        .find(|p| p.id == project_id)
        .and_then(|p| p.space_id.clone())
}

/// Whether a chat may show in `space_id` (v1
/// `entryBelongs`/`inSpace`): free chat and unknown
/// projects always may, a known project only in its own.
fn view_belongs(s: &State, view: &SpaceView, space_id: &str) -> bool {
    let project_id = match view {
        SpaceView::Draft(None) => return true,
        SpaceView::Draft(Some(project_id)) => project_id.clone(),
        SpaceView::Thread(thread_id) => match s
            .projects
            .iter()
            .find(|p| p.threads.iter().any(|th| &th.id == thread_id))
        {
            Some(p) => p.id.clone(),
            // Recents are free chat; an unloaded thread's
            // project is unknown. Both always show (v1).
            None => return true,
        },
    };
    if project_id == crate::daemon::FREE_CHAT_PROJECT_ID {
        return true;
    }
    match s.projects.iter().find(|p| p.id == project_id) {
        Some(p) => p.space_id.as_deref() == Some(space_id),
        None => true,
    }
}

/// The chat a space shows (v1 `chatOf`): the one it last
/// had while that still exists and belongs, else its
/// first project's draft, else a free chat. A remembered
/// thread on another machine cannot open here yet, so it
/// falls back like a stale one.
fn chat_of(s: &State, space_id: &str) -> SpaceView {
    if let Some((_, view)) = s.rest.space_views.iter().find(|(id, _)| id == space_id)
        && view_belongs(s, view, space_id)
    {
        let valid = match view {
            SpaceView::Thread(thread_id) => s
                .projects
                .iter()
                .flat_map(|p| &p.threads)
                .chain(&s.recents)
                .any(|th| &th.id == thread_id && th.machine_id.is_none()),
            SpaceView::Draft(None) => true,
            SpaceView::Draft(Some(project_id)) => s.projects.iter().any(|p| &p.id == project_id),
        };
        if valid {
            return view.clone();
        }
    }
    match s.projects.iter().find(|p| {
        p.space_id.as_deref() == Some(space_id)
            && !p.id.is_empty()
            && p.id != crate::daemon::FREE_CHAT_PROJECT_ID
    }) {
        Some(p) => SpaceView::Draft(Some(p.id.clone())),
        None => SpaceView::Draft(None),
    }
}

/// Put a chat behind the current page (v1 `selectChat`
/// from a switch): page, Settings and Schedules stay.
fn apply_space_view(s: &mut State, view: SpaceView) {
    match view {
        SpaceView::Thread(thread_id) => {
            if let Some(idx) = flat_thread_index(s, &thread_id) {
                s.select_thread_quiet(idx);
            }
        }
        SpaceView::Draft(project_id) => {
            let was_draft = s.new_chat;
            crate::enter_new_chat(s);
            s.draft_project = project_id;
            if !was_draft {
                s.transcript.clear();
            }
        }
    }
}

/// Keep the active space and the open chat in step (v1
/// `reconcile` follow): opening anything that lives in
/// another space makes that space active, and the active
/// space remembers the chat it is showing.
pub(crate) fn follow_space(s: &mut State) {
    let Some(active) = s.rest.active_space.clone() else {
        return;
    };
    if let Some(target) = chat_space(s)
        && target != active
        && s.rest.spaces.iter().any(|sp| sp.id == target)
    {
        s.rest.set_active_space(Some(target.clone()));
        let view = chat_view(s);
        s.rest.remember_space_view(&target, view);
        return;
    }
    let view = chat_view(s);
    if view_belongs(s, &view, &active) {
        s.rest.remember_space_view(&active, view);
    }
}

/// Make `id` the active space (v1 `switchSpace`): the
/// page stays, the chat behind it becomes the one the
/// space last showed (or its first project's draft, or a
/// free chat), Settings and the palette close. False
/// when already there or unknown. The switch is local
/// state, so there is no load to fail or roll back; a
/// remembered remote thread falls back in `chat_of`.
pub(crate) fn switch_space(s: &mut State, id: &str) -> bool {
    if s.rest.active_space.as_deref() == Some(id) || !s.rest.spaces.iter().any(|sp| sp.id == id) {
        return false;
    }
    let previous = s.rest.active_space.clone();
    let chat = chat_view(s);
    if let Some(previous) = &previous
        && view_belongs(s, &chat, previous)
    {
        s.rest.remember_space_view(previous, chat);
    }
    let target = chat_of(s, id);
    s.rest.set_active_space(Some(id.to_owned()));
    s.settings.open = false;
    s.rest.palette_open = false;
    apply_space_view(s, target);
    let view = chat_view(s);
    s.rest.remember_space_view(id, view);
    true
}

/// A space tile or shortcut (v1 `activateSpace`):
/// another space switches; the active one goes Home.
pub(crate) fn activate_space(s: &mut State, id: &str) {
    if switch_space(s, id) || s.rest.active_space.as_deref() != Some(id) {
        return;
    }
    if s.rest.page != Page::Home || s.settings.open || s.settings.schedules_open {
        s.record_nav();
        s.rest.page = Page::Home;
        s.settings.open = false;
        s.settings.schedules_open = false;
    }
}

/// How a fold settle treats a chat that already belongs
/// in the new active space: keep it (delete/list), or
/// switch to the space's remembered chat anyway (create).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SpaceSettle {
    KeepBelonging,
    Switch,
}

/// Settle the chat after a fold moved the active space
/// (create/delete/list): a chat that belongs in the new
/// space stays (delete moved its project there); a
/// forced settle (create, v1 editor `switchSpace`) and
/// any other chat swap to the space's remembered chat.
/// With no previous space (first list), the open chat's
/// own space wins instead (v1 `reconcile` follow).
pub(crate) fn settle_space_chat(s: &mut State, previous: Option<String>, settle: SpaceSettle) {
    let Some(active) = s.rest.active_space.clone() else {
        return;
    };
    if previous.is_none()
        && let Some(target) = chat_space(s)
        && target != active
        && s.rest.spaces.iter().any(|sp| sp.id == target)
    {
        s.rest.set_active_space(Some(target.clone()));
        let view = chat_view(s);
        s.rest.remember_space_view(&target, view);
        return;
    }
    let chat = chat_view(s);
    if settle == SpaceSettle::KeepBelonging && view_belongs(s, &chat, &active) {
        s.rest.remember_space_view(&active, chat);
        return;
    }
    if let Some(previous) = &previous
        && view_belongs(s, &chat, previous)
    {
        s.rest.remember_space_view(previous, chat);
    }
    let target = chat_of(s, &active);
    apply_space_view(s, target);
    let view = chat_view(s);
    s.rest.remember_space_view(&active, view);
}

/// Open the space editor for `space_id` (rail tile
/// secondary press, palette Rename space…): name field
/// and swatch seeded from the space.
pub(crate) fn open_edit_space(s: &mut State, space_id: &str) {
    let Some(space) = s.rest.spaces.iter().find(|sp| sp.id == space_id) else {
        return;
    };
    s.rest.dialog_input = TextEdit::new(&space.name);
    s.rest.dialog_error = None;
    s.rest.dialog = Some(Dialog::EditSpace {
        space_id: space.id.clone(),
        color: space.color.clone(),
    });
}

/// Commit the space editor: empty/overlong name is a
/// no-op with the error named (v1 name rules); live sends
/// `spaces.update` with only the changed fields riding
/// the call (busy until its settle, error stays inline);
/// seeded/no-client refuses named, never fakes a rename.
pub(crate) fn commit_edit_space(s: &mut State) {
    if s.rest.space_busy {
        return;
    }
    let Some(Dialog::EditSpace { space_id, color }) = s.rest.dialog.clone() else {
        return;
    };
    let name = s.rest.dialog_input.text.trim().to_owned();
    if name.is_empty() {
        s.rest.dialog_error = Some("Give the space a name.".to_owned());
        return;
    }
    if name.chars().count() > 32 {
        s.rest.dialog_error = Some("Space names can be up to 32 characters.".to_owned());
        return;
    }
    if s.client.is_none() {
        s.rest.dialog_error = Some("Not connected to kokod — change not sent.".to_owned());
        return;
    }
    s.rest.dialog_error = None;
    s.rest.space_busy = true;
    s.rest.palette_outbox.push(PaletteCall::UpdateSpace {
        space_id,
        name,
        color,
    });
}

/// Move the dialog's space one place up/down the rail
/// (v1 tile menu Move up/down, riding the editor dialog
/// here since secondary press opens it): optimistic swap,
/// `spaces.reorder` live, refusal rolls back in
/// `apply_palette`. Ends are inert (v1 disabled items);
/// seeded/no-client refuses named, never fakes a move.
pub(crate) fn move_space(s: &mut State, space_id: &str, delta: i32) {
    if s.rest.space_busy {
        return;
    }
    let Some(ids) = reordered_space_ids(&s.rest.spaces, space_id, delta) else {
        return;
    };
    if s.client.is_none() {
        s.rest.dialog_error = Some("Not connected to kokod — change not sent.".to_owned());
        return;
    }
    let previous: Vec<String> = s.rest.spaces.iter().map(|sp| sp.id.clone()).collect();
    s.rest
        .spaces
        .sort_by_key(|sp| ids.iter().position(|id| id == &sp.id).unwrap_or(usize::MAX));
    s.rest.dialog_error = None;
    s.rest.space_busy = true;
    s.rest.palette_outbox.push(PaletteCall::ReorderSpaces {
        space_ids: ids,
        previous,
    });
}

/// Confirm deleting the dialog's space: the default space
/// never reaches here (editor hides Delete, v1
/// `canDeleteSpace`); seeded/no-client refuses named.
pub(crate) fn commit_delete_space(s: &mut State) {
    if s.rest.space_busy {
        return;
    }
    let Some(Dialog::DeleteSpace { space_id }) = s.rest.dialog.clone() else {
        return;
    };
    let Some(space) = s.rest.spaces.iter().find(|sp| sp.id == space_id) else {
        s.rest.dialog = None;
        return;
    };
    if space.is_default {
        s.rest.dialog_error = Some("Your default space can't be deleted.".to_owned());
        return;
    }
    if s.client.is_none() {
        s.rest.dialog_error = Some("Not connected to kokod — change not sent.".to_owned());
        return;
    }
    let name = space.name.clone();
    s.rest.dialog_error = None;
    s.rest.space_busy = true;
    s.rest
        .palette_outbox
        .push(PaletteCall::DeleteSpace { space_id, name });
}

/// Move a project to `space_id` (move dialog row):
/// optimistic placement (v1), `spaces.place` live with
/// the self machine when known, refusal rolls back in
/// main's fold. Seeded/no-client and already-there refuse
/// named / no-op; free chat is never in a space.
pub(crate) fn move_project_to_space(s: &mut State, project_id: &str, space_id: &str) {
    move_project_to_space_undo(s, project_id, space_id, MoveUndo::Offer);
}

/// Press the moved notice's Undo (v1 toast action):
/// move back to the origin space, no Undo offered on
/// that move. A stale Undo (notice replaced) is inert.
pub(crate) fn undo_notice_move(s: &mut State) {
    let Some(undo) = s.rest.notice_undo.take() else {
        return;
    };
    if s.rest.notice.as_deref() != Some(undo.notice.as_str()) {
        return;
    }
    s.rest.notice = None;
    move_project_to_space_undo(
        s,
        &undo.project_id,
        &undo.origin_space_id,
        MoveUndo::Suppress,
    );
}

/// v1 `moveProjectToSpace` `undo` option.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MoveUndo {
    /// Offer Undo on the moved notice.
    Offer,
    /// No Undo (the Undo move, create-then-move).
    Suppress,
}

/// `move_project_to_space` with v1's `undo` option.
pub(crate) fn move_project_to_space_undo(
    s: &mut State,
    project_id: &str,
    space_id: &str,
    undo: MoveUndo,
) {
    let Some(space) = s.rest.spaces.iter().find(|sp| sp.id == space_id) else {
        return;
    };
    let space_name = space.name.clone();
    let Some(project) = s.projects.iter_mut().find(|p| p.id == project_id) else {
        return;
    };
    if project.id.is_empty() || project.id == crate::daemon::FREE_CHAT_PROJECT_ID {
        return;
    }
    if project.space_id.as_deref() == Some(space_id) {
        s.rest.dialog = None;
        return;
    }
    if s.client.is_none() {
        s.rest.dialog = None;
        s.rest.notice = Some("Not connected to kokod — change not sent.".to_owned());
        return;
    }
    let previous = project.space_id.clone();
    let project_name = project.name.clone();
    let group = project.group;
    project.space_id = Some(space_id.to_owned());
    let machine_id = s
        .rest
        .machines
        .iter()
        .find(|machine| machine.local)
        .map(|machine| machine.id.clone())
        .filter(|id| !id.is_empty());
    s.rest.dialog = None;
    // v1 `moveToEndOfOrder`: the moved project
    // lands after the target space's ordered
    // projects, never mid-list by alphabet.
    s.projects_ui.project_order.retain(|id| id != project_id);
    s.projects_ui.project_order.push(project_id.to_owned());
    resort_projects(s);
    s.rest.palette_outbox.push(PaletteCall::PlaceProject {
        project_id: project_id.to_owned(),
        project_name,
        group,
        machine_id,
        space_id: space_id.to_owned(),
        space_name,
        previous,
        offer_undo: undo == MoveUndo::Offer,
    });
}

/// Apply one history entry (back/forward share
/// the surface restore).
fn apply_nav(s: &mut State, entry: NavEntry) {
    // Drafts swap with the surface (v1 free
    // draft): entering stashes the leaving
    // thread's text before selection moves,
    // leaving restores the arriving thread's.
    if entry.new_chat && !s.new_chat {
        crate::enter_new_chat(s);
    }
    s.selected = entry.selected.min(s.thread_count().saturating_sub(1));
    if !entry.new_chat && s.new_chat {
        crate::leave_new_chat(s);
    }
    s.rest.page = entry.page;
    s.new_chat = entry.new_chat;
    s.settings.open = entry.settings_open;
    s.settings.schedules_open = entry.schedules_open;
    if s.rest.panes.len() == 2
        && let Some(pane) = s.rest.panes.get_mut(s.rest.active_pane)
    {
        *pane = s.selected;
    }
    if !s.new_chat
        && let Some(th) = s.thread_at_mut(s.selected)
    {
        th.unread = false;
    }
    s.request_open();
    follow_space(s);
}

/// Go back: pop the back stack to the previous
/// thread/page (entries naming the current surface
/// are skipped); the left surface joins the
/// forward stack. With no stack, Back closes
/// Settings (v1 history). True when it moved.
pub(crate) fn go_back(s: &mut State) -> bool {
    while let Some(entry) = s.rest.nav_back.pop() {
        if entry == s.nav_entry() {
            continue;
        }
        let leaving = s.nav_entry();
        s.rest.nav_forward.push(leaving);
        apply_nav(s, entry);
        return true;
    }
    if s.settings.open {
        s.settings.open = false;
        return true;
    }
    false
}

/// Go forward: pop the forward stack (v1
/// `goForward`); stands down in Settings, where
/// Back is the way out. True when it moved.
pub(crate) fn go_forward(s: &mut State) -> bool {
    if s.settings.open {
        return false;
    }
    while let Some(entry) = s.rest.nav_forward.pop() {
        if entry == s.nav_entry() {
            continue;
        }
        let leaving = s.nav_entry();
        s.rest.nav_back.push(leaving);
        apply_nav(s, entry);
        return true;
    }
    false
}

/// Split orientation (v1 split-right/split-down).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitDir {
    /// Second pane beside the first.
    Right,
    /// Second pane below the first.
    Down,
}

/// Split the open thread into a second pane;
/// already split,
/// the press focuses the other pane / restacks
/// it (v1 `splitActive` at the split limit still
/// consumes). True when a pane exists after.
pub(crate) fn split_pane(s: &mut State, dir: SplitDir) -> bool {
    let down = dir == SplitDir::Down;
    if s.rest.panes.len() == 2 {
        if s.rest.split_down != down {
            s.rest.split_down = down;
        } else {
            focus_split(s);
        }
        return true;
    }
    if s.thread_count() == 0 {
        return false;
    }
    s.rest.split_cache = s.transcript.clone();
    s.rest.panes = vec![s.selected, s.selected];
    s.rest.active_pane = 1;
    s.rest.split_down = down;
    s.rest.page = Page::Home;
    s.settings.open = false;
    s.settings.schedules_open = false;
    s.new_chat = false;
    true
}

/// Close pane (v1 `closeFocusedPane`): the split
/// first, then the terminal pane, then the active
/// dock tab; what closed is remembered for Reopen
/// tab. True when a pane actually closed (a dirty
/// editor's confirm bar also consumes).
pub(crate) fn close_pane(s: &mut State) -> bool {
    if s.rest.panes.len() == 2 {
        let inactive = 1 - s.rest.active_pane.min(1);
        s.rest.closed_pane = Some(ClosedPane::Split {
            thread: s.rest.panes[inactive],
            down: s.rest.split_down,
        });
        close_split(s);
        return true;
    }
    if s.rest.terminal_open {
        s.rest.terminal_open = false;
        s.rest.closed_pane = Some(ClosedPane::Terminal);
        return true;
    }
    if s.dock.has_active_tab() {
        if let Some(tab) = s.dock.close_active_tab() {
            s.rest.closed_pane = Some(ClosedPane::Dock(tab));
        }
        return true;
    }
    false
}

/// Header ✕ (v1 dock-tab close): the active shell
/// closes with the tab and the pane hides; other
/// sessions stay listed for the reopen. Remembered
/// for Reopen tab like `close_pane`.
fn close_terminal_pane(s: &mut State) {
    s.rest.term.close_active();
    s.rest.terminal_open = false;
    s.rest.term_cli_menu = false;
    s.rest.term_menu = None;
    s.rest.closed_pane = Some(ClosedPane::Terminal);
}

/// Header panel button (v1 `dock-collapse`,
/// `setDock({ open: false })`): collapse only — the
/// shell keeps running and no closed tab is
/// remembered.
fn collapse_terminal_pane(s: &mut State) {
    s.rest.terminal_open = false;
    s.rest.term_cli_menu = false;
    s.rest.term_menu = None;
}

/// Reopen tab (v1 `reopenTab`): restore the last
/// closed pane/tab. True when one reopened.
pub(crate) fn reopen_pane(s: &mut State) -> bool {
    let Some(closed) = s.rest.closed_pane.take() else {
        return false;
    };
    match closed {
        ClosedPane::Split { thread, down } => {
            if s.thread_count() == 0 {
                return false;
            }
            s.rest.split_cache = s.transcript.clone();
            s.rest.panes = vec![s.selected, thread.min(s.thread_count() - 1)];
            s.rest.active_pane = 0;
            s.rest.split_down = down;
            s.rest.page = Page::Home;
            s.settings.open = false;
            s.settings.schedules_open = false;
            true
        }
        ClosedPane::Dock(tab) => {
            s.dock.reopen_tab(tab);
            true
        }
        ClosedPane::Terminal => {
            s.rest.terminal_open = true;
            let thread_id = (!s.open_thread.is_empty()).then(|| s.open_thread.clone());
            s.rest.term.open(thread_id);
            true
        }
    }
}

/// Open parent thread (v1 `openParentShortcut`):
/// the open subagent thread's parent opens; no
/// parent (or not a subagent) consumes nothing.
pub(crate) fn open_parent(s: &mut State) -> bool {
    let Some(parent) = s
        .thread_at(s.selected)
        .filter(|th| th.subagent)
        .and_then(|th| th.parent_thread_id.clone())
        .filter(|id| !id.is_empty())
    else {
        return false;
    };
    // A listed parent selects in place; an unlisted
    // one opens by id, as archived threads do.
    let mut idx = 0;
    for project in &s.projects {
        for th in &project.threads {
            if th.id == parent {
                s.select_thread(idx);
                return true;
            }
            idx += 1;
        }
    }
    for th in &s.recents {
        if th.id == parent {
            s.select_thread(idx);
            return true;
        }
        idx += 1;
    }
    s.record_nav();
    s.rest.page = Page::Home;
    s.settings.open = false;
    s.settings.schedules_open = false;
    s.new_chat = false;
    if parent != s.open_thread {
        s.open_thread = parent.clone();
        s.pending_open = Some(parent);
        s.transcript.clear();
    }
    true
}

/// Focus the inactive split pane (header press): cached
/// turns swap into the main content, selection follows.
pub(crate) fn focus_split(s: &mut State) {
    if s.rest.panes.len() != 2 {
        return;
    }
    let inactive = 1 - s.rest.active_pane.min(1);
    let idx = s.rest.panes[inactive];
    s.record_nav();
    std::mem::swap(&mut s.transcript, &mut s.rest.split_cache);
    s.rest.active_pane = inactive;
    s.selected = idx;
    s.new_chat = false;
    s.rest.page = Page::Home;
    if let Some(th) = s.thread_at_mut(idx) {
        th.unread = false;
    }
    s.request_open();
}

/// Close the split (inactive pane header X); the active
/// pane stays as the single content.
pub(crate) fn close_split(s: &mut State) {
    s.rest.panes.clear();
    s.rest.split_cache.clear();
    s.rest.active_pane = 0;
    s.rest.split_down = false;
}

/// What mark-all-read would clear (v1
/// `markAllReadHere`/`markAllReadTargets`): this
/// machine's awake unread threads — snoozed,
/// other-machine, child/subagent and archived rows
/// are out of scope and keep their marks.
pub(crate) fn mark_all_read_count(s: &State) -> usize {
    s.projects
        .iter()
        .flat_map(|p| &p.threads)
        .chain(&s.recents)
        .filter(|th| {
            th.unread
                && th.machine_id.is_none()
                && !th.snoozed
                && !th.archived
                && !th.subagent
                && th.parent_thread_id.is_none()
        })
        .count()
}

/// Sidebar mark-all-read (v1 `markAllThreadsRead`):
/// clears exactly the [`mark_all_read_count`] scope.
/// The port's unread signal is local (no daemon
/// manual-unread marks yet), so no token sweep rides.
pub(crate) fn mark_all_read(s: &mut State) {
    for th in s
        .projects
        .iter_mut()
        .flat_map(|p| p.threads.iter_mut())
        .chain(s.recents.iter_mut())
    {
        if th.machine_id.is_none()
            && !th.snoozed
            && !th.archived
            && !th.subagent
            && th.parent_thread_id.is_none()
        {
            th.unread = false;
        }
    }
}

/// The link/path Copy surface puts on the clipboard: an
/// open dock file's path wins (v1 "link or path"), else a
/// `koko://` link naming the surface. The exact v1 link
/// spelling is not in the recorded sources (leftover in
/// docs/palette-commands.md); the clipboard write itself
/// is real Rune `Tx::copy_then`.
fn surface_copy_text(s: &State) -> String {
    if s.dock.open {
        let path = s.dock.surface_path();
        if !path.is_empty() {
            return path.to_owned();
        }
    }
    if s.settings.open {
        return format!("koko://settings/{}", s.settings.tab_label().to_lowercase());
    }
    if s.settings.schedules_open {
        return "koko://schedules".to_owned();
    }
    if s.rest.page == Page::Tasks {
        return "koko://tasks".to_owned();
    }
    if s.new_chat {
        return "koko://new-chat".to_owned();
    }
    let id = crate::current_thread_id(s);
    if !id.is_empty() {
        return format!("koko://thread/{id}");
    }
    format!("koko://thread/{}", crate::selected_title(s))
}

/// Snooze presets (v1 `SNOOZE_PRESETS`): elapsed
/// minutes, then tomorrow / next week at 9am local
/// wall-clock, then indefinitely.
pub(crate) const SNOOZE_PRESETS: [&str; 6] = [
    "30 minutes",
    "1 hour",
    "2 hours",
    "Tomorrow morning",
    "Next week",
    "Indefinitely",
];

/// Deadline for a preset index; None = indefinitely.
/// The 9am presets are local wall-clock (v1
/// `morningAfter`), so they hold across timezone and
/// DST changes; the OS zone comes from Rune's
/// `LocalTime`.
fn snooze_until(preset: usize, now: i64) -> Option<String> {
    snooze_until_at(preset, now, |secs| {
        rune::LocalTime::at(secs.saturating_mul(1000)).offset
    })
}

/// [`snooze_until`] with the zone offset (seconds east
/// of UTC at an epoch second) supplied, so tests pin a
/// zone instead of reading the host's.
fn snooze_until_at(preset: usize, now: i64, offset_at: impl Fn(i64) -> i32) -> Option<String> {
    let at = match preset {
        0 => now + 30 * 60,
        1 => now + 3600,
        2 => now + 2 * 3600,
        3 | 4 => {
            let days = if preset == 3 { 1 } else { 7 };
            // Local civil day of `now`, +days, at 9:00
            // wall; the offset depends on the instant,
            // so iterate from the wall reading. A 9am
            // inside a DST gap resolves to the first
            // instant at or past it, as JS `Date` does.
            let local_day = (now + i64::from(offset_at(now))).div_euclid(86_400);
            let wall = (local_day + days) * 86_400 + 9 * 3600;
            let mut candidates = [wall; 3];
            let mut at = wall;
            for slot in &mut candidates {
                at = wall - i64::from(offset_at(at));
                *slot = at;
            }
            candidates
                .into_iter()
                .filter(|&at| at + i64::from(offset_at(at)) >= wall)
                .min()
                .unwrap_or(wall)
        }
        _ => return None,
    };
    Some(crate::daemon::rfc3339_utc(at))
}

/// Preset label for the snooze dialog (v1
/// `snoozePresetLabel`): a choice a week or more out
/// names its local date ("Next week \u{b7} Dec 29");
/// near presets keep their short label.
fn snooze_preset_label(preset: usize, now: i64) -> String {
    snooze_preset_label_at(preset, now, |secs| {
        rune::LocalTime::at(secs.saturating_mul(1000)).offset
    })
}

/// [`snooze_preset_label`] with the zone offset
/// supplied, for pinned-zone tests.
fn snooze_preset_label_at(preset: usize, now: i64, offset_at: impl Fn(i64) -> i32) -> String {
    let label = SNOOZE_PRESETS.get(preset).copied().unwrap_or_default();
    let Some(until) = snooze_until_at(preset, now, &offset_at) else {
        return label.to_owned();
    };
    let Some(at) = crate::features::parse_iso_unix(&until) else {
        return label.to_owned();
    };
    let day_of = |secs: i64| (secs + i64::from(offset_at(secs))).div_euclid(86_400);
    if day_of(at) - day_of(now) < 7 {
        return label.to_owned();
    }
    let local = rune::LocalTime::at_offset(at.saturating_mul(1000), offset_at(at));
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let month = MONTHS
        .get(usize::try_from(local.month).unwrap_or(0).saturating_sub(1))
        .copied()
        .unwrap_or("");
    format!("{label} \u{b7} {month} {}", local.day)
}

/// Wake wording (v1 `wakeLabel`): "indefinitely",
/// "until 3:30 PM", "until tomorrow 9:00 AM",
/// "until Mon 9:00 AM", "until Dec 22 9:00 AM".
/// Clock is the reader's local wall-clock (r52 usage
/// local-clock tail), matching the preset deadlines.
pub(crate) enum WakeUntil<'a> {
    Indefinitely,
    At(Option<&'a str>),
}

impl<'a> WakeUntil<'a> {
    fn of(th: &'a Thread) -> Self {
        if th.snoozed_indefinitely {
            Self::Indefinitely
        } else {
            Self::At(th.snoozed_until.as_deref())
        }
    }
}

pub(crate) fn wake_label(until: WakeUntil<'_>, now: i64) -> String {
    wake_label_at(until, now, |secs| {
        rune::LocalTime::at(secs.saturating_mul(1000)).offset
    })
}

/// [`wake_label`] with the zone offset supplied, for
/// pinned-zone tests.
fn wake_label_at(until: WakeUntil<'_>, now: i64, offset_at: impl Fn(i64) -> i32) -> String {
    let until = match until {
        WakeUntil::Indefinitely => return "indefinitely".to_owned(),
        WakeUntil::At(until) => until,
    };
    let Some(at) = until.and_then(rfc3339_secs) else {
        return String::new();
    };
    let local = rune::LocalTime::at_offset(at.saturating_mul(1000), offset_at(at));
    let (hour, meridiem) = match local.hour {
        0 => (12, "AM"),
        1..=11 => (local.hour, "AM"),
        12 => (12, "PM"),
        h => (h - 12, "PM"),
    };
    let clock = format!("{hour}:{:02} {meridiem}", local.minute);
    let day_of = |secs: i64| (secs + i64::from(offset_at(secs))).div_euclid(86_400);
    let days = day_of(at) - day_of(now);
    if days <= 0 {
        format!("until {clock}")
    } else if days == 1 {
        format!("until tomorrow {clock}")
    } else if days < 7 {
        // 1970-01-01 was a Thursday.
        const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
        let weekday = WEEKDAYS[usize::try_from((day_of(at) + 4).rem_euclid(7)).unwrap_or(0)];
        format!("until {weekday} {clock}")
    } else {
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let month = MONTHS
            .get(usize::try_from(local.month).unwrap_or(0).saturating_sub(1))
            .copied()
            .unwrap_or("");
        format!("until {month} {} {clock}", local.day)
    }
}

/// Read a custom snooze (v1 `parseCustomSnooze`): a
/// duration ("45m", "2 hours", "3d"), "tomorrow" /
/// "tomorrow 9am", "next week", "indefinitely", or an
/// RFC 3339 / `YYYY-MM-DD HH:MM` instant. Outer `None`
/// = unreadable (snooze nothing, never reuse a prior
/// duration); inner `None` = indefinitely. v1 also
/// takes whatever the platform date parser reads;
/// that breadth stays owed.
fn parse_custom_snooze(text: &str, now: i64) -> Option<Option<String>> {
    parse_custom_snooze_at(text, now, |secs| {
        rune::LocalTime::at(secs.saturating_mul(1000)).offset
    })
}

/// [`parse_custom_snooze`] with the zone offset
/// supplied, for pinned-zone tests.
fn parse_custom_snooze_at(
    text: &str,
    now: i64,
    offset_at: impl Fn(i64) -> i32,
) -> Option<Option<String>> {
    let input = text.trim().to_lowercase();
    if input.is_empty() {
        return None;
    }
    if matches!(input.as_str(), "indefinitely" | "indefinite" | "forever") {
        return Some(None);
    }
    if input == "tomorrow"
        || matches!(
            input.as_str(),
            "tomorrow 9" | "tomorrow 9am" | "tomorrow 9 am" | "tomorrow morning"
        )
    {
        return Some(snooze_until_at(3, now, &offset_at));
    }
    if input == "next week" {
        return Some(snooze_until_at(4, now, &offset_at));
    }
    // Duration: number (fraction allowed) + unit word.
    // A bare instant has no unit word; it falls
    // through to the date parse below.
    let (amount, unit) = match input.find(|c: char| c.is_alphabetic()) {
        Some(split) => input.split_at(split),
        None => (input.as_str(), ""),
    };
    if let Ok(amount) = amount.trim().parse::<f64>() {
        let unit_secs = match unit.trim() {
            "m" | "min" | "mins" | "minute" | "minutes" => Some(60.0),
            "h" | "hr" | "hrs" | "hour" | "hours" => Some(3600.0),
            "d" | "day" | "days" => Some(86_400.0),
            "w" | "week" | "weeks" => Some(604_800.0),
            _ => None,
        };
        if let Some(unit_secs) = unit_secs {
            let secs = amount * unit_secs;
            if amount > 0.0 && secs > 0.0 {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "custom snooze durations are human-scale; f64 seconds fit i64"
                )]
                let at = now + secs as i64;
                return Some(Some(crate::daemon::rfc3339_utc(at)));
            }
            return None;
        }
    }
    // An explicit instant: RFC 3339 as written, or a
    // bare `YYYY-MM-DD HH:MM` read on the reader's
    // local wall-clock (v1 platform date parse).
    if input.len() == 16 && input.as_bytes()[10] == b' ' {
        let wall = rfc3339_secs(&format!("{}T{}:00Z", &input[..10], &input[11..]))?;
        let mut at = wall - i64::from(offset_at(wall));
        at = wall - i64::from(offset_at(at));
        return (at > now).then(|| Some(crate::daemon::rfc3339_utc(at)));
    }
    match rfc3339_secs(text.trim()) {
        Some(at) if at > now => Some(Some(crate::daemon::rfc3339_utc(at))),
        _ => None,
    }
}

/// Raise the snooze dialog on a specific row (v1
/// `showDialog({kind:'snooze', threadId})`); the
/// custom field starts empty, error cleared.
pub(crate) fn open_snooze_dialog(s: &mut State, idx: usize) {
    let Some(th) = s.thread_at(idx) else { return };
    let id = th.id.clone();
    s.rest.dialog_input = TextEdit::default();
    s.rest.dialog_error = None;
    s.rest.dialog = Some(Dialog::Snooze { idx, id });
}

/// Resolve the snooze dialog's target row (by daemon
/// id when it has one, else the captured index).
fn snooze_dialog_idx(s: &State) -> Option<usize> {
    let Some(Dialog::Snooze { idx, id }) = &s.rest.dialog else {
        return None;
    };
    menu_thread_idx(s, *idx, id)
}

/// Commit the dialog's custom snooze field (v1
/// `applyCustom`): unreadable text errors inline and
/// snoozes nothing; a read choice snoozes the target
/// row and closes.
fn commit_custom_snooze(s: &mut State) {
    let Some(idx) = snooze_dialog_idx(s) else {
        s.rest.dialog = None;
        return;
    };
    let now = crate::daemon::now_unix();
    match parse_custom_snooze(&s.rest.dialog_input.text, now) {
        Some(until) => {
            snooze_at(s, idx, until, now);
            s.rest.dialog = None;
            s.rest.dialog_error = None;
        }
        None => {
            s.rest.dialog_error = Some(
                "That time could not be read. Try \u{201c}45m\u{201d}, \u{201c}2 hours\u{201d}, \u{201c}tomorrow 9am\u{201d}, or a date and time."
                    .to_owned(),
            );
        }
    }
}

/// Snooze a specific row to `until` (None =
/// indefinitely; v1 `snoozeThread`): optimistic
/// flags, live `threads.update` patch queued (error
/// rolls back in main's Palette fold). Snoozing the
/// open thread advances to the next active one,
/// wrapping (v1 `snoozeAdvanceTarget`); snoozing any
/// other row leaves the selection alone. Seeded:
/// local flags + notice.
fn snooze_at(s: &mut State, idx: usize, until: Option<String>, now: i64) {
    let Some(th) = s.thread_at(idx) else { return };
    let (id, title) = (th.id.clone(), th.title.clone());
    if s.client.is_some() && id.is_empty() {
        s.rest.notice = Some("Snooze failed: this thread is not on the daemon.".to_owned());
        return;
    }
    if let Some(th) = s.thread_at_mut(idx) {
        th.snoozed = true;
        th.snoozed_indefinitely = until.is_none();
        th.snoozed_until.clone_from(&until);
    }
    if s.client.is_some() {
        s.rest.palette_outbox.push(PaletteCall::Snooze {
            thread_id: id,
            client_now: until.as_ref().map(|_| crate::daemon::rfc3339_utc(now)),
            until,
        });
    } else {
        s.rest.notice = Some(format!("\u{201c}{title}\u{201d} snoozed."));
    }
    if idx != s.selected {
        return;
    }
    // Advance: next non-snoozed, non-settled row after
    // the snoozed one, wrapping; stay when it is the
    // only one.
    let count = s.thread_count();
    for step in 1..count {
        let next = (s.selected + step) % count;
        if s.thread_at(next)
            .is_some_and(|th| !th.snoozed && !th.settled)
        {
            s.select_thread(next);
            break;
        }
    }
}

/// Apply a snooze preset to a specific row (menu /
/// dialog pick).
fn snooze_preset_at(s: &mut State, idx: usize, preset: usize) {
    let now = crate::daemon::now_unix();
    let until = snooze_until(preset, now);
    snooze_at(s, idx, until, now);
}

/// Wake a specific snoozed row (v1 `wakeThread`):
/// optimistic flag clear, live WAKE_PATCH queued.
pub(crate) fn wake_at(s: &mut State, idx: usize) {
    let Some(th) = s.thread_at(idx) else { return };
    let (id, title) = (th.id.clone(), th.title.clone());
    if s.client.is_some() && id.is_empty() {
        s.rest.notice = Some("Wake failed: this thread is not on the daemon.".to_owned());
        return;
    }
    if let Some(th) = s.thread_at_mut(idx) {
        th.snoozed = false;
        th.snoozed_until = None;
        th.snoozed_indefinitely = false;
    }
    if s.client.is_some() {
        s.rest
            .palette_outbox
            .push(PaletteCall::Wake { thread_id: id });
    } else {
        s.rest.notice = Some(format!("\u{201c}{title}\u{201d} woken."));
    }
}

/// Wake the selected snoozed thread (#1490).
pub(crate) fn wake_selected(s: &mut State) {
    wake_at(s, s.selected);
}

/// The text Copy reference puts on the clipboard (v1
/// `threadCopyReference`): title + id, folder, agent
/// (harness, plus model when set), `koko://thread`
/// link (machine-scoped for remote rows). Pasting it
/// into a composer inserts the thread chip.
fn thread_copy_reference(th: &crate::Thread) -> String {
    let label = th.title.split_whitespace().collect::<Vec<_>>().join(" ");
    let label = if label.is_empty() {
        "Untitled thread".to_owned()
    } else {
        label
    };
    let harness = crate::sessions::provider_display_name(&th.provider_kind);
    let model = th.model.trim();
    let agent = if model.is_empty() {
        harness.to_owned()
    } else {
        format!("{harness} \u{b7} {model}")
    };
    let link = match &th.machine_id {
        Some(machine) => format!("koko://thread/{machine}/{}", th.id),
        None => format!("koko://thread/{}", th.id),
    };
    format!(
        "\u{201c}{label}\u{201d} (thread {})\nFolder: {}\nAgent: {agent}\n{link}",
        th.id, th.cwd
    )
}

/// Copy a row's reference to the clipboard (v1 menu
/// `copyText`); only a refusal is named.
fn copy_reference_at(s: &mut State, idx: usize) {
    let Some(th) = s.thread_at(idx) else { return };
    let text = thread_copy_reference(th);
    if let Err(reason) = crate::copy_file::write_clipboard_text(&text) {
        s.rest.notice = Some(format!("Copy reference failed: {reason}"));
    }
}

/// Open the notes destination (v1 `goPage('notes')`):
/// no Notes page yet, so select the dock Notes tab (the
/// notes surface here) and refresh its list.
fn open_notes(s: &mut State) {
    s.record_nav();
    s.rest.page = Page::Home;
    s.settings.open = false;
    s.settings.schedules_open = false;
    s.dock.open_notes_tab();
    s.dock.refresh_notes();
}

/// Run one palette command. Returns the clipboard payload
/// for Copy surface (the caller owns the `Tx` that writes
/// it); every other command completes here.
fn run_palette(s: &mut State, action: PaletteAction) -> Option<String> {
    s.rest.close_palette();
    match action {
        PaletteAction::ResumeSession => {
            // v1 Resume session dialog (nav/Sessions.tsx),
            // scoped to the selected thread's project.
            let mut index = 0;
            let mut project_id = None;
            for project in &s.projects {
                for _thread in &project.threads {
                    if index == s.selected && !project.id.is_empty() {
                        project_id = Some(project.id.clone());
                    }
                    index += 1;
                }
            }
            s.sessions.open(project_id);
        }
        PaletteAction::SplitRight => {
            split_pane(s, SplitDir::Right);
        }
        PaletteAction::GoBack => {
            go_back(s);
        }
        PaletteAction::SettleThread => {
            // v1 settle refusals the local model can see:
            // running/waiting/already settled. Live, the
            // daemon is the judge (`threads.update
            // {settle:true}`); the flag paints optimistically
            // and rolls back on its error settle.
            let th = s.thread_at(s.selected)?;
            let (status, settled, id, title) =
                (th.status, th.settled, th.id.clone(), th.title.clone());
            let refusal = if settled {
                Some("Thread is already settled.")
            } else if status == Status::Running {
                Some("Thread is running — settle refused.")
            } else if status == Status::Pending {
                Some("Thread is waiting on you — settle refused.")
            } else {
                None
            };
            if let Some(reason) = refusal {
                s.rest.notice = Some(reason.to_owned());
                return None;
            }
            if let Some(th) = s.thread_at_mut(s.selected) {
                th.settled = true;
                th.unread = false;
            }
            if s.client.is_some() && !id.is_empty() {
                s.rest
                    .palette_outbox
                    .push(PaletteCall::Settle { thread_id: id });
            } else {
                s.rest.notice = Some(format!("“{title}” settled."));
            }
        }
        PaletteAction::MarkUnread => {
            // Marking unread lifts any dismissal, so a
            // waved-off thread asks again (v1
            // `markUnreadSignals`).
            if let Some(id) = s.thread_at(s.selected).map(|th| th.id.clone()) {
                s.projects_ui.dismissals.remove(&id);
            }
            if let Some(th) = s.thread_at_mut(s.selected) {
                th.unread = true;
                th.settled = false;
            }
        }
        PaletteAction::NextAttention => {
            // v1 order (`attentionItems`): blocked >
            // failed > unread, newest `updated_at` first
            // within a rank, cycling after the current
            // thread in that list, wrapping.
            // Attention scopes to the active space (v1
            // `attention.ts` `inSpace`); recents (free
            // chat) always count. Flat indices are kept.
            let now = crate::daemon::now_unix();
            let mut items: Vec<(u8, std::cmp::Reverse<String>, usize)> = Vec::new();
            let mut idx = 0;
            for p in &s.projects {
                for th in &p.threads {
                    if s.project_in_space(p)
                        && let Some(rank) = crate::attention_rank(
                            th,
                            now,
                            s.projects_ui.dismissals.get(&th.id).copied(),
                        )
                    {
                        items.push((rank, std::cmp::Reverse(th.updated_at.clone()), idx));
                    }
                    idx += 1;
                }
            }
            for th in &s.recents {
                if let Some(rank) =
                    crate::attention_rank(th, now, s.projects_ui.dismissals.get(&th.id).copied())
                {
                    items.push((rank, std::cmp::Reverse(th.updated_at.clone()), idx));
                }
                idx += 1;
            }
            items.sort();
            let items: Vec<usize> = items.into_iter().map(|(_, _, idx)| idx).collect();
            if items.is_empty() {
                s.rest.notice = Some("Nothing needs attention.".to_owned());
                return None;
            }
            let at = items.iter().position(|&i| i == s.selected);
            let next = match at {
                Some(pos) => items[(pos + 1) % items.len()],
                None => items[0],
            };
            // Selecting clears its unread (v1); a lone
            // unread current thread cycles to itself.
            if next == s.selected {
                if let Some(th) = s.thread_at_mut(next) {
                    th.unread = false;
                }
                s.rest.page = Page::Home;
                s.new_chat = false;
            } else {
                s.select_thread(next);
            }
        }
        PaletteAction::CopySurface => return Some(surface_copy_text(s)),
        PaletteAction::NewSpace => open_new_space(s),
        PaletteAction::AddSecret => open_add_secret(s),
        PaletteAction::SwitchSpace(id) => {
            // v1 `switchSpace`: another space becomes
            // active (persisted), its remembered chat
            // swaps in behind the page.
            switch_space(s, &id);
        }
        PaletteAction::RenameSpace => {
            if let Some(id) = s.rest.active_space.clone() {
                open_edit_space(s, &id);
            }
        }
        PaletteAction::NewChat => {
            s.record_nav();
            s.rest.page = Page::Home;
            s.settings.open = false;
            s.settings.schedules_open = false;
            crate::enter_new_chat(s);
            s.transcript.clear();
        }
        PaletteAction::OpenTasks => {
            s.record_nav();
            s.rest.page = Page::Tasks;
            s.settings.open = false;
            s.settings.schedules_open = false;
        }
        PaletteAction::NewTask => {
            s.record_nav();
            s.rest.page = Page::Tasks;
            open_quick_add(s);
        }
        PaletteAction::ToggleDock => s.dock.toggle(),
        PaletteAction::OpenTerminal => {
            s.rest.terminal_open = true;
            let thread_id = (!s.open_thread.is_empty()).then(|| s.open_thread.clone());
            s.rest.term.open(thread_id);
        }
        PaletteAction::FindInThread => {
            s.rest.page = Page::Home;
            let thread_id = crate::current_thread_id(s);
            s.rest.open_find(&thread_id);
        }
        PaletteAction::RenameThread => start_rename_at(s, s.selected),
        PaletteAction::TagThread => start_tags_at(s, s.selected),
        PaletteAction::ArchiveThread => {
            let title = crate::selected_title(s).to_owned();
            let thread_id = s
                .thread_at(s.selected)
                .map(|th| th.id.clone())
                .unwrap_or_default();
            s.rest.dialog = Some(Dialog::Confirm {
                title: "Archive this thread?".to_owned(),
                desc: format!(
                    "“{title}” moves to Archived. Its worktree stays until cleanup removes it."
                ),
                action: "Archive".to_owned(),
                intent: "threads.archive { thread_id }".to_owned(),
                drop_task: None,
                archive_thread: Some((s.selected, thread_id)),
            });
        }
        PaletteAction::SnoozeThread => open_snooze_dialog(s, s.selected),
        PaletteAction::WakeThread => wake_selected(s),
        PaletteAction::OpenSettings => {
            s.record_nav();
            s.settings.open = true;
            s.settings.schedules_open = false;
        }
        PaletteAction::OpenMachines => {
            s.record_nav();
            open_machines(s);
        }
        PaletteAction::ReplayWelcome => crate::onboarding::reopen(s),
        PaletteAction::MigrateThread => {
            s.features.migrate_open = true;
            s.features.migrate_error = None;
            s.features.migrate_query = TextEdit::default();
        }
        PaletteAction::Thread(idx) => s.select_thread(idx),
        PaletteAction::ArchivedThread(id, jump) => {
            // Viewing an archived thread never un-archives
            // it (v1); it is not in the sidebar lists, so
            // open it by id directly. A message hit opens
            // at the matched message (v1 `jumpToSearchHit`
            // seeds the find session); a title hit plainly.
            s.record_nav();
            s.rest.page = Page::Home;
            s.settings.open = false;
            s.settings.schedules_open = false;
            s.new_chat = false;
            if id != s.open_thread {
                s.open_thread = id.clone();
                s.pending_open = Some(id.clone());
                s.transcript.clear();
            }
            if let Some(jump) = jump {
                s.rest.jump_to_search_hit(&id, jump);
            }
        }
        PaletteAction::Project(pi) => {
            if let Some(p) = s.projects.get_mut(pi) {
                p.collapsed = false;
            }
            let first: usize = s.projects[..pi].iter().map(|p| p.threads.len()).sum();
            if s.projects.get(pi).is_some_and(|p| !p.threads.is_empty()) {
                s.select_thread(first);
            }
        }
        PaletteAction::Task(i) => {
            s.record_nav();
            s.rest.page = Page::Tasks;
            s.rest.task_open = Some(i);
        }
        PaletteAction::OpenNotes => open_notes(s),
        PaletteAction::NewNote => {
            // v1 newNote: create empty, open its editor.
            s.record_nav();
            s.rest.page = Page::Home;
            s.settings.open = false;
            s.settings.schedules_open = false;
            s.dock.new_note();
        }
        PaletteAction::CaptureNote => {
            // v1 openQuickNote: overlay over the current
            // surface, no navigation.
            s.dock.open_quick();
        }
        PaletteAction::Note { id, title } => {
            s.record_nav();
            s.rest.page = Page::Home;
            s.settings.open = false;
            s.settings.schedules_open = false;
            s.dock.open_note(&id, &title);
        }
        PaletteAction::ToggleTheme => {
            // v1 `setAppearance({theme})`: explicit variant,
            // mirrored into the settings theme slot like the
            // onboarding/settings pickers.
            let dark = s.mode != crate::Mode::Dark;
            s.mode = if dark {
                crate::Mode::Dark
            } else {
                crate::Mode::Light
            };
            s.settings.theme = usize::from(dark);
            s.settings
                .patch("appearance", if dark { "dark" } else { "light" });
        }
        PaletteAction::SelectTheme(id) => {
            // v1 `selectTheme(def.variant, def.id)`: applies
            // immediately and persists, like the picker.
            let variant = if s.mode == crate::Mode::Dark {
                crate::theme::Variant::Dark
            } else {
                crate::theme::Variant::Light
            };
            s.settings.theme_studio.select(variant, id);
        }
        PaletteAction::ClearBackground => {
            let variant = if s.mode == crate::Mode::Dark {
                crate::theme::Variant::Dark
            } else {
                crate::theme::Variant::Light
            };
            s.settings.theme_studio.clear_background(variant);
        }
    }
    None
}

/// Run a palette command with the handler `Tx`: Copy
/// surface writes the real system clipboard through Rune
/// (`Tx::copy_then`), outcome named in the notice pill.
fn run_palette_tx(s: &mut State, action: PaletteAction, tx: &mut rune::Tx) {
    // Opening the terminal focuses its screen (v1 focuses
    // the host on attach), so typing lands in the shell.
    // Find and rename likewise land typing in their field
    // (v1 `focusGeneration` / inline rename mount), the
    // query/title already selected whole by the action.
    let focus_terminal = matches!(action, PaletteAction::OpenTerminal);
    let focus_find = matches!(action, PaletteAction::FindInThread)
        || matches!(&action, PaletteAction::ArchivedThread(_, Some(_)));
    let focus_rename = matches!(action, PaletteAction::RenameThread);
    let focus_tags = matches!(action, PaletteAction::TagThread);
    if let Some(text) = run_palette(s, action) {
        let shown = text.clone();
        tx.copy_then(text, move |s: &mut State, result, _| {
            s.rest.notice = Some(match result {
                Ok(()) => format!("Copied {shown}"),
                Err(err) => format!("Copy failed: {err}"),
            });
        });
    }
    if focus_terminal {
        tx.focus("terminal-screen", false);
    }
    if focus_find && s.rest.find_open {
        tx.focus("thread-find-field", false);
    }
    if focus_rename && s.rest.rename_thread.is_some() {
        tx.focus("thread-rename-input", false);
    }
    if focus_tags && s.rest.tag_thread.is_some() {
        tx.focus("thread-tags-input", false);
    }
}

/// Enter in the palette: run the highlighted row (v1).
fn run_highlighted(s: &mut State, tx: &mut rune::Tx) {
    let items = palette_items(s);
    if items.is_empty() {
        return;
    }
    let at = s.rest.palette_highlight.min(items.len() - 1);
    run_palette_tx(s, items[at].action.clone(), tx);
}

/// Reveal the active find match after a step/select
/// (v1 `useFindJump`): the exact target opens its fold
/// and scrolls; the seeded local fold scrolls to its
/// keyed active highlight.
fn reveal_find(s: &mut State, tx: &mut rune::Tx) {
    match s.rest.find_target.clone() {
        Some(target) => {
            crate::transcript::jump_to_target(
                tx,
                &mut s.transcript,
                &target,
                s.rest.transcript_viewport_h,
            );
        }
        None => crate::transcript::scroll_to_active(
            tx,
            s.rest.transcript_viewport_h,
            crate::transcript::FindReveal::Local(s.rest.find_index),
        ),
    }
}

/// Settings › Keyboard recorder capture (v1
/// Keyboard.tsx): while recording, every press is
/// the recorder's — Escape cancels, Backspace/
/// Delete unassigns, a modifier alone keeps
/// waiting, an uncapturable or refused chord names
/// itself in the row, a conflict/built-in/layout
/// warning holds for Replace/Use anyway.
fn kb_record(s: &mut State, ev: &KeyEvent) -> bool {
    let Some(id) = s.settings.kb_recording else {
        return false;
    };
    if !s.settings.open {
        s.settings.kb_recording = None;
        return false;
    }
    match ev.key {
        Key::Escape => {
            s.settings.kb_recording = None;
            s.settings.kb_error = None;
        }
        Key::Backspace | Key::Delete => {
            s.settings.kb_recording = None;
            s.settings.kb_error = None;
            s.settings.keybindings.set(id, None);
            s.settings.save_keybindings();
        }
        _ => {
            if crate::keybindings::is_modifier_press(ev) {
                return true;
            }
            let Some(chord) = crate::keybindings::chord_from_event(ev) else {
                s.settings.kb_error = Some(
                    "That chord cannot be captured here; it types a character on this layout, or the system keeps it. Press another chord, or Escape to cancel."
                        .to_owned(),
                );
                return true;
            };
            match crate::keybindings::validate(&chord) {
                crate::keybindings::Verdict::Refuse(error) => {
                    s.settings.kb_error = Some(error);
                }
                verdict => {
                    s.settings.kb_recording = None;
                    s.settings.kb_error = None;
                    let conflict = s.settings.keybindings.conflict(id, &chord);
                    let pending = if let Some(other) = conflict {
                        Some(crate::settings::KbPending {
                            id,
                            message: format!(
                                "{} already runs “{}”. Replace it and leave that command unassigned?",
                                chord.label(),
                                other.label
                            ),
                            replace: Some(other.id),
                            chord: chord.clone(),
                        })
                    } else if let Some(builtin) = crate::keybindings::builtin_collision(&chord) {
                        Some(crate::settings::KbPending {
                            id,
                            message: format!(
                                "{} is the built-in shortcut for “{builtin}”. Your binding wins while this command's surface is showing and yields everywhere else.",
                                chord.label()
                            ),
                            replace: None,
                            chord: chord.clone(),
                        })
                    } else if let crate::keybindings::Verdict::Warn(message) = verdict {
                        Some(crate::settings::KbPending {
                            id,
                            message,
                            replace: None,
                            chord: chord.clone(),
                        })
                    } else {
                        None
                    };
                    match pending {
                        Some(pending) => s.settings.kb_pending = Some(pending),
                        None => {
                            s.settings.keybindings.set(id, Some(chord));
                            s.settings.save_keybindings();
                        }
                    }
                }
            }
        }
    }
    true
}

/// Table-driven dispatch for the rebindable long
/// tail (v1 nav/keys.ts + Composer chords): the
/// chord in force fires its command on the surface
/// v1 acts on, consumed only where v1 consumes.
/// A focused terminal off macOS keeps shipped
/// Ctrl-without-Shift and Alt chords for its shell;
/// a custom binding is the explicit override (v1
/// `terminalOwns`). Copy yields to a terminal
/// selection the same way.
fn kb_dispatch(s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx) -> bool {
    let Some(command) = s.settings.keybindings.command_for(ev) else {
        return false;
    };
    let Some(chord) = s.settings.keybindings.chord(command) else {
        return false;
    };
    // A bare hand-edited chord never steals typing
    // from the home composer (v1 editable guard).
    if chord.bare_printable() && s.rest.page == Page::Home && !s.settings.open {
        return false;
    }
    let custom = s.settings.keybindings.customized(command.id);
    if s.rest.term_focused && !custom && !crate::keybindings::is_mac() {
        let shell_chord = ((chord.primary || chord.ctrl) && !chord.shift)
            || (chord.alt && !chord.primary && !chord.ctrl)
            || command.id == "copy-surface";
        if shell_chord {
            return false;
        }
    }
    let home = s.rest.page == Page::Home && !s.settings.open && !s.rest.palette_open;
    match command.id {
        "new-chat" => {
            s.rest.close_palette();
            run_palette_tx(s, PaletteAction::NewChat, tx);
            true
        }
        "open-search" => {
            if s.rest.palette_open {
                s.rest.close_palette();
            } else {
                s.rest.open_palette();
                s.dock.ensure_notes();
                tx.focus("palette-input", false);
            }
            true
        }
        "find-in-thread" => {
            if s.rest.page != Page::Home || s.settings.open {
                return false;
            }
            let thread_id = crate::current_thread_id(s);
            if thread_id.is_empty() && !s.open_thread.is_empty() {
                s.rest.open_find(&s.open_thread.clone());
            } else if !thread_id.is_empty() {
                s.rest.open_find(&thread_id);
            } else if s.client.is_none() {
                s.rest.open_find("");
            } else {
                return false;
            }
            tx.focus("thread-find-field", false);
            true
        }
        // History presses consume on their surface
        // even with an empty stack (v1
        // historyShortcut); Forward stands down in
        // Settings, Back closes it.
        "go-back" => {
            if s.rest.palette_open {
                return false;
            }
            go_back(s);
            true
        }
        "go-forward" => {
            if s.rest.palette_open || s.settings.open {
                return false;
            }
            go_forward(s);
            true
        }
        "copy-surface" => {
            if s.rest.palette_open || s.rest.dialog.is_some() {
                return false;
            }
            run_palette_tx(s, PaletteAction::CopySurface, tx);
            true
        }
        "stash-draft" | "edit-newest-queued" | "send-oldest-queued" => {
            // Composer chords (v1 Composer.tsx): the
            // home composer surface only, never a
            // focused terminal/dialog/palette/settings.
            if !home || s.rest.dialog.is_some() || s.rest.term_focused {
                return false;
            }
            match command.id {
                "stash-draft" => {
                    crate::stash_current(s);
                }
                "edit-newest-queued" => {
                    let newest = (s.features.queued_thread == crate::current_thread_id(s))
                        .then(|| s.features.queued.last().cloned())
                        .flatten();
                    match newest {
                        Some(item) => crate::edit_queued(s, &item.id, &item.message),
                        None => {
                            s.rest.notice = Some("No queued follow-up to edit".to_owned());
                        }
                    }
                }
                _ => {
                    let oldest = (s.features.queued_thread == crate::current_thread_id(s))
                        .then(|| s.features.queued.first().cloned())
                        .flatten();
                    match oldest {
                        Some(item) => {
                            s.features.queued.retain(|q| q.id != item.id);
                            s.features.outbox.push(crate::features::Call::QueueSteer {
                                thread_id: item.thread_id,
                                id: item.id,
                                message: item.message,
                            });
                        }
                        None => {
                            s.rest.notice = Some("No queued follow-up to send".to_owned());
                        }
                    }
                }
            }
            true
        }
        _ => {
            // Thread/tab commands: home page outside
            // Settings and the palette (v1 guards);
            // snooze/unread also need an open thread.
            if !home || s.rest.dialog.is_some() {
                return false;
            }
            match command.id {
                "snooze-thread" => {
                    if s.new_chat || s.thread_at(s.selected).is_none() {
                        return false;
                    }
                    let action = if s.thread_at(s.selected).is_some_and(|th| th.snoozed) {
                        PaletteAction::WakeThread
                    } else {
                        PaletteAction::SnoozeThread
                    };
                    run_palette_tx(s, action, tx);
                    true
                }
                "mark-thread-unread" => {
                    if s.new_chat || s.thread_at(s.selected).is_none() {
                        return false;
                    }
                    run_palette_tx(s, PaletteAction::MarkUnread, tx);
                    true
                }
                "next-attention" => {
                    run_palette_tx(s, PaletteAction::NextAttention, tx);
                    true
                }
                "reopen-tab" => reopen_pane(s),
                "close-pane" => close_pane(s),
                "open-parent-thread" => open_parent(s),
                "split-right" => split_pane(s, SplitDir::Right),
                "split-down" => split_pane(s, SplitDir::Down),
                _ => false,
            }
        }
    }
}

/// Which space a digit picks (v1 `spaceForDigit`,
/// spaces/keys.ts): 1-8 by position, 9 the last (the
/// browser-tab convention); a digit past the list picks
/// nothing and is not consumed.
#[must_use]
pub fn space_for_digit(digit: usize, count: usize) -> Option<usize> {
    if !(1..=9).contains(&digit) {
        return None;
    }
    let index = if digit == 9 {
        count.checked_sub(1)?
    } else {
        digit - 1
    };
    (index < count).then_some(index)
}

/// Space digit shortcut (v1 `spaceKey` + platform/keys.ts
/// `isSpaceModifier`): Ctrl+1-9 on macOS, Alt+1-9
/// elsewhere (Ctrl+digits pick tabs there; AltGr arrives
/// as Ctrl+Alt and never matches). Only with 2+ spaces,
/// and never while a terminal has focus (Ctrl+3-8 are
/// control bytes for its PTY). Switching is the rail
/// tile's `activate_space`: another space switches with
/// its remembered chat, the active one goes Home.
fn space_key(s: &mut State, ev: &KeyEvent) -> bool {
    space_key_on(s, ev, crate::keybindings::is_mac())
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "single platform seam so tests can drive both modifier maps"
)]
fn space_key_on(s: &mut State, ev: &KeyEvent, mac: bool) -> bool {
    let m = &ev.mods;
    let modifier = if mac {
        m.ctrl && !m.cmd && !m.alt && !m.shift && !m.logo
    } else {
        m.alt && !m.ctrl && !m.cmd && !m.shift && !m.logo
    };
    if !modifier || s.rest.spaces.len() < 2 || s.rest.term_focused {
        return false;
    }
    let digit = match &ev.key {
        Key::Text(text) if text.chars().count() == 1 => {
            text.chars().next().and_then(|c| c.to_digit(10))
        }
        Key::Command(c) => c.to_digit(10),
        _ => None,
    };
    let Some(index) = digit
        .and_then(|digit| usize::try_from(digit).ok())
        .and_then(|digit| space_for_digit(digit, s.rest.spaces.len()))
    else {
        return false;
    };
    let id = s.rest.spaces[index].id.clone();
    activate_space(s, &id);
    true
}

/// Type-ahead hit (v1 kit Select `typeahead`): the
/// first label starting with `query` (case-folded),
/// searching from just after `active` for a
/// single-char query (repeated presses cycle) and
/// from `active` itself once the prefix grows,
/// wrapping either way. `None` keeps the highlight.
fn typeahead_hit<T: AsRef<str>>(labels: &[T], active: usize, query: &str) -> Option<usize> {
    if labels.is_empty() || query.is_empty() {
        return None;
    }
    let start = active.min(labels.len() - 1);
    let offset = usize::from(query.chars().count() == 1);
    let q = query.to_lowercase();
    (0..labels.len())
        .map(|i| (start + offset + i) % labels.len())
        .find(|&i| labels[i].as_ref().to_lowercase().starts_with(&q))
}

impl Rest {
    /// Fold one type-ahead key into the prefix (v1:
    /// keys within 500 ms extend it, a later key or a
    /// different popover starts over) and return the
    /// prefix to match.
    fn typeahead_query(&mut self, owner: &str, c: char, now_ms: i64) -> String {
        let (at_owner, text, at) = &mut self.select_typed;
        if at_owner != owner || now_ms - *at >= 500 {
            text.clear();
        }
        *at_owner = owner.to_owned();
        text.push(c);
        *at = now_ms;
        text.clone()
    }
}

/// Printable type-ahead key (v1 kit Select
/// `printable`): one non-space char, never with
/// Cmd/Ctrl (Alt still counts there).
fn typeahead_char(ev: &KeyEvent) -> Option<char> {
    if ev.mods.cmd || ev.mods.ctrl {
        return None;
    }
    match &ev.key {
        Key::Text(text) => {
            let mut chars = text.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) if c != ' ' => Some(c),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Root keyboard entry (Rune `on_key_preview`, capture
/// phase so chords work while a field has focus): ⌘K
/// toggles the palette, ⌘F opens find on the open thread,
/// ⌘G/⇧⌘G step it, palette ↑↓ (and Ctrl+N/P) move the
/// highlight, Ctrl+Tab steps status tabs, Escape closes
/// the machine menu, then palette, then find. Returns
/// true when consumed. ⌘ is Ctrl off macOS (Rune
/// `Key::Command`, as v1 `platform/keys.ts`).
pub fn key(s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx) -> bool {
    // Embedded login terminal focused: root chords
    // yield to the PTY (v1 focused terminal).
    if s.features.login_term_focused {
        return false;
    }
    if kb_record(s, ev) {
        return true;
    }
    if crate::onboarding::key(s, ev) {
        return true;
    }
    if ev.key == Key::Escape && s.settings.reset_step != crate::settings::ResetStep::Closed {
        // Reset dialog: Escape closes unless running
        // (v1 FactoryReset close()).
        crate::settings::close_factory_reset(s);
        return true;
    }
    if s.settings.open && s.settings.memory.scope_menu_open {
        // Memory scope popover (v1 kit Select keyboard,
        // settings/Memory.tsx Select): Escape/Tab close
        // without leaving Settings, arrows/Home/End
        // move the highlight clamped, Enter/Space pick
        // the highlighted scope, printable keys
        // type-ahead. Innermost wins.
        match ev.key {
            Key::Escape | Key::Tab => {
                s.settings.memory.scope_menu_open = false;
                return true;
            }
            Key::Down => {
                s.settings.memory.move_scope_active(1);
                return true;
            }
            Key::Up => {
                s.settings.memory.move_scope_active(-1);
                return true;
            }
            Key::Home => {
                s.settings.memory.move_scope_active(isize::MIN);
                return true;
            }
            Key::End => {
                s.settings.memory.move_scope_active(isize::MAX);
                return true;
            }
            Key::Enter => {
                for call in s.settings.memory.pick_scope_active() {
                    s.settings.queue_call(crate::settings::Call::Memory(call));
                }
                return true;
            }
            Key::Text(ref text) if text == " " => {
                for call in s.settings.memory.pick_scope_active() {
                    s.settings.queue_call(crate::settings::Call::Memory(call));
                }
                return true;
            }
            _ => {
                if let Some(c) = typeahead_char(ev) {
                    let query = s.rest.typeahead_query("memory-scope", c, update_now_ms());
                    let labels = s.settings.memory.scope_labels();
                    if let Some(hit) =
                        typeahead_hit(&labels, s.settings.memory.scope_active, &query)
                    {
                        s.settings.memory.scope_active = hit;
                    }
                    return true;
                }
            }
        }
    }
    if s.settings.open && s.settings.select_menu.is_some() {
        // Select popover (v1 kit Select keyboard):
        // Escape/Tab close, arrows/Home/End move the
        // highlight clamped, Enter/Space pick,
        // printable keys type-ahead over the painted
        // labels (`select_labels`, static and dynamic
        // alike), focus returns to the trigger on a
        // keyboard close/pick (v1 `focusTrigger`).
        // The innermost overlay wins over settings
        // keys.
        match ev.key {
            Key::Escape | Key::Tab => {
                s.settings.select_menu = None;
                let trigger = s.settings.select_trigger.clone();
                if !trigger.is_empty() {
                    tx.focus(trigger, true);
                }
                return true;
            }
            Key::Down => {
                s.settings.move_select_active(1);
                return true;
            }
            Key::Up => {
                s.settings.move_select_active(-1);
                return true;
            }
            Key::Home => {
                s.settings.move_select_active(isize::MIN);
                return true;
            }
            Key::End => {
                s.settings.move_select_active(isize::MAX);
                return true;
            }
            Key::Enter => {
                let active = s.settings.select_active;
                crate::settings::pick_select_in(s, active);
                let trigger = s.settings.select_trigger.clone();
                if !trigger.is_empty() {
                    tx.focus(trigger, true);
                }
                return true;
            }
            Key::Text(ref text) if text == " " => {
                let active = s.settings.select_active;
                crate::settings::pick_select_in(s, active);
                let trigger = s.settings.select_trigger.clone();
                if !trigger.is_empty() {
                    tx.focus(trigger, true);
                }
                return true;
            }
            _ => {
                if let Some(c) = typeahead_char(ev) {
                    // Owner includes the trigger so two
                    // rows of one menu (compaction
                    // thresholds) start over, as v1's
                    // per-Select `typed` does.
                    let owner =
                        format!("{:?}:{}", s.settings.select_menu, s.settings.select_trigger);
                    let query = s.rest.typeahead_query(&owner, c, update_now_ms());
                    let labels = s.settings.select_labels();
                    let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
                    if let Some(hit) = typeahead_hit(&refs, s.settings.select_active, &query) {
                        s.settings.select_active = hit;
                    }
                    return true;
                }
            }
        }
    }
    if ev.key == Key::Escape && s.settings.open && !s.settings.tools_query.text.is_empty() {
        // Tools search (v1 43caa04): Escape clears a typed
        // query; the field x is the other clear control.
        s.settings.tools_query = rune::TextEdit::default();
        return true;
    }
    if ev.key == Key::Escape && s.edit_menu.is_some() {
        // Dismiss the in-window field edit menu (v1 menus
        // close on Escape); native menus never reach here.
        s.edit_menu = None;
        tx.resolve_field_menu(None);
        return true;
    }
    // Pasted-secret catcher (v1 composer keys):
    // Enter opens the name form (never sends),
    // primary+Enter keeps as text and sends, Escape
    // keeps as text / cancels the form. Only on the
    // home composer surface, no dialog/palette/
    // settings/terminal claiming the keys.
    if !s.secret_queue.is_empty()
        && s.rest.page == Page::Home
        && s.rest.dialog.is_none()
        && !s.rest.palette_open
        && !s.settings.open
        && !s.rest.term_focused
    {
        let naming = s.secret_queue.first().is_some_and(|head| head.naming);
        if ev.key == Key::Enter && (ev.mods.cmd || ev.mods.ctrl) && !ev.mods.shift && !ev.mods.alt {
            crate::secret_keep(s, crate::SecretKeep::Send);
            return true;
        }
        if ev.key == Key::Enter && !ev.mods.shift && !ev.mods.alt && !ev.mods.ctrl && !ev.mods.cmd {
            if naming {
                crate::secret_commit_store(s);
            } else {
                crate::secret_open_form(s);
            }
            return true;
        }
        if ev.key == Key::Escape {
            if naming {
                crate::secret_cancel_form(s);
            } else {
                crate::secret_keep(s, crate::SecretKeep::Text);
            }
            return true;
        }
    }
    // Queued-edit cancel (v1 composer Escape):
    // the lock clears, the text stays as a draft.
    // Home composer only, plain Escape.
    if ev.key == Key::Escape
        && !ev.mods.cmd
        && !ev.mods.ctrl
        && !ev.mods.alt
        && !ev.mods.shift
        && s.features.queued_editing.is_some()
        && s.rest.page == Page::Home
        && s.rest.dialog.is_none()
        && !s.rest.palette_open
        && !s.settings.open
        && !s.rest.term_focused
    {
        s.features.queued_editing = None;
        s.rest.notice = Some("Edit cancelled, the text stays as a draft".to_owned());
        return true;
    }
    if ev.is_command('n') && ev.mods.shift && !ev.mods.alt {
        // v1 Cmd/Ctrl+Shift+N: quick capture anywhere.
        s.rest.close_palette();
        s.dock.open_quick();
        return true;
    }
    if s.dock.quick_note().is_some() {
        if ev.key == Key::Escape {
            // v1: Esc saves and closes.
            s.rest.quick_scope_open = false;
            s.dock.quick_save();
            return true;
        }
        if ev.key == Key::Enter && (ev.mods.cmd || ev.mods.ctrl) {
            s.dock.quick_save();
            return true;
        }
    }
    // Surface handlers run first (v1): the tasks
    // page keeps its own Cmd+N quick-add over the
    // new-chat chord.
    if tasks_key(s, ev) {
        return true;
    }
    // Rebindable long tail (src/keybindings.rs):
    // new chat, search, find, snooze, unread, next
    // attention, reopen, close pane, copy, stash,
    // parent, queued edit/send, split, back/forward.
    if kb_dispatch(s, ev, tx) {
        return true;
    }
    // Space digits (v1 spaces/keys.ts): after the
    // rebindable chords, so a custom Alt+digit binding
    // still wins off macOS.
    if space_key(s, ev) {
        return true;
    }
    if ev.key == Key::Function(2) && !ev.mods.cmd && !ev.mods.ctrl && !ev.mods.alt && !ev.mods.shift
    {
        // F2 renames the open thread (v1 `renameShortcut`,
        // nav/keys.ts): a focused terminal keeps F2 for its
        // program, as do the find bar, settings, the
        // palette, sessions, and any open dialog. The row
        // edit itself (seed/keep draft, select whole,
        // focus) is the palette Rename action's.
        if s.rest.page != Page::Home
            || s.settings.open
            || s.rest.palette_open
            || s.rest.dialog.is_some()
            || s.rest.find_open
            || s.rest.term_focused
            || s.sessions.open
            || s.thread_at(s.selected).is_none()
        {
            return false;
        }
        run_palette_tx(s, PaletteAction::RenameThread, tx);
        return true;
    }
    if ev.key == Key::Escape && s.rest.sidebar_menu.is_some() {
        s.rest.sidebar_menu = None;
        return true;
    }
    if sidebar_menu_key(s, ev, tx) {
        return true;
    }
    if ev.key == Key::Escape && (s.rest.term_cli_menu || s.rest.term_menu.is_some()) {
        // v1 menus close on Escape; an open submenu
        // closes first, the root keeps the keys.
        if s.rest.term_paste_from_open {
            s.rest.term_paste_from_open = false;
            s.rest.term_paste_active = None;
            return true;
        }
        s.rest.term_cli_menu = false;
        s.rest.term_cli_active = None;
        s.rest.term_menu = None;
        s.rest.term_menu_active = None;
        return true;
    }
    if term_menu_key(s, ev, tx) {
        return true;
    }
    if ev.is_command('g')
        && !ev.mods.alt
        && s.rest.find_open
        // A focused terminal / other page keeps ⌘G
        // for itself (v1 `findPane` returns null):
        // ⇧⌘G there never steps the thread find.
        && s.rest.page == Page::Home
        && !s.settings.open
        && !s.rest.term_focused
    {
        let local = find_hits(s).len();
        if s.rest.step_find(
            if ev.mods.shift {
                Step::Prev
            } else {
                Step::Next
            },
            local,
        ) {
            reveal_find(s, tx);
        }
        return true;
    }
    // Open dialog: Escape closes it as Cancel does (v1
    // kit escape stack, innermost overlay first; busy
    // writes refuse). Before palette/find/sessions so a
    // dialog over them wins the key.
    if ev.key == Key::Escape && close_dialog(s) {
        return true;
    }
    if s.sessions.open {
        match &ev.key {
            Key::Escape => {
                s.sessions.close();
                return true;
            }
            Key::Down => {
                s.sessions.move_selection(1);
                return true;
            }
            Key::Up => {
                s.sessions.move_selection(-1);
                return true;
            }
            Key::Enter => {
                let at = s.sessions.selected;
                s.sessions.resume(at);
                return true;
            }
            _ => {}
        }
    }
    if s.rest.palette_open {
        match &ev.key {
            Key::Down => {
                let len = palette_items(s).len();
                if len > 0 {
                    s.rest.palette_highlight = (s.rest.palette_highlight + 1) % len;
                }
                true
            }
            Key::Up => {
                let len = palette_items(s).len();
                if len > 0 {
                    s.rest.palette_highlight = (s.rest.palette_highlight + len - 1) % len;
                }
                true
            }
            Key::Tab if ev.mods.ctrl && !ev.mods.alt => {
                // Ctrl+Tab forward, Ctrl+Shift+Tab back,
                // clamped at either end (v1 paletteTabStep).
                // Off macOS Rune reports Ctrl as cmd too, so
                // ctrl alone is the test that travels.
                let at: usize = match s.rest.palette_tab {
                    PaletteTab::Active => 0,
                    PaletteTab::Archived => 1,
                    PaletteTab::All => 2,
                };
                let next = if ev.mods.shift {
                    at.saturating_sub(1)
                } else {
                    (at + 1).min(2)
                };
                s.rest.palette_tab =
                    [PaletteTab::Active, PaletteTab::Archived, PaletteTab::All][next];
                s.rest.palette_highlight = 0;
                true
            }
            Key::Text(text) if ev.mods.ctrl && !ev.mods.alt => {
                // Emacs Ctrl+N/P move the highlight (v1).
                let len = palette_items(s).len();
                if len > 0 && text == "n" {
                    s.rest.palette_highlight = (s.rest.palette_highlight + 1) % len;
                    return true;
                }
                if len > 0 && text == "p" {
                    s.rest.palette_highlight = (s.rest.palette_highlight + len - 1) % len;
                    return true;
                }
                false
            }
            Key::Escape => {
                if s.rest.machine_menu_open {
                    s.rest.machine_menu_open = false;
                } else {
                    s.rest.close_palette();
                }
                true
            }
            _ => false,
        }
    } else if s.rest.find_open && ev.key == Key::Escape {
        s.rest.close_find(tx);
        true
    } else if s.rest.rename_thread.is_some() && ev.key == Key::Escape {
        // Inline rename: Escape cancels (v1 InlineRename).
        s.rest.rename_thread = None;
        s.rest.rename_id = None;
        true
    } else if s.rest.rename_project.is_some() && ev.key == Key::Escape {
        s.rest.rename_project = None;
        s.rest.rename_project_id = None;
        true
    } else if s.rest.tag_thread.is_some() && ev.key == Key::Escape {
        // Inline tag edit: Escape cancels (v1 rows.tsx).
        s.rest.tag_thread = None;
        s.rest.tag_id = None;
        true
    } else if s.delivery_menu_open && ev.key == Key::Escape {
        // The delivery menu is the nearer claim:
        // Escape closes it, never stops the turn.
        s.delivery_menu_open = false;
        true
    } else if ev.key == Key::Escape
        && !ev.mods.cmd
        && !ev.mods.ctrl
        && !ev.mods.alt
        && !ev.mods.shift
        && crate::escape_stops_turn(s)
    {
        // v1 #735: Escape stops the running turn once
        // every nearer claim above has passed; while
        // stopping it is consumed, never re-sent.
        if !s.stopping {
            crate::stop_turn(s);
        }
        true
    } else {
        false
    }
}

/// Painted task order for keyboard moves (v1 `sequence`):
/// list groups in `TaskStatus::ORDER` with the collapsed
/// Done group left out, board columns left to right
/// (Canceled last, only while shown). Indices into
/// `rest.tasks`, filtered exactly as painted.
fn task_sequence(s: &State) -> Vec<usize> {
    let visible = visible_tasks(s);
    let order: &[TaskStatus] = match s.rest.task_view {
        TaskView::List => &[
            TaskStatus::Running,
            TaskStatus::NeedsReview,
            TaskStatus::Todo,
            TaskStatus::Inbox,
            TaskStatus::Canceled,
        ],
        TaskView::Board => &[
            TaskStatus::Inbox,
            TaskStatus::Todo,
            TaskStatus::Running,
            TaskStatus::NeedsReview,
            TaskStatus::Done,
            TaskStatus::Canceled,
        ],
    };
    order
        .iter()
        .flat_map(|status| {
            visible
                .iter()
                .copied()
                .filter(move |i| s.rest.tasks[*i].status == *status)
        })
        .collect()
}

/// Tasks page keyboard (v1 `TasksPage` window key
/// handler, 3a8730e): the hints bar's keys are real.
/// ⌘N/C quick-add, j/k/↑↓ move focus (in the detail they
/// open the next/previous task), ←/→ cross board columns,
/// Enter opens, S/P open the status/priority menu on the
/// targets (selection, else open/focused), x toggles
/// selection, ⌘A selects the sequence, ⇧j/k/↑↓ range-picks,
/// ⌘↵ opens the run composer, ⌘⌫ deletes a selection at
/// once with Undo (single task still asks the confirm),
/// Esc closes menu/composer / leaves the detail / clears
/// selection / clears focus. Plain keys yield while
/// typing in a tasks field, quick-add, or the composer.
fn tasks_key(s: &mut State, ev: &KeyEvent) -> bool {
    if s.rest.page != Page::Tasks
        || s.rest.palette_open
        || s.rest.dialog.is_some()
        || s.settings.open
    {
        return false;
    }
    // Off macOS not with Alt: Windows AltGr is Ctrl+Alt
    // (v1 handler's cmd rule).
    let cmd = (ev.mods.cmd || ev.mods.ctrl) && !ev.mods.alt;
    if cmd && ev.is_command('n') && !ev.mods.shift {
        s.rest.task_open = None;
        open_quick_add(s);
        return true;
    }
    if ev.key == Key::Escape && s.rest.task_drag.is_some() {
        end_task_drag(s, crate::pals_ui::DragEnd::Cancel);
        return true;
    }
    if s.rest.task_batch_chip.is_some() && ev.key == Key::Escape {
        // v1 PickerMenu Escape closes the menu only; the
        // composer under it must not take the same press.
        s.rest.task_batch_chip = None;
        return true;
    }
    if s.rest.task_quick_scope_open && ev.key == Key::Escape {
        s.rest.task_quick_scope_open = false;
        return true;
    }
    if s.rest.task_menu.is_some() {
        if ev.key == Key::Escape {
            s.rest.task_menu = None;
            return true;
        }
        if let Key::Text(text) = &ev.key {
            match text.to_lowercase().as_str() {
                "s" => {
                    s.rest.task_menu = Some(TaskMenu::Status);
                    return true;
                }
                "p" => {
                    s.rest.task_menu = Some(TaskMenu::Priority);
                    return true;
                }
                _ => {}
            }
        }
        return false;
    }
    let current = s
        .rest
        .task_open
        .filter(|i| *i < s.rest.tasks.len())
        .or_else(|| s.rest.task_focused.filter(|i| *i < s.rest.tasks.len()));
    if cmd && ev.key == Key::Enter {
        if s.rest.task_run_open.is_some() || !s.rest.task_run_batch.is_empty() || s.rest.task_typing
        {
            return false;
        }
        // A selection opens the batch composer (v1);
        // otherwise the single composer in its detail.
        let selected = selected_task_indices(s);
        if s.rest.task_open.is_none() && selected.len() > 1 {
            let ids = selected
                .iter()
                .map(|i| task_ident(&s.rest.tasks[*i]))
                .collect();
            open_task_composer(s, ids);
            return true;
        }
        let Some(i) = current else { return false };
        s.rest.task_open = Some(i);
        s.rest.task_focused = Some(i);
        open_task_run(s, i);
        return true;
    }
    if ev.key == Key::Escape {
        // In-place title/description editing owns Escape
        // (revert / commit, v1 `Content.tsx`).
        if s.rest.task_edit_focus.is_some() {
            return false;
        }
        if !s.rest.task_run_batch.is_empty() {
            s.rest.task_run_batch.clear();
        } else if s.rest.task_run_open.is_some() && s.rest.task_open.is_none() {
            s.rest.task_run_open = None;
        } else if s.rest.task_open.is_some() {
            // v1 openTask(null) also puts the composer away.
            s.rest.task_open = None;
            s.rest.task_run_open = None;
        } else if !s.rest.task_selected.is_empty() {
            s.rest.task_selected.clear();
        } else {
            s.rest.task_focused = None;
        }
        return true;
    }
    if s.rest.task_typing
        || s.rest.task_quick_open
        || s.rest.task_run_open.is_some()
        || !s.rest.task_run_batch.is_empty()
    {
        return false;
    }
    if cmd && ev.is_command('a') && !ev.mods.shift && s.rest.task_open.is_none() {
        let sequence = task_sequence(s);
        s.rest.task_selected = sequence
            .iter()
            .map(|i| task_ident(&s.rest.tasks[*i]))
            .collect();
        s.rest.task_anchor = sequence.first().map(|i| task_ident(&s.rest.tasks[*i]));
        return true;
    }
    if cmd && ev.key == Key::Backspace {
        // A selection deletes at once (v1); a lone task
        // keeps the existing confirm.
        let selected = selected_task_indices(s);
        if s.rest.task_open.is_none() && !selected.is_empty() {
            delete_tasks_many(s, &selected);
            return true;
        }
        let Some(i) = current else { return false };
        let title = s.rest.tasks[i].title.clone();
        s.rest.dialog = Some(Dialog::Confirm {
            title: "Delete this task?".to_owned(),
            desc: format!("\u{201c}{title}\u{201d} is deleted for everyone on this machine."),
            action: "Delete".to_owned(),
            intent: "tasks.items.delete { id }".to_owned(),
            drop_task: Some(i),
            archive_thread: None,
        });
        return true;
    }
    if cmd || ev.mods.alt {
        return false;
    }
    let text = match &ev.key {
        Key::Text(text) => text.to_lowercase(),
        _ => String::new(),
    };
    match text.as_str() {
        "c" => {
            s.rest.task_open = None;
            open_quick_add(s);
            true
        }
        "s" | "p" => {
            if task_targets(s).is_empty() {
                return false;
            }
            s.rest.task_menu = Some(if text == "s" {
                TaskMenu::Status
            } else {
                TaskMenu::Priority
            });
            true
        }
        "x" => {
            if s.rest.task_open.is_some() {
                return false;
            }
            let Some(i) = current else { return false };
            pick_task(s, i, Pick::Toggle);
            true
        }
        "j" | "k" => {
            move_task_focus(s, if text == "j" { Step::Next } else { Step::Prev });
            if ev.mods.shift
                && s.rest.task_open.is_none()
                && let Some(i) = s.rest.task_focused
            {
                pick_task(s, i, Pick::Range);
            }
            true
        }
        _ if ev.key == Key::Down || ev.key == Key::Up => {
            move_task_focus(
                s,
                if ev.key == Key::Down {
                    Step::Next
                } else {
                    Step::Prev
                },
            );
            if ev.mods.shift
                && s.rest.task_open.is_none()
                && let Some(i) = s.rest.task_focused
            {
                pick_task(s, i, Pick::Range);
            }
            true
        }
        _ if ev.key == Key::Enter => {
            if s.rest.task_open.is_some() {
                return false;
            }
            let Some(i) = current else { return false };
            s.rest.task_open = Some(i);
            true
        }
        _ if (ev.key == Key::Left || ev.key == Key::Right)
            && s.rest.task_view == TaskView::Board
            && s.rest.task_open.is_none() =>
        {
            let Some(i) = current else { return false };
            let columns: [TaskStatus; 5] = [
                TaskStatus::Inbox,
                TaskStatus::Todo,
                TaskStatus::Running,
                TaskStatus::NeedsReview,
                TaskStatus::Done,
            ];
            let visible = visible_tasks(s);
            let column = |status: TaskStatus| -> Vec<usize> {
                visible
                    .iter()
                    .copied()
                    .filter(|j| s.rest.tasks[*j].status == status)
                    .collect()
            };
            let from = columns
                .iter()
                .position(|status| *status == s.rest.tasks[i].status);
            let Some(from) = from else { return false };
            let row = column(columns[from])
                .iter()
                .position(|j| *j == i)
                .unwrap_or(0);
            let step: isize = if ev.key == Key::Right { 1 } else { -1 };
            let mut at = from as isize + step;
            while (0..columns.len() as isize).contains(&at) {
                let rows = column(columns[at.cast_unsigned()]);
                if let Some(target) = rows.get(row.min(rows.len().saturating_sub(1))) {
                    s.rest.task_focused = Some(*target);
                    break;
                }
                at += step;
            }
            true
        }
        _ => false,
    }
}

/// j/k/↑↓ step (v1): clamped at both ends; from no focus
/// (or a focus outside the painted sequence) down lands
/// on the first row, up on the last. In the detail the
/// step opens that task instead of only focusing it.
fn move_task_focus(s: &mut State, step: Step) {
    let down = matches!(step, Step::Next);
    let sequence = task_sequence(s);
    if sequence.is_empty() {
        return;
    }
    let current = s.rest.task_open.or(s.rest.task_focused);
    let at = current.and_then(|i| sequence.iter().position(|j| *j == i));
    let next = match at {
        None => {
            if down {
                sequence[0]
            } else {
                sequence[sequence.len() - 1]
            }
        }
        Some(at) => {
            let stepped = if down {
                (at + 1).min(sequence.len() - 1)
            } else {
                at.saturating_sub(1)
            };
            sequence[stepped]
        }
    };
    s.rest.task_focused = Some(next);
    if s.rest.task_open.is_some() {
        s.rest.task_open = Some(next);
    }
}

/// Status tab labels; with a query they carry their
/// thread-match counts (v1 `paletteStatusCounts`): Active
/// counts local thread rows, Archived/All wait for the
/// daemon answer for this query.
fn palette_tab_labels(s: &State) -> Vec<String> {
    let labels = ["Active", "Archived", "All"];
    if s.rest.palette_query.text.trim().is_empty() {
        return labels.iter().map(|label| (*label).to_owned()).collect();
    }
    let items = palette_items(s);
    let active = items
        .iter()
        .filter(|item| item.group == "Threads" && matches!(item.action, PaletteAction::Thread(_)))
        .count();
    let loaded = s.rest.archived_key.as_deref() == Some(s.rest.palette_query.text.trim())
        && s.rest.archived.data().is_some()
        && !s.rest.archived.loading();
    if !loaded {
        return vec![
            format!("Active {active}"),
            "Archived".to_owned(),
            "All".to_owned(),
        ];
    }
    let archived = s.rest.archived.data().map_or(0, Vec::len);
    vec![
        format!("Active {active}"),
        format!("Archived {archived}"),
        format!("All {}", active + archived),
    ]
}

/// Palette shortcut caps (v1 kit Kbd on the popover: no
/// fill, hairline border). Caps spell Ctrl off macOS and
/// ⌘ on it, as v1 `platform/keys.ts`.
fn palette_kbd(keys: &[&str], t: Tokens) -> El {
    let mut row_ = row().items_center().gap(3.0);
    for key in keys {
        let key = if *key == "Ctrl" && cfg!(target_os = "macos") {
            "\u{2318}"
        } else {
            key
        };
        row_ = row_.child(
            el().h(18.0)
                .px(5.0)
                .center()
                .radius(5.0)
                .border(1.0, t.wash(0.10))
                .child(label(key, 11.0, 500.0, t.dim(0.65))),
        );
    }
    row_
}

/// Palette status segmented (v1 kit Segmented on the
/// popover): 24 tall, measured track fill — the shared
/// segmented wash paints too dark on this surface.
fn palette_tabs(labels: &[String], active: usize, t: Tokens) -> El {
    let mut row_ = row()
        .key("palette-status-tabs")
        .h(24.0)
        .items_center()
        .gap(2.0)
        .padding(2.0)
        .radius(8.0)
        .fill(hue(if t.dark { 0x003A_3A3A } else { 0x00E7_E6E1 }));
    for (i, name) in labels.iter().enumerate() {
        let on = i == active;
        row_ = row_.child(
            row()
                .key(format!("palette-status-tabs-{i}"))
                .role("button")
                .label(name.clone())
                .a11y_selected(on)
                .h(20.0)
                .items_center()
                .px(8.0)
                .radius(6.0)
                .fill(if on {
                    if t.dark { hue(0x0045_4545) } else { t.composer }
                } else {
                    Color::TRANSPARENT
                })
                .shadow(
                    if on { 1.0 } else { 0.0 },
                    if on { 3.0 } else { 0.0 },
                    if on {
                        Color::BLACK.alpha(0.10)
                    } else {
                        Color::TRANSPARENT
                    },
                )
                .on_press(move |s: &mut State| {
                    s.rest.palette_tab = match i {
                        1 => PaletteTab::Archived,
                        2 => PaletteTab::All,
                        _ => PaletteTab::Active,
                    };
                })
                .child(label(
                    name,
                    12.5,
                    if on { 500.0 } else { 400.0 },
                    if on { t.text } else { t.dim(0.65) },
                )),
        );
    }
    row_
}

/// Search palette (v1 `nav/Palette.tsx`), 672 wide at top
/// 156 over a dark scrim (b482d8f refs).
/// Palette row label with its match ranges washed
/// (label match only; a project-only match paints
/// plain). No ranges keeps the truncating single label
/// the refs pin; segmented rows clip instead.
fn palette_label(item: &PaletteItem, t: Tokens) -> El {
    if item.highlights.is_empty() {
        return label(&item.label, 14.0, 400.0, t.text)
            .grow(1.0)
            .shrink()
            .truncate();
    }
    let mut row_ = row().grow(1.0).shrink().clip_rounded(0.0);
    let mut at = 0;
    for &(start, end) in &item.highlights {
        if start > at {
            row_ = row_.child(label(&item.label[at..start], 14.0, 400.0, t.text));
        }
        row_ = row_.child(el().radius(3.0).fill(t.wash(0.14)).child(label(
            &item.label[start..end],
            14.0,
            500.0,
            t.text,
        )));
        at = end;
    }
    if at < item.label.len() {
        row_ = row_.child(label(&item.label[at..], 14.0, 400.0, t.text));
    }
    row_
}

/// Whether the palette's archived answer is still in
/// flight (v1 `loadingArchived`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum ArchivedLoad {
    Loading,
    Settled,
}

/// What a screen reader hears from the palette (v1
/// `paletteSpoken.ts`): loading first, then the empty
/// line word for word, then a query's result count;
/// browsing with no query stays silent, since the rows
/// themselves are the announcement then.
fn palette_spoken(
    query: &str,
    results: usize,
    loading_archived: ArchivedLoad,
    empty_text: &str,
) -> String {
    if loading_archived == ArchivedLoad::Loading {
        "Loading archived threads.".to_owned()
    } else if results == 0 {
        empty_text.to_owned()
    } else if query.trim().is_empty() {
        String::new()
    } else if results == 1 {
        "1 result.".to_owned()
    } else {
        format!("{results} results.")
    }
}

fn palette(s: &State, t: Tokens) -> El {
    let items = palette_items(s);
    let tab = match s.rest.palette_tab {
        PaletteTab::Active => 0,
        PaletteTab::Archived => 1,
        PaletteTab::All => 2,
    };
    // Highlight outline: v1 brand accent, measured off the
    // 49fe014 refs (#526d28 light, #a1b17f dark — the dark
    // outline is muted, not the solid Koko lime accent).
    let brand = if t.dark {
        hue(0x00A1_B17F)
    } else {
        hue(0x0052_6D28)
    };
    // The empty line is spoken word for word through the
    // live region below, so it is named once here (v1).
    let empty_text = if s.rest.palette_tab == PaletteTab::Archived
        && s.rest.palette_query.text.trim().is_empty()
    {
        "No archived threads."
    } else {
        "No matches. Try a thread title or a project name."
    };
    // Archived rows still loading for this query read as
    // loading, never as empty (v1); a failed search
    // settles to the empty copy and retries on the next
    // keystroke/tab switch.
    let archived_loading = items.is_empty()
        && s.client.is_some()
        && s.rest.palette_tab != PaletteTab::Active
        && (s.rest.archived_key.as_deref() != Some(s.rest.palette_query.text.trim())
            || s.rest.archived.loading());
    let spoken = palette_spoken(
        &s.rest.palette_query.text,
        items.len(),
        if archived_loading {
            ArchivedLoad::Loading
        } else {
            ArchivedLoad::Settled
        },
        empty_text,
    );
    let mut list = col().key("palette-list").px(8.0);
    if items.is_empty() {
        list = list.child(col().items_center().py(40.0).child(label(
            if archived_loading {
                "Loading archived threads\u{2026}"
            } else {
                empty_text
            },
            13.5,
            400.0,
            t.dim(0.6),
        )));
    }
    let mut group = "";
    for (i, item) in items.iter().enumerate() {
        if item.group != group {
            if !group.is_empty() {
                list = list.child(el().h(1.0).mx(8.0).my(5.0).fill(t.wash(0.09)));
            }
            group = item.group;
            list = list.child(
                col()
                    .h(33.0)
                    .justify_center()
                    .child(label(group, 12.0, 500.0, t.dim(0.62)).pl(9.0).mt(3.0)),
            );
        }
        let action = item.action.clone();
        let highlighted = i == s.rest.palette_highlight.min(items.len().saturating_sub(1));
        list = list.child(
            row()
                .key(format!("palette-item-{i}"))
                .role("option")
                .label(item.label.clone())
                .a11y_selected(highlighted)
                .h(32.0)
                .items_center()
                .gap(9.0)
                .px(8.0)
                .radius(10.0)
                .fill(if highlighted {
                    t.wash(0.035)
                } else {
                    Color::TRANSPARENT
                })
                .border(
                    2.0,
                    if highlighted {
                        brand
                    } else {
                        Color::TRANSPARENT
                    },
                )
                .hover(t.wash(0.035))
                .press_fill(t.wash(0.06))
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    run_palette_tx(s, action.clone(), tx)
                })
                .child(
                    el().size(20.0, 20.0).center().child(
                        crate::pals_ui::thread_avatar(&s.pals_ui, &item.thread_id, 14.0, t)
                            .unwrap_or_else(|| icon(item.glyph, 15.0).color(t.pack(item.color))),
                    ),
                )
                .child(palette_label(item, t))
                .child(if item.keys.is_empty() {
                    label(&item.meta, 12.0, 400.0, t.dim(0.55)).truncate()
                } else {
                    palette_kbd(item.keys, t)
                }),
        );
    }
    let panel = col()
        .key("palette")
        .w(672.0)
        .pt(2.0)
        .radius(16.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.055))
        .clip_rounded(16.0)
        // Screen-reader announcer (v1 `palette-announcer`:
        // role status, aria-live polite, 1x1 invisible);
        // zero-size here so the panel geometry is the
        // refs' exactly.
        .child(
            el().key("palette-announcer")
                .role("status")
                .live_region(LiveRegion::Polite)
                .label(spoken)
                .size(0.0, 0.0),
        )
        .child(
            row()
                .h(46.0)
                .items_center()
                .gap(4.0)
                .px(17.0)
                .child(
                    el().size(20.0, 20.0)
                        .center()
                        .child(icon(&SEARCH, 15.0).color(t.dim(0.55))),
                )
                .child(
                    text_input(&s.rest.palette_query, font(15.0, 400.0))
                        .single_line()
                        .key("palette-input")
                        .label("Search the palette")
                        .color(t.text)
                        .placeholder(
                            "Search threads, notes, tasks, projects, and commands",
                            t.dim(0.42),
                        )
                        .on_edit(|s: &mut State| &mut s.rest.palette_query)
                        .on_submit(|s: &mut State, tx: &mut rune::Tx| run_highlighted(s, tx))
                        .grow(1.0)
                        .shrink(),
                ),
        )
        .child(
            row()
                // 25: list/group/selected rows land 1px up
                // on the 49fe014 refs (selected y261-292).
                .h(25.0)
                .items_center()
                .gap(8.0)
                .px(17.0)
                .child(palette_tabs(&palette_tab_labels(s), tab, t))
                .child(el().grow(1.0))
                .child(palette_kbd(&["Ctrl", "Tab"], t)),
        )
        .child(
            list.scroll(ScrollSpec::default())
                .shrink()
                .min_h(0.0)
                // Panel bottom border paints y574 in
                // the 49fe014 refs, not 573.
                .max_h(347.0),
        );
    col()
        .key("palette-scrim")
        .w_full()
        .h_full()
        .items_center()
        .pt(155.0)
        // v1 scrim is flat (r5 ref bg ratio 0.40 light,
        // 0.38 dark = alpha 0.60/0.62). Light stays 0.61:
        // at 0.60 the bg is exact but transcript/sidebar
        // AA mismatch under the scrim costs more Δ8 than
        // the 2/255 bg error; revisit when bg closes.
        .fill(Color::BLACK.alpha(if t.dark { 0.62 } else { 0.61 }))
        // Shadow on the wrapper: clip_rounded on the panel
        // itself clips its own shadow (ref band below the
        // panel is ~11/255 darker than the flat scrim).
        .child(
            el().radius(16.0)
                .shadow(8.0, 40.0, Color::BLACK.alpha(0.25))
                .child(panel),
        )
        .absolute(0.0, 0.0)
}

/// One find hit over the open transcript (seeded/live fold).
struct LocalFindHit {
    role: &'static str,
    when: String,
    snippet: String,
}

fn find_hits(s: &State) -> Vec<LocalFindHit> {
    let q = s.rest.find_query.text.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for turn in &s.transcript {
        for (role, text, when) in [
            ("You", &turn.user, &turn.user_at),
            ("Assistant", &turn.assistant, &turn.at),
        ] {
            if text.to_lowercase().contains(&q) {
                let flat: String = text.chars().filter(|c| *c != '\n').collect();
                hits.push(LocalFindHit {
                    role,
                    when: when.clone(),
                    snippet: flat.chars().take(110).collect(),
                });
            }
        }
    }
    hits
}

/// One painted find row, live daemon hit or seeded fold.
struct FindRow {
    role: String,
    when: String,
    snippet: String,
}

/// Find in thread (v1 `find/FindBar.tsx`), 440 top-trailing.
/// Live, rows/count read the `threads.find` page for the
/// current criteria (stale pages never paint); seeded (no
/// client) they fold the open transcript, snap unchanged.
fn find_bar(s: &State, t: Tokens) -> El {
    let live = s.client.is_some();
    let criteria = s.rest.find_criteria();
    let searched_current = criteria.as_ref().is_some_and(|(query, from, to)| {
        s.rest.find_key.as_ref()
            == Some(&(
                s.rest.find_thread.clone(),
                query.clone(),
                from.clone(),
                to.clone(),
            ))
    });
    // A settled page for the current criteria paints live
    // or seeded (the find scene seeds the r5 page); stale
    // criteria never paint it.
    let page = if searched_current {
        s.rest.find.data()
    } else {
        None
    };
    let rows: Vec<FindRow> = match page {
        Some(page) => page
            .hits
            .iter()
            .map(|hit: &FindHit| FindRow {
                role: hit.role_label().to_owned(),
                when: hit.when_label(),
                snippet: hit.snippet.clone(),
            })
            .collect(),
        None if live => Vec::new(),
        None => find_hits(s)
            .into_iter()
            .map(|hit| FindRow {
                role: hit.role.to_owned(),
                when: hit.when,
                snippet: hit.snippet,
            })
            .collect(),
    };
    // v1 findCount over the session, held page included:
    // an edit keeps the old count (and a failure its
    // headline) until the new search settles, and the
    // debounce alone never paints "Searching…". The
    // seeded local fold (no daemon, no settled page for
    // the edited query) counts its own rows instead.
    let failed = live && s.rest.find.error().is_some();
    let held = s.rest.find.data();
    let count = if live || searched_current {
        find_count(&FindCount {
            criteria: criteria.is_some(),
            failure: if live { s.rest.find.error() } else { None },
            searched_current,
            searching: s.rest.find.loading(),
            hits: held.map_or(0, |page| page.hits.len()),
            hits_offset: s.rest.find_hits_offset,
            truncated: held.is_some_and(|page| page.truncated),
            total: held.and_then(|page| page.total),
            index: s.rest.find_index,
        })
    } else if criteria.is_none() {
        String::new()
    } else if rows.is_empty() {
        "No results".to_owned()
    } else {
        format!(
            "{} of {}",
            s.rest.find_index.min(rows.len() - 1) + 1,
            rows.len()
        )
    };
    let shown = rows.len().min(s.rest.find_render_cap);
    let more_shown = shown < rows.len();
    let more_loaded = page.is_some_and(|page| page.truncated);
    // v1 find fields: light popover_field, dark #3a3a3a
    // (ref fill 58 over panel 46; token paints 52).
    let field = if t.dark {
        hue(0x003A_3A3A)
    } else {
        t.popover_field
    };
    // Faint find ink (From/To/Showing/when): ref glyph
    // cores ~8 darker light / ~4 brighter dark than
    // dim 0.34/0.29 painted; 0.38/0.31 matches.
    let faint = t.dim(if t.dark { 0.31 } else { 0.38 });
    let date_field =
        |key: &str, name: &str, edit: &TextEdit, pick: fn(&mut State) -> &mut TextEdit| {
            let invalid = !edit.text.is_empty() && find_day(&edit.text).is_none();
            row()
                .key(key.to_owned())
                .w(104.0)
                .h(24.0)
                .items_center()
                .px(8.0)
                .radius(8.0)
                .fill(field)
                .border(1.0, if invalid { t.red } else { Color::TRANSPARENT })
                .child(
                    text_input(edit, font(12.0, 400.0).mono())
                        .single_line()
                        .key(format!("{key}-input"))
                        .label(name.to_owned())
                        .color(t.text)
                        .placeholder("YYYY-MM-DD", t.dim(0.42))
                        .on_edit(pick)
                        .on_key_preview(|s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx| {
                            if ev.key == Key::Escape {
                                s.rest.close_find(tx);
                                true
                            } else {
                                false
                            }
                        })
                        .grow(1.0)
                        .shrink(),
                )
        };
    let mut panel = col()
        .key("thread-find-bar")
        .w(440.0)
        .pt(5.0)
        .pb(5.0)
        .pl(7.0)
        .pr(5.0)
        .gap(4.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.07))
        // v1 shadow y2 blur8 spread-2 alpha .12/.4; Rune
        // has no spread, so light blur/alpha spread it.
        .shadow(
            2.0,
            if t.dark { 8.0 } else { 14.0 },
            Color::BLACK.alpha(if t.dark { 0.4 } else { 0.07 }),
        )
        .child(
            row()
                .h(32.0)
                .items_center()
                .gap(4.0)
                .child(
                    row()
                        .w(220.0)
                        .h(28.0)
                        .items_center()
                        .gap(6.0)
                        .px(10.0)
                        .radius(9.0)
                        .fill(field)
                        .child(icon(&FIND_SEARCH, 14.0).color(t.dim(0.34)))
                        .child(
                            text_input(&s.rest.find_query, font(13.0, 400.0).lh(16.0))
                                .single_line()
                                .key("thread-find-field")
                                .label("Find in thread")
                                .color(t.text)
                                .placeholder("Find", t.dim(0.4))
                                .on_edit(|s: &mut State| &mut s.rest.find_query)
                                .on_submit(|s: &mut State, tx: &mut rune::Tx| {
                                    let local = find_hits(s).len();
                                    if s.rest.step_find(Step::Next, local) {
                                        reveal_find(s, tx);
                                    }
                                })
                                // ⇧Enter steps back (v1 FindBar
                                // onSubmit shift); Rune's submit
                                // carries no modifiers, so the
                                // field previews the key itself.
                                .on_key_preview(
                                    |s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx| {
                                        if ev.key == Key::Enter
                                            && ev.mods.shift
                                            && !ev.mods.cmd
                                            && !ev.mods.ctrl
                                            && !ev.mods.alt
                                        {
                                            let local = find_hits(s).len();
                                            if s.rest.step_find(Step::Prev, local) {
                                                reveal_find(s, tx);
                                            }
                                            true
                                        } else {
                                            false
                                        }
                                    },
                                )
                                .grow(1.0)
                                .shrink(),
                        )
                        .child(if s.rest.find_query.text.is_empty() {
                            el().size(0.0, 0.0)
                        } else {
                            el().key("thread-find-clear")
                                .role("button")
                                .label("Clear find query")
                                .size(16.0, 16.0)
                                .radius(8.0)
                                .center()
                                .fill(t.wash(0.12))
                                .hover(t.wash(0.2))
                                .on_press(|s: &mut State, tx: &mut rune::Tx| {
                                    // v1 SearchField clear is
                                    // onChange('') inside the
                                    // field: criteria edit only
                                    // (a date range left behind
                                    // re-searches, the wash
                                    // stands until it settles),
                                    // focus stays in the field.
                                    s.rest.find_query = TextEdit::default();
                                    tx.focus("thread-find-field", false);
                                })
                                .child(icon(&FIND_X, 9.0).color(if t.dark {
                                    hue(0x0018_1818)
                                } else {
                                    Color::WHITE
                                }))
                        }),
                )
                .child(
                    label(
                        &count,
                        12.0,
                        400.0,
                        if failed { t.red } else { t.dim(0.58) },
                    )
                    .key("thread-find-count")
                    .pl(4.0)
                    .pr(2.0)
                    .min_w(72.0)
                    .max_w(200.0)
                    .grow(1.0)
                    .truncate(),
                )
                .child(find_btn(
                    "thread-find-previous",
                    &CHEV_U,
                    "Previous match",
                    t,
                    t.dim(if rows.is_empty() { 0.34 } else { 0.55 }),
                    rows.is_empty(),
                    |s: &mut State, tx: &mut rune::Tx| {
                        let local = find_hits(s).len();
                        if s.rest.step_find(Step::Prev, local) {
                            reveal_find(s, tx);
                        }
                    },
                ))
                .child(find_btn(
                    "thread-find-next",
                    &FIND_CHEV_D,
                    "Next match",
                    t,
                    t.dim(if rows.is_empty() { 0.34 } else { 0.55 }),
                    rows.is_empty(),
                    |s: &mut State, tx: &mut rune::Tx| {
                        let local = find_hits(s).len();
                        if s.rest.step_find(Step::Next, local) {
                            reveal_find(s, tx);
                        }
                    },
                ))
                .child(find_btn(
                    "thread-find-close",
                    &FIND_X,
                    "Close find",
                    t,
                    t.dim(0.55),
                    false,
                    |s: &mut State, tx: &mut rune::Tx| s.rest.close_find(tx),
                )),
        )
        .child(
            row()
                .items_center()
                .gap(6.0)
                .pl(2.0)
                // Ref date-row label ink y104-111; centred
                // labels sat y103-110, mt2 nets +1.
                .child(label("From", 11.0, 400.0, faint).mt(2.0))
                .child(date_field(
                    "thread-find-from",
                    "Find from date",
                    &s.rest.find_from,
                    |s: &mut State| &mut s.rest.find_from,
                ))
                .child(label("To", 11.0, 400.0, faint).mt(2.0))
                // Ref second field x985, ours x984 (the
                // fractional To width rounds up in v1).
                .child(
                    date_field(
                        "thread-find-to",
                        "Find to date",
                        &s.rest.find_to,
                        |s: &mut State| &mut s.rest.find_to,
                    )
                    .ml(1.0),
                )
                .child(
                    if rows.is_empty()
                        || (live && (s.rest.find.loading() || s.rest.find.error().is_some()))
                    {
                        // v1 paints Showing only once the search
                        // for the current criteria is done; a
                        // re-search keeps the rows, not the line.
                        el().size(0.0, 0.0)
                    } else {
                        // v1: Showing {shown} of {total|loaded+}
                        let of = page.and_then(|page| page.total).map_or_else(
                            || format!("{}{}", rows.len(), if more_loaded { "+" } else { "" }),
                            |total| total.to_string(),
                        );
                        label(&format!("Showing {shown} of {of}"), 11.0, 400.0, faint)
                            .mt(2.0)
                            .truncate()
                    },
                ),
        );
    if !rows.is_empty() {
        let mut results = col().key("thread-find-results").max_h(320.0).pr(2.0);
        for (i, hit) in rows.iter().take(shown).enumerate() {
            let active = i == s.rest.find_index.min(rows.len() - 1);
            results = results.child(
                col()
                    .key(format!("thread-find-result-{i}"))
                    .role("button")
                    .label(format!("{}: {}", hit.role, hit.snippet))
                    .gap(1.0)
                    .py(5.0)
                    .px(8.0)
                    .radius(8.0)
                    .fill(if active {
                        t.wash(0.035)
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(t.wash(0.045))
                    .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                        s.rest.select_find(i);
                        reveal_find(s, tx);
                    })
                    .child(
                        row()
                            .gap(6.0)
                            .child(
                                label(&hit.role, 11.0, 500.0, t.dim(0.58))
                                    .font(font(11.0, 500.0).lh(18.0)),
                            )
                            .child(
                                // Ref when ink x886, ours
                                // x885 (role width rounds
                                // up in v1).
                                label(&hit.when, 11.0, 400.0, faint)
                                    .font(font(11.0, 400.0).lh(18.0))
                                    .ml(1.0),
                            ),
                    )
                    .child(
                        label(&hit.snippet, 12.0, 400.0, t.text)
                            .font(font(12.0, 400.0).lh(16.0))
                            .truncate(),
                    ),
            );
        }
        if more_shown || more_loaded {
            let more_label = if s.rest.find_paging {
                "Loading\u{2026}".to_owned()
            } else if let Some(total) = page.and_then(|page| page.total) {
                format!(
                    "Show more ({} more)",
                    total.saturating_sub(
                        s.rest.find_hits_offset + u64::try_from(rows.len()).unwrap_or(u64::MAX)
                    )
                )
            } else {
                "Show more results".to_owned()
            };
            results = results.child(
                row()
                    .key("thread-find-more")
                    .role("button")
                    .label(more_label.clone())
                    .pt(6.0)
                    .pb(6.0)
                    .px(8.0)
                    .radius(8.0)
                    .hover(t.wash(0.045))
                    .on_press(move |s: &mut State| {
                        s.rest.find_render_cap += FIND_RENDER_PAGE;
                        if !more_shown {
                            let offset = s.rest.find_hits_offset
                                + u64::try_from(s.rest.find.data().map_or(0, |p| p.hits.len()))
                                    .unwrap_or(u64::MAX);
                            s.rest.queue_find(offset);
                        }
                    })
                    .child(label(&more_label, 12.0, 400.0, t.accent_fg())),
            );
        }
        panel = panel.child(results.scroll(ScrollSpec::default()).shrink().min_h(0.0));
    }
    // Transcript card starts at x=308 (rail 52 + sidebar 256);
    // v1 anchors right 16 inside it: 1280-8-16-440 = 816.
    panel.absolute(815.0, 55.0)
}

/// v1 `TAILSCALE_DOWNLOAD` (machines/NetworkIntro.tsx):
/// Get Tailscale opens this in the browser (`openUrl`).
pub const TAILSCALE_DOWNLOAD: &str = "https://tailscale.com/download";

/// Opens Settings on the Machines tab and re-reads
/// `network.status` (v1 machines-tab fetch; connect already
/// fetched once). The machines surface is the settings pane
/// (v1 `settings/Machines.tsx`), not a standalone page.
pub fn open_machines(s: &mut State) {
    s.rest.page = Page::Home;
    s.settings.open = true;
    s.settings.schedules_open = false;
    s.settings.tab = crate::settings::MACHINES_TAB;
    s.rest.queue_machine(MachineAction::Refresh);
    s.rest.queue_machine(MachineAction::OutboxList);
    s.rest.queue_machine(MachineAction::ClipboardStatus);
}

/// Opens the add-machine dialog with a clean error line.
pub fn open_add_machine(s: &mut State) {
    s.rest.dialog_error = None;
    s.rest.dialog = Some(Dialog::AddMachine);
}

/// Opens the SSH-add dialog (v1 `showEnvironmentDialog
/// {kind:'add'}`, SSH tab first): clean fields, host
/// suggestions from `~/.ssh/config` (v1 `listSshHosts`;
/// unreadable config is no suggestions, never an error).
pub fn open_add_ssh(s: &mut State) {
    s.rest.dialog_error = None;
    s.rest.dialog_input = TextEdit::default();
    s.rest.dialog_address = TextEdit::default();
    s.rest.dialog_data_dir = TextEdit::default();
    s.rest.ssh_connected = false;
    s.rest.ssh_hosts = std::env::var_os("HOME")
        .map(|home| std::path::PathBuf::from(home).join(".ssh/config"))
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|text| crate::machines_rpc::ssh_config_hosts(&text))
        .unwrap_or_default();
    s.rest.dialog = Some(Dialog::AddSshMachine { advanced: false });
}

/// SSH-add submit (v1 `SshForm.submit`, connect step):
/// name 1-80, target parsed rule-for-rule, then a real
/// key-only ssh probe (`BatchMode`, v1 ssh arguments)
/// on a thread; the tick folds its settle. Install /
/// start / pair bootstrap legs stay owed and are named
/// on success, never faked as added.
pub fn submit_add_ssh(s: &mut State) {
    if s.rest.ssh_busy {
        return;
    }
    let name = s.rest.dialog_input.text.trim().to_owned();
    if name.is_empty() || name.chars().count() > 80 {
        s.rest.dialog_error = Some("Enter a machine name of 1\u{2013}80 characters".to_owned());
        return;
    }
    let typed = s.rest.dialog_address.text.trim().to_owned();
    let parsed = match crate::machines_rpc::parse_ssh_target(&typed) {
        Ok(parsed) => parsed,
        Err(reason) => {
            s.rest.dialog_error = Some(reason);
            return;
        }
    };
    s.rest.dialog_error = None;
    s.rest.ssh_connected = false;
    s.rest.ssh_busy = true;
    let slot = s.rest.ssh_result.clone();
    std::thread::spawn(move || {
        let destination = parsed
            .target
            .strip_suffix(']')
            .and_then(|head| {
                head.rsplit_once('[').map(|(user, addr)| {
                    if user.is_empty() {
                        addr.to_owned()
                    } else {
                        format!("{user}{addr}")
                    }
                })
            })
            .unwrap_or_else(|| parsed.target.clone());
        let mut command = std::process::Command::new("ssh");
        command.args([
            "-o",
            "BatchMode=yes",
            "-o",
            "StrictHostKeyChecking=accept-new",
            "-o",
            "ConnectTimeout=15",
            "-o",
            "LogLevel=ERROR",
        ]);
        if let Some(port) = parsed.port {
            command.args(["-p", &port.to_string()]);
        }
        let result = command
            .arg(&destination)
            .arg("true")
            .stdin(std::process::Stdio::null())
            .output()
            .map_err(|_| "Start ssh; install OpenSSH and make sure `ssh` is on PATH".to_owned())
            .and_then(|output| {
                if output.status.success() {
                    Ok(())
                } else {
                    Err(crate::machines_rpc::explain_ssh_failure(
                        &destination,
                        output.status.code(),
                        &String::from_utf8_lossy(&output.stderr),
                    ))
                }
            });
        if let Ok(mut slot) = slot.lock() {
            *slot = Some(result);
        }
    });
}

/// Accent pill (v1 machines card actions): tinted fill,
/// accent 13/600 label, 24 tall. Light measured off the
/// b482d8f machines refs; dark is lime ink on a 16% lime
/// tint over the card (#1583).
fn blue_pill(
    key: &str,
    text: &str,
    glyph: Option<&'static Icon>,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let ink = t.accent_fg();
    let mut pill = row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(24.0)
        .items_center()
        .gap(6.0)
        .px(10.0)
        .radius(7.0)
        .fill(if t.dark {
            hue(0x003D_4232)
        } else {
            hue(0x00D1_DCE1)
        })
        .hover(t.wash(0.05))
        .on_press(on_press)
        .child(label(text, 13.0, 600.0, ink));
    if let Some(glyph) = glyph {
        pill = pill.child(icon(glyph, 13.0).color(ink));
    }
    pill
}

/// One OS tile in the turn-on row cluster (T/W/L, 20px,
/// radius 5; fills/letters measured off the refs).
fn os_tile(letter: &str, fill: u32, ink: u32) -> El {
    el().size(20.0, 20.0)
        .radius(5.0)
        .center()
        .fill(hue(fill))
        .child(label(letter, 12.0, 600.0, hue(ink)))
}

/// Machines settings pane (v1 `settings/Machines.tsx`): the
/// "Your network" card — couldn't-find-Tailscale row when
/// Tailscale is missing, then the turn-on row (enabled swaps
/// in Show-a-code/Add/Turn-off) — with the live member list,
/// found-on-tailnet rows and loading/problem lines below it.
/// Seeded scene state is missing+off, painting the ref card
/// exactly; live states extend the same pane, nothing is
/// deleted to match the snap.
/// "Name your machines" (v1 `NameYourMachines`,
/// settings/Machines.tsx at 7d6028d): members whose name
/// a host made up, each with a rename field; "Not now"
/// dismisses for good. Live + network-on only, so the
/// seeded missing-Tailscale card is unchanged. The
/// machine badge glyph is the card icon here (no
/// per-machine glyph model yet, federation owed).
fn machines_names_hint(s: &State, t: Tokens) -> Option<El> {
    let rest = &s.rest;
    if !rest.machines_live || !rest.network_enabled {
        return None;
    }
    let unnamed = rest.unnamed_machines();
    if unnamed.is_empty() {
        return None;
    }
    let card_fill = if t.dark { t.card } else { hue(0x00EB_EAE4) };
    let hint = if unnamed.len() == 1 {
        "This machine has a name its host made up. A name you recognise shows on its badge, in the thread header and in the machine picker."
    } else {
        "These machines have names their hosts made up. A name you recognise shows on its badge, in the thread header and in the machine picker."
    };
    let mut card = col()
        .radius(12.0)
        .fill(card_fill)
        .border(1.0, t.wash(0.09))
        .clip_rounded(12.0)
        .child(
            label(hint, 13.0, 400.0, t.dim(0.62))
                .wrap()
                .px(18.0)
                .pt(14.0)
                .pb(6.0),
        );
    for machine in unnamed {
        let id = machine.id.clone();
        let draft = rest
            .name_hint_inputs
            .iter()
            .find(|(key, _)| key == &id)
            .map_or_else(TextEdit::default, |(_, edit)| edit.clone());
        let busy = rest.name_hint_busy.as_deref() == Some(id.as_str());
        let saveable = !draft.text.trim().is_empty() && !busy;
        let field_id = id.clone();
        let submit_id = id.clone();
        let save_id = id.clone();
        card = card.child(
            row()
                .key(format!("name-hint-{id}"))
                .items_center()
                .gap(8.0)
                .px(18.0)
                .pt(6.0)
                .pb(10.0)
                .child(
                    icon(if machine.local { &LAPTOP } else { &SERVER }, 18.0)
                        .color(hue(0x004B_80D4)),
                )
                .child(
                    label(&machine.name, 13.0, 400.0, t.dim(0.62))
                        .truncate()
                        .w(150.0)
                        .shrink(),
                )
                .child(
                    row()
                        .h(34.0)
                        .grow(1.0)
                        .items_center()
                        .px(10.0)
                        .radius(8.0)
                        .fill(t.popover_field)
                        .border(1.0, t.wash(0.08))
                        .child(
                            text_input(&draft, font(14.0, 400.0))
                                .single_line()
                                .key(format!("name-hint-input-{id}"))
                                .label(format!("New name for {}", machine.name))
                                .color(t.text)
                                .placeholder("For example, Studio PC", t.dim(0.4))
                                .on_edit(move |s: &mut State| s.rest.name_hint_input_mut(&field_id))
                                .on_submit(move |s: &mut State, _| {
                                    s.rest.save_name_hint(&submit_id);
                                })
                                .grow(1.0)
                                .shrink(),
                        ),
                )
                .child(if saveable {
                    primary(
                        &format!("name-hint-save-{id}"),
                        "Rename",
                        t,
                        move |s: &mut State| {
                            s.rest.save_name_hint(&save_id);
                        },
                    )
                } else {
                    row()
                        .key(format!("name-hint-save-{id}"))
                        .role("button")
                        .label("Rename".to_owned())
                        .h(32.0)
                        .items_center()
                        .px(14.0)
                        .radius(8.0)
                        .fill(t.wash(0.06))
                        .child(label(
                            if busy { "Renaming…" } else { "Rename" },
                            13.5,
                            500.0,
                            t.dim(0.4),
                        ))
                }),
        );
    }
    Some(
        col()
            .key("name-your-machines")
            .pb(30.0)
            .child(
                row()
                    .h(36.0)
                    .pb(12.0)
                    .items_center()
                    .child(
                        label("Name your machines", 14.0, 600.0, t.text)
                            .pl(2.0)
                            .grow(1.0),
                    )
                    .child(button(
                        "machines-names-dismiss",
                        "Not now",
                        t,
                        |s: &mut State| {
                            s.rest.dismiss_names_hint();
                        },
                    )),
            )
            .child(card),
    )
}

pub fn machines_pane(s: &State, t: Tokens) -> Vec<El> {
    let rest = &s.rest;
    let card_fill = if t.dark { t.card } else { hue(0x00EB_EAE4) };
    let mut card = col()
        .key("page-machines")
        .radius(12.0)
        .fill(card_fill)
        .border(1.0, t.wash(0.09))
        .clip_rounded(12.0);
    if rest.tailscale_missing {
        card = card
            .child(
                row()
                    .items_center()
                    .gap(12.0)
                    .px(18.0)
                    .pt(16.0)
                    .pb(13.0)
                    .child(icon(&TAILSCALE_DOTS, 20.0).color(t.dim(0.75)))
                    .child(
                        col()
                            .gap(4.0)
                            .child(
                                label("Koko couldn’t find Tailscale", 14.0, 500.0, t.text)
                                    .font(font(14.0, 500.0).lh(21.0)),
                            )
                            .child(
                                label(
                                    "Download and install Tailscale on this computer. Open it and sign in to create a private connection between your computers.",
                                    14.0,
                                    400.0,
                                    t.dim(0.62),
                                )
                                .font(font(14.0, 400.0).lh(24.0))
                                .wrap()
                                .w(451.0)
                                .shrink(),
                            ),
                    )
                    .child(el().grow(1.0))
                    .child(blue_pill(
                        "machines-get-tailscale",
                        "Get Tailscale",
                        Some(&EXT_LINK),
                        t,
                        |s: &mut State| {
                            s.rest.open_url_pending =
                                Some(TAILSCALE_DOWNLOAD.to_owned());
                        },
                    ))
                    .child(icon(&WIFI, 16.0).color(t.dim(0.55))),
            )
            .child(el().h(1.0).fill(t.wash(0.09)));
    }
    // Turn-on row: seeded/off paints the ref row; live-enabled
    // swaps copy + Show-a-code controls in the same row.
    let tiles = row()
        .gap(2.0)
        .child(col().child(el().h(18.0)).child(os_tile(
            "T",
            if t.dark { 0x0058_2D42 } else { 0x00FF_D8E9 },
            if t.dark { 0x00E8_AAD5 } else { 0x0098_2B56 },
        )))
        .child(
            col()
                .gap(2.0)
                .child(os_tile(
                    "W",
                    if t.dark { 0x0000_4653 } else { 0x00BF_EFF9 },
                    if t.dark { 0x007F_E3F2 } else { 0x0000_7A8A },
                ))
                .child(os_tile(
                    "L",
                    if t.dark { 0x0046_335A } else { 0x00ED_DDFF },
                    if t.dark { 0x00BA_B0FF } else { 0x008E_4080 },
                )),
        );
    let mut network = col().gap(4.0).child(
        label(
            if rest.network_enabled {
                "Your machines can find each other"
            } else {
                "Use all your computers from one window"
            },
            14.0,
            500.0,
            t.dim(0.88),
        )
        .font(font(14.0, 500.0).lh(21.0)),
    );
    network = network.child(
        label(
            if rest.network_enabled {
                "Machines signed in to the same Tailscale account join without a code."
            } else {
                "Turn on the Koko network to use agents, terminals and previews on your other computers from this sidebar."
            },
            14.0,
            400.0,
            t.dim(0.62),
        )
        .font(font(14.0, 400.0).lh(24.0))
        .wrap()
        .w(451.0)
        .shrink(),
    );
    if rest.network_enabled {
        network = network.child(el().h(8.0)).child(
            row()
                .items_center()
                .gap(8.0)
                .child(blue_pill(
                    "machines-show-code",
                    if rest.machines_busy {
                        "Working…"
                    } else {
                        "Show a code"
                    },
                    None,
                    t,
                    |s: &mut State| {
                        s.rest.queue_machine(MachineAction::ShowCode);
                    },
                ))
                .child(button(
                    "machines-add",
                    "Add a machine",
                    t,
                    |s: &mut State| open_add_machine(s),
                ))
                .child(button(
                    "machines-add-ssh",
                    "Add over SSH",
                    t,
                    |s: &mut State| open_add_ssh(s),
                ))
                .child(ghost(
                    "machines-network-off",
                    "Turn off",
                    t,
                    |s: &mut State| {
                        s.rest.queue_machine(MachineAction::SetEnabled(false));
                    },
                )),
        );
        if let Some(code) = &rest.machine_code {
            let address = if rest.machine_code_endpoints.is_empty() {
                "No reachable address yet.".to_owned()
            } else {
                format!("Address: {}", rest.machine_code_endpoints.join(", "))
            };
            network = network
                .child(el().h(8.0))
                .child(
                    label(code, 20.0, 600.0, t.text)
                        .key("machines-shown-code")
                        .font(font(20.0, 600.0).mono()),
                )
                .child(label(&address, 13.0, 400.0, t.dim(0.62)).wrap())
                .child(
                    label(
                        "Another machine of yours enters it to add this one. The code works for ten minutes.",
                        12.5,
                        400.0,
                        t.dim(0.5),
                    )
                    .wrap(),
                );
        }
    } else {
        let mut actions = row()
            .items_center()
            .gap(18.0)
            .child(blue_pill(
                "machines-network",
                if rest.machines_busy {
                    "Turning on…"
                } else {
                    "Turn on Koko network"
                },
                None,
                t,
                |s: &mut State| {
                    s.rest.queue_machine(MachineAction::SetEnabled(true));
                },
            ))
            .child(
                label("What is this?", 13.0, 400.0, t.dim(0.8))
                    .key("machines-what")
                    .role("button")
                    .label("What is this?".to_owned())
                    .on_press(|s: &mut State| {
                        s.network_intro.open_from_settings();
                    }),
            );
        if !rest.tailscale_missing {
            // Add-by-code stays reachable whenever the ref
            // card is not the whole story (Tailscale present).
            actions = actions.child(button(
                "machines-add",
                "Add a machine",
                t,
                |s: &mut State| open_add_machine(s),
            ));
        }
        network = network.child(el().h(4.0)).child(actions);
    }
    card = card.child(
        row()
            .items_start()
            .gap(18.0)
            .px(18.0)
            .pt(18.0)
            // pb19: card bottom border lands y456 (49fe014).
            .pb(19.0)
            .child(tiles)
            .child(network.grow(1.0).shrink()),
    );
    // Section header like the other settings panes: 14/600,
    // min-height 24 + margin-bottom 12, title pad-left 2.
    // No top margin (generic `section` has none): the card
    // top lands on the ref row y208, not 4px under it.
    let mut sections = vec![
        col()
            .pb(30.0)
            .child(
                row()
                    .h(36.0)
                    .pb(12.0)
                    .items_center()
                    .child(label("Your network", 14.0, 600.0, t.text).pl(2.0).grow(1.0)),
            )
            .child(card),
    ];
    if let Some(hint) = machines_names_hint(s, t) {
        sections.insert(0, hint);
    }
    // Live states below the card: loading until the first
    // status, problem named without wiping rows. The member
    // list paints once the network is on, or whenever
    // Tailscale is present; missing+off is the ref card only.
    let mut below = col().gap(12.0);
    let mut has_below = false;
    if !rest.machines_loaded && rest.machines_problem.is_none() {
        below = below.child(
            label("Looking for machines…", 13.5, 400.0, t.dim(0.62))
                .key("machines-loading")
                .pl(2.0),
        );
        has_below = true;
    }
    if let Some(problem) = &rest.machines_problem {
        below = below.child(
            label(problem, 13.5, 400.0, t.red)
                .key("machines-problem")
                .pl(2.0)
                .wrap(),
        );
        has_below = true;
    }
    let show_list = rest.network_enabled || !rest.tailscale_missing;
    if show_list {
        for (i, machine) in rest.machines.iter().enumerate() {
            has_below = true;
            let renaming = rest.renaming_machine == Some(i);
            let live = rest.machines_live;
            let paused = machine.paused;
            let mut actions = row().gap(6.0);
            if !machine.local || live {
                actions = actions.child(button(
                    &format!("machine-rename-{i}"),
                    "Rename",
                    t,
                    move |s: &mut State| {
                        let name = s
                            .rest
                            .machines
                            .get(i)
                            .map_or_else(String::new, |m| m.name.clone());
                        s.rest.renaming_machine = Some(i);
                        s.rest.machine_name = TextEdit::new(&name);
                    },
                ));
            }
            if !machine.local && live {
                actions = actions.child(button(
                    &format!("machine-pause-{i}"),
                    if paused { "Resume" } else { "Pause" },
                    t,
                    move |s: &mut State| {
                        if let Some(id) = s.rest.machines.get(i).map(|m| m.id.clone()) {
                            s.rest.queue_machine(MachineAction::Pause {
                                machine_id: id,
                                paused: !paused,
                            });
                        }
                    },
                ));
            }
            if !machine.local {
                actions = actions.child(button(
                    &format!("machine-remove-{i}"),
                    "Remove",
                    t,
                    move |s: &mut State| {
                        if let Some(machine) = s.rest.machines.get(i) {
                            s.rest.dialog_error = None;
                            s.rest.dialog = Some(Dialog::RemoveMachine {
                                machine_id: machine.id.clone(),
                                name: machine.name.clone(),
                                stolen: false,
                                also_remove: Vec::new(),
                            });
                        }
                    },
                ));
            }
            // v1 card fold: a restarting machine reads
            // Restarting… (warn dot), never offline.
            let restarting = rest
                .update_run
                .iter()
                .any(|row| row.machine_id == machine.id && row.phase == UpdatePhase::Restarting);
            let mut machine_card = col()
                .key(format!("machine-card-{i}"))
                .padding(18.0)
                .gap(10.0)
                .radius(12.0)
                .fill(card_fill)
                .border(1.0, t.wash(0.09))
                .child(
                    row()
                        .items_center()
                        .gap(12.0)
                        .child(
                            el().size(36.0, 36.0)
                                .radius(10.0)
                                .center()
                                .fill(t.wash(0.05))
                                .child(
                                    icon(if machine.local { &LAPTOP } else { &SERVER }, 18.0)
                                        .color(hue(0x004B_80D4)),
                                ),
                        )
                        .child(
                            col()
                                .grow(1.0)
                                .shrink()
                                .child(
                                    row()
                                        .items_center()
                                        .gap(8.0)
                                        .child(label(&machine.name, 15.0, 600.0, t.text).truncate())
                                        .child(el().size(7.0, 7.0).radius(3.5).fill(
                                            if restarting {
                                                hue(0x00D9_8A2E)
                                            } else if machine.online {
                                                t.green
                                            } else {
                                                t.dim(0.35)
                                            },
                                        ))
                                        .child(label(
                                            if restarting {
                                                "Restarting…"
                                            } else {
                                                &machine.status
                                            },
                                            12.0,
                                            400.0,
                                            t.dim(0.55),
                                        )),
                                )
                                .child(label(&machine.detail, 13.0, 400.0, t.dim(0.6)).truncate()),
                        )
                        .child(if machine.local && !live {
                            el().size(0.0, 0.0)
                        } else {
                            actions
                        }),
                );
            if renaming {
                machine_card = machine_card.child(
                    row()
                        .items_center()
                        .gap(8.0)
                        .child(
                            row()
                                .h(34.0)
                                .grow(1.0)
                                .items_center()
                                .px(10.0)
                                .radius(8.0)
                                .fill(t.popover_field)
                                .border(1.0, t.wash(0.08))
                                .child(
                                    text_input(&rest.machine_name, font(14.0, 400.0))
                                        .single_line()
                                        .key("machine-name-input")
                                        .label("Machine name")
                                        .color(t.text)
                                        .placeholder("Machine name", t.dim(0.4))
                                        .on_edit(|s: &mut State| &mut s.rest.machine_name)
                                        .grow(1.0)
                                        .shrink(),
                                ),
                        )
                        .child(primary(
                            "machine-name-save",
                            "Rename",
                            t,
                            move |s: &mut State| {
                                let name = s.rest.machine_name.text.trim().to_owned();
                                if !name.is_empty() {
                                    let id = s.rest.machines.get(i).map(|m| m.id.clone());
                                    // Live: the status answer renames
                                    // the card; offline/seeded keeps
                                    // the local edit (snap + tests).
                                    if !s.rest.machines_live
                                        && let Some(m) = s.rest.machines.get_mut(i)
                                    {
                                        m.name.clone_from(&name);
                                    }
                                    if let Some(machine_id) = id {
                                        s.rest.queue_machine(MachineAction::Rename {
                                            machine_id,
                                            name,
                                        });
                                    }
                                }
                                s.rest.renaming_machine = None;
                            },
                        ))
                        .child(ghost(
                            "machine-name-cancel",
                            "Cancel",
                            t,
                            |s: &mut State| {
                                s.rest.renaming_machine = None;
                            },
                        )),
                );
            }
            below = below.child(machine_card);
        }
        if rest.machines_live && rest.machines_loaded && rest.machines.len() <= 1 {
            below = below.child(
                label(
                    "This is your only machine. Machines on your Tailscale network show up below, and you can add one with a code.",
                    13.0,
                    400.0,
                    t.dim(0.62),
                )
                .key("machines-single")
                .pl(2.0)
                .wrap(),
            );
            has_below = true;
        }
    }
    // Found on the tailnet; the missing-Tailscale note is
    // the card row above, so only the stopped note paints.
    let note = if rest.tailscale_missing {
        None
    } else {
        rest.tailscale_note.as_ref()
    };
    if !rest.found_machines.is_empty() || note.is_some() {
        has_below = true;
        below = below.child(label("Found on your tailnet", 15.0, 600.0, t.text).pl(2.0));
        if let Some(note) = note {
            below = below.child(
                label(note, 13.0, 400.0, t.dim(0.62))
                    .key("found-tailscale-note")
                    .pl(2.0)
                    .wrap(),
            );
        }
        for entry in &rest.found_machines {
            let id = entry.id.clone();
            let mergeable = entry.mergeable;
            below = below.child(
                row()
                    .key(format!("found-{id}"))
                    .items_center()
                    .gap(12.0)
                    .padding(14.0)
                    .radius(12.0)
                    .fill(card_fill)
                    .border(1.0, t.wash(0.09))
                    .child(
                        col()
                            .grow(1.0)
                            .shrink()
                            .child(label(&entry.name, 15.0, 600.0, t.text).truncate())
                            .child(label(&entry.detail, 13.0, 400.0, t.dim(0.6)).truncate()),
                    )
                    .child(button(
                        &format!("found-add-{id}"),
                        if mergeable { "Merge" } else { "Add" },
                        t,
                        move |s: &mut State| {
                            s.rest.queue_machine(if mergeable {
                                MachineAction::MergeFound {
                                    found_id: id.clone(),
                                }
                            } else {
                                MachineAction::AddFound {
                                    found_id: id.clone(),
                                }
                            });
                        },
                    )),
            );
        }
    }
    if has_below {
        sections.push(below.pb(30.0));
    }
    sections
}

/// Sidebar machine filter menu (v1 `MachineFilter.tsx`):
/// "All machines" (checked when no filter is active), then
/// each member — local named "{name} (this computer)",
/// status word trailing, checked when it is the filter —
/// writing `Settings::machine_filter`, which the sidebar
/// lists fold through (`State::thread_on_machine` /
/// `project_on_machine`). Manage/Add/Reconnect stay below
/// the separator (this app's existing entries; v1's menu
/// is filter-only and its single-machine row opens
/// Settings > Machines directly).
fn machine_menu(s: &State, t: Tokens) -> El {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Check {
        Checked,
        Unchecked,
    }
    fn item(
        key: String,
        glyph: &'static Icon,
        name: String,
        meta: &str,
        check: Check,
        t: Tokens,
        on_press: impl Fn(&mut State) + 'static,
    ) -> El {
        let checked = check == Check::Checked;
        row()
            .key(key)
            .role("button")
            .label(name.clone())
            .a11y_selected(checked)
            .h(30.0)
            .items_center()
            .gap(8.0)
            .px(8.0)
            .radius(8.0)
            .hover(t.wash(0.05))
            .on_press(on_press)
            .child(icon(glyph, 15.0).color(t.dim(0.8)))
            .child(
                label(&name, 14.0, 400.0, t.text)
                    .grow(1.0)
                    .shrink()
                    .truncate(),
            )
            .child(label(meta, 12.0, 400.0, t.dim(0.5)))
            .child(el().size(14.0, 14.0).center().child(if checked {
                icon(&CHECK, 13.0).color(t.text)
            } else {
                el().size(0.0, 0.0)
            }))
    }
    let active = s.active_machine().map(str::to_owned);
    let mut menu = col()
        .key("machine-menu")
        .w(248.0)
        .padding(4.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
        .child(item(
            "machine-filter-all".to_owned(),
            &LAPTOP,
            "All machines".to_owned(),
            "",
            if active.is_none() {
                Check::Checked
            } else {
                Check::Unchecked
            },
            t,
            |s: &mut State| {
                s.rest.machine_menu_open = false;
                s.settings.machine_filter = None;
            },
        ));
    for machine in &s.rest.machines {
        let id = machine.id.clone();
        let name = if machine.local {
            format!("{} (this computer)", machine.name)
        } else {
            machine.name.clone()
        };
        menu = menu.child(item(
            format!("machine-filter-{id}"),
            &SERVER,
            name,
            &machine.status,
            if active.as_deref() == Some(id.as_str()) {
                Check::Checked
            } else {
                Check::Unchecked
            },
            t,
            move |s: &mut State| {
                s.rest.machine_menu_open = false;
                s.settings.machine_filter = Some(id.clone());
            },
        ));
    }
    menu.child(el().h(1.0).mx(8.0).my(4.0).fill(t.wash(0.09)))
        .child(item(
            "machine-manage".to_owned(),
            &GEAR,
            "Manage machines…".to_owned(),
            "",
            Check::Unchecked,
            t,
            |s: &mut State| {
                s.rest.machine_menu_open = false;
                open_machines(s);
            },
        ))
        .child(item(
            "machine-add-menu".to_owned(),
            &PLUS,
            "Add a machine…".to_owned(),
            "",
            Check::Unchecked,
            t,
            |s: &mut State| {
                s.rest.machine_menu_open = false;
                open_add_machine(s);
            },
        ))
        .child(item(
            "machine-reconnect".to_owned(),
            &HISTORY,
            "Reconnect".to_owned(),
            "",
            Check::Unchecked,
            t,
            |s: &mut State| {
                s.rest.machine_menu_open = false;
                reconnect(s);
            },
        ))
        .absolute(58.0, 92.0)
}

/// The terminal's own commands, claimed before the shell
/// sees the key (v1 `terminalCommand` + viewport
/// select-all, `terminal/keys.ts` at `b482d8f`): ⌘C/⌘V/⌘F/
/// ⌘End on macOS, Ctrl+Shift+C/V/F/End elsewhere (plain
/// Ctrl+C/V/F belong to the shell), ⇧⌘H / Ctrl+Shift+H
/// history, ⇧⌘I/X explain/fix, ⌘A / Ctrl+Shift+A
/// select-all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TermCommand {
    Copy,
    Paste,
    Find,
    Latest,
    History,
    Explain,
    Fix,
    SelectAll,
}

fn terminal_command(ev: &KeyEvent) -> Option<TermCommand> {
    let m = ev.mods;
    let ch = match &ev.key {
        Key::Command(c) => Some(*c),
        Key::Text(text) => {
            let mut chars = text.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => Some(c.to_ascii_lowercase()),
                _ => None,
            }
        }
        _ => None,
    };
    let mac = cfg!(target_os = "macos");
    // Shifted primary: ⇧⌘ on macOS, Ctrl+Shift elsewhere,
    // the other command key and Alt excluded (v1
    // `isPrimaryChord`).
    let shifted = if mac {
        m.logo && m.shift && !m.alt && !m.ctrl
    } else {
        m.ctrl && m.shift && !m.alt && !m.logo
    };
    if shifted {
        match ch {
            Some('h') => return Some(TermCommand::History),
            Some('i') => return Some(TermCommand::Explain),
            Some('x') => return Some(TermCommand::Fix),
            _ => {}
        }
        if !mac {
            match ch {
                Some('c') => return Some(TermCommand::Copy),
                Some('v') => return Some(TermCommand::Paste),
                Some('f') => return Some(TermCommand::Find),
                Some('a') => return Some(TermCommand::SelectAll),
                _ if ev.key == Key::End => return Some(TermCommand::Latest),
                _ => {}
            }
        }
    }
    if mac && m.logo {
        // v1: ⌘ alone decides copy/paste/find/latest;
        // select-all is exact ⌘A.
        match ch {
            Some('c') => return Some(TermCommand::Copy),
            Some('v') => return Some(TermCommand::Paste),
            Some('f') => return Some(TermCommand::Find),
            Some('a') if !m.shift && !m.alt && !m.ctrl => {
                return Some(TermCommand::SelectAll);
            }
            _ if ev.key == Key::End => return Some(TermCommand::Latest),
            _ => {}
        }
    }
    None
}

/// A secret-looking selection held back from the
/// draft (v1 `secretHold`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermSecretHold {
    intent: crate::quote::Intent,
    text: String,
    provider: &'static str,
}

/// An explain/fix ask in flight (v1 `stageAsk`):
/// the selection plus where it ran, waiting on the
/// history leg for the last command's context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermAsk {
    intent: crate::quote::Intent,
    text: String,
    thread_id: String,
    terminal_id: String,
    cwd: String,
}

/// Explain / fix the selection (v1 `ask`): no
/// thread or a blank selection does nothing; a
/// secret-looking selection is held for the bar;
/// anything else stages.
fn ask_term(s: &mut State, intent: crate::quote::Intent) {
    let Some(thread_id) = s.rest.term.scope_thread().map(str::to_owned) else {
        return;
    };
    let text = s.rest.term.selected_text();
    if text.trim().is_empty() {
        return;
    }
    if let Some(secret) = crate::secret::find_secret(&text) {
        s.rest.term_secret_hold = Some(TermSecretHold {
            intent,
            text,
            provider: secret.provider,
        });
        return;
    }
    stage_term_ask_now(s, intent, text, thread_id);
}

/// Queue the staging history leg (v1 `stageAsk`
/// first half). A seeded pane never dials, so it
/// stages without command context at once.
fn stage_term_ask_now(
    s: &mut State,
    intent: crate::quote::Intent,
    text: String,
    thread_id: String,
) {
    let terminal_id = s
        .rest
        .term
        .active_session()
        .map_or_else(String::new, |session| session.info.id.clone());
    let cwd = s
        .rest
        .term
        .active_session()
        .map_or_else(String::new, |session| session.info.cwd.clone());
    s.rest.term_ask_pending = Some(TermAsk {
        intent,
        text,
        thread_id: thread_id.clone(),
        terminal_id,
        cwd,
    });
    if s.rest.term.is_seeded() {
        stage_term_ask(s, None);
    } else {
        s.rest.term.ask_staging_history(&thread_id);
    }
}

/// Stage the pending ask as a chip in the thread's
/// draft (v1 `stageAsk` second half): the latest
/// recorded command in this terminal rides as
/// context when history answered; a failed or
/// absent history stages without it. Nothing is
/// sent and nothing runs.
pub fn stage_term_ask(s: &mut State, page: Option<crate::terminal::HistoryPage>) {
    let Some(ask) = s.rest.term_ask_pending.take() else {
        return;
    };
    let (mut command, mut exit_code, mut cwd) = (None, None, ask.cwd);
    if let Some(page) = page
        && let Some(latest) = page
            .entries
            .iter()
            .find(|entry| entry.terminal_id == ask.terminal_id)
    {
        command = Some(latest.display_command.clone());
        exit_code = latest.exit_code;
        if !latest.cwd.is_empty() {
            cwd = latest.cwd.clone();
        }
    }
    let id = s.next_quote_key;
    let Some(quote) = crate::quote::make_terminal_quote(
        id,
        ask.thread_id.clone(),
        ask.intent,
        cwd,
        command,
        exit_code,
        &ask.text,
    ) else {
        return;
    };
    // One draft holds MAX_QUOTES chips (v1
    // `mergeQuote`); past that nothing is replaced
    // and the notice says why.
    let held = s
        .quotes
        .iter()
        .filter(|held| held.thread_id == ask.thread_id)
        .count();
    if held >= crate::quote::MAX_QUOTES {
        s.rest.notice = Some(format!(
            "This draft already holds {} quote chips; send or remove one first.",
            crate::quote::MAX_QUOTES
        ));
        return;
    }
    s.next_quote_key += 1;
    let truncated_note = if quote.truncated {
        format!(" (truncated, {} characters omitted)", quote.omitted)
    } else {
        String::new()
    };
    s.quotes.push(quote);
    s.rest.notice = Some(format!(
        "{} added to the draft{truncated_note}, review and send when ready",
        ask.intent.verb()
    ));
}

/// Paste into the shell (v1 `paste`): clipboard
/// text through the ordered input stream, newlines
/// to carriage returns, bracketed when the program
/// asked. A dead session pastes nothing (the menu
/// disables the row; the chord keeps v1's write to
/// the exited pty, which the daemon settles named).
fn paste_term(_s: &mut State, tx: &mut rune::Tx) {
    tx.read_clipboard(|s: &mut State, content, _| {
        let mode = if s
            .rest
            .term
            .active_session()
            .is_some_and(|session| session.bracketed_paste)
        {
            crate::terminal::Paste::Bracketed
        } else {
            crate::terminal::Paste::Plain
        };
        let bytes = crate::terminal::paste_bytes(content.text(), mode);
        s.rest.term.send_raw(&bytes);
    });
}

/// Open the history panel (v1 `openHistory`): query reset,
/// ask, search field focused.
fn open_term_history(s: &mut State, tx: &mut rune::Tx) {
    s.rest.term_history_open = true;
    s.rest.term_history_query = TextEdit::default();
    s.rest.seen_term_history_query.clear();
    s.rest.term.load_history();
    tx.focus("terminal-history-search", false);
}

/// Close the history panel; focus returns to the screen
/// (v1 `closeHistory`).
fn close_term_history(s: &mut State, tx: &mut rune::Tx) {
    s.rest.term_history_open = false;
    tx.focus("terminal-screen", false);
}

/// History row picked: insert/run through the raw stream,
/// panel closes (v1 `pickHistory`; a dead session keeps
/// the panel, nothing sent).
fn pick_term_history(
    s: &mut State,
    index: usize,
    run: crate::terminal::HistoryPick,
    tx: &mut rune::Tx,
) {
    if s.rest.term.pick_history(index, run) {
        close_term_history(s, tx);
    }
}

/// Commit the search field text before a scope/failures
/// toggle asks, so one ask carries the typed query.
fn sync_term_history_query(s: &mut State) {
    s.rest.seen_term_history_query = s.rest.term_history_query.text.clone();
    s.rest.term.history_query = s.rest.term_history_query.text.clone();
}

/// Keys in the history search field (v1 `onKeyDown`):
/// Escape closes, ↑↓ move the highlight, Shift+Enter runs
/// (plain Enter inserts via the field's submit).
fn term_history_key(s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx) -> bool {
    match ev.key {
        Key::Escape => {
            close_term_history(s, tx);
            true
        }
        Key::Down => {
            let len = s.rest.term.history.len();
            if len > 0 {
                s.rest.term.history_index = (s.rest.term.history_index + 1).min(len - 1);
            }
            true
        }
        Key::Up => {
            s.rest.term.history_index = s.rest.term.history_index.saturating_sub(1);
            true
        }
        Key::Enter if ev.mods.shift => {
            let index = s.rest.term.history_index;
            pick_term_history(s, index, crate::terminal::HistoryPick::Run, tx);
            true
        }
        _ => false,
    }
}

/// Open the scrollback find bar (v1 `setSearch('')`):
/// query reset, field focused, no match yet.
fn open_term_find(s: &mut State, tx: &mut rune::Tx) {
    s.rest.term_find_open = true;
    s.rest.term_find_reveal = None;
    s.rest.term_find_query = TextEdit::default();
    s.rest.seen_term_find_query.clear();
    if let Some(session) = s.rest.term.active_session_mut() {
        session.find_match = None;
    }
    tx.focus("terminal-search", false);
}

/// Close the find bar; focus returns to the screen (v1
/// Escape/Close).
fn close_term_find(s: &mut State, tx: &mut rune::Tx) {
    s.rest.term_find_open = false;
    s.rest.term_find_reveal = None;
    tx.focus("terminal-screen", false);
}

/// Step the find match (v1 `find(search, backwards)`) and
/// scroll it into view.
fn step_term_find(s: &mut State, dir: crate::terminal::FindDir, tx: &mut rune::Tx) {
    let query = s.rest.term_find_query.text.clone();
    s.rest.seen_term_find_query = query.clone();
    // This step scrolls itself; a keystroke scroll still
    // owed would land after it on the older match.
    s.rest.term_find_reveal = None;
    let found = s.rest.term.active_session_mut().and_then(|session| {
        let from = session.find_match;
        session.find_in_scrollback(&query, dir, from)
    });
    if let Some(index) = found {
        anchor_term_window(s, index);
        tx.scroll_into_view_in("terminal-scroll", format!("terminal-line-{index}"));
    }
}

/// Mount the paint window over `row` (find jump / latest):
/// past one window of scrollback the target row must be
/// mounted before `scroll_into_view_in` can land on it.
fn anchor_term_window(s: &mut State, row: usize) {
    if let Some(session) = s.rest.term.active_session() {
        let id = session.info.id.clone();
        s.rest.term_paint_anchor =
            Some((id, row.saturating_sub(crate::terminal::PAINT_WINDOW / 4)));
    }
}

/// Copy the selection (v1 `copy`): empty copies nothing;
/// the write is Rune `Tx::copy_then`, failure named in
/// the notice pill, success silent like v1.
fn copy_term_selection(s: &mut State, tx: &mut rune::Tx) {
    let text = s.rest.term.selected_text();
    if text.is_empty() {
        return;
    }
    tx.copy_then(text, |s: &mut State, result, _| {
        if let Err(err) = result {
            s.rest.notice = Some(format!("Copy failed: {err}"));
        }
    });
}

/// Scroll to the latest output (v1 `latest`: follow).
fn term_latest(s: &mut State, tx: &mut rune::Tx) {
    if let Some(session) = s.rest.term.active_session() {
        let rows = session.paint_row_count();
        if rows > 0 {
            anchor_term_window(s, rows - 1);
            tx.scroll_into_view_in("terminal-scroll", format!("terminal-line-{}", rows - 1));
        }
    }
}

/// xterm modifier bits for a mouse report (v1
/// `terminalMouse`: Alt 8, Ctrl 16; shift/cmd suppress
/// reporting entirely, handled by callers).
fn mouse_mods(mods: rune::Mods) -> u8 {
    (if mods.alt { 8 } else { 0 }) + (if mods.ctrl { 16 } else { 0 })
}

/// One drag event on a terminal row (v1 TerminalLine
/// onMouseDown/Move/Up + `reportMouse`/`selectCell`):
/// tracking programs hear down/move/up at the cell
/// (shift overrides to selection, v1); otherwise the
/// primary button drags a selection (double = word,
/// triple = line, shift-click extends). Row travel comes
/// from the drag's local y over the 21px row pitch, so a
/// drag captured by one row reaches the others. Cell is
/// 7px (v1 `CELL`); selection columns round like
/// v1 `column`, mouse columns floor like `mouseColumn`.
fn term_row_drag(s: &mut State, row: usize, drag: &mut rune::Drag, tx: &mut rune::Tx) {
    tx.focus("terminal-screen", false);
    let button = match tx.button() {
        rune::PointerButton::Primary => 0_u8,
        rune::PointerButton::Middle => 1,
        rune::PointerButton::Secondary => 2,
        _ => return,
    };
    let mods = tx.mods();
    let (cols, rows_len, tracking, offset) = match s.rest.term.active_session() {
        Some(session) => (
            session.cols(),
            session.paint_row_count(),
            session.mouse_tracking(),
            session.paint_screen_offset(),
        ),
        None => return,
    };
    if rows_len == 0 || cols == 0 {
        return;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "pointer cell clamped to grid columns"
    )]
    let mouse_col =
        usize::try_from(((drag.x / 7.0).floor() as i32).clamp(0, cols as i32 - 1)).unwrap_or(0);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "pointer cell clamped to grid columns"
    )]
    let sel_col =
        usize::try_from(((drag.x / 7.0).round() as i32).clamp(0, cols as i32)).unwrap_or(0);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "pointer row clamped to paint rows"
    )]
    let target_row = usize::try_from(
        (row as i32 + (drag.y / 21.0).floor() as i32).clamp(0, rows_len as i32 - 1),
    )
    .unwrap_or(0);
    // Screen row for reports: paint rows are history +
    // screen; v1 reports the screen row. History rows
    // above the screen clamp to its top (the pane paints
    // scrollback the program cannot address).
    let screen_row = target_row
        .saturating_sub(offset)
        .min(usize::from(crate::terminal::ROWS) - 1);
    let report = tracking != 0 && !mods.shift && !mods.logo;
    // Text-area pixel point for SGR-pixels (1016):
    // row-local x, screen-row y plus the within-row
    // offset the drag travelled.
    #[expect(clippy::cast_precision_loss, reason = "screen row <= 24")]
    let (px, py) = (
        drag.x.max(0.0),
        screen_row as f32 * 21.0 + drag.y.rem_euclid(21.0),
    );
    match drag.phase {
        rune::Phase::Down => {
            if let Some(session) = s.rest.term.active_session_mut() {
                session.pressed_button = Some(button);
            }
            if report {
                s.rest.term.send_mouse(
                    button,
                    mouse_col,
                    screen_row,
                    true,
                    false,
                    mouse_mods(mods),
                    px,
                    py,
                );
            } else if button == 0 {
                let col = if drag.clicks > 1 { mouse_col } else { sel_col };
                if let Some(session) = s.rest.term.active_session_mut() {
                    session.select_cell(target_row, col, true, false, drag.clicks, mods.shift);
                }
            }
        }
        rune::Phase::Move => {
            if report {
                s.rest.term.send_mouse(
                    button,
                    mouse_col,
                    screen_row,
                    true,
                    true,
                    mouse_mods(mods),
                    px,
                    py,
                );
            } else if button == 0
                && let Some(session) = s.rest.term.active_session_mut()
            {
                session.select_cell(target_row, sel_col, false, false, 1, false);
            }
        }
        rune::Phase::Up => {
            if let Some(session) = s.rest.term.active_session_mut() {
                session.pressed_button = None;
            }
            if drag.cancelled() {
                if let Some(session) = s.rest.term.active_session_mut() {
                    session.select_cell(target_row, sel_col, false, true, 1, false);
                }
                return;
            }
            if report {
                s.rest.term.send_mouse(
                    button,
                    mouse_col,
                    screen_row,
                    false,
                    false,
                    mouse_mods(mods),
                    px,
                    py,
                );
            } else if button == 2 {
                // Right-click menu (v1 onAuxClick):
                // tracking programs hear the button
                // instead, shift overrides to the menu.
                s.rest.term_menu = Some((drag.window[0], drag.window[1]));
                s.rest.term_menu_active = None;
                s.rest.term_paste_from_open = false;
                s.rest.term_paste_active = None;
            } else if button == 0
                && let Some(session) = s.rest.term.active_session_mut()
            {
                session.select_cell(target_row, sel_col, false, true, 1, false);
            }
        }
    }
}

/// One key press on the focused terminal screen (v1
/// `onKeyDown`): terminal commands claimed first, then
/// the raw key bytes through `terminal::send_key` — Ctrl-C/
/// D/Z, arrows, Tab, DECCKM and friends reach the daemon
/// from the pane. ⌘/Super never reaches the shell.
/// Shift+PageUp/Down stay unconsumed (v1 viewport scroll;
/// Rune scrolls the screen). Copy/find/latest/select-all
/// and history/paste are real (round10); explain/fix
/// stage a quote chip in the draft (round11).
fn terminal_key(s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx) -> bool {
    if s.rest.palette_open || s.rest.dialog.is_some() || s.rest.find_open {
        return false;
    }
    if let Some(command) = terminal_command(ev) {
        match command {
            TermCommand::History => open_term_history(s, tx),
            TermCommand::Paste => paste_term(s, tx),
            TermCommand::Copy => copy_term_selection(s, tx),
            TermCommand::Find => open_term_find(s, tx),
            TermCommand::SelectAll => s.rest.term.select_all(),
            TermCommand::Latest => term_latest(s, tx),
            TermCommand::Explain => ask_term(s, crate::quote::Intent::Explain),
            TermCommand::Fix => ask_term(s, crate::quote::Intent::Fix),
        }
        return true;
    }
    if ev.mods.logo {
        return false;
    }
    // A line typed before a session existed (or restored
    // after a failed send) still runs on Enter instead of
    // stranding in the box under the raw stream.
    if ev.key == Key::Enter
        && !ev.mods.shift
        && !ev.mods.alt
        && !ev.mods.ctrl
        && !s.rest.term_input.text.trim().is_empty()
    {
        run_terminal_input(s);
        return true;
    }
    if s.rest.term.send_key(ev) {
        // v1: a key that reaches the shell drops the
        // selection and follows the output.
        s.rest.term.clear_selection();
        return true;
    }
    // A dead session still owns its shell keys (v1 writes
    // to the exited pty and toasts); they do not fall into
    // the line box. No session / seeded scene: the box
    // keeps typing locally.
    let Some(session) = s.rest.term.active_session() else {
        return false;
    };
    if s.rest.term.is_seeded() {
        return false;
    }
    let cursor = if session.application_cursor {
        crate::terminal::CursorKeys::Application
    } else {
        crate::terminal::CursorKeys::Normal
    };
    crate::terminal::key_bytes(ev, cursor).is_some()
}

/// v1 `historyWhen`: relative under a week, then a short
/// date. Unparseable paints empty.
fn history_when(started_at: &str, now_secs: i64) -> String {
    let Some(at) = rfc3339_secs(started_at) else {
        return String::new();
    };
    let seconds = (now_secs - at).max(0);
    if seconds < 60 {
        return "just now".to_owned();
    }
    let minutes = seconds / 60;
    if minutes < 60 {
        return format!("{minutes}m ago");
    }
    let hours = minutes / 60;
    if hours < 24 {
        return format!("{hours}h ago");
    }
    let days = hours / 24;
    if days < 7 {
        return format!("{days}d ago");
    }
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let month = started_at
        .get(5..7)
        .and_then(|m| m.parse::<usize>().ok())
        .filter(|m| (1..=12).contains(m));
    let day = started_at
        .get(8..10)
        .and_then(|d| d.parse::<u32>().ok())
        .filter(|d| (1..=31).contains(d));
    match (month, day) {
        (Some(month), Some(day)) => format!("{} {day}", MONTHS[month - 1]),
        _ => String::new(),
    }
}

/// v1 `historyMeta`: project, folder, when, masked note.
fn history_meta(entry: &crate::terminal::HistoryEntry, now_secs: i64) -> String {
    let folder = entry
        .cwd
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default();
    let folder = if folder.is_empty() {
        entry.cwd.as_str()
    } else {
        folder
    };
    let when = history_when(&entry.started_at, now_secs);
    [
        entry.project_name.as_deref().unwrap_or_default(),
        folder,
        &when,
        if entry.secret_like { "masked" } else { "" },
    ]
    .into_iter()
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(" · ")
}

/// Runs the typed terminal line against the active PTY
/// session; nowhere to send it (no session / exited) keeps
/// the line in the box.
fn run_terminal_input(s: &mut State) {
    let cmd = s.rest.term_input.text.trim().to_owned();
    if !cmd.is_empty() && s.rest.term.send_input(&cmd) {
        s.rest.term_input = TextEdit::default();
    }
}

/// Cursor cell paint (v1 TerminalLine): 7px cell,
/// bar 1 wide, underline 1 tall at the row foot,
/// block the whole cell with its glyph in the
/// surface colour, inactive outline a 1px box.
/// Colour: OSC 12 override, else theme palette,
/// else the fixed palette cursor (light
/// rgb(38,56,78), dark rgb(180,203,255)).
pub(crate) fn terminal_cursor_el(
    session: &crate::terminal::Session,
    col: usize,
    shape: crate::terminal::CursorShape,
    t: Tokens,
    mono: rune::TextStyle,
    key: &str,
) -> El {
    use crate::terminal::CursorShape;
    #[expect(clippy::cast_precision_loss, reason = "column <= 512")]
    let x = col as f32 * 7.0;
    let color = session.cursor_color().map_or_else(
        || {
            if t.dark {
                Color::srgb(0x00B4_CBFF)
            } else {
                Color::srgb(0x0026_384E)
            }
        },
        |(r, g, b)| Color::srgb((u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)),
    );
    match shape {
        CursorShape::Block => el()
            .key(key.to_owned())
            .size(7.0, 21.0)
            .absolute(x, 0.0)
            .fill(color)
            .child(label(&session.cursor_char(), 12.0 * 7.0 / 7.2, 300.0, t.content).font(mono)),
        CursorShape::Outline => el()
            .key(key.to_owned())
            .size(7.0, 21.0)
            .absolute(x, 0.0)
            .border(1.0, color),
        CursorShape::Underline => el()
            .key(key.to_owned())
            .size(7.0, 1.0)
            .absolute(x, 20.0)
            .fill(color),
        _ => el()
            .key(key.to_owned())
            .size(1.0, 21.0)
            .absolute(x, 0.0)
            .fill(color),
    }
}

/// Terminal dock pane (v1 `terminal/Terminal.tsx`): tab strip
/// 36, mono 12/16.2 lines, live kokod PTY sessions
/// (`crate::terminal`) — create/input/resize/close/output,
/// seeded scene unchanged.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "host reduced-motion flag from the view's Cx; an enum would only rename it"
)]
pub fn terminal_view(s: &State, t: Tokens, reduced_motion: bool) -> El {
    let term = &s.rest.term;
    let mut strip = row()
        .key("terminal-tabs")
        .min_h(36.0)
        .items_center()
        .gap(4.0)
        .px(6.0)
        .py(4.0);
    for (i, session) in term.sessions.iter().enumerate() {
        let on = term.active.as_deref() == Some(session.info.id.as_str());
        let name = term.tab_label(i);
        // v1 kit Tabs sm: label, then the unseen-outcome
        // detail word (Done/Failed/Idle, text3) on a
        // background tab, then a 16px close slot (glyph
        // 11, radius 5) that keeps its room. Rune has no
        // per-tab hover state here, so the glyph paints
        // faint on inactive tabs instead of hover-only.
        let marker = if on {
            None
        } else {
            term.marker(&session.info.id)
        };
        let mut tab = row()
            .key(format!("terminal-tab-{i}"))
            .role("button")
            .label(name.clone())
            .a11y_selected(on)
            .h(26.0)
            .items_center()
            .gap(6.0)
            .pl(9.0)
            .pr(4.0)
            .radius(7.0)
            .fill(if on { t.wash(0.07) } else { Color::TRANSPARENT })
            .hover(t.wash(0.045))
            .on_press(move |s: &mut State| s.rest.term.select(i))
            // Agent-CLI tabs carry the provider mark
            // (v1 Tabs `mark`), shells the terminal glyph.
            .child(match &session.cli {
                Some((kind, _)) => crate::settings::provider_mark(kind, 14.0, t),
                None => icon(&TERM, 14.0).color(t.pack(0x0079_D29C)),
            })
            .child(label(
                &name,
                12.5,
                500.0,
                if on && session.info.alive {
                    t.text
                } else {
                    t.dim(0.65)
                },
            ));
        if let Some(marker) = marker {
            tab = tab.child(label(marker, 11.0, 500.0, t.dim(0.5)));
        }
        strip = strip.child(
            tab.child(
                el().key(format!("terminal-tab-close-{i}"))
                    .role("button")
                    .label(format!("Close {name}"))
                    .size(16.0, 16.0)
                    .radius(5.0)
                    .center()
                    .hover(t.wash(0.10))
                    .press_fill(t.wash(0.14))
                    .on_press(move |s: &mut State| {
                        s.rest.term.close_tab(i);
                    })
                    .child(icon(&X, 11.0).color(t.dim(if on { 0.65 } else { 0.35 }))),
            ),
        );
    }
    // v1 dock tab chrome (62b5248 terminal ref): the
    // pane is a dock tab — terminal glyph + "Terminal" +
    // close-session x on the left, new-terminal + and
    // panel toggle trailing, hairline under. History is
    // Ctrl+Shift+H (terminal_command), not a header icon.
    // The session tab strip only paints with >1 session.
    let alive = term.active_session().is_some_and(|s| s.info.alive);
    // Header ink (04b022b ref): glyph x749-760 y63-74,
    // label x768-819 y64-74 at 13/500 (dock tab size),
    // close x830-836 y66-72. Trailing +/panel cores
    // darkened at 6b5042c (v0.5.0 iconSecondary):
    // ref 128/118 light, 138/143 dark vs the old
    // dim 0.36-0.52 calibration's 159/138, 118/141,
    // so the + paints dim 0.52 and the panel dim
    // 0.47 (r40 term core, stepped down for the dock
    // lane's panel stroke 2 coverage). The + glyph is
    // 9x9 ink vs ref 10x10 at size 13, so it sizes
    // 14.5 (r25, docs/term-find-r25.md).
    let header = row()
        .key("terminal-header")
        .h(44.0)
        .items_center()
        .gap(7.0)
        .pl(14.0)
        .pr(10.0)
        .child(icon(&TERM, 15.0).color(t.dim(if t.dark { 0.87 } else { 0.88 })))
        .child(
            label(
                "Terminal",
                13.0,
                500.0,
                if alive { t.text } else { t.dim(0.65) },
            )
            .ml(-2.0)
            .mt(5.0),
        )
        .child(
            el().key("terminal-close-session")
                .ml(-3.0)
                .mt(2.0)
                .role("button")
                .label("Close terminal session")
                .size(20.0, 20.0)
                .radius(5.0)
                .center()
                .hover(t.wash(0.05))
                .press_fill(t.wash(0.08))
                .on_press(|s: &mut State| close_terminal_pane(s))
                // Ref close-x core is tertiary-faint both
                // themes (49fe014), not secondary.
                .child(icon(&X, 11.0).color(t.dim(0.38))),
        )
        .child(el().grow(1.0))
        // Trailing glyphs at ref ink size (04b022b):
        // + ink 10x10 solid, panel ink 14x14; the shared
        // 15px icon_btn paints + fringed 10x11 and panel
        // 13x11, so these two size locally.
        .child(
            el().key("terminal-new")
                .role("button")
                .label("New terminal")
                .size(24.0, 24.0)
                .radius(6.0)
                .center()
                .hover(t.wash(0.05))
                .press_fill(t.wash(0.08))
                // v1 + opens a menu (tabs-add: New
                // terminal + Agent CLIs), not a shell
                // directly.
                .on_press(|s: &mut State, _: &mut rune::Tx| {
                    s.rest.term_cli_menu = !s.rest.term_cli_menu;
                    s.rest.term_cli_active = None;
                })
                .child(icon(&PLUS, 14.5).color(t.dim(0.52))),
        )
        .child(
            el().key("terminal-collapse-pane")
                .role("button")
                .label("Collapse panel")
                .size(24.0, 24.0)
                .radius(6.0)
                .center()
                .hover(t.wash(0.05))
                .press_fill(t.wash(0.08))
                .on_press(|s: &mut State, _: &mut rune::Tx| collapse_terminal_pane(s))
                .child(icon(&PANEL_R, 17.0).color(t.dim(0.47))),
        );
    // v1 screen (Terminal.tsx): JetBrains Mono sized
    // 12 * CELL / 7.2 = 11.667 so a glyph advances one
    // 7px cell, weight 300 (bold 500; weight 250 +
    // fuller alpha and bold-stroke header glyphs both
    // measured Δ8-worse at 6b5042c, r41 — see
    // docs/term-r41.md), text 24px from
    // the dock edge (PAD_X), first line cap y113 on the
    // 8b581ff refs, pitch 21. Foreground is the palette
    // colour at full opacity, not an alpha wash.
    let mono = term_font();
    // v1 screen is the keyboard host (`tabIndex={0}`,
    // role textbox): click focuses it, keys preview here
    // before the line field edits, raw bytes go to the
    // shell. Focus-within tells the root chords to yield.
    let mut screen = col()
        .key("terminal-screen")
        .role("textbox")
        .label("Terminal")
        .focusable(true)
        .on_key_preview(|s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx| terminal_key(s, ev, tx))
        .on_focus_within_change(|s: &mut State, within, _tx: &mut rune::Tx| {
            s.rest.term_focused = within;
            // Focus reporting (`CSI ?1004h`): the program
            // hears focus in/out (v1 onFocus/onBlur).
            if within {
                s.rest.term.focus_in();
            } else {
                s.rest.term.focus_out();
            }
        })
        // Wheel (v1 onScroll over the whole surface):
        // tracking reports it, alternate screen turns it
        // into cursor keys, otherwise the scrollback
        // scrolls (declined). Padding clamps to the edge
        // cell (v1 `terminalWheelCell`); text starts at
        // pl 24 / pt 14, cell 7, row 21.
        .on_wheel(|s: &mut State, e: rune::WheelEvent, _tx: &mut rune::Tx| {
            if e.mods.logo {
                return false;
            }
            let (cols, rows_len, offset) = match s.rest.term.active_session() {
                Some(session) => (
                    session.cols(),
                    session.paint_row_count(),
                    session.paint_screen_offset(),
                ),
                None => return false,
            };
            if cols == 0 || rows_len == 0 {
                return false;
            }
            #[expect(
                clippy::cast_possible_truncation,
                reason = "pointer cell clamped to grid columns"
            )]
            let col =
                usize::try_from((((e.x - 24.0) / 7.0).floor() as i32).clamp(0, cols as i32 - 1))
                    .unwrap_or(0);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "pointer row clamped to paint rows"
            )]
            let paint_row = usize::try_from(
                (((e.y - 14.0) / 21.0).floor() as i32).clamp(0, rows_len as i32 - 1),
            )
            .unwrap_or(0);
            let screen_row = paint_row
                .saturating_sub(offset)
                .min(usize::from(crate::terminal::ROWS) - 1);
            s.rest.term.send_wheel(crate::terminal::Wheel {
                col,
                row: screen_row,
                dy: e.dy,
                precise: e.precise,
                shift: e.mods.shift,
                mods: mouse_mods(e.mods),
                px: (e.x - 24.0).max(0.0),
                py: (e.y - 14.0).max(0.0),
            })
        })
        // Any-motion tracking (`CSI ?1003h`): hover moves
        // report with no button held (v1 move with
        // `pressedButton` undefined -> code 3+32); drag
        // motion rides the row drag instead.
        // Right-click anywhere on the screen opens
        // the menu (v1 host onAuxClick), unless a
        // tracking program owns the button and shift
        // is not held. Row drags open it too; both
        // set the same point.
        .on_secondary_press_local(|s: &mut State, e: rune::PointerEvent, tx: &mut rune::Tx| {
            let tracking = s
                .rest
                .term
                .active_session()
                .is_some_and(|session| session.mouse_tracking() != 0);
            if !tracking || tx.mods().shift {
                s.rest.term_menu = Some((e.window_x, e.window_y));
                s.rest.term_menu_active = None;
                s.rest.term_paste_from_open = false;
                s.rest.term_paste_active = None;
            }
        })
        .on_pointer_move_local(|s: &mut State, e: rune::PointerEvent, tx: &mut rune::Tx| {
            if e.pressing {
                return;
            }
            let mods = tx.mods();
            if mods.shift || mods.logo {
                return;
            }
            let Some(session) = s.rest.term.active_session() else {
                return;
            };
            if session.mouse_tracking() != 1003 {
                return;
            }
            let (cols, rows_len, offset) = (
                session.cols(),
                session.paint_row_count(),
                session.paint_screen_offset(),
            );
            if cols == 0 || rows_len == 0 {
                return;
            }
            #[expect(
                clippy::cast_possible_truncation,
                reason = "pointer cell clamped to grid columns"
            )]
            let col =
                usize::try_from((((e.x - 24.0) / 7.0).floor() as i32).clamp(0, cols as i32 - 1))
                    .unwrap_or(0);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "pointer row clamped to paint rows"
            )]
            let paint_row = usize::try_from(
                (((e.y - 14.0) / 21.0).floor() as i32).clamp(0, rows_len as i32 - 1),
            )
            .unwrap_or(0);
            let screen_row = paint_row
                .saturating_sub(offset)
                .min(usize::from(crate::terminal::ROWS) - 1);
            s.rest.term.send_mouse(
                3,
                col,
                screen_row,
                true,
                true,
                mouse_mods(mods),
                (e.x - 24.0).max(0.0),
                (e.y - 14.0).max(0.0),
            );
        })
        .grow(1.0)
        .min_h(0.0)
        .pl(24.0)
        .pr(12.0)
        .pt(14.0)
        // Pane resize (v1 observeElementBounds -> fit):
        // window/dock resizes refit the PTY grid.
        .on_layout(move |s: &mut State, rect: [f32; 4]| {
            s.rest.term.set_reduced_motion(reduced_motion);
            s.rest.term.resize_pane(rect[2], rect[3]);
        });
    if let Some(error) = &term.error {
        screen = screen.child(
            label(error, 12.0, 400.0, t.red)
                .key("terminal-error")
                .font(mono)
                .wrap(),
        );
    }
    match term.active_session() {
        None => {
            let note = if term.loading {
                "Starting terminal\u{2026}"
            } else {
                "No terminal yet. Press + to start one."
            };
            screen = screen.child(label(note, 12.0, 400.0, t.dim(0.5)).font(mono));
        }
        Some(session) => {
            // Styled grid rows (v1 vt.ts runs): SGR pens
            // paint as rich spans over the mono base ink;
            // seeded scenes are plain runs, unchanged.
            let cursor = session.cursor_paint(s.rest.term_focused, reduced_motion);
            // Paint window over a long scrollback (v1
            // virtual-list): mount one window of rows,
            // spacers keep the scroll height exact; short
            // scrollback (seeded scenes included) mounts
            // whole, byte-identical paint.
            let total = session.paint_row_count();
            let anchor = match &s.rest.term_paint_anchor {
                Some((id, start)) if *id == session.info.id => Some(*start),
                _ => None,
            };
            let ranges = crate::terminal::paint_window_ranges(total, anchor);
            let mut mounted_from = 0_usize;
            for range in ranges {
                if range.start > mounted_from {
                    #[expect(clippy::cast_precision_loss, reason = "spacer rows <= scrollback cap")]
                    let gap = (range.start - mounted_from) as f32 * crate::terminal::ROW_PX;
                    screen =
                        screen.child(el().key(format!("terminal-spacer-{}", range.start)).h(gap));
                }
                for (offset, paint_row) in session.paint_window(range.clone()).iter().enumerate() {
                    let i = range.start + offset;
                    let mut text = String::new();
                    let mut spans: Vec<Span> = Vec::new();
                    let mut strikes: Vec<(usize, usize)> = Vec::new();
                    // Drawn underlines (v1 underline.ts): styled
                    // or coloured underlines paint as rects at
                    // (column, columns, style, colour).
                    let mut underlines: Vec<(usize, usize, Option<u8>, Color)> = Vec::new();
                    // Custom glyphs (v1 glyphs.ts): box/block
                    // cells hold a space in the text and paint
                    // as cell-filling rects (x, y, w, h, ink).
                    let mut glyphs: Vec<(f32, f32, f32, f32, Color)> = Vec::new();
                    let mut column = 0_usize;
                    for run in &paint_row.runs {
                        let run_column = column;
                        column += run.columns;
                        let pen = &run.pen;
                        let (plain, run_glyphs) =
                            crate::terminal::plain_and_glyphs(&run.text, pen, 21.0);
                        let start = text.len();
                        text.push_str(&plain);
                        let end = text.len();
                        let rgb = |color: crate::terminal::TermColor| t.term_color(session, color);
                        // drawBoldTextInBrightColors (v1
                        // resolveRun): bold ANSI 0-7 fg uses 8-15.
                        let bright = |color: crate::terminal::TermColor| match color {
                            crate::terminal::TermColor::Indexed(i) if pen.bold && i < 8 => {
                                rgb(crate::terminal::TermColor::Indexed(i + 8))
                            }
                            other => rgb(other),
                        };
                        let default_fg = if t.dark {
                            Color::srgb(0x00ED_F1F7)
                        } else {
                            Color::srgb(0x001C_2129)
                        };
                        let fg = if pen.hidden {
                            Some(Color::TRANSPARENT)
                        } else if pen.inverse {
                            Some(pen.bg.map_or(t.content, rgb))
                        } else {
                            pen.fg.map(bright)
                        };
                        if !run_glyphs.is_empty() {
                            // Rect ink follows the span ink:
                            // resolved fg, dim at half alpha,
                            // default fg at the pane ink alpha
                            // below; shade blocks multiply.
                            let (color, alpha) = match fg {
                                Some(color) if pen.dim => (color, 0.5),
                                Some(color) => (color, 1.0),
                                None if pen.dim => (default_fg, 0.5),
                                None => (default_fg, if t.dark { 0.97 } else { 0.90 }),
                            };
                            for (col, rect) in run_glyphs {
                                #[expect(clippy::cast_precision_loss, reason = "column <= 512")]
                                let x = (run_column + col) as f32 * 7.0 + rect.x;
                                glyphs.push((
                                    x,
                                    rect.y,
                                    rect.w,
                                    rect.h,
                                    color.alpha(alpha * rect.alpha),
                                ));
                            }
                        }
                        if *pen == crate::terminal::Pen::default() {
                            continue;
                        }
                        let mut span = Span::new(start, end);
                        if let Some(color) = fg {
                            // Dim blends halfway to the bg (v1
                            // blend 0.5); alpha over the row bg
                            // is the same composite.
                            span = span.color(if pen.dim { color.alpha(0.5) } else { color });
                        } else if pen.dim {
                            span = span.color(default_fg.alpha(0.5));
                        }
                        let bg = if pen.inverse {
                            Some(pen.fg.map_or(t.text, bright))
                        } else {
                            pen.bg.map(rgb)
                        };
                        if let Some(color) = bg {
                            span = span.bg(color, 0.0);
                        }
                        if pen.bold {
                            span = span.weight(500.0);
                        }
                        if pen.italic {
                            span = span.italic();
                        }
                        if (pen.underline || pen.link.is_some()) && !pen.hidden {
                            if pen.underline_color.is_some() || pen.underline_style.is_some() {
                                underlines.push((
                                    run_column,
                                    run.columns,
                                    pen.underline_style,
                                    pen.underline_color
                                        .map(rgb)
                                        .unwrap_or_else(|| fg.unwrap_or(default_fg)),
                                ));
                            } else {
                                span = span.underline(fg.unwrap_or(default_fg));
                            }
                        }
                        if pen.strike {
                            strikes.push((start, end));
                        }
                        spans.push(span);
                    }
                    // Ink at v1 full opacity: the old
                    // 0.90/0.97 alphas compensated Geist
                    // Mono Regular's heavier stems; with
                    // JetBrains Mono Light the ink-scale
                    // sim on the 7d6028d refs optima at
                    // k~1.06, past the alpha ceiling.
                    // JetBrains Mono's ascent sits the
                    // baseline 1px higher in the 21px row
                    // than Geist Mono's did (first-row ink
                    // y112 vs ref y113 on the 7d6028d
                    // terminal refs; shift sim saves
                    // ~1.0-1.6k bad px/theme).
                    let mut line_el = rich(text, spans)
                        .mt(1.0)
                        .font(mono)
                        .color(if t.dark {
                            Color::srgb(0x00ED_F1F7)
                        } else {
                            Color::srgb(0x001C_2129)
                        })
                        .grow(1.0)
                        .shrink()
                        .truncate();
                    for (start, end) in strikes {
                        line_el = line_el.strike(start, end, None);
                    }
                    let mut row_el = row()
                        .key(format!("terminal-line-{i}"))
                        .h(21.0)
                        // Selection drag + mouse reporting (v1
                        // TerminalLine handlers): secondary and
                        // middle buttons report too; a plain
                        // right-click still opens no menu here
                        // (context menu owed, doc'd).
                        .pointer_buttons([
                            rune::PointerButton::Secondary,
                            rune::PointerButton::Middle,
                        ])
                        .on_drag(
                            move |s: &mut State, drag: &mut rune::Drag, tx: &mut rune::Tx| {
                                term_row_drag(s, i, drag, tx);
                            },
                        )
                        .child(line_el);
                    for (n, (x, y, w, h, color)) in glyphs.into_iter().enumerate() {
                        row_el = row_el.child(
                            el().key(format!("terminal-glyph-{i}-{n}"))
                                .absolute(x, y)
                                .size(w, h)
                                .fill(color),
                        );
                    }
                    if session.find_match == Some(i) {
                        // Find match row (v1 scrolls to it; the
                        // wash is ours so the hit is visible in
                        // a pane that paints all scrollback).
                        row_el = row_el.child(
                            el().key(format!("terminal-find-match-{i}"))
                                .absolute(0.0, 0.0)
                                .size(501.0, 21.0)
                                .fill(t.accent().alpha(if t.dark { 0.10 } else { 0.14 })),
                        );
                    }
                    if let Some((from, to)) = session.selection_columns(i)
                        && to > from
                    {
                        // Selection overlay (v1 palette.selection:
                        // light rgba(37,63,99,0.2), dark
                        // rgba(180,203,255,0.25)).
                        #[expect(clippy::cast_precision_loss, reason = "column <= 512")]
                        let (x, w) = (from as f32 * 7.0, (to - from) as f32 * 7.0);
                        row_el = row_el.child(
                            el().key(format!("terminal-selection-{i}"))
                                .absolute(x, 0.0)
                                .size(w, 21.0)
                                .fill(if t.dark {
                                    Color::srgb(0x00B4_CBFF).alpha(0.25)
                                } else {
                                    Color::srgb(0x0025_3F63).alpha(0.20)
                                }),
                        );
                    }
                    for (at, (col, columns, style, color)) in underlines.iter().enumerate() {
                        // v1 underlineRects at CELL 7 / row 21:
                        // baseline 4 above the row foot.
                        #[expect(clippy::cast_precision_loss, reason = "column <= 512")]
                        let (x0, width) = (*col as f32 * 7.0, *columns as f32 * 7.0);
                        let y = 17.0;
                        let rects: Vec<(f32, f32, f32)> = match style {
                            Some(2) => vec![(x0, y - 2.0, width), (x0, y, width)],
                            Some(3) => (0..(*columns * 4))
                                .map(|step| {
                                    #[expect(
                                        clippy::cast_precision_loss,
                                        reason = "curly underline step within grid columns"
                                    )]
                                    let dx = step as f32 * 1.75;
                                    (x0 + dx, y - 1.0 + [1.0, 0.0, 0.0, 1.0][step % 4], 1.75)
                                })
                                .collect(),
                            Some(4) => (0..(*columns * 2))
                                .map(|step| {
                                    #[expect(
                                        clippy::cast_precision_loss,
                                        reason = "dotted underline step within grid columns"
                                    )]
                                    let dx = step as f32 * 3.5;
                                    (x0 + dx, y, 1.5)
                                })
                                .collect(),
                            Some(5) => (0..*columns)
                                .map(|step| {
                                    #[expect(
                                        clippy::cast_precision_loss,
                                        reason = "dashed underline step within grid columns"
                                    )]
                                    let dx = step as f32 * 7.0;
                                    (x0 + dx, y, 3.5)
                                })
                                .collect(),
                            _ => vec![(x0, y, width)],
                        };
                        for (n, (x, ry, w)) in rects.into_iter().enumerate() {
                            row_el = row_el.child(
                                el().key(format!("terminal-underline-{i}-{at}-{n}"))
                                    .absolute(x, ry)
                                    .size(w, 1.0)
                                    .fill(*color),
                            );
                        }
                    }
                    if let Some(code) = paint_row.exit_code {
                        row_el = row_el.child(
                            el().key(format!("terminal-exit-mark-{i}"))
                                .role("img")
                                .label(format!("Exit code {code}"))
                                .size(14.0, 21.0)
                                .center()
                                .absolute(-18.0, 0.0)
                                .child(label(
                                    if code == 0 { "\u{2713}" } else { "\u{2715}" },
                                    11.0,
                                    400.0,
                                    if code == 0 { t.green } else { t.red },
                                )),
                        );
                    }
                    if let Some((cursor_row, cursor_col, shape)) = cursor
                        && cursor_row == i
                        && session.info.alive
                    {
                        row_el = row_el.child(terminal_cursor_el(
                            session,
                            cursor_col,
                            shape,
                            t,
                            mono,
                            "terminal-cursor",
                        ));
                    }
                    screen = screen.child(row_el);
                }
                mounted_from = range.end;
            }
            if mounted_from < total {
                #[expect(clippy::cast_precision_loss, reason = "spacer rows <= scrollback cap")]
                let gap = (total - mounted_from) as f32 * crate::terminal::ROW_PX;
                screen = screen.child(el().key("terminal-spacer-tail").h(gap));
            }
            // v1 has no input bar — typing lands in the
            // terminal (raw keys preview on the screen,
            // echo paints in the output). The line field
            // sits inline under the output like a shell
            // prompt, no Run pill: it anchors focus and
            // holds a line typed before a session existed
            // (or restored after a failed send) until
            // Enter runs it.
            screen = screen.child(
                row().h(21.0).items_center().gap(6.0).child(
                    text_input(&s.rest.term_input, font(12.0, 400.0).mono())
                        .single_line()
                        .key("terminal-input")
                        .label("Terminal input")
                        .color(t.text)
                        .on_edit(|s: &mut State| &mut s.rest.term_input)
                        .on_submit(|s: &mut State, _: &mut rune::Tx| run_terminal_input(s))
                        .grow(1.0)
                        .shrink(),
                ),
            );
        }
    }
    // Pane edges (62b5248 ref): card edge on top/right/
    // bottom (216 light / 39 dark), left is the single
    // soft divider column the content pane already paints
    // at x733 — no second border column inside. Header
    // hairline sits at y92 (233/30, wash ~0.04), 2px under
    // the 44 header; screen pt above compensates.
    let mut pane = col()
        .key("dock-terminal")
        .w(538.0)
        .h_full()
        .min_h(0.0)
        .fill(t.content)
        .corners([0.0, 12.0, 12.0, 0.0])
        .border_sides([0.6, 0.6, 0.6, 0.0], t.card_edge)
        .clip_rounded(12.0)
        .child(header)
        .child(el().h(1.0).mt(2.0).fill(t.wash(0.04)));
    if term.sessions.len() > 1 {
        pane = pane.child(strip);
    }
    if s.rest.term_find_open {
        // v1 search bar: field, No match / Line N,
        // previous/next, Close; Enter steps forward,
        // Escape closes back to the screen.
        let match_label = match term.active_session().and_then(|session| session.find_match) {
            Some(index) => format!("Line {}", index + 1),
            None => "No match".to_owned(),
        };
        let find_btn =
            |key: &str, text: &str, name: &str, on_press: fn(&mut State, &mut rune::Tx)| {
                row()
                    .key(key.to_owned())
                    .role("button")
                    .label(name.to_owned())
                    .h(28.0)
                    .items_center()
                    .px(10.0)
                    .radius(7.0)
                    .hover(t.wash(0.05))
                    .on_press(on_press)
                    .child(label(text, 13.0, 400.0, t.dim(0.8)))
            };
        pane = pane
            .child(
                row()
                    .key("terminal-find-bar")
                    .h(32.0)
                    .items_center()
                    .gap(4.0)
                    .pl(8.0)
                    .pr(8.0)
                    .child(
                        text_input(&s.rest.term_find_query, font(13.0, 400.0))
                            .single_line()
                            .key("terminal-search")
                            .label("Search terminal scrollback")
                            .color(t.text)
                            .placeholder("Search scrollback…", t.dim(0.4))
                            .on_edit(|s: &mut State| &mut s.rest.term_find_query)
                            .on_key_preview(|s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx| {
                                if ev.key == Key::Escape {
                                    close_term_find(s, tx);
                                    true
                                } else {
                                    false
                                }
                            })
                            .on_submit(|s: &mut State, tx: &mut rune::Tx| {
                                step_term_find(s, crate::terminal::FindDir::Forward, tx);
                            })
                            .grow(1.0)
                            .shrink(),
                    )
                    .child(label(&match_label, 10.0, 400.0, t.dim(0.62)))
                    .child(find_btn(
                        "terminal-find-prev",
                        "↑",
                        "Previous match",
                        |s: &mut State, tx: &mut rune::Tx| {
                            step_term_find(s, crate::terminal::FindDir::Backward, tx)
                        },
                    ))
                    .child(find_btn(
                        "terminal-find-next",
                        "↓",
                        "Next match",
                        |s: &mut State, tx: &mut rune::Tx| {
                            step_term_find(s, crate::terminal::FindDir::Forward, tx)
                        },
                    ))
                    .child(find_btn(
                        "terminal-find-close",
                        "Close",
                        "Close",
                        close_term_find,
                    )),
            )
            .child(el().h(1.0).fill(t.wash(0.08)));
    }
    if s.rest.term_history_open {
        // v1 history palette: search field + scope/failures
        // toggles + Close, badge/meta rows (click inserts,
        // Run runs), footer with the kept count.
        let scope = match term.history_scope {
            crate::terminal::HistoryScope::Project => "This project",
            crate::terminal::HistoryScope::All => "All projects",
        };
        let mut panel = col()
            .key("terminal-history-panel")
            .gap(6.0)
            .px(8.0)
            .py(6.0)
            .child(
                row()
                    .items_center()
                    .gap(4.0)
                    .child(
                        row()
                            .h(28.0)
                            .items_center()
                            .gap(6.0)
                            .px(8.0)
                            .radius(8.0)
                            .fill(t.wash(0.045))
                            .grow(1.0)
                            .shrink()
                            .child(icon(&SEARCH, 13.0).color(t.pack(0x00FA_CE63)))
                            .child(
                                text_input(&s.rest.term_history_query, font(13.0, 400.0))
                                    .single_line()
                                    .key("terminal-history-search")
                                    .label("Search command history")
                                    .color(t.text)
                                    .placeholder("Search command history…", t.dim(0.4))
                                    .on_edit(|s: &mut State| &mut s.rest.term_history_query)
                                    .on_key_preview(
                                        |s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx| {
                                            term_history_key(s, ev, tx)
                                        },
                                    )
                                    .on_submit(|s: &mut State, tx: &mut rune::Tx| {
                                        let index = s.rest.term.history_index;
                                        pick_term_history(
                                            s,
                                            index,
                                            crate::terminal::HistoryPick::Insert,
                                            tx,
                                        );
                                    })
                                    .grow(1.0)
                                    .shrink(),
                            ),
                    )
                    .child(history_btn(
                        "terminal-history-scope",
                        scope,
                        HistoryToggle::Off,
                        t,
                        |s: &mut State| {
                            sync_term_history_query(s);
                            s.rest.term.toggle_history_scope();
                        },
                    ))
                    .child(history_btn(
                        "terminal-history-failures",
                        "Failures",
                        if term.history_failures {
                            HistoryToggle::On
                        } else {
                            HistoryToggle::Off
                        },
                        t,
                        |s: &mut State| {
                            sync_term_history_query(s);
                            s.rest.term.toggle_history_failures();
                        },
                    ))
                    .child(
                        row()
                            .key("terminal-history-close")
                            .role("button")
                            .label("Close")
                            .h(28.0)
                            .items_center()
                            .px(10.0)
                            .radius(7.0)
                            .hover(t.wash(0.05))
                            .on_press(|s: &mut State, tx: &mut rune::Tx| {
                                close_term_history(s, tx);
                            })
                            .child(label("Close", 13.0, 400.0, t.dim(0.8))),
                    ),
            );
        if let Some(error) = &term.history_error {
            panel = panel.child(label(error, 11.0, 400.0, t.red).wrap());
        } else if term.history.is_empty() {
            let note = if term.history_query.trim().is_empty() && !term.history_failures {
                "No commands recorded yet. Commands you run in Koko terminals appear here."
            } else {
                "No commands match."
            };
            panel = panel.child(label(note, 11.0, 400.0, t.dim(0.6)).wrap());
        } else {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or_default());
            let mut list = col().key("terminal-history-list").max_h(220.0);
            for (i, entry) in term.history.iter().enumerate() {
                let (badge, badge_color) = match entry.exit_code {
                    Some(0) => ("exit 0".to_owned(), t.green),
                    Some(code) => (format!("exit {code}"), t.red),
                    None if entry.finished => ("exit unknown".to_owned(), t.dim(0.45)),
                    None => ("running".to_owned(), t.dim(0.45)),
                };
                let meta = history_meta(entry, now);
                let mut texts = col().grow(1.0).shrink().child(
                    label(&entry.display_command, 12.0, 400.0, t.text)
                        .font(font(12.0, 400.0).mono())
                        .truncate(),
                );
                if !meta.is_empty() {
                    texts = texts.child(label(&meta, 10.0, 400.0, t.dim(0.45)).truncate());
                }
                list = list.child(
                    row()
                        .key(format!("terminal-history-{i}"))
                        .items_center()
                        .gap(8.0)
                        .px(6.0)
                        .py(4.0)
                        .radius(6.0)
                        .fill(if i == term.history_index {
                            t.wash(0.07)
                        } else {
                            Color::TRANSPARENT
                        })
                        .hover(t.wash(0.045))
                        .child(
                            row()
                                .role("button")
                                .label(entry.display_command.clone())
                                .items_center()
                                .gap(8.0)
                                .grow(1.0)
                                .shrink()
                                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                                    pick_term_history(
                                        s,
                                        i,
                                        crate::terminal::HistoryPick::Insert,
                                        tx,
                                    );
                                })
                                .child(label(&badge, 10.0, 400.0, badge_color).min_w(64.0).shrink())
                                .child(texts),
                        )
                        .child(
                            row()
                                .key(format!("terminal-history-run-{i}"))
                                .role("button")
                                .label("Run")
                                .h(28.0)
                                .items_center()
                                .px(10.0)
                                .radius(7.0)
                                .hover(t.wash(0.05))
                                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                                    pick_term_history(s, i, crate::terminal::HistoryPick::Run, tx);
                                })
                                .child(label("Run", 13.0, 400.0, t.dim(0.8))),
                        ),
                );
            }
            panel = panel.child(list.scroll(ScrollSpec::default()).shrink());
        }
        let footer = match term.history_total {
            Some((total, cap)) => format!(
                "Enter inserts without running · Shift+Enter or Run runs it · {total} of {cap} kept on this machine"
            ),
            None => "Enter inserts without running · Shift+Enter or Run runs it".to_owned(),
        };
        pane = pane
            .child(panel.child(label(&footer, 10.0, 400.0, t.dim(0.45))))
            .child(el().h(1.0).fill(t.wash(0.08)));
    }
    if let Some(hold) = &s.rest.term_secret_hold {
        // Secret hold bar (v1): the selection has not
        // been added to the draft or sent anywhere.
        let what = match hold.provider {
            "a key" | "a private key" | "a JWT" | "a service URL" => hold.provider.to_owned(),
            provider => format!("a {provider} key"),
        };
        pane = pane
            .child(
                row()
                    .key("terminal-secret-hold")
                    .items_center()
                    .gap(6.0)
                    .px(8.0)
                    .py(6.0)
                    .child(
                        label(
                            &format!(
                                "This selection looks like it contains {what}. It has not been added to the draft or sent anywhere."
                            ),
                            12.0,
                            400.0,
                            t.text,
                        )
                        .grow(1.0)
                        .shrink()
                        .wrap(),
                    )
                    .child(
                        row()
                            .key("terminal-secret-cancel")
                            .role("button")
                            .label("Cancel")
                            .h(28.0)
                            .items_center()
                            .px(10.0)
                            .radius(7.0)
                            .hover(t.wash(0.05))
                            .on_press(|s: &mut State| {
                                s.rest.term_secret_hold = None;
                            })
                            .child(label("Cancel", 13.0, 400.0, t.dim(0.85))),
                    )
                    .child(
                        row()
                            .key("terminal-secret-anyway")
                            .role("button")
                            .label("Add to draft anyway")
                            .h(28.0)
                            .items_center()
                            .px(10.0)
                            .radius(7.0)
                            .fill(t.text)
                            .hover(t.dim(0.85))
                            .on_press(|s: &mut State| {
                                if let Some(hold) = s.rest.term_secret_hold.take()
                                    && let Some(thread_id) =
                                        s.rest.term.scope_thread().map(str::to_owned)
                                {
                                    stage_term_ask_now(
                                        s,
                                        hold.intent,
                                        hold.text,
                                        thread_id,
                                    );
                                }
                            })
                            .child(label(
                                "Add to draft anyway",
                                13.0,
                                500.0,
                                t.composer,
                            )),
                    ),
            )
            .child(el().h(1.0).fill(t.wash(0.08)));
    }
    let mut scrolled = screen
        .scroll(ScrollSpec::default())
        .key("terminal-scroll")
        .shrink()
        .min_h(0.0);
    // Past one paint window the scroll offset drives the
    // mounted window (v1 `onVisibleRange`); short
    // scrollback stays handler-free, seeded paint exact.
    // Chat transcript scroll is a different element and
    // untouched (items_start + stick_bottom stand).
    if term
        .active_session()
        .is_some_and(|session| session.paint_row_count() > crate::terminal::PAINT_WINDOW)
    {
        scrolled = scrolled.on_scroll_offset_state(
            |s: &mut State, pos: rune::ScrollPos, _tx: &mut rune::Tx| {
                let Some(session) = s.rest.term.active_session() else {
                    return;
                };
                let id = session.info.id.clone();
                let anchor = crate::terminal::paint_anchor(pos.offset[1]);
                let stale = match &s.rest.term_paint_anchor {
                    Some((held, start)) => {
                        *held != id || start.abs_diff(anchor) >= crate::terminal::PAINT_WINDOW / 4
                    }
                    None => true,
                };
                if stale {
                    s.rest.term_paint_anchor = Some((id, anchor));
                }
            },
        );
    }
    pane.child(scrolled)
}

/// Status glyph (v1 `tasks/Glyphs.tsx` shapes, mono tints).
fn status_glyph(status: TaskStatus, t: Tokens) -> El {
    // 62b5248 ref glyphs: dashed inbox, hollow todo,
    // blue half-disc running, orange ring needs-review,
    // green filled check done.
    let (glyph, color) = match status {
        TaskStatus::Inbox => (&DASHED, t.dim(0.45)),
        TaskStatus::Todo => (&CIRCLE, t.dim(0.45)),
        TaskStatus::Running => (&HALF, hue(0x0027_6ED2)),
        TaskStatus::NeedsReview => (&EYE_RING, hue(0x00D4_8300)),
        TaskStatus::Done => (&CHECK_FILLED, hue(0x0038_8E56)),
        TaskStatus::Canceled => (&X, t.dim(0.4)),
    };
    icon(glyph, 15.0).color(color)
}

/// Tasks search rank (v1 key/title/body ranked,
/// docs/r5-tasks.md): exact key, key prefix, key
/// substring, title prefix, title substring, body
/// substring; `None` = no match. Case-insensitive,
/// whole query as typed (trimmed by the caller).
fn task_search_rank(task: &Task, q: &str) -> Option<u8> {
    let key = task.key.to_lowercase();
    if key == q {
        return Some(0);
    }
    if key.starts_with(q) {
        return Some(1);
    }
    if key.contains(q) {
        return Some(2);
    }
    let title = task.title.to_lowercase();
    if title.starts_with(q) {
        return Some(3);
    }
    if title.contains(q) {
        return Some(4);
    }
    task.body.to_lowercase().contains(q).then_some(5)
}

/// v1 `compareTaskKeys`: prefix, then number (ADE-9
/// before ADE-10); unparseable keys compare as text.
fn compare_task_keys(a: &str, b: &str) -> std::cmp::Ordering {
    fn split(key: &str) -> Option<(String, u64)> {
        // v1 `splitTaskKey` trims and uppercases before
        // the ^([A-Z][A-Z0-9]{1,4})-(\d+)$ match, so a
        // lowercase key still parses as prefix + number.
        let normalized = key.trim().to_uppercase();
        let (prefix, number) = normalized.rsplit_once('-')?;
        let mut chars = prefix.chars();
        if !(2..=5).contains(&prefix.len())
            || !chars.next().is_some_and(|c| c.is_ascii_uppercase())
            || !chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            || number.is_empty()
            || !number.bytes().all(|c| c.is_ascii_digit())
        {
            return None;
        }
        Some((prefix.to_owned(), number.parse().ok()?))
    }
    match (split(a), split(b)) {
        (Some((pa, na)), Some((pb, nb))) => pa.cmp(&pb).then(na.cmp(&nb)),
        // v1 fallback is `a.localeCompare(b)`: case-folded
        // primary order, lowercase first on a case-only tie
        // (reverse byte order for ASCII).
        _ => a
            .to_lowercase()
            .cmp(&b.to_lowercase())
            .then_with(|| b.cmp(a)),
    }
}

/// v1 `sortTasks` within one status group/column:
/// updated is newest first outright; finished work reads
/// newest status-change first (rank dead); priority is
/// urgent first, no priority last, rank inside; manual
/// is rank, then key.
fn task_order_cmp(a: &Task, b: &Task, ordering: TaskOrdering) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    if ordering == TaskOrdering::Updated {
        return b.updated_at.cmp(&a.updated_at);
    }
    let closed = |t: &Task| matches!(t.status, TaskStatus::Done | TaskStatus::Canceled);
    if closed(a) && closed(b) {
        return b.status_changed_at.cmp(&a.status_changed_at);
    }
    let by_rank = a
        .rank
        .partial_cmp(&b.rank)
        .unwrap_or(Ordering::Equal)
        .then_with(|| compare_task_keys(&a.key, &b.key));
    if ordering == TaskOrdering::Priority {
        let weight = |t: &Task| if t.priority == 0 { 5 } else { t.priority };
        return weight(a).cmp(&weight(b)).then(by_rank);
    }
    by_rank
}

fn visible_tasks(s: &State) -> Vec<usize> {
    let q = s.rest.task_query.text.trim().to_lowercase();
    let mut rows: Vec<(u8, usize)> = s
        .rest
        .tasks
        .iter()
        .enumerate()
        .filter(|(_, task)| {
            s.rest.task_filter.matches(task)
                && (s.rest.task_show_done || task.status != TaskStatus::Done)
                && (s.rest.task_show_canceled || task.status != TaskStatus::Canceled)
        })
        .filter_map(|(i, task)| {
            if q.is_empty() {
                Some((0, i))
            } else {
                task_search_rank(task, &q).map(|rank| (rank, i))
            }
        })
        .collect();
    if q.is_empty() {
        // v1 groupTasks/boardColumns sort each group by
        // the ordering pref; paint and sequence regroup
        // by status, so sorting the flat list with the
        // within-status comparator orders every group.
        let ordering = s.rest.task_ordering;
        // Status partitions first: the within-status
        // comparator is not transitive across groups
        // (closed sorts by date, open by rank).
        let group = |i: usize| {
            TaskStatus::ORDER
                .iter()
                .position(|status| *status == s.rest.tasks[i].status)
                .unwrap_or(usize::MAX)
        };
        rows.sort_by(|(_, a), (_, b)| {
            group(*a)
                .cmp(&group(*b))
                .then_with(|| task_order_cmp(&s.rest.tasks[*a], &s.rest.tasks[*b], ordering))
        });
    } else {
        // Stable: painted order holds inside a search tier.
        rows.sort_by_key(|(rank, _)| *rank);
    }
    rows.into_iter().map(|(_, i)| i).collect()
}

/// Tasks page (v1 `tasks/TasksPage.tsx` + sidebar/header).
pub fn tasks_view(s: &State, t: Tokens) -> El {
    row()
        .key("page-tasks")
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .child(tasks_sidebar(s, t))
        .child(tasks_content(s, t))
}

fn tasks_sidebar(s: &State, t: Tokens) -> El {
    // v1 counts: All and project rows exclude done;
    // Recently done counts only fresh done (the seeded
    // done task is 2w old and counts 0 in the ref).
    let count = |filter: TaskFilter| {
        s.rest
            .tasks
            .iter()
            .filter(|task| match filter {
                TaskFilter::All => task.status != TaskStatus::Done,
                TaskFilter::Done => task.status == TaskStatus::Done && !task.when.ends_with('w'),
                _ => filter.matches(task),
            })
            .count()
    };
    let mut side = col()
        .key("tasks-sidebar")
        .w(256.0)
        .h_full()
        .fill(t.sidebar)
        .corners([12.0, 0.0, 0.0, 12.0])
        .border_sides([0.6, 0.0, 0.6, 0.6], t.card_edge)
        .child(
            row()
                .h(48.0)
                .items_center()
                .gap(8.0)
                .pl(16.0)
                .pr(10.0)
                .child(label("Tasks", 15.0, 600.0, t.text).grow(1.0))
                .child(icon_btn(
                    "task-new",
                    &SLIDERS_T,
                    "New task",
                    t,
                    t.dim(0.75),
                    None,
                    |s: &mut State, _: &mut rune::Tx| {
                        open_quick_add(s);
                        s.rest.task_open = None;
                    },
                )),
        )
        .child(
            col().px(10.0).pb(10.0).child(
                row()
                    .h(30.0)
                    .items_center()
                    .gap(6.0)
                    .px(8.0)
                    .radius(8.0)
                    .fill(t.wash(0.045))
                    .child(icon(&SEARCH, 15.0).color(t.pack(0x00FA_CE63)))
                    .child(
                        text_input(&s.rest.task_query, font(13.0, 400.0))
                            .single_line()
                            .key("task-search")
                            .label("Search tasks")
                            .color(t.text)
                            .placeholder("Search", t.dim(0.4))
                            .on_edit(|s: &mut State| &mut s.rest.task_query)
                            .on_focus_change(|s: &mut State, focused, _: &mut rune::Tx| {
                                s.rest.task_typing = focused;
                            })
                            .grow(1.0)
                            .shrink(),
                    ),
            ),
        );
    for filter in [
        TaskFilter::All,
        TaskFilter::Inbox,
        TaskFilter::Running,
        TaskFilter::NeedsReview,
        TaskFilter::Done,
        TaskFilter::Global,
    ] {
        let on = s.rest.task_filter == filter;
        let glyph = match filter {
            TaskFilter::All => icon(&TASKS, 16.0).color(t.pack(0x0069_AFEC)),
            TaskFilter::Global => el().size(8.0, 8.0).radius(4.0).fill(hue(0x009A_B8D0)),
            TaskFilter::Inbox => status_glyph(TaskStatus::Inbox, t),
            TaskFilter::Running => status_glyph(TaskStatus::Running, t),
            TaskFilter::NeedsReview => status_glyph(TaskStatus::NeedsReview, t),
            TaskFilter::Done => status_glyph(TaskStatus::Done, t),
        };
        side = side.child(
            col()
                .px(8.0)
                .pt(if filter == TaskFilter::Global {
                    8.0
                } else {
                    0.0
                })
                .child(
                    row()
                        .key(format!("task-filter-{}", filter.label()))
                        .role("button")
                        .label(filter.label().to_owned())
                        .a11y_selected(on)
                        .h(30.0)
                        .items_center()
                        .gap(9.0)
                        .px(8.0)
                        .radius(7.0)
                        .fill(if on {
                            t.wash(0.075)
                        } else {
                            Color::TRANSPARENT
                        })
                        .hover(t.wash(0.04))
                        .on_press(move |s: &mut State| {
                            s.rest.task_filter = filter;
                            s.rest.task_open = None;
                            let shown: Vec<String> = visible_tasks(s)
                                .iter()
                                .map(|i| task_ident(&s.rest.tasks[*i]))
                                .collect();
                            s.rest.task_selected.retain(|sel| shown.contains(sel));
                        })
                        .child(el().w(16.0).center().child(glyph))
                        .child(
                            label(filter.label(), 13.0, 400.0, t.text)
                                .grow(1.0)
                                .truncate(),
                        )
                        .child(label(&count(filter).to_string(), 12.0, 400.0, t.dim(0.45))),
                ),
        );
    }
    side = side.child(
        row()
            .h(42.0)
            .items_end()
            .gap(4.0)
            .pl(16.0)
            .pr(10.0)
            .pb(6.0)
            .child(label("Projects", 12.0, 500.0, t.dim(0.5)))
            .child(icon(&CHEV_D, 12.0).color(t.dim(0.5)))
            .child(el().grow(1.0)),
    );
    for p in &s.projects {
        let n = s
            .rest
            .tasks
            .iter()
            .filter(|task| task.project == p.name && task.status != TaskStatus::Done)
            .count();
        side = side.child(
            col().px(8.0).child(
                row()
                    .h(30.0)
                    .items_center()
                    .gap(9.0)
                    .px(8.0)
                    .radius(7.0)
                    .hover(t.wash(0.04))
                    .child(
                        el().w(16.0)
                            .center()
                            .child(el().size(8.0, 8.0).radius(4.0).fill(project_color(&p.name))),
                    )
                    .child(label(&p.name, 13.0, 400.0, t.text).grow(1.0).truncate())
                    .child(label(&n.to_string(), 12.0, 400.0, t.dim(0.45))),
            ),
        );
    }
    let running = count(TaskFilter::Running);
    let review = count(TaskFilter::NeedsReview);
    side.child(el().grow(1.0))
        .child(if running > 0 || review > 0 {
            row()
                .gap(10.0)
                .padding(16.0)
                .items_center()
                .child(status_glyph(
                    if running > 0 {
                        TaskStatus::Running
                    } else {
                        TaskStatus::NeedsReview
                    },
                    t,
                ))
                .child(label(
                    &if running > 0 {
                        format!(
                            "{running} {} running",
                            if running == 1 { "agent" } else { "agents" }
                        )
                    } else {
                        format!("{review} waiting for review")
                    },
                    13.0,
                    400.0,
                    t.dim(0.65),
                ))
        } else {
            el().size(0.0, 0.0)
        })
}

fn task_row(s: &State, i: usize, t: Tokens) -> El {
    let task = &s.rest.tasks[i];
    // 62b5248 ref row: checkbox, priority slot (urgent
    // badge / signal bars / dots), key, status glyph,
    // title, project dot + name, age.
    let priority = match task.priority {
        1 => el()
            .size(14.0, 14.0)
            .radius(4.0)
            .center()
            .fill(hue(0x00D9_3A2B))
            .child(label("!", 10.0, 700.0, Color::WHITE)),
        2 | 3 => icon(&BARS, 14.0).color(t.dim(0.55)),
        4 => icon(&BARS, 14.0).color(t.dim(0.35)),
        _ => label("···", 12.0, 400.0, t.dim(0.4)),
    };
    let selected = s.rest.task_selected.contains(&task_ident(task));
    let focused = s.rest.task_focused == Some(i);
    // Drag (v1): the held source dims to 0.35, the drop
    // slot takes an accent insertion line. No drag held =
    // opacity 1 + zero border, seeded paint unchanged.
    let dragging = s
        .rest
        .task_drag
        .as_ref()
        .is_some_and(|d| d.active && d.ident == task_ident(task));
    let edge = task_drop_edge(s, task);
    row()
        .key(format!("task-row-{i}"))
        .h(40.0)
        .opacity(if dragging { 0.35 } else { 1.0 })
        .border_sides(
            match edge {
                Some(true) => [2.0, 0.0, 0.0, 0.0],
                Some(false) => [0.0, 0.0, 2.0, 0.0],
                None => [0.0, 0.0, 0.0, 0.0],
            },
            t.accent(),
        )
        .items_center()
        .pl(9.0)
        .pr(20.0)
        // v1 row wash steps: selected > focused > hover.
        .fill(if selected {
            t.wash(if t.dark { 0.095 } else { 0.08 })
        } else if focused {
            t.wash(0.06)
        } else {
            Color::TRANSPARENT
        })
        .hover(t.wash(0.035))
        .child(
            el().key(format!("task-select-{i}"))
                .role("button")
                .label(format!("Select {}", task.title))
                .a11y_selected(selected)
                .size(16.0, 16.0)
                .radius(5.0)
                .center()
                .fill(if selected { t.text } else { Color::TRANSPARENT })
                .border(1.2, t.wash(0.22))
                .on_press(move |s: &mut State| pick_task(s, i, Pick::Toggle))
                .child(if selected {
                    icon(&CHECK, 11.0).color(t.composer)
                } else {
                    el().size(11.0, 11.0)
                }),
        )
        .child(el().w(10.0))
        .child(
            row()
                .key(format!("task-open-{i}"))
                .role("button")
                .label(task.title.clone())
                .grow(1.0)
                .items_center()
                .press_fill(t.wash(0.06))
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    press_task_row(s, i, tx.mods());
                })
                .on_drag(
                    move |s: &mut State, drag: &mut rune::Drag, tx: &mut rune::Tx| {
                        if tx.button() != rune::PointerButton::Primary {
                            return;
                        }
                        match drag.phase {
                            rune::Phase::Down => begin_task_drag(s, i, drag.y),
                            rune::Phase::Move => track_task_drag(s, drag.dx, drag.dy),
                            rune::Phase::Up => end_task_drag(
                                s,
                                if drag.cancelled() {
                                    crate::pals_ui::DragEnd::Cancel
                                } else {
                                    crate::pals_ui::DragEnd::Commit
                                },
                            ),
                        }
                    },
                )
                .child(el().w(16.0).center().child(priority))
                .child(el().w(12.0))
                .child(
                    label(&task.key, 12.0, 400.0, t.dim(0.45))
                        .w(40.0)
                        .truncate(),
                )
                .child(el().w(6.0))
                .child(
                    el().w(26.0)
                        .h(30.0)
                        .items_center()
                        .center()
                        .child(status_glyph(task.status, t)),
                )
                .child(el().w(8.0))
                .child(
                    label(
                        &task.title,
                        13.0,
                        400.0,
                        if matches!(task.status, TaskStatus::Done | TaskStatus::Canceled) {
                            t.dim(0.55)
                        } else {
                            t.text
                        },
                    )
                    .grow(1.0)
                    .shrink()
                    .truncate(),
                )
                .child(
                    row()
                        .w(163.0)
                        .items_center()
                        .gap(8.0)
                        .child(
                            el().size(7.0, 7.0)
                                .radius(4.0)
                                .fill(project_color(&task.project)),
                        )
                        .child(
                            label(&task.project, 12.0, 400.0, t.dim(0.6))
                                .grow(1.0)
                                .truncate(),
                        )
                        .child(label(&task.when, 12.0, 400.0, t.dim(0.45))),
                ),
        )
}

/// Project of the selected thread (v1 `quickAdd` home when
/// the filter names none); free chats/recents are global.
fn selected_project_id(s: &State) -> Option<String> {
    let mut index = 0;
    for project in &s.projects {
        for _ in &project.threads {
            if index == s.selected {
                return (!project.id.is_empty()).then(|| project.id.clone());
            }
            index += 1;
        }
    }
    None
}

/// Open quick-add (v1 `quickAdd`): the scope chip starts
/// at the filter's home — Global filter is global, else
/// the selected thread's project (v1 also honours a
/// `project:` filter and the draft project; this client's
/// filter has no project arm and its draft home is the
/// selected thread, so those two legs collapse here).
/// Reopening re-seeds, as v1's fresh request does.
fn open_quick_add(s: &mut State) {
    s.rest.task_quick_project = if s.rest.task_filter == TaskFilter::Global {
        None
    } else {
        selected_project_id(s)
    };
    s.rest.task_quick_scope_open = false;
    s.rest.task_quick_open = true;
}

/// Chip label (v1 QuickAdd `name`): Global, the picked
/// project's name, or "Project" when the pick no longer
/// resolves (the id still submits, as v1 sends it).
fn quick_scope_name(s: &State) -> String {
    match &s.rest.task_quick_project {
        None => "Global".to_owned(),
        Some(id) => s
            .projects
            .iter()
            .find(|p| &p.id == id)
            .map_or_else(|| "Project".to_owned(), |p| p.name.clone()),
    }
}

/// Scope menu rows (v1 QuickAdd menu): Global first, then
/// the active space's projects (`useSpaceProjects`;
/// free-chat is the global home, never a second row).
fn quick_scope_rows(s: &State) -> Vec<(Option<String>, String)> {
    let mut rows = vec![(None, "Global".to_owned())];
    for project in &s.projects {
        if project.id.is_empty()
            || project.id == crate::daemon::FREE_CHAT_PROJECT_ID
            || !s.project_in_space(project)
        {
            continue;
        }
        rows.push((Some(project.id.clone()), project.name.clone()));
    }
    rows
}

/// Quick-add submit. Seeded scenes append locally (snap
/// behaviour unchanged); live queues `tasks.items.create`
/// and keeps the draft until the settle (v1 busy + restore
/// on failure).
fn submit_quick(s: &mut State) {
    let title = s.rest.task_quick.text.trim().to_owned();
    if title.is_empty() || s.rest.task_creating {
        return;
    }
    if s.rest.tasks_seeded {
        let n = s.rest.tasks.len() + 1;
        s.rest.tasks.push(Task {
            id: String::new(),
            key: format!("NEW-{n}"),
            title,
            status: TaskStatus::Inbox,
            priority: 0,
            project_id: s.rest.task_quick_project.clone().unwrap_or_default(),
            project: quick_scope_name(s),
            when: "now".to_owned(),
            body: String::new(),
            criteria: Vec::new(),
            revision: 0,
            rank: 0.0,
            created_at: String::new(),
            updated_at: String::new(),
            status_changed_at: String::new(),
            note_ids: Vec::new(),
            source_note_id: None,
            pending_followup: None,
            run: None,
        });
        s.rest.task_quick = TextEdit::default();
        s.rest.task_quick_open = false;
        s.rest.task_quick_scope_open = false;
        return;
    }
    let project_id = s.rest.task_quick_project.clone();
    s.rest.task_creating = true;
    s.rest.task_problem = None;
    s.rest
        .task_outbox
        .push(TaskCall::Create { title, project_id });
}

/// Selection identity: daemon id live, key seeded (v1
/// selects by id; seeded rows have none).
fn task_ident(task: &Task) -> String {
    if task.id.is_empty() {
        task.key.clone()
    } else {
        task.id.clone()
    }
}

/// Selected row indices, selection order kept.
fn selected_task_indices(s: &State) -> Vec<usize> {
    s.rest
        .task_selected
        .iter()
        .filter_map(|sel| {
            s.rest
                .tasks
                .iter()
                .position(|task| &task_ident(task) == sel)
        })
        .collect()
}

/// Menu/delete targets (v1 `targets`): the selection on
/// the list, else the open/focused task.
fn task_targets(s: &State) -> Vec<usize> {
    if s.rest.task_open.is_none() {
        let selected = selected_task_indices(s);
        if !selected.is_empty() {
            return selected;
        }
    }
    s.rest
        .task_open
        .filter(|i| *i < s.rest.tasks.len())
        .or_else(|| s.rest.task_focused.filter(|i| *i < s.rest.tasks.len()))
        .into_iter()
        .collect()
}

/// Toggle/range-pick a row (v1 `pick`): plain toggles and
/// re-anchors; range adds the anchor..row span of the
/// painted sequence and keeps the anchor. Focus follows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pick {
    Toggle,
    Range,
}

fn pick_task(s: &mut State, i: usize, pick: Pick) {
    let range = pick == Pick::Range;
    let Some(task) = s.rest.tasks.get(i) else {
        return;
    };
    let id = task_ident(task);
    let sequence = task_sequence(s);
    let anchor_at = s.rest.task_anchor.as_ref().and_then(|anchor| {
        sequence
            .iter()
            .position(|j| &task_ident(&s.rest.tasks[*j]) == anchor)
    });
    let at = sequence.iter().position(|j| *j == i);
    if range && let (Some(a), Some(b)) = (anchor_at, at) {
        for j in &sequence[a.min(b)..=a.max(b)] {
            let span_id = task_ident(&s.rest.tasks[*j]);
            if !s.rest.task_selected.contains(&span_id) {
                s.rest.task_selected.push(span_id);
            }
        }
        if s.rest.task_anchor.is_none() {
            s.rest.task_anchor = Some(id);
        }
    } else if let Some(pos) = s.rest.task_selected.iter().position(|sel| sel == &id) {
        s.rest.task_selected.remove(pos);
        s.rest.task_anchor = Some(id);
    } else {
        s.rest.task_selected.push(id.clone());
        s.rest.task_anchor = Some(id);
    }
    s.rest.task_focused = Some(i);
}

/// Painted list layout at drag start (v1 measured bounds,
/// here the fixed metrics the list paints): groups in
/// `TaskStatus::ORDER`, first header 41, later 50, rows
/// 40, Done header-only (collapsed). Filtered exactly as
/// painted, so a search narrows the drop candidates the
/// same way v1's sequence does.
fn task_drag_layout(s: &State) -> Vec<TaskDragRegion> {
    let visible = visible_tasks(s);
    let mut regions = Vec::new();
    let mut y = 0.0;
    let mut first = true;
    for status in TaskStatus::ORDER {
        let rows: Vec<usize> = visible
            .iter()
            .copied()
            .filter(|i| s.rest.tasks[*i].status == status)
            .collect();
        if rows.is_empty() {
            continue;
        }
        let top = y;
        y += if first { 41.0 } else { 50.0 };
        first = false;
        let mut painted = Vec::new();
        if status != TaskStatus::Done {
            for i in rows {
                painted.push((task_ident(&s.rest.tasks[i]), y));
                y += 40.0;
            }
        }
        regions.push(TaskDragRegion {
            status,
            top,
            bottom: y,
            rows: painted,
        });
    }
    regions
}

/// Resolve the drop under a list-content pointer y (v1
/// `resolveTarget`): the region holding the pointer,
/// `before` the first candidate whose midpoint is below
/// it, manual ordering only. Done/Canceled take no
/// `before` (rank is dead there), and a non-manual
/// cross-status drop sends `before_id: null`; outside
/// every region is no target.
fn resolve_task_drop(drag: &TaskDrag, y: f32) -> Option<TaskDrop> {
    let region = drag.regions.iter().find(|r| y >= r.top && y < r.bottom)?;
    let action = region.status.drop_action();
    let manual = drag.ordering == TaskOrdering::Manual
        && !matches!(region.status, TaskStatus::Done | TaskStatus::Canceled);
    let before = if action == TaskDropAction::Move && manual {
        region
            .rows
            .iter()
            .find(|(ident, top)| ident != &drag.ident && y < top + 20.0)
            .map(|(ident, _)| ident.clone())
    } else {
        None
    };
    Some(TaskDrop {
        status: region.status,
        before,
        action,
    })
}

/// Press on a list row arms the drag (v1 `beginTaskDrag`);
/// a plain press that never lifts stays a click, handled
/// by the row's press. Board rows arm nothing (no measured
/// column geometry; board drag owed).
fn begin_task_drag(s: &mut State, i: usize, grab_y: f32) {
    s.rest.task_drag_suppress = None;
    if s.rest.task_view != TaskView::List {
        return;
    }
    let Some(task) = s.rest.tasks.get(i) else {
        return;
    };
    let ident = task_ident(task);
    let from_status = task.status;
    let regions = task_drag_layout(s);
    let Some(source_top) = regions
        .iter()
        .flat_map(|r| &r.rows)
        .find(|(row, _)| row == &ident)
        .map(|(_, top)| *top)
    else {
        return;
    };
    s.rest.task_drag = Some(TaskDrag {
        ordering: s.rest.task_ordering,
        ident,
        from_status,
        dx: 0.0,
        dy: 0.0,
        grab_y,
        source_top,
        active: false,
        target: None,
        regions,
    });
}

/// Pointer travel on the armed drag (v1 `trackTaskDrag`):
/// past 5px it lifts and the target follows the pointer.
fn track_task_drag(s: &mut State, dx: f32, dy: f32) {
    let Some(drag) = &mut s.rest.task_drag else {
        return;
    };
    drag.dx = dx;
    drag.dy = dy;
    if !drag.active && dx.hypot(dy) < 5.0 {
        return;
    }
    drag.active = true;
    let y = drag.source_top + drag.grab_y + dy;
    drag.target = resolve_task_drop(drag, y);
}

/// Release (v1 `releaseDrag`): Send opens the run
/// composer (never for a running task), Move queues
/// `tasks.items.update {status, before_id}` live or
/// repositions seeded rows at once, None/outside/cancel
/// lands nothing. An active drag eats its release press.
/// Dropping back on the exact slot it left sends nothing
/// (v1 re-sends the same rank write; named deviation).
fn end_task_drag(s: &mut State, end: crate::pals_ui::DragEnd) {
    let Some(drag) = s.rest.task_drag.take() else {
        return;
    };
    if !drag.active {
        return;
    }
    s.rest.task_drag_suppress = Some(drag.ident.clone());
    if end == crate::pals_ui::DragEnd::Cancel {
        return;
    }
    let Some(target) = drag.target else {
        return;
    };
    match target.action {
        TaskDropAction::None => {}
        TaskDropAction::Send => {
            if drag.from_status != TaskStatus::Running {
                open_task_composer(s, vec![drag.ident]);
            }
        }
        TaskDropAction::Move => {
            // v1 releaseDrag: a same-status drop only
            // moves in manual ordering; priority/updated
            // order is not the user's to drag.
            if target.status == drag.from_status && drag.ordering != TaskOrdering::Manual {
                return;
            }
            if target.status == drag.from_status {
                let region = drag.regions.iter().find(|r| r.status == target.status);
                let home = region.and_then(|r| {
                    let at = r.rows.iter().position(|(id, _)| id == &drag.ident)?;
                    Some(r.rows.get(at + 1).map(|(id, _)| id.clone()))
                });
                if home == Some(target.before.clone()) {
                    return;
                }
            }
            let Some(i) = s
                .rest
                .tasks
                .iter()
                .position(|t| task_ident(t) == drag.ident)
            else {
                return;
            };
            if s.rest.tasks_seeded || s.rest.tasks[i].id.is_empty() {
                s.rest
                    .reposition_task(&drag.ident, target.status, target.before.as_deref());
            } else {
                let id = s.rest.tasks[i].id.clone();
                s.rest.task_problem = None;
                s.rest.task_outbox.push(TaskCall::Move {
                    id,
                    status: target.status,
                    before_id: target.before,
                });
            }
        }
    }
}

/// Row/card press (v1 `finishClick`): Cmd/Ctrl-click
/// toggles the pick, Shift-click range-picks, plain opens.
/// A finished drag's release press is eaten once.
fn press_task_row(s: &mut State, i: usize, mods: rune::Mods) {
    let Some(task) = s.rest.tasks.get(i) else {
        return;
    };
    let ident = task_ident(task);
    if s.rest.task_drag_suppress.as_deref() == Some(ident.as_str()) {
        s.rest.task_drag_suppress = None;
        return;
    }
    if mods.shift {
        pick_task(s, i, Pick::Range);
    } else if mods.cmd || mods.ctrl {
        pick_task(s, i, Pick::Toggle);
    } else {
        s.rest.task_focused = Some(i);
        s.rest.task_open = Some(i);
    }
}

/// Insertion edge for the active drop on this row: the
/// `before` row takes the line on top, an end-of-group
/// drop lines the group's last candidate underneath.
fn task_drop_edge(s: &State, task: &Task) -> Option<bool> {
    let drag = s.rest.task_drag.as_ref().filter(|d| d.active)?;
    let target = drag.target.as_ref()?;
    if target.action != TaskDropAction::Move || task.status != target.status {
        return None;
    }
    let ident = task_ident(task);
    if target.before.as_deref() == Some(ident.as_str()) {
        return Some(true);
    }
    if target.before.is_none() {
        let region = drag.regions.iter().find(|r| r.status == target.status)?;
        let last = region.rows.iter().rev().find(|(id, _)| id != &drag.ident)?;
        if last.0 == ident {
            return Some(false);
        }
    }
    None
}

/// Apply a status to every target (v1 `updateMany`): each
/// live row queues its own update and settles on its own;
/// seeded rows mutate locally.
fn set_task_status_many(s: &mut State, targets: &[usize], status: TaskStatus) {
    for &i in targets {
        let Some(task) = s.rest.tasks.get(i) else {
            continue;
        };
        if s.rest.tasks_seeded || task.id.is_empty() {
            s.rest.tasks[i].status = status;
        } else {
            let id = task.id.clone();
            s.rest.task_problem = None;
            s.rest.task_outbox.push(TaskCall::SetStatus { id, status });
        }
    }
    s.rest.task_menu = None;
}

/// Apply a priority to every target, same discipline.
fn set_task_priority_many(s: &mut State, targets: &[usize], priority: usize) {
    for &i in targets {
        let Some(task) = s.rest.tasks.get(i) else {
            continue;
        };
        if s.rest.tasks_seeded || task.id.is_empty() {
            s.rest.tasks[i].priority = priority;
        } else {
            let id = task.id.clone();
            s.rest.task_problem = None;
            s.rest
                .task_outbox
                .push(TaskCall::SetPriority { id, priority });
        }
    }
    s.rest.task_menu = None;
}

/// Delete every target at once (v1 `deleteTasks`, bar /
/// Cmd+Backspace on a selection): live rows queue soft
/// deletes and drop on settle under one Undo; seeded rows
/// drop locally. Selection clears for the deleted rows.
fn delete_tasks_many(s: &mut State, targets: &[usize]) {
    let mut seeded_drop: Vec<usize> = Vec::new();
    for &i in targets {
        let Some(task) = s.rest.tasks.get(i) else {
            continue;
        };
        let ident = task_ident(task);
        s.rest.task_selected.retain(|sel| sel != &ident);
        if s.rest.tasks_seeded || task.id.is_empty() {
            seeded_drop.push(i);
        } else {
            let id = task.id.clone();
            s.rest.task_problem = None;
            s.rest.task_outbox.push(TaskCall::Delete { id });
        }
    }
    seeded_drop.sort_unstable_by(|a, b| b.cmp(a));
    for i in seeded_drop {
        if i < s.rest.tasks.len() {
            s.rest.tasks.remove(i);
        }
    }
    if s.rest.task_open.is_some_and(|i| i >= s.rest.tasks.len()) {
        s.rest.task_open = None;
    }
    s.rest.task_menu = None;
}

/// Criterion toggle: seeded flips locally; live rewrites
/// the checklist line in the body under the revision guard
/// (v1 autosave patch shape).
fn toggle_criterion_at(s: &mut State, i: usize, ci: usize) {
    let Some(task) = s.rest.tasks.get(i) else {
        return;
    };
    if s.rest.tasks_seeded || task.id.is_empty() {
        if let Some((_, flag)) = s.rest.tasks.get_mut(i).and_then(|x| x.criteria.get_mut(ci)) {
            *flag = !*flag;
        }
        return;
    }
    let Some(body) = toggle_criterion(&task.body, ci) else {
        return;
    };
    let call = TaskCall::SetBody {
        id: task.id.clone(),
        body,
        expected_revision: task.revision,
    };
    s.rest.task_problem = None;
    // An edit commit behind this toggle defers until it
    // settles (same revision guard, v1 one queue).
    s.rest.task_content_inflight = Some(task.id.clone());
    s.rest.task_outbox.push(call);
}

/// Opens the run composer on a task (v1 detail dock field
/// / Send to agent: `composer: [id]`). The draft is kept
/// per task across close/reopen (v1 draft key); opening a
/// different task starts a fresh draft.
fn open_task_run(s: &mut State, i: usize) {
    let Some(task) = s.rest.tasks.get(i).cloned() else {
        return;
    };
    let id = if task.id.is_empty() {
        task.key.clone()
    } else {
        task.id.clone()
    };
    if s.rest.task_run_open.as_deref() != Some(id.as_str()) {
        s.rest.task_run_draft = TextEdit::default();
        seed_task_send(s, Some(&task));
    }
    s.rest.task_run_open = Some(id);
    s.rest.task_problem = None;
}

/// Seed the tray at composer open (v1 `useState`
/// initializers): project is the single task's own, else
/// the first project; choices are that project's saved
/// send prefs. Seeded scenes keep empty choices and never
/// read the file.
fn seed_task_send(s: &mut State, single: Option<&Task>) {
    let own = single.map_or("", |task| task.project_id.as_str());
    s.rest.task_send_project = if own.is_empty() {
        s.projects
            .iter()
            .find(|project| !project.id.is_empty())
            .map_or_else(String::new, |project| project.id.clone())
    } else {
        own.to_owned()
    };
    s.rest.task_send_choices = if s.rest.tasks_seeded {
        TaskSendPrefs::default()
    } else {
        load_task_send_prefs(&crate::bundle::app_root(), send_prefs_key(s))
    };
}

/// Prefs record key for the tray project (v1
/// `projectId || 'global'`).
fn send_prefs_key(s: &State) -> &str {
    if s.rest.task_send_project.is_empty() {
        "global"
    } else {
        &s.rest.task_send_project
    }
}

/// Tray project row, when the pick still resolves.
fn send_project(s: &State) -> Option<&crate::Project> {
    s.projects
        .iter()
        .find(|project| project.id == s.rest.task_send_project && !project.id.is_empty())
}

/// Resolved tray picks for one send (v1 `common` plus the
/// prefs snapshot saved on settle).
struct TaskSendResolved {
    provider_kind: String,
    provider_instance: String,
    model: Option<String>,
    effort: Option<String>,
    permission_mode: String,
    use_worktree: bool,
    base_branch: Option<String>,
    project_id: Option<String>,
    prefs_key: String,
    prefs: TaskSendPrefs,
}

/// Resolve the tray against the catalog and project (v1
/// `RunComposer` derivations): a saved provider pick wins
/// while its kind is available, else the fallback (the app
/// composer's pick, else first available; an empty catalog
/// sends the seeded-rail pick as the main composer does);
/// permission is the saved pick else the composer's mode
/// (v1 settings default stand-in), locked to full-access
/// for antigravity (v1 `onlyFullAccess` kind leg; reported
/// supported modes are not held here); worktree is on for
/// a git project unless the pick turned it off. `Err` is
/// v1's guard copy, in v1's order (provider, project).
fn resolve_task_send(s: &State, picked: &[Task]) -> Result<TaskSendResolved, &'static str> {
    let choices = &s.rest.task_send_choices;
    let available = |kind: &str| {
        s.catalog
            .iter()
            .any(|row| row.available && row.kind == kind)
    };
    let (provider_kind, provider_instance) = match &choices.provider {
        Some((kind, instance)) if s.catalog.is_empty() || available(kind) => {
            (kind.clone(), instance.clone())
        }
        _ => match task_provider_pick(s) {
            Some((kind, instance)) => (kind, instance),
            None => return Err("Install a coding agent, then try again."),
        },
    };
    if picked.iter().any(|task| task.project_id.is_empty()) && s.rest.task_send_project.is_empty() {
        return Err("Choose a project to run these tasks in.");
    }
    let permission_mode = if provider_kind == "antigravity" {
        "full-access".to_owned()
    } else {
        choices
            .permission
            .clone()
            .unwrap_or_else(|| crate::PERMISSION_WIRE[s.permission.min(3)].to_owned())
    };
    let is_git = send_project(s).is_some_and(|project| project.is_git);
    let use_worktree = is_git && choices.use_worktree.unwrap_or(true);
    let mut prefs = choices.clone();
    prefs.provider = Some((provider_kind.clone(), provider_instance.clone()));
    prefs.permission = Some(permission_mode.clone());
    Ok(TaskSendResolved {
        provider_kind,
        provider_instance,
        model: choices.model.clone(),
        effort: choices.effort.clone(),
        permission_mode,
        use_worktree,
        base_branch: use_worktree.then(|| choices.base_branch.clone()).flatten(),
        project_id: (!s.rest.task_send_project.is_empty())
            .then(|| s.rest.task_send_project.clone()),
        prefs_key: send_prefs_key(s).to_owned(),
        prefs,
    })
}

/// Provider chip press: cycle the available catalog rows
/// (v1 provider picker, inline-cycle stand-in); picking a
/// provider clears model/effort (v1 `onProviderChange`
/// takes the new provider's choice, none here). An empty
/// catalog has nothing to cycle.
fn cycle_task_send_provider(s: &mut State) {
    let kinds: Vec<(String, String)> = s
        .catalog
        .iter()
        .filter(|row| row.available)
        .map(|row| {
            (
                row.kind.clone(),
                row.instances
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "default".to_owned()),
            )
        })
        .collect();
    if kinds.is_empty() {
        return;
    }
    let current = resolve_task_send(s, &[])
        .ok()
        .map(|resolved| resolved.provider_kind);
    let at = current
        .as_ref()
        .and_then(|kind| kinds.iter().position(|(row, _)| row == kind))
        .map_or(0, |at| (at + 1) % kinds.len());
    s.rest.task_send_choices.provider = Some(kinds[at].clone());
    s.rest.task_send_choices.model = None;
    s.rest.task_send_choices.effort = None;
}

/// Model chip press: Default, then the resolved
/// provider's catalog models in order, wrapping; a model
/// pick takes its default effort (v1 `onModelChange`).
fn cycle_task_send_model(s: &mut State) {
    let Ok(resolved) = resolve_task_send(s, &[]) else {
        return;
    };
    let Some(row) = s
        .catalog
        .iter()
        .find(|row| row.kind == resolved.provider_kind)
    else {
        return;
    };
    let at = s
        .rest
        .task_send_choices
        .model
        .as_ref()
        .and_then(|model| row.models.iter().position(|choice| &choice.id == model));
    match at {
        None => {
            if let Some(first) = row.models.first() {
                s.rest.task_send_choices.model = Some(first.id.clone());
                s.rest.task_send_choices.effort = first.default_effort.clone();
            }
        }
        Some(at) if at + 1 < row.models.len() => {
            let next = &row.models[at + 1];
            s.rest.task_send_choices.model = Some(next.id.clone());
            s.rest.task_send_choices.effort = next.default_effort.clone();
        }
        Some(_) => {
            s.rest.task_send_choices.model = None;
            s.rest.task_send_choices.effort = None;
        }
    }
}

/// Permission chip press: cycle the four modes in v1
/// order; antigravity stays locked to full-access.
fn cycle_task_send_permission(s: &mut State) {
    let Ok(resolved) = resolve_task_send(s, &[]) else {
        return;
    };
    if resolved.provider_kind == "antigravity" {
        return;
    }
    let at = crate::PERMISSION_WIRE
        .iter()
        .position(|wire| *wire == resolved.permission_mode)
        .unwrap_or(0);
    s.rest.task_send_choices.permission =
        Some(crate::PERMISSION_WIRE[(at + 1) % crate::PERMISSION_WIRE.len()].to_owned());
}

/// Project chip press (v1 `ProjectPickChip`): cycle the
/// projects; the new project's saved choices load in
/// place of the old one's (v1 `onPick`).
fn cycle_task_send_project(s: &mut State) {
    let ids: Vec<String> = s
        .projects
        .iter()
        .filter(|project| !project.id.is_empty())
        .map(|project| project.id.clone())
        .collect();
    if ids.is_empty() {
        return;
    }
    let at = ids
        .iter()
        .position(|id| id == &s.rest.task_send_project)
        .map_or(0, |at| (at + 1) % ids.len());
    s.rest.task_send_project = ids[at].clone();
    s.rest.task_send_choices = if s.rest.tasks_seeded {
        TaskSendPrefs::default()
    } else {
        load_task_send_prefs(&crate::bundle::app_root(), send_prefs_key(s))
    };
}

/// Worktree chip press (v1 `WorkspaceTrayChip`): flip the
/// pick against its git-project default of on.
fn toggle_task_send_worktree(s: &mut State) {
    let current = s.rest.task_send_choices.use_worktree.unwrap_or(true);
    s.rest.task_send_choices.use_worktree = Some(!current);
}

/// Run composer submit (v1 `RunComposer.send`, single
/// task): follow-up kind when the latest run is live /
/// needs review, else a new run with the tray picks.
/// Nothing paints as sent before the daemon settle;
/// failure keeps the draft in the open composer.
fn submit_task_run(s: &mut State, i: usize) {
    let Some(task) = s.rest.tasks.get(i).cloned() else {
        return;
    };
    let prompt = s.rest.task_run_draft.text.trim().to_owned();
    if prompt.is_empty() || s.rest.task_run_busy {
        return;
    }
    if s.rest.tasks_seeded || task.id.is_empty() {
        s.rest.task_problem = Some("Seeded scene tasks can’t be sent to an agent.".to_owned());
        return;
    }
    if task.followup_default()
        && let Some(run) = task.run.as_ref()
    {
        let call = TaskCall::Followup {
            id: task.id.clone(),
            run_number: run.number,
            live: run.live(),
            pending_before: task.pending_followup.clone(),
            text: prompt,
        };
        s.rest.task_run_busy = true;
        s.rest.task_problem = None;
        s.rest.task_outbox.push(call);
        return;
    }
    let resolved = match resolve_task_send(s, std::slice::from_ref(&task)) {
        Ok(resolved) => resolved,
        Err(problem) => {
            s.rest.task_problem = Some(problem.to_owned());
            return;
        }
    };
    let call = TaskCall::Send {
        id: task.id.clone(),
        key: task.key.clone(),
        provider_kind: resolved.provider_kind,
        provider_instance: resolved.provider_instance,
        model: resolved.model,
        effort: resolved.effort,
        permission_mode: resolved.permission_mode,
        use_worktree: resolved.use_worktree,
        base_branch: resolved.base_branch,
        project_id: resolved.project_id,
        prompt,
        note_ids: task.run_note_ids(),
        prefs_key: resolved.prefs_key,
        prefs: resolved.prefs,
    };
    s.rest.task_run_busy = true;
    s.rest.task_problem = None;
    s.rest.task_outbox.push(call);
}

/// Fallback provider for a task run when no saved pick
/// resolves: the app composer's pick when usable, else
/// the first available catalog row, else `None` (v1's
/// install-an-agent error). An empty catalog (not loaded
/// yet) sends the seeded-rail pick, as the main composer
/// send does.
fn task_provider_pick(s: &State) -> Option<(String, String)> {
    if s.catalog.is_empty() {
        Some((
            crate::agent_kind(s, s.agent).to_owned(),
            s.instance
                .clone()
                .unwrap_or_else(|| crate::agent_instance(s, s.agent)),
        ))
    } else if let Some(row) = s.catalog.get(s.agent).filter(|row| row.available) {
        Some((
            row.kind.clone(),
            s.instance
                .clone()
                .or_else(|| row.instances.first().cloned())
                .unwrap_or_else(|| "default".to_owned()),
        ))
    } else {
        s.catalog.iter().find(|row| row.available).map(|row| {
            (
                row.kind.clone(),
                row.instances
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "default".to_owned()),
            )
        })
    }
}

/// Opens the run composer on `ids` (v1 `setTasks({composer:
/// ids})` from the selection bar / status menu): one id is
/// the single composer in its detail, several open the
/// batch composer over the list. The draft belongs to the
/// set the composer opened on (v1 draft key), so reopening
/// the same set keeps it and a different set starts fresh;
/// batch mode resets to separate on a fresh open (v1
/// `useState('separate')` per mount).
fn open_task_composer(s: &mut State, ids: Vec<String>) {
    if ids.len() == 1 {
        if let Some(i) = s
            .rest
            .tasks
            .iter()
            .position(|task| task_ident(task) == ids[0])
        {
            s.rest.task_run_batch.clear();
            s.rest.task_batch_chip = None;
            s.rest.task_open = Some(i);
            s.rest.task_focused = Some(i);
            open_task_run(s, i);
        }
        return;
    }
    if ids.is_empty() {
        return;
    }
    if s.rest.task_run_batch != ids {
        s.rest.task_run_draft = TextEdit::default();
        s.rest.task_run_combined = false;
        seed_task_send(s, None);
    }
    s.rest.task_run_batch = ids;
    s.rest.task_batch_chip = None;
    s.rest.task_run_open = None;
    s.rest.task_menu = None;
    s.rest.task_problem = None;
}

/// A task leaves the batch run (v1 `removeFromRun`): the
/// selection loses it too, and removing the last one
/// closes the composer. The draft stays for a reopen of
/// the same set.
fn remove_from_task_batch(s: &mut State, id: &str) {
    s.rest.task_run_batch.retain(|other| other != id);
    s.rest.task_selected.retain(|other| other != id);
    if s.rest.task_run_batch.is_empty() {
        // Removing the last task closes the composer, and
        // its chip menu with it (v1 `removeFromRun`).
        s.rest.task_batch_chip = None;
    }
}

/// Batch chip press (v1 PickerMenu trigger): toggles its
/// menu, closing the sibling chip's.
fn toggle_task_batch_chip(s: &mut State, chip: TaskBatchChip) {
    s.rest.task_batch_chip = if s.rest.task_batch_chip == Some(chip) {
        None
    } else {
        Some(chip)
    };
}

/// Batch mode pick (v1 `BatchModeChip.onChange`): sets
/// the mode and closes the menu (PickerItem pick).
fn pick_task_batch_mode(s: &mut State, mode: TaskBatchMode) {
    s.rest.task_run_combined = mode.combined();
    s.rest.task_batch_chip = None;
}

/// Batch tasks still in the list, batch order kept (v1
/// `picked`).
fn task_batch_picked(s: &State) -> Vec<Task> {
    s.rest
        .task_run_batch
        .iter()
        .filter_map(|id| {
            s.rest
                .tasks
                .iter()
                .find(|task| &task_ident(task) == id)
                .cloned()
        })
        .collect()
}

/// v1 `incompatible`: combined mode over tasks whose
/// effective projects (own, else the tray project pick)
/// differ.
fn task_batch_incompatible(s: &State, picked: &[Task]) -> bool {
    if !s.rest.task_run_combined {
        return false;
    }
    let fallback = s.rest.task_send_project.as_str();
    let mut seen: Vec<&str> = Vec::new();
    for task in picked {
        let project = if task.project_id.is_empty() {
            fallback
        } else {
            task.project_id.as_str()
        };
        if !seen.contains(&project) {
            seen.push(project);
        }
    }
    seen.len() > 1
}

/// Batch composer submit (v1 `RunComposer.send`, batch
/// arm): `tasks.items.send_batch` with the tray picks,
/// the union of linked notes, and v1's guards in v1's
/// order (provider, project, combined-projects). Nothing
/// paints as sent before the settle; failure keeps the
/// draft in the open composer.
fn submit_task_batch(s: &mut State) {
    let picked = task_batch_picked(s);
    let prompt = s.rest.task_run_draft.text.trim().to_owned();
    if prompt.is_empty() || s.rest.task_run_busy || picked.is_empty() {
        return;
    }
    if s.rest.tasks_seeded || picked.iter().any(|task| task.id.is_empty()) {
        s.rest.task_problem = Some("Seeded scene tasks can’t be sent to an agent.".to_owned());
        return;
    }
    let resolved = match resolve_task_send(s, &picked) {
        Ok(resolved) => resolved,
        Err(problem) => {
            s.rest.task_problem = Some(problem.to_owned());
            return;
        }
    };
    if task_batch_incompatible(s, &picked) {
        s.rest.task_problem = Some(
            "Combined tasks must belong to the same project. Choose separate runs.".to_owned(),
        );
        return;
    }
    let mut note_ids: Vec<String> = Vec::new();
    for task in &picked {
        for id in task.run_note_ids() {
            if !note_ids.contains(&id) {
                note_ids.push(id);
            }
        }
    }
    let call = TaskCall::SendBatch {
        ids: picked.iter().map(|task| task.id.clone()).collect(),
        combined: s.rest.task_run_combined,
        provider_kind: resolved.provider_kind,
        provider_instance: resolved.provider_instance,
        model: resolved.model,
        effort: resolved.effort,
        permission_mode: resolved.permission_mode,
        use_worktree: resolved.use_worktree,
        base_branch: resolved.base_branch,
        project_id: resolved.project_id,
        prompt,
        note_ids,
        prefs_key: resolved.prefs_key,
        prefs: resolved.prefs,
    };
    s.rest.task_run_busy = true;
    s.rest.task_problem = None;
    s.rest.task_outbox.push(call);
}

/// Problem / deleted-Undo notice row (v1 toast + ProblemLine
/// copy, inline: this app has no toast surface yet). Paints
/// nothing when there is nothing to say, so seeded scenes
/// are unchanged.
fn task_notice(s: &State, t: Tokens) -> El {
    if let Some(problem) = &s.rest.task_problem {
        return row()
            .key("task-problem")
            .items_center()
            .gap(8.0)
            .px(20.0)
            .py(8.0)
            .child(
                label(problem, 12.5, 400.0, t.red)
                    .grow(1.0)
                    .shrink()
                    .truncate(),
            )
            .child(ghost(
                "task-problem-dismiss",
                "Dismiss",
                t,
                |s: &mut State| {
                    s.rest.task_problem = None;
                },
            ));
    }
    if !s.rest.task_deleted.is_empty() {
        let n = s.rest.task_deleted.len();
        let copy = if n == 1 {
            "Task deleted".to_owned()
        } else {
            format!("{n} tasks deleted")
        };
        return row()
            .key("task-deleted")
            .items_center()
            .gap(8.0)
            .px(20.0)
            .py(8.0)
            .child(label(&copy, 12.5, 400.0, t.dim(0.7)).grow(1.0))
            .child(button("task-undo-delete", "Undo", t, |s: &mut State| {
                for id in std::mem::take(&mut s.rest.task_deleted) {
                    s.rest.task_outbox.push(TaskCall::Restore { id });
                }
            }))
            .child(ghost(
                "task-deleted-dismiss",
                "Dismiss",
                t,
                |s: &mut State| {
                    s.rest.task_deleted.clear();
                },
            ));
    }
    el().size(0.0, 0.0)
}

/// Titlebar label for the tasks page (filter name, or
/// Search while querying).
pub fn tasks_title(s: &State) -> &str {
    if s.rest.task_query.text.trim().is_empty() {
        s.rest.task_filter.label()
    } else {
        "Search"
    }
}

/// Project dot colour: deterministic palette by name
/// (v1 assigns each project a colour; the wire carries
/// none yet).
fn project_color(name: &str) -> Color {
    const PALETTE: [u32; 6] = [
        0x00C8_635D,
        0x004B_A8F5,
        0x00E8_8A2B,
        0x008C_74CC,
        0x0038_8E56,
        0x0000_9E90,
    ];
    let sum: usize = name
        .bytes()
        .enumerate()
        .map(|(i, b)| (i + 1) * usize::from(b))
        .sum();
    hue(PALETTE[sum % PALETTE.len()])
}

/// Tasks header controls in the titlebar row (62b5248
/// ref): icon segmented List/Board + Display pill with
/// sliders glyph and chevron.
pub fn tasks_header_controls(s: &State, t: Tokens) -> El {
    let seg = |key: &str, glyph: &'static Icon, name: &str, on: bool, board: bool| {
        el().key(key.to_owned())
            .role("button")
            .label(name.to_owned())
            .a11y_selected(on)
            .size(28.0, 24.0)
            .radius(6.0)
            .center()
            .fill(if on { t.composer } else { Color::TRANSPARENT })
            .shadow(if on { 1.0 } else { 0.0 }, 3.0, Color::BLACK.alpha(0.10))
            .hover(t.wash(0.04))
            .on_press(move |s: &mut State| {
                s.rest.task_view = if board {
                    TaskView::Board
                } else {
                    TaskView::List
                };
            })
            .child(icon(glyph, 15.0).color(if on { t.text } else { t.dim(0.6) }))
    };
    row()
        .key("tasks-header-controls")
        .items_center()
        .gap(12.0)
        .pr(30.0)
        .child(
            row()
                .key("task-view")
                .h(28.0)
                .items_center()
                .gap(2.0)
                .padding(2.0)
                .radius(8.0)
                .fill(t.wash(if t.dark { 0.075 } else { 0.045 }))
                .child(seg(
                    "task-view-0",
                    &LIST_GLYPH,
                    "List",
                    s.rest.task_view == TaskView::List,
                    false,
                ))
                .child(seg(
                    "task-view-1",
                    &BOARD_GLYPH,
                    "Board",
                    s.rest.task_view == TaskView::Board,
                    true,
                )),
        )
        .child(
            row()
                .key("task-display")
                .role("button")
                .label("Display")
                .h(28.0)
                .items_center()
                .gap(6.0)
                .px(10.0)
                .radius(8.0)
                .fill(t.wash(if t.dark { 0.075 } else { 0.045 }))
                .hover(t.wash(0.10))
                .on_press(|s: &mut State| {
                    s.rest.task_display_open = !s.rest.task_display_open;
                })
                .child(icon(&SLIDERS_T, 14.0).color(t.dim(0.75)))
                .child(label("Display", 13.0, 500.0, t.text))
                .child(icon(&CHEV_D, 11.0).color(t.dim(0.5))),
        )
}

/// Selection bar (v1 `SelectionBar.tsx`): raised 44 pill
/// centred over the page foot, "{n} selected" + primary
/// Send to agent (opens the batch composer) + Status /
/// Priority menus + Delete + Clear. The bar gives way to
/// the open batch composer (v1 `footVisible`).
fn task_selection_bar(s: &State, t: Tokens) -> El {
    let selected = selected_task_indices(s);
    if selected.is_empty() || s.rest.task_open.is_some() || !s.rest.task_run_batch.is_empty() {
        return el().size(0.0, 0.0);
    }
    let n = selected.len();
    row()
        .key("task-selection")
        .items_center()
        .justify_center()
        .pb(12.0)
        .child(
            row()
                .h(44.0)
                .items_center()
                .gap(4.0)
                .padding(6.0)
                .radius(14.0)
                .fill(t.popover)
                .border(0.6, t.card_edge)
                .shadow(10.0, 28.0, Color::BLACK.alpha(0.18))
                .child(
                    label(&format!("{n} selected"), 13.0, 500.0, t.text)
                        .pl(10.0)
                        .pr(12.0),
                )
                .child(primary(
                    "task-batch-open",
                    "Send to agent",
                    t,
                    |s: &mut State| {
                        let ids = selected_task_indices(s)
                            .iter()
                            .map(|i| task_ident(&s.rest.tasks[*i]))
                            .collect();
                        open_task_composer(s, ids);
                    },
                ))
                .child(button("task-batch-status", "Status", t, |s: &mut State| {
                    s.rest.task_menu = Some(TaskMenu::Status);
                }))
                .child(button(
                    "task-batch-priority",
                    "Priority",
                    t,
                    |s: &mut State| {
                        s.rest.task_menu = Some(TaskMenu::Priority);
                    },
                ))
                .child(ghost(
                    "task-selection-delete",
                    "Delete",
                    t,
                    |s: &mut State| {
                        let targets = selected_task_indices(s);
                        delete_tasks_many(s, &targets);
                    },
                ))
                .child(ghost(
                    "task-selection-clear",
                    "Clear selection",
                    t,
                    |s: &mut State| {
                        s.rest.task_selected.clear();
                        s.rest.task_menu = None;
                    },
                )),
        )
}

/// Status/priority menu (v1 `TaskMenus.tsx`): user
/// statuses / priorities in menu order, checked when every
/// target already carries the value; picking applies to
/// all targets (`updateMany`). Paints over the selection
/// bar, or under the detail property row when open there.
fn task_menu_view(s: &State, t: Tokens) -> Option<El> {
    let menu = s.rest.task_menu?;
    if s.rest.page != Page::Tasks {
        return None;
    }
    let targets = task_targets(s);
    if targets.is_empty() {
        return None;
    }
    let item = |key: String, name: &str, checked: bool, on_press: Box<dyn Fn(&mut State)>| {
        row()
            .key(key)
            .role("menuitem")
            .label(name.to_owned())
            .a11y_selected(checked)
            .h(30.0)
            .items_center()
            .gap(8.0)
            .px(8.0)
            .radius(8.0)
            .hover(t.wash(0.05))
            .on_press(move |s: &mut State| on_press(s))
            .child(label(name, 13.5, 400.0, t.text).grow(1.0))
            .child(el().size(14.0, 14.0).center().child(if checked {
                icon(&CHECK, 13.0).color(t.text)
            } else {
                el().size(0.0, 0.0)
            }))
    };
    let mut panel = col()
        .key("task-menu")
        .w(220.0)
        .padding(4.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    match menu {
        TaskMenu::Status => {
            for status in TaskStatus::USER {
                let checked = targets.iter().all(|i| s.rest.tasks[*i].status == status);
                panel = panel.child(item(
                    format!("task-status-{}", status.wire()),
                    status.label(),
                    checked,
                    Box::new(move |s: &mut State| {
                        let targets = task_targets(s);
                        set_task_status_many(s, &targets, status);
                    }),
                ));
            }
            // v1 status menu tail: separator + Send to
            // agent… opening the composer on the targets.
            panel = panel.child(el().h(1.0).fill(t.wash(0.10))).child(item(
                "task-status-send".to_owned(),
                "Send to agent…",
                false,
                Box::new(|s: &mut State| {
                    let ids = task_targets(s)
                        .iter()
                        .map(|i| task_ident(&s.rest.tasks[*i]))
                        .collect();
                    s.rest.task_menu = None;
                    open_task_composer(s, ids);
                }),
            ));
        }
        TaskMenu::Priority => {
            for (priority, name) in PRIORITY_LABELS.iter().enumerate() {
                let checked = targets
                    .iter()
                    .all(|i| s.rest.tasks[*i].priority == priority);
                panel = panel.child(item(
                    format!("task-priority-{priority}"),
                    name,
                    checked,
                    Box::new(move |s: &mut State| {
                        let targets = task_targets(s);
                        set_task_priority_many(s, &targets, priority);
                    }),
                ));
            }
        }
    }
    let rows = match menu {
        TaskMenu::Status => 5.0,
        TaskMenu::Priority => 5.0,
    };
    let (x, y) = if s.rest.task_open.is_some() {
        (360.0, 190.0)
    } else {
        (560.0, 716.0 - rows * 30.0)
    };
    Some(panel.absolute(x, y))
}

/// Scope chip menu (v1 QuickAdd Menu, align end): Global
/// plus the space's projects, checked on the current pick;
/// picking sets the scope and closes (v1 `setProject`).
fn task_quick_scope_view(s: &State, t: Tokens) -> Option<El> {
    if !s.rest.task_quick_scope_open || !s.rest.task_quick_open || s.rest.page != Page::Tasks {
        return None;
    }
    let rows = quick_scope_rows(s);
    let mut panel = col()
        .key("task-quick-scope-menu")
        .w(220.0)
        .padding(4.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    for (id, name) in rows {
        let checked = s.rest.task_quick_project == id;
        let key = format!("task-quick-project-{}", id.as_deref().unwrap_or("global"));
        panel = panel.child(
            row()
                .key(key)
                .role("menuitem")
                .label(name.clone())
                .a11y_selected(checked)
                .h(30.0)
                .items_center()
                .gap(8.0)
                .px(8.0)
                .radius(8.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    s.rest.task_quick_project = id.clone();
                    s.rest.task_quick_scope_open = false;
                })
                .child(label(&name, 13.5, 400.0, t.text).grow(1.0).truncate())
                .child(el().size(14.0, 14.0).center().child(if checked {
                    icon(&CHECK, 13.0).color(t.text)
                } else {
                    el().size(0.0, 0.0)
                })),
        );
    }
    // Under the quick-add row, right-aligned to the chip
    // (v1 align="end" sideOffset 6); the row sits at the
    // content top under the page header.
    Some(panel.absolute(560.0, 150.0))
}

fn tasks_content(s: &State, t: Tokens) -> El {
    if let Some(i) = s.rest.task_open.filter(|i| *i < s.rest.tasks.len()) {
        return task_detail(s, i, t);
    }
    let visible = visible_tasks(s);
    let mut body = col()
        .key("tasks-content")
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .fill(t.content)
        .corners([0.0, 12.0, 12.0, 0.0])
        .border(0.6, t.card_edge);
    if s.rest.task_display_open {
        let mut display_row = row()
            .items_center()
            .gap(8.0)
            .px(20.0)
            .py(8.0)
            .child(label("Group by Status", 12.5, 400.0, t.dim(0.65)))
            .child(el().grow(1.0));
        // v1 DisplayMenu "Tasks of all machines": only
        // with more than one machine, checked while on.
        if s.rest.machines.len() > 1 {
            let on = s.rest.task_all_machines;
            display_row = display_row.child(
                button(
                    "task-all-machines",
                    "Tasks of all machines",
                    t,
                    move |s: &mut State| s.rest.set_task_all_machines((!on).into()),
                )
                .a11y_selected(on),
            );
        }
        body = body.child(
            display_row
                .child(button(
                    "task-ordering",
                    &format!("Order: {}", s.rest.task_ordering.label()),
                    t,
                    |s: &mut State| s.rest.cycle_task_ordering(),
                ))
                .child(button(
                    "task-show-done",
                    if s.rest.task_show_done {
                        "Hide done"
                    } else {
                        "Show done"
                    },
                    t,
                    |s: &mut State| s.rest.toggle_task_show_done(),
                ))
                .child(button(
                    "task-show-canceled",
                    if s.rest.task_show_canceled {
                        "Hide canceled"
                    } else {
                        "Show canceled"
                    },
                    t,
                    |s: &mut State| s.rest.toggle_task_show_canceled(),
                ))
                .child(button(
                    "task-show-hints",
                    if s.rest.task_show_hints {
                        "Hide keyboard hints"
                    } else {
                        "Show keyboard hints"
                    },
                    t,
                    |s: &mut State| s.rest.toggle_task_hints(),
                )),
        );
    }
    // v1 `tasks-federation-footer`: the machines a merged
    // read left out, named above the list (12/18 tertiary,
    // 20 pad, 8 vertical).
    if s.rest.task_all_machines
        && let Some(footer) = &s.rest.task_federation_footer
    {
        body = body.child(
            row()
                .key("tasks-federation-footer".to_owned())
                .px(20.0)
                .py(8.0)
                .child(
                    label(footer, 12.0, 400.0, t.dim(0.55))
                        .font(font(12.0, 400.0).lh(18.0))
                        .wrap(),
                ),
        );
    }
    if s.rest.task_quick_open {
        body = body.child(
            row()
                .key("task-quick-add")
                .h(48.0)
                .items_center()
                .gap(8.0)
                .pl(20.0)
                .pr(12.0)
                .child(icon(&CIRCLE, 15.0).color(t.dim(0.45)))
                .child(
                    text_input(&s.rest.task_quick, font(13.5, 400.0))
                        .single_line()
                        .key("task-quick-input")
                        .label("New task title")
                        .color(t.text)
                        .placeholder("Task title", t.dim(0.4))
                        .on_edit(|s: &mut State| &mut s.rest.task_quick)
                        .on_focus_change(|s: &mut State, focused, _: &mut rune::Tx| {
                            s.rest.task_typing = focused;
                        })
                        .grow(1.0)
                        .shrink(),
                )
                .child(
                    // Scope chip (v1 PickerChip quiet sm,
                    // maxWidth 160): dot + name + chevron,
                    // menu below via the overlay layer.
                    row()
                        .key("task-quick-project")
                        .role("button")
                        .label(quick_scope_name(s))
                        .h(26.0)
                        .max_w(160.0)
                        .items_center()
                        .gap(6.0)
                        .px(8.0)
                        .radius(8.0)
                        .hover(t.wash(0.06))
                        .on_press(|s: &mut State| {
                            s.rest.task_quick_scope_open = !s.rest.task_quick_scope_open;
                        })
                        .child(el().size(8.0, 8.0).radius(4.0).fill(
                            if s.rest.task_quick_project.is_none() {
                                t.dim(0.35)
                            } else {
                                t.accent()
                            },
                        ))
                        .child(label(&quick_scope_name(s), 13.0, 400.0, t.text).truncate())
                        .child(icon(&CHEV_D, 11.0).color(t.dim(0.5))),
                )
                .child(primary(
                    "task-quick-create",
                    if s.rest.task_creating {
                        "Creating…"
                    } else {
                        "Create task"
                    },
                    t,
                    submit_quick,
                ))
                .child(ghost("task-quick-cancel", "Cancel", t, |s: &mut State| {
                    s.rest.task_quick_open = false;
                    s.rest.task_quick_scope_open = false;
                })),
        );
    }
    body = body.child(task_notice(s, t));
    if !s.rest.tasks_seeded && s.rest.task_loaded && s.rest.task_error.is_some() {
        // Loaded, then a refresh failed: v1 ProblemLine over
        // the rows, which stay painted below.
        body = body.child(
            row()
                .key("task-load-problem")
                .items_center()
                .gap(8.0)
                .px(20.0)
                .py(8.0)
                .child(label("Couldn’t load the tasks.", 12.5, 400.0, t.red).grow(1.0))
                .child(button(
                    "task-load-retry-line",
                    if s.rest.task_loading {
                        "Trying…"
                    } else {
                        "Try again"
                    },
                    t,
                    |s: &mut State| s.rest.queue_task_list(),
                )),
        );
    }
    if !s.rest.tasks_seeded && !s.rest.task_loaded {
        // v1 first load: LoadFailure replaces the loading
        // label; the two are never on the page together.
        body = body.child(match &s.rest.task_error {
            Some(error) => col()
                .key("tasks-load-failure")
                .grow(1.0)
                .items_center()
                .justify_center()
                .gap(12.0)
                .padding(32.0)
                .child(label("Couldn’t load tasks", 17.0, 500.0, t.text))
                .child(
                    label(&error.load_desc(), 13.0, 400.0, t.dim(0.5))
                        .w(340.0)
                        .wrap(),
                )
                .child(button(
                    "task-load-retry",
                    if s.rest.task_loading {
                        "Trying…"
                    } else {
                        "Try again"
                    },
                    t,
                    |s: &mut State| s.rest.queue_task_list(),
                )),
            None => col()
                .key("tasks-loading")
                .grow(1.0)
                .padding(32.0)
                .child(label("Loading tasks…", 13.0, 400.0, t.dim(0.65))),
        });
    } else if visible.is_empty() && !s.rest.task_quick_open {
        body = body.child(
            col()
                .grow(1.0)
                .items_center()
                .justify_center()
                .gap(12.0)
                .child(label(
                    if s.rest.task_query.text.trim().is_empty() {
                        "No tasks yet"
                    } else {
                        "No matching tasks"
                    },
                    17.0,
                    400.0,
                    t.text,
                ))
                .child(label(
                    if s.rest.task_query.text.trim().is_empty() {
                        "Create a task to keep track of work."
                    } else {
                        "Try another search."
                    },
                    13.0,
                    400.0,
                    t.dim(0.5),
                ))
                .child(primary("task-empty-new", "New task", t, |s: &mut State| {
                    open_quick_add(s);
                })),
        );
    } else if s.rest.task_view == TaskView::Board {
        body = body.child(task_board(s, &visible, t));
    } else {
        let mut list = col().key("task-list");
        let mut first = true;
        for status in TaskStatus::ORDER {
            let rows: Vec<usize> = visible
                .iter()
                .copied()
                .filter(|i| s.rest.tasks[*i].status == status)
                .collect();
            if rows.is_empty() {
                continue;
            }
            // Done group is collapsed in v1 (chevron,
            // rows hidden until expanded); To do/Inbox
            // headers carry a trailing calendar glyph.
            let done = status == TaskStatus::Done;
            let mut head = row()
                .h(if first { 41.0 } else { 50.0 })
                .items_center()
                .gap(10.0)
                .pl(29.0)
                .pr(20.0)
                .pt(if first { 4.0 } else { 14.0 })
                .child(status_glyph(status, t))
                .child(label(status.label(), 13.0, 500.0, t.text));
            if done {
                head = head.child(icon(&CHEV_R, 11.0).color(t.dim(0.45)));
            }
            head = head
                .child(label(&rows.len().to_string(), 13.0, 400.0, t.dim(0.45)))
                .child(el().grow(1.0));
            // Drop hint (v1 ghost Hint, here on the target
            // group header): Send/Cannot-drop name
            // themselves while the drag is over the group.
            if let Some(drag) = s.rest.task_drag.as_ref().filter(|d| d.active)
                && let Some(target) = &drag.target
                && target.status == status
                && target.action != TaskDropAction::Move
            {
                head = head.child(label(
                    if target.action == TaskDropAction::Send {
                        "Send to agent"
                    } else {
                        "Cannot drop here"
                    },
                    12.0,
                    400.0,
                    if target.action == TaskDropAction::None {
                        t.red
                    } else {
                        t.dim(0.55)
                    },
                ));
            }
            if matches!(status, TaskStatus::Todo | TaskStatus::Inbox) {
                head = head.child(icon(&CALENDAR, 14.0).color(t.dim(0.45)));
            }
            list = list.child(head);
            first = false;
            if !done {
                for i in rows {
                    list = list.child(task_row(s, i, t));
                }
            }
        }
        body = body.child(
            list.scroll(ScrollSpec::default())
                .shrink()
                .min_h(0.0)
                .grow(1.0),
        );
    }
    // Hint groups: cap-to-label 8, group-to-group 20
    // (49fe014 ref word starts; a uniform 20 gap drifts
    // every group right, Send to agent ending ~70px late).
    let hint = |keys: &[&str], text: &str| {
        row()
            .items_center()
            .gap(8.0)
            .child(kbd(keys, t))
            .child(label(text, 12.0, 400.0, t.dim(0.5)))
    };
    if !s.rest.task_run_batch.is_empty() {
        body = body.child(task_batch_composer(s, t));
    }
    body = body.child(task_selection_bar(s, t));
    if !s.rest.task_show_hints || !s.rest.task_run_batch.is_empty() {
        // v1 `footVisible`: hints off paints no hints bar;
        // the selection bar above still shows.
        return body;
    }
    let selecting = !selected_task_indices(s).is_empty();
    let mut hints = row()
        .h(36.0)
        // Caps paint y784-801 in the refs, 1px
        // above the centred row.
        .pb(2.0)
        .items_center()
        .gap(20.0)
        .px(20.0);
    if selecting {
        // v1 Hints selecting variant.
        hints = hints
            .child(hint(&["S"], "Status"))
            .child(hint(&["P"], "Priority"))
            .child(hint(&["Ctrl", "Enter"], "Send to agent"))
            .child(hint(&["Ctrl", "Backspace"], "Delete"))
            .child(hint(&["Ctrl", "A"], "Select all"))
            .child(hint(&["Esc"], "Clear"));
    } else {
        hints = hints
            .child(hint(&["↑", "↓"], "Move"))
            .child(hint(&["Enter"], "Open"))
            .child(hint(&["S"], "Status"))
            .child(hint(&["P"], "Priority"))
            .child(hint(&["Ctrl", "Enter"], "Send to agent"));
    }
    body.child(hints.child(el().grow(1.0)).child(ghost(
        "task-hide-hints",
        "Hide hints",
        t,
        |s: &mut State| s.rest.hide_task_hints(),
    )))
}

fn task_board(s: &State, visible: &[usize], t: Tokens) -> El {
    let mut board = row()
        .key("task-board")
        .grow(1.0)
        .min_h(0.0)
        .gap(12.0)
        .pt(8.0)
        .px(16.0);
    // v1 boardColumns: Canceled only while Display
    // allows it and it has tasks (visible already
    // filters it out while hidden).
    for status in [
        TaskStatus::Inbox,
        TaskStatus::Todo,
        TaskStatus::Running,
        TaskStatus::NeedsReview,
        TaskStatus::Done,
        TaskStatus::Canceled,
    ] {
        let rows: Vec<usize> = visible
            .iter()
            .copied()
            .filter(|i| s.rest.tasks[*i].status == status)
            .collect();
        if status == TaskStatus::Canceled && rows.is_empty() {
            continue;
        }
        let mut column = col().grow(1.0).shrink().min_w(0.0).gap(8.0).child(
            row()
                .h(34.0)
                .items_center()
                .gap(9.0)
                .px(4.0)
                .child(status_glyph(status, t))
                .child(label(status.label(), 13.0, 500.0, t.text))
                .child(label(&rows.len().to_string(), 13.0, 400.0, t.dim(0.45))),
        );
        for i in rows {
            let task = &s.rest.tasks[i];
            column = column.child(
                col()
                    .key(format!("task-card-{i}"))
                    .role("button")
                    .label(task.title.clone())
                    .gap(8.0)
                    .padding(12.0)
                    .radius(10.0)
                    .fill(t.card)
                    // v1 focused/selected card: 1.5px ink ring.
                    .border(
                        if s.rest.task_focused == Some(i)
                            || s.rest.task_selected.contains(&task_ident(task))
                        {
                            1.5
                        } else {
                            0.5
                        },
                        if s.rest.task_focused == Some(i)
                            || s.rest.task_selected.contains(&task_ident(task))
                        {
                            t.wash(0.14)
                        } else {
                            t.wash(0.10)
                        },
                    )
                    .shadow(1.0, 2.0, Color::BLACK.alpha(0.05))
                    .hover(t.wash(0.02))
                    .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                        press_task_row(s, i, tx.mods());
                    })
                    .child(label(&task.key, 12.0, 400.0, t.dim(0.45)))
                    .child(label(&task.title, 13.0, 400.0, t.text).wrap())
                    .child(label(&task.project, 12.0, 400.0, t.dim(0.55)).truncate()),
            );
        }
        board = board.child(column.scroll(ScrollSpec::default()).shrink().min_h(0.0));
    }
    board
}

fn task_detail(s: &State, i: usize, t: Tokens) -> El {
    let task = &s.rest.tasks[i];
    // In-place editing (v1 `Content.tsx`): title and
    // description edit where they sit, no edit mode or
    // boxed field. Buffers seed in tick; until they name
    // this task the saved text paints as before. The
    // description is plain text here — v1's rich markdown
    // editor (images, slash menu) is owed.
    let editing = s.rest.task_edit_for.as_deref() == Some(task_ident(task).as_str());
    let title_el = if editing {
        text_input(&s.rest.task_title_edit, font(24.0, 600.0))
            .single_line()
            .key("task-title")
            .label("Title")
            .color(t.text)
            .placeholder("Task title", t.dim(0.4))
            .on_edit(|s: &mut State| &mut s.rest.task_title_edit)
            .on_focus_change(|s: &mut State, focused, _: &mut rune::Tx| {
                s.rest.task_typing = focused;
                if focused {
                    s.rest.task_edit_focus = Some(TaskEditField::Title);
                } else {
                    if s.rest.task_edit_focus == Some(TaskEditField::Title) {
                        s.rest.task_edit_focus = None;
                    }
                    s.rest.commit_task_edit();
                }
            })
            .on_submit(|s: &mut State, _: &mut rune::Tx| s.rest.commit_task_edit())
            .on_key(|s: &mut State, ev: &KeyEvent, _: &mut rune::Tx| {
                if ev.key == Key::Escape {
                    s.rest.revert_task_title();
                    true
                } else {
                    false
                }
            })
            .w_full()
            .shrink()
    } else {
        label(&task.title, 24.0, 600.0, t.text).wrap()
    };
    let mut column = col()
        .w(680.0)
        .pt(26.0)
        .px(34.0)
        .pb(40.0)
        .gap(8.0)
        .child(
            row()
                .items_center()
                .gap(6.0)
                .child(ghost("task-back", "Tasks", t, |s: &mut State| {
                    s.rest.task_open = None;
                }))
                .child(label("/", 13.0, 400.0, t.dim(0.3)))
                .child(label(&task.key, 13.0, 500.0, t.text))
                .child(el().grow(1.0))
                .child(button("task-delete", "Delete", t, move |s: &mut State| {
                    let title = s
                        .rest
                        .tasks
                        .get(i)
                        .map_or_else(String::new, |x| x.title.clone());
                    s.rest.dialog = Some(Dialog::Confirm {
                        title: "Delete this task?".to_owned(),
                        desc: format!("“{title}” is deleted for everyone on this machine."),
                        action: "Delete".to_owned(),
                        intent: "tasks.items.delete { id }".to_owned(),
                        drop_task: Some(i),
                        archive_thread: None,
                    });
                })),
        )
        .child(el().h(10.0))
        .child(title_el)
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(button(
                    "task-status",
                    task.status.label(),
                    t,
                    |s: &mut State| {
                        s.rest.task_menu = Some(TaskMenu::Status);
                    },
                ))
                .child(button(
                    "task-priority",
                    PRIORITY_LABELS[task.priority.min(4)],
                    t,
                    |s: &mut State| {
                        s.rest.task_menu = Some(TaskMenu::Priority);
                    },
                ))
                .child(label(&task.project, 12.5, 400.0, t.dim(0.55)))
                .child(el().grow(1.0))
                .child(primary(
                    "task-run",
                    "Send to agent",
                    t,
                    move |s: &mut State| open_task_run(s, i),
                )),
        );
    // Live bodies carry criteria as checklist lines; the
    // description edits without them (they paint below,
    // and a commit recomposes the body around them).
    if editing {
        column = column.child(el().h(8.0)).child(
            text_input(&s.rest.task_desc_edit, font(14.0, 400.0).lh(21.0))
                .key("task-desc")
                .label("Description")
                .color(t.dim(0.85))
                .placeholder("Add a description…", t.dim(0.4))
                .return_inserts_newline(true)
                .on_edit(|s: &mut State| &mut s.rest.task_desc_edit)
                .on_focus_change(|s: &mut State, focused, _: &mut rune::Tx| {
                    s.rest.task_typing = focused;
                    if focused {
                        s.rest.task_edit_focus = Some(TaskEditField::Description);
                    } else {
                        if s.rest.task_edit_focus == Some(TaskEditField::Description) {
                            s.rest.task_edit_focus = None;
                        }
                        s.rest.commit_task_edit();
                    }
                })
                .on_key(|s: &mut State, ev: &KeyEvent, _: &mut rune::Tx| {
                    // v1 Escape commits and exits; focus
                    // stays here (no blur seam named yet).
                    if ev.key == Key::Escape {
                        s.rest.commit_task_edit();
                        true
                    } else {
                        false
                    }
                })
                .w_full()
                .min_h(24.0)
                .shrink(),
        );
    } else {
        let prose = split_criteria(&task.body).0;
        if !prose.is_empty() {
            column = column
                .child(el().h(8.0))
                .child(label(&prose, 14.0, 400.0, t.dim(0.85)).wrap());
        }
    }
    if s.rest.task_problem.is_some() || !s.rest.task_deleted.is_empty() {
        column = column.child(task_notice(s, t));
    }
    if !task.criteria.is_empty() {
        column =
            column
                .child(el().h(14.0))
                .child(label("Acceptance criteria", 13.0, 600.0, t.text));
        for (ci, (text, done)) in task.criteria.iter().enumerate() {
            let done = *done;
            column = column.child(
                row()
                    .key(format!("task-criterion-{ci}"))
                    .role("button")
                    .label(text.clone())
                    .a11y_selected(done)
                    .min_h(32.0)
                    .items_center()
                    .gap(10.0)
                    .px(8.0)
                    .radius(8.0)
                    .hover(t.wash(0.04))
                    .on_press(move |s: &mut State| toggle_criterion_at(s, i, ci))
                    .child(
                        el().size(18.0, 18.0)
                            .radius(5.0)
                            .center()
                            .fill(if done { t.text } else { Color::TRANSPARENT })
                            .border(1.0, t.wash(0.18))
                            .child(if done {
                                icon(&CHECK, 12.0).color(t.composer)
                            } else {
                                el().size(12.0, 12.0)
                            }),
                    )
                    .child(
                        label(text, 13.5, 400.0, if done { t.dim(0.55) } else { t.text })
                            .grow(1.0)
                            .wrap(),
                    ),
            );
        }
    }
    let run_open = s.rest.task_run_open.as_deref()
        == Some(if task.id.is_empty() {
            task.key.as_str()
        } else {
            task.id.as_str()
        });
    if run_open {
        column = column.child(el().h(18.0)).child(task_run_composer(s, i, t));
    }
    col()
        .key("task-detail")
        .grow(1.0)
        .h_full()
        .items_center()
        .fill(t.content)
        .corners([0.0, 12.0, 12.0, 0.0])
        .border(0.6, t.card_edge)
        .child(column.scroll(ScrollSpec::default()).shrink().min_h(0.0))
}

/// Tray picker row (v1 `RunComposer` tray + shared
/// composer pickers): provider/model/permission chips,
/// the project chip while a picked task is global, and
/// the worktree chip for a git project. Press cycles, the
/// inline stand-in for v1's popover menus (owed); picks
/// feed the send and persist per project on settle.
fn task_tray(s: &State, picked: &[Task], t: Tokens) -> El {
    let resolved = resolve_task_send(s, &[]).ok();
    let provider = resolved.as_ref().map_or_else(
        || "No agent".to_owned(),
        |resolved| {
            s.catalog
                .iter()
                .find(|row| row.kind == resolved.provider_kind)
                .map_or_else(
                    || resolved.provider_kind.clone(),
                    |row| row.display_name.clone(),
                )
        },
    );
    let model = s.rest.task_send_choices.model.as_ref().map_or_else(
        || "Default model".to_owned(),
        |model| {
            s.catalog
                .iter()
                .flat_map(|row| &row.models)
                .find(|choice| &choice.id == model)
                .map_or_else(|| model.clone(), |choice| choice.display_name.clone())
        },
    );
    let permission = resolved.as_ref().map_or_else(
        || "Ask".to_owned(),
        |resolved| {
            crate::PERMISSION_WIRE
                .iter()
                .position(|wire| *wire == resolved.permission_mode)
                .map_or_else(
                    || resolved.permission_mode.clone(),
                    |at| crate::PERMISSION_MODES[at].0.to_owned(),
                )
        },
    );
    let mut tray = row()
        .key("task-tray")
        .items_center()
        .gap(8.0)
        .child(button(
            "task-tray-provider",
            &provider,
            t,
            |s: &mut State| {
                cycle_task_send_provider(s);
            },
        ))
        .child(button("task-tray-model", &model, t, |s: &mut State| {
            cycle_task_send_model(s);
        }))
        .child(button(
            "task-tray-permission",
            &permission,
            t,
            |s: &mut State| {
                cycle_task_send_permission(s);
            },
        ));
    if picked.iter().any(|task| task.project_id.is_empty()) {
        let name = send_project(s).map_or_else(|| "Project".to_owned(), |p| p.name.clone());
        tray = tray.child(button("task-tray-project", &name, t, |s: &mut State| {
            cycle_task_send_project(s);
        }));
    }
    if send_project(s).is_some_and(|project| project.is_git) {
        let worktree = s.rest.task_send_choices.use_worktree.unwrap_or(true);
        tray = tray.child(button(
            "task-tray-worktree",
            if worktree { "New worktree" } else { "Checkout" },
            t,
            |s: &mut State| {
                toggle_task_send_worktree(s);
            },
        ));
    }
    tray
}

/// Run composer (v1 `RunComposer` subset): tray line naming
/// the task (and the run, when following up), saved
/// follow-up / linked-notes lines, tray pickers, prompt
/// field, Send.
fn task_run_composer(s: &State, i: usize, t: Tokens) -> El {
    let task = &s.rest.tasks[i];
    let followup = task.followup_default();
    let mut panel = col()
        .key("task-run-composer")
        .gap(8.0)
        .padding(12.0)
        .radius(14.0)
        .fill(t.card)
        .border(0.5, t.wash(0.10))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(label(&task.key, 12.5, 600.0, t.text))
                .child(
                    label(
                        &match (&task.run, followup) {
                            (Some(run), true) => format!(
                                "Run {} · {} · {}",
                                run.number,
                                run.provider_kind,
                                if run.live() {
                                    "running"
                                } else {
                                    "needs review"
                                }
                            ),
                            _ => "New run".to_owned(),
                        },
                        12.5,
                        400.0,
                        t.dim(0.55),
                    )
                    .grow(1.0)
                    .truncate(),
                )
                .child(ghost("task-run-close", "Hide", t, |s: &mut State| {
                    s.rest.task_run_open = None;
                })),
        );
    if !followup
        && let Some(pending) = task
            .pending_followup
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
    {
        panel = panel.child(
            label(
                &format!("Next run includes: {pending}"),
                12.0,
                400.0,
                t.dim(0.55),
            )
            .wrap(),
        );
    }
    let notes = task.run_note_ids().len();
    if !followup && notes > 0 {
        panel = panel.child(label(
            &format!(
                "{notes} linked {} included",
                if notes == 1 { "note" } else { "notes" }
            ),
            12.0,
            400.0,
            t.dim(0.55),
        ));
    }
    if !followup {
        panel = panel.child(task_tray(s, std::slice::from_ref(task), t));
    }
    panel.child(
        row()
            .items_center()
            .gap(8.0)
            .child(
                text_input(&s.rest.task_run_draft, font(13.5, 400.0))
                    .key("task-run-input")
                    .label("Task prompt")
                    .color(t.text)
                    .placeholder(
                        if followup {
                            "Ask for follow-up changes…".to_owned()
                        } else {
                            format!("Tell an agent what to do with {}…", task.key)
                        },
                        t.dim(0.4),
                    )
                    .on_edit(|s: &mut State| &mut s.rest.task_run_draft)
                    .on_focus_change(|s: &mut State, focused, _: &mut rune::Tx| {
                        s.rest.task_typing = focused;
                    })
                    .grow(1.0)
                    .shrink(),
            )
            .child(primary(
                "task-run-send",
                if s.rest.task_run_busy {
                    "Sending…"
                } else {
                    "Send"
                },
                t,
                move |s: &mut State| submit_task_run(s, i),
            )),
    )
}

/// Batch chip popover (v1 `BatchChips.tsx` PickerMenus,
/// side top, offset 8, house panel from `task_menu_view`):
/// TasksChip is 320 wide — "Tasks in this run" label,
/// rows past 264 scroll, key 52 muted, title, remove
/// control, menu stays open per removal (`keepOpen`);
/// BatchModeChip is 256 — "Run tasks as", the two modes
/// with hints and a check on the current one, picking
/// closes. Zero-height anchor under the chip row (the
/// settings select seam): the panel floats up over the
/// list, an outside press closes without picking (v1
/// `onMouseDownOutside`). Exact chip-width anchoring for
/// the mode menu and keyboard nav are owed.
fn task_batch_chip_view(s: &State, picked: &[Task], t: Tokens) -> Option<El> {
    let chip = s.rest.task_batch_chip?;
    let label_row = |text: &str| {
        row()
            .px(8.0)
            .py(6.0)
            .child(label(text, 12.0, 400.0, t.dim(0.45)))
    };
    let (height, x, panel) = match chip {
        TaskBatchChip::Tasks => {
            let mut rows = col().key("task-batch-tasks-rows").max_h(264.0);
            for task in picked {
                let id = task_ident(task);
                let remove_label = format!("Remove {} from this run", task.key);
                rows = rows.child(
                    row()
                        .key(format!("task-batch-task-{id}"))
                        .role("menuitem")
                        .label(task.title.clone())
                        .h(26.0)
                        .items_center()
                        .gap(8.0)
                        .pl(8.0)
                        .pr(2.0)
                        .radius(8.0)
                        .hover(t.wash(0.05))
                        .child(label(&task.key, 12.0, 400.0, t.dim(0.6)).w(52.0).truncate())
                        .child(
                            label(
                                if task.title.is_empty() {
                                    "Untitled task"
                                } else {
                                    &task.title
                                },
                                13.5,
                                400.0,
                                t.text,
                            )
                            .grow(1.0)
                            .truncate(),
                        )
                        .child(
                            row()
                                .key(format!("task-batch-remove-{id}"))
                                .role("button")
                                .label(remove_label)
                                .size(24.0, 24.0)
                                .center()
                                .radius(6.0)
                                .hover(t.wash(0.08))
                                .on_press(move |s: &mut State| {
                                    remove_from_task_batch(s, &id);
                                })
                                .child(icon(&X, 11.0).color(t.dim(0.65))),
                        ),
                );
            }
            #[expect(clippy::cast_precision_loss, reason = "batch size is small")]
            let rows_h = (picked.len() as f32 * 26.0).min(264.0);
            let panel = col()
                .key("task-batch-tasks-menu")
                .w(320.0)
                .padding(4.0)
                .radius(12.0)
                .fill(t.popover)
                .border(1.0, t.wash(0.10))
                .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
                .child(label_row("Tasks in this run"))
                .child(rows.scroll(ScrollSpec::default()).shrink().min_h(0.0));
            (8.0 + 28.0 + rows_h, 0.0, panel)
        }
        TaskBatchChip::Mode => {
            let mut panel = col()
                .key("task-batch-mode-menu")
                .w(256.0)
                .padding(4.0)
                .radius(12.0)
                .fill(t.popover)
                .border(1.0, t.wash(0.10))
                .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
                .child(label_row("Run tasks as"));
            for (mode, name, hint) in [
                (
                    TaskBatchMode::Separate,
                    "Separate runs",
                    "One agent per task",
                ),
                (
                    TaskBatchMode::Combined,
                    "One run",
                    "One agent for all tasks",
                ),
            ] {
                let combined = mode.combined();
                let checked = s.rest.task_run_combined == combined;
                panel = panel.child(
                    row()
                        .key(if combined {
                            "task-batch-mode-combined"
                        } else {
                            "task-batch-mode-separate"
                        })
                        .role("menuitem")
                        .label(name.to_owned())
                        .a11y_selected(checked)
                        .items_center()
                        .gap(8.0)
                        .px(8.0)
                        .py(4.0)
                        .radius(8.0)
                        .hover(t.wash(0.05))
                        .on_press(move |s: &mut State| pick_task_batch_mode(s, mode))
                        .child(
                            col()
                                .grow(1.0)
                                .py(3.0)
                                .child(label(name, 13.5, 400.0, t.text).truncate())
                                .child(label(hint, 12.0, 400.0, t.dim(0.7)).truncate()),
                        )
                        .child(el().size(12.0, 12.0).center().child(if checked {
                            icon(&CHECK, 12.0).color(t.text)
                        } else {
                            el().size(0.0, 0.0)
                        })),
                );
            }
            // Mode chip sits right of the tasks chip;
            // its width varies with the count label.
            (8.0 + 28.0 + 2.0 * 50.0, 104.0, panel)
        }
    };
    Some(
        el().key("task-batch-chip-anchor")
            .h(0.0)
            .child(
                el().key("task-batch-chip-scrim")
                    .size(4000.0, 4000.0)
                    .on_press(|s: &mut State| {
                        s.rest.task_batch_chip = None;
                    })
                    .absolute(-2000.0, -2000.0),
            )
            // Anchor sits one gap below the 28px chip
            // row; menu bottom 8 above the chip top.
            .child(panel.absolute(x, -(height + 44.0))),
    )
}

/// Batch run composer (v1 `RunComposer` batch arm +
/// `BatchChips`): tasks chip + mode chip (Separate runs
/// / One run, only while >1 picked), each opening its
/// popover menu above the chip row, incompatible /
/// linked-notes lines, tray pickers, prompt field, Send.
fn task_batch_composer(s: &State, t: Tokens) -> El {
    let picked = task_batch_picked(s);
    let n = picked.len();
    // v1 BatchChips: the tasks chip always, the mode
    // chip only while more than one task is picked
    // (`picked.length > 1` in RunComposer).
    let mut chips = row().items_center().gap(8.0).child(button(
        "task-batch-tasks",
        &format!("{n} {}", if n == 1 { "task" } else { "tasks" }),
        t,
        |s: &mut State| toggle_task_batch_chip(s, TaskBatchChip::Tasks),
    ));
    if n > 1 {
        chips = chips.child(button(
            "task-batch-mode",
            if s.rest.task_run_combined {
                "One run"
            } else {
                "Separate runs"
            },
            t,
            |s: &mut State| toggle_task_batch_chip(s, TaskBatchChip::Mode),
        ));
    }
    let mut panel = col()
        .key("task-batch-composer")
        .gap(8.0)
        .padding(12.0)
        .radius(14.0)
        .fill(t.card)
        .border(0.5, t.wash(0.10))
        .child(chips.child(el().grow(1.0)).child(ghost(
            "task-batch-close",
            "Hide",
            t,
            |s: &mut State| {
                s.rest.task_run_batch.clear();
                s.rest.task_batch_chip = None;
            },
        )));
    if let Some(menu) = task_batch_chip_view(s, &picked, t) {
        panel = panel.child(menu);
    }
    if task_batch_incompatible(s, &picked) {
        panel = panel.child(label(
            "Choose separate runs for tasks in different projects.",
            12.0,
            400.0,
            t.red,
        ));
    }
    let mut notes: Vec<String> = Vec::new();
    for task in &picked {
        for id in task.run_note_ids() {
            if !notes.contains(&id) {
                notes.push(id);
            }
        }
    }
    if !notes.is_empty() {
        panel = panel.child(label(
            &format!(
                "{} linked {} included",
                notes.len(),
                if notes.len() == 1 { "note" } else { "notes" }
            ),
            12.0,
            400.0,
            t.dim(0.55),
        ));
    }
    panel = panel.child(task_tray(s, &picked, t));
    col().px(12.0).pb(12.0).child(
        panel.child(
            row()
                .items_center()
                .gap(8.0)
                .child(
                    text_input(&s.rest.task_run_draft, font(13.5, 400.0))
                        .key("task-batch-input")
                        .label("Task prompt")
                        .color(t.text)
                        .placeholder(
                            "Tell an agent what to do with these tasks…".to_owned(),
                            t.dim(0.4),
                        )
                        .on_edit(|s: &mut State| &mut s.rest.task_run_draft)
                        .on_focus_change(|s: &mut State, focused, _: &mut rune::Tx| {
                            s.rest.task_typing = focused;
                        })
                        .grow(1.0)
                        .shrink(),
                )
                .child(primary(
                    "task-batch-send",
                    if s.rest.task_run_busy {
                        "Sending…"
                    } else {
                        "Send"
                    },
                    t,
                    submit_task_batch,
                )),
        ),
    )
}

/// Alert dialog shell (v1 `kit/AlertDialog.tsx`): 512 card,
/// radius 22, scrim 0.6, header 16/16/8, footer right.
/// A backdrop press does NOT close an alert dialog.
fn dialog_shell(title: &str, desc: &str, body: El, footer: El, t: Tokens) -> El {
    dialog_shell_kind(title, desc, body, footer, t, ShellKind::Alert)
}

/// Nav dialog shell (v1 `nav/overlay.tsx` `Dialog`):
/// same card, but a press outside it closes, through
/// the same busy guards as Cancel/Escape
/// (`close_dialog`); a press on the card itself never
/// reaches the scrim.
fn dialog_shell_nav(title: &str, desc: &str, body: El, footer: El, t: Tokens) -> El {
    dialog_shell_kind(title, desc, body, footer, t, ShellKind::Nav)
}

/// Which v1 host a dialog card sits in: kit
/// AlertDialog (backdrop inert) or nav Dialog
/// (outside press closes).
#[derive(Clone, Copy, PartialEq, Eq)]
enum ShellKind {
    Alert,
    Nav,
}

fn dialog_shell_kind(
    title: &str,
    desc: &str,
    body: El,
    footer: El,
    t: Tokens,
    kind: ShellKind,
) -> El {
    let mut panel = col()
        .key("alert-dialog")
        .w(512.0)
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
                .child(label(title, 18.0, 600.0, t.text).wrap())
                .child(label(desc, 14.0, 400.0, t.dim(0.68)).wrap()),
        )
        .child(body)
        .child(
            row()
                .justify_end()
                .items_center()
                .gap(8.0)
                .px(16.0)
                .py(12.0)
                .child(footer),
        );
    let mut scrim = col()
        .key("dialog-scrim")
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK.alpha(0.6));
    if kind == ShellKind::Nav {
        // The card swallows its own presses (innermost
        // handler wins); only the scrim around it closes.
        panel = panel.on_background_press(|_: &mut State| {});
        scrim = scrim.on_background_press(|s: &mut State| {
            close_dialog(s);
        });
    }
    scrim.child(panel).absolute(0.0, 0.0)
}

/// Large footer button (v1 AlertDialogClose, size lg).
fn dialog_button(
    key: &str,
    text: &str,
    kind: DialogButton,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let (fill, ink) = match kind {
        DialogButton::Primary => (t.text, t.composer),
        DialogButton::Destructive => (t.red, Color::WHITE),
        DialogButton::Secondary => (t.wash(0.06), t.text),
    };
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(36.0)
        .items_center()
        .px(16.0)
        .radius(9.0)
        .fill(fill)
        .hover(t.wash(0.10))
        .press_fill(t.wash(0.14))
        .on_press(on_press)
        .child(label(text, 14.0, 500.0, ink))
}

#[derive(Clone, Copy)]
enum DialogButton {
    Primary,
    Destructive,
    Secondary,
}

fn dialog_view(s: &State, t: Tokens) -> El {
    match &s.rest.dialog {
        Some(Dialog::Confirm {
            title,
            desc,
            action,
            intent,
            drop_task,
            archive_thread,
        }) => {
            let intent = intent.clone();
            let drop_task = *drop_task;
            let archive_thread = archive_thread.clone();
            let destructive = action == "Delete";
            dialog_shell(
                title,
                desc,
                el().size(0.0, 0.0),
                row()
                    .gap(8.0)
                    .child(dialog_button(
                        "dialog-cancel",
                        "Cancel",
                        DialogButton::Secondary,
                        t,
                        |s: &mut State| {
                            close_dialog(s);
                        },
                    ))
                    .child(dialog_button(
                        "dialog-confirm",
                        action,
                        if destructive {
                            DialogButton::Destructive
                        } else {
                            DialogButton::Primary
                        },
                        t,
                        move |s: &mut State| {
                            if let Some((idx, thread_id)) = &archive_thread {
                                confirm_archive(s, *idx, thread_id);
                            } else if let Some(i) = drop_task {
                                // Live row: queue the soft
                                // delete; the row drops on its
                                // settle, with Undo (v1). Seeded
                                // rows drop locally as before.
                                let live_id = s
                                    .rest
                                    .tasks
                                    .get(i)
                                    .map(|task| task.id.clone())
                                    .filter(|id| !id.is_empty());
                                match live_id {
                                    Some(id) if !s.rest.tasks_seeded => {
                                        s.rest.task_problem = None;
                                        s.rest.task_outbox.push(TaskCall::Delete { id });
                                    }
                                    _ => {
                                        if i < s.rest.tasks.len() {
                                            s.rest.tasks.remove(i);
                                        }
                                        s.rest.task_open = None;
                                    }
                                }
                            }
                            if archive_thread.is_none() && drop_task.is_none() {
                                s.rest.intent(intent.clone());
                            }
                            s.rest.dialog = None;
                        },
                    )),
                t,
            )
        }
        Some(Dialog::RemoveMachine {
            machine_id,
            name,
            stolen,
            also_remove,
        }) => {
            // v1 RemoveDialog: stolen field, then the
            // also-remove checkboxes over every other
            // member; error inside, busy confirm.
            let busy = s.rest.machines_busy;
            let check_row =
                |key: String, text: String, checked: bool, on_press: Box<dyn Fn(&mut State)>| {
                    row()
                        .key(key)
                        .role("checkbox")
                        .label(text.clone())
                        .a11y_selected(checked)
                        .items_center()
                        .gap(8.0)
                        .on_press(move |s: &mut State| on_press(s))
                        .child(
                            el().size(16.0, 16.0)
                                .radius(4.0)
                                .center()
                                .fill(if checked { t.text } else { Color::TRANSPARENT })
                                .border(1.0, t.wash(0.25))
                                .child(if checked {
                                    icon(&CHECK, 11.0).color(t.composer)
                                } else {
                                    el().size(11.0, 11.0)
                                }),
                        )
                        .child(label(&text, 14.0, 400.0, t.text))
                };
            let field_label = |text: &str| label(text, 12.0, 500.0, t.dim(0.62));
            let mut body = col().px(16.0).pb(4.0).gap(12.0).child(
                col()
                    .gap(6.0)
                    .child(field_label("If it is lost or stolen"))
                    .child(check_row(
                        "machine-remove-stolen".to_owned(),
                        "This machine might be lost or stolen".to_owned(),
                        *stolen,
                        Box::new(|s: &mut State| {
                            if let Some(Dialog::RemoveMachine { stolen, .. }) = &mut s.rest.dialog {
                                *stolen = !*stolen;
                            }
                        }),
                    ))
                    .child(
                        label(
                            "Every machine then drops the keys and device tokens it gave it.",
                            13.0,
                            400.0,
                            t.dim(0.62),
                        )
                        .wrap(),
                    ),
            );
            let others: Vec<(String, String)> = s
                .rest
                .machines
                .iter()
                .filter(|m| &m.id != machine_id)
                .map(|m| (m.id.clone(), m.name.clone()))
                .collect();
            if !others.is_empty() {
                let mut field = col()
                    .gap(6.0)
                    .child(field_label("Also remove machines it added"));
                for (id, other_name) in others {
                    let checked = also_remove.contains(&id);
                    field = field.child(check_row(
                        format!("machine-remove-also-{id}"),
                        other_name,
                        checked,
                        Box::new(move |s: &mut State| {
                            if let Some(Dialog::RemoveMachine { also_remove, .. }) =
                                &mut s.rest.dialog
                            {
                                if let Some(at) = also_remove.iter().position(|x| x == &id) {
                                    also_remove.remove(at);
                                } else {
                                    also_remove.push(id.clone());
                                }
                            }
                        }),
                    ));
                }
                body = body.child(field);
            }
            if let Some(error) = &s.rest.dialog_error {
                body = body.child(
                    label(error, 13.0, 400.0, t.red)
                        .key("machine-remove-error")
                        .wrap(),
                );
            }
            dialog_shell(
                &format!("Remove {name}?"),
                &format!(
                    "{name} leaves your network on every machine. Its projects and threads stay on it."
                ),
                body,
                row()
                    .gap(8.0)
                    .child(dialog_button(
                        "dialog-cancel",
                        "Cancel",
                        DialogButton::Secondary,
                        t,
                        |s: &mut State| {
                            close_dialog(s);
                        },
                    ))
                    .child(dialog_button(
                        "machine-remove-confirm",
                        if busy {
                            "Removing\u{2026}"
                        } else {
                            "Remove from network"
                        },
                        DialogButton::Destructive,
                        t,
                        |s: &mut State| {
                            s.rest.confirm_remove_machine();
                        },
                    )),
                t,
            )
        }
        Some(Dialog::AddMachine) => {
            // v1 join: code + address, both required; the
            // dialog stays open busy/error until the join
            // settles (apply_machines closes it on success).
            let field = |key: &'static str,
                         label_text: &'static str,
                         placeholder: &'static str,
                         edit: &TextEdit,
                         on_edit: fn(&mut State) -> &mut TextEdit| {
                col()
                    .gap(6.0)
                    .child(label(label_text, 12.0, 500.0, t.dim(0.62)))
                    .child(
                        row()
                            .h(38.0)
                            .items_center()
                            .px(12.0)
                            .radius(9.0)
                            .fill(t.popover_field)
                            .border(1.0, t.wash(0.08))
                            .child(
                                text_input(edit, font(15.0, 500.0).mono())
                                    .single_line()
                                    .key(key)
                                    .label(label_text)
                                    .color(t.text)
                                    .placeholder(placeholder, t.dim(0.4))
                                    .on_edit(on_edit)
                                    .grow(1.0)
                                    .shrink(),
                            ),
                    )
            };
            let mut body = col()
                .px(16.0)
                .pb(4.0)
                .gap(12.0)
                .child(field(
                    "add-machine-code",
                    "Code",
                    "KOKO-0000",
                    &s.rest.dialog_input,
                    |s: &mut State| &mut s.rest.dialog_input,
                ))
                .child(field(
                    "add-machine-address",
                    "Address",
                    "100.64.0.2:4173",
                    &s.rest.dialog_address,
                    |s: &mut State| &mut s.rest.dialog_address,
                ));
            if let Some(error) = &s.rest.dialog_error {
                body = body.child(
                    label(error, 13.0, 400.0, t.red)
                        .key("add-machine-error")
                        .wrap(),
                );
            }
            dialog_shell_nav(
                "Add a machine",
                "On the other machine, choose Show a code for this machine (or run koko machines code), then enter the code and its address here.",
                body,
                row()
                    .gap(8.0)
                    .child(dialog_button(
                        "dialog-cancel",
                        "Cancel",
                        DialogButton::Secondary,
                        t,
                        |s: &mut State| {
                            close_dialog(s);
                        },
                    ))
                    .child(dialog_button(
                        "dialog-confirm",
                        if s.rest.join_busy { "Adding…" } else { "Add" },
                        DialogButton::Primary,
                        t,
                        |s: &mut State| {
                            let code = s.rest.dialog_input.text.trim().to_owned();
                            let address = s.rest.dialog_address.text.trim().to_owned();
                            if code.is_empty() || address.is_empty() {
                                s.rest.dialog_error =
                                    Some("Enter the code and its address.".to_owned());
                                return;
                            }
                            s.rest.dialog_error = None;
                            s.rest.queue_machine(MachineAction::Join { code, address });
                        },
                    )),
                t,
            )
        }
        Some(Dialog::AddSshMachine { advanced }) => {
            // v1 SshForm: Name + Machine (user@host) +
            // hint + Advanced data directory; host
            // suggestions from ~/.ssh/config under the
            // machine field; connect step paints busy /
            // done, refusal inside the dialog.
            let advanced = *advanced;
            let field = |key: &'static str,
                         label_text: &'static str,
                         placeholder: &'static str,
                         edit: &TextEdit,
                         on_edit: fn(&mut State) -> &mut TextEdit| {
                col()
                    .gap(6.0)
                    .child(label(label_text, 12.0, 500.0, t.dim(0.62)))
                    .child(
                        row()
                            .h(38.0)
                            .items_center()
                            .px(12.0)
                            .radius(9.0)
                            .fill(t.popover_field)
                            .border(1.0, t.wash(0.08))
                            .child(
                                text_input(edit, font(15.0, 500.0))
                                    .single_line()
                                    .key(key)
                                    .label(label_text)
                                    .color(t.text)
                                    .placeholder(placeholder, t.dim(0.4))
                                    .on_edit(on_edit)
                                    .grow(1.0)
                                    .shrink(),
                            ),
                    )
            };
            let typed = s.rest.dialog_address.text.trim().to_owned();
            let suggestions: Vec<String> = if typed.is_empty() {
                Vec::new()
            } else {
                s.rest
                    .ssh_hosts
                    .iter()
                    .filter(|host| host.starts_with(&typed) && *host != &typed)
                    .take(4)
                    .cloned()
                    .collect()
            };
            let mut body = col()
                .px(16.0)
                .pb(4.0)
                .gap(12.0)
                .child(field(
                    "environment-name",
                    "Name",
                    "Dev server",
                    &s.rest.dialog_input,
                    |s: &mut State| &mut s.rest.dialog_input,
                ))
                .child(field(
                    "environment-machine",
                    "Machine",
                    "user@host",
                    &s.rest.dialog_address,
                    |s: &mut State| &mut s.rest.dialog_address,
                ));
            if !suggestions.is_empty() {
                let mut chips = row().gap(4.0);
                for host in suggestions {
                    let pick = host.clone();
                    chips = chips.child(button(
                        &format!("ssh-host-{host}"),
                        &host,
                        t,
                        move |s: &mut State| {
                            s.rest.dialog_address = TextEdit::new(&pick);
                        },
                    ));
                }
                body = body.child(chips);
            }
            body = body
                .child(
                    label(
                        "Koko signs in with your SSH keys, never a password, installs and starts the daemon there, and pairs this device through a tunnel it keeps open. Aliases from ~/.ssh/config and host:port work too.",
                        13.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .wrap(),
                )
                .child(
                    label("Advanced", 13.0, 500.0, t.text)
                        .key("environment-advanced")
                        .role("button")
                        .label("Advanced".to_owned())
                        .a11y_selected(advanced)
                        .on_press(move |s: &mut State| {
                            if let Some(Dialog::AddSshMachine { advanced }) =
                                &mut s.rest.dialog
                            {
                                *advanced = !*advanced;
                            }
                        }),
                );
            if advanced {
                body = body.child(field(
                    "environment-data-dir",
                    "Data directory on that machine (optional)",
                    "~/.koko",
                    &s.rest.dialog_data_dir,
                    |s: &mut State| &mut s.rest.dialog_data_dir,
                ));
            }
            if s.rest.ssh_busy || s.rest.ssh_connected {
                body = body.child(
                    label(
                        if s.rest.ssh_busy {
                            "Connect over SSH\u{2026}"
                        } else {
                            "Connect over SSH \u{2713}"
                        },
                        13.0,
                        500.0,
                        t.text,
                    )
                    .key("environment-setup-progress"),
                );
            }
            if let Some(error) = &s.rest.dialog_error {
                body = body.child(
                    label(error, 13.0, 400.0, t.red)
                        .key("environment-error")
                        .wrap(),
                );
            }
            dialog_shell_nav(
                "Add a machine",
                "It joins your list of machines. Each keeps its own projects and threads, and you see them all together.",
                body,
                row()
                    .gap(8.0)
                    .child(dialog_button(
                        "dialog-cancel",
                        "Cancel",
                        DialogButton::Secondary,
                        t,
                        |s: &mut State| {
                            close_dialog(s);
                        },
                    ))
                    .child(dialog_button(
                        "environment-save",
                        if s.rest.ssh_busy {
                            "Setting up"
                        } else {
                            "Set up and connect"
                        },
                        DialogButton::Primary,
                        t,
                        |s: &mut State| submit_add_ssh(s),
                    )),
                t,
            )
        }
        Some(Dialog::Snooze { .. }) => {
            // v1 SnoozeDialog on the target row: preset
            // rows, a custom field, Wake now while
            // snoozed; title/desc flip to Change snooze.
            let target = snooze_dialog_idx(s).and_then(|idx| s.thread_at(idx));
            let snoozed = target.is_some_and(|th| th.snoozed);
            let now = crate::daemon::now_unix();
            let desc = if snoozed {
                format!(
                    "Snoozed {}. Pick a new time, or wake it now.",
                    target.map_or_else(String::new, |th| { wake_label(WakeUntil::of(th), now) })
                )
            } else {
                "It leaves the active list and wakes then, or sooner if it needs approval, asks a question, fails, or gets a message."
                    .to_owned()
            };
            let mut options = col().px(8.0).pb(4.0);
            for i in 0..SNOOZE_PRESETS.len() {
                let name = snooze_preset_label(i, now);
                options = options.child(
                    row()
                        .key(format!("snooze-{i}"))
                        .role("button")
                        .label(name.clone())
                        .h(36.0)
                        .items_center()
                        .gap(10.0)
                        .px(10.0)
                        .radius(9.0)
                        .hover(t.wash(0.05))
                        .on_press(move |s: &mut State| {
                            if let Some(idx) = snooze_dialog_idx(s) {
                                snooze_preset_at(s, idx, i);
                            }
                            s.rest.dialog = None;
                        })
                        .child(icon(&MOON, 15.0).color(t.pack(0x0070_B8F3)))
                        .child(label(&name, 14.0, 400.0, t.text)),
                );
            }
            options = options.child(
                row()
                    .key("snooze-custom-row")
                    .items_center()
                    .gap(8.0)
                    .px(10.0)
                    .pt(8.0)
                    .child(
                        row()
                            .h(36.0)
                            .items_center()
                            .px(12.0)
                            .radius(9.0)
                            .fill(t.popover_field)
                            .border(1.0, t.wash(0.08))
                            .grow(1.0)
                            .shrink()
                            .child(
                                text_input(&s.rest.dialog_input, font(14.0, 400.0))
                                    .single_line()
                                    .key("snooze-custom-input")
                                    .label("Custom snooze time")
                                    .color(t.text)
                                    .placeholder("Custom: 45m, 2 hours, tomorrow 9am…", t.dim(0.4))
                                    .on_edit(|s: &mut State| &mut s.rest.dialog_input)
                                    .on_submit(|s: &mut State, _| commit_custom_snooze(s))
                                    .grow(1.0)
                                    .shrink(),
                            ),
                    )
                    .child(dialog_button(
                        "snooze-custom-apply",
                        "Snooze",
                        DialogButton::Primary,
                        t,
                        |s: &mut State| commit_custom_snooze(s),
                    )),
            );
            if let Some(error) = &s.rest.dialog_error {
                options = options.child(
                    label(error, 13.0, 400.0, t.red)
                        .key("snooze-custom-error")
                        .px(10.0)
                        .pt(6.0)
                        .wrap(),
                );
            }
            let mut footer = row().gap(8.0);
            if snoozed {
                footer = footer.child(dialog_button(
                    "snooze-wake-now",
                    "Wake now",
                    DialogButton::Secondary,
                    t,
                    |s: &mut State| {
                        if let Some(idx) = snooze_dialog_idx(s) {
                            wake_at(s, idx);
                        }
                        s.rest.dialog = None;
                    },
                ));
            }
            footer = footer.child(dialog_button(
                "dialog-cancel",
                "Cancel",
                DialogButton::Secondary,
                t,
                |s: &mut State| {
                    close_dialog(s);
                },
            ));
            dialog_shell_nav(
                if snoozed {
                    "Change snooze"
                } else {
                    "Snooze thread"
                },
                &desc,
                options,
                footer,
                t,
            )
        }
        Some(Dialog::NewSpace) => {
            // v1 name entry: one field, Create commits
            // (`spaces.create` live, local seeded); busy
            // until the daemon settles, error stays inline.
            let mut body = col().px(16.0).pb(4.0).gap(12.0).child(
                col()
                    .gap(6.0)
                    .child(label("Space name", 12.0, 500.0, t.dim(0.62)))
                    .child(
                        row()
                            .h(38.0)
                            .items_center()
                            .px(12.0)
                            .radius(9.0)
                            .fill(t.popover_field)
                            .border(1.0, t.wash(0.08))
                            .child(
                                text_input(&s.rest.dialog_input, font(15.0, 400.0))
                                    .single_line()
                                    .key("new-space-name")
                                    .label("Space name")
                                    .color(t.text)
                                    .placeholder("e.g. Work", t.dim(0.4))
                                    .on_edit(|s: &mut State| &mut s.rest.dialog_input)
                                    .on_submit(|s: &mut State, _| commit_new_space(s))
                                    .grow(1.0)
                                    .shrink(),
                            ),
                    ),
            );
            if let Some(error) = &s.rest.dialog_error {
                body = body.child(
                    label(error, 13.0, 400.0, t.red)
                        .key("new-space-error")
                        .wrap(),
                );
            }
            dialog_shell(
                "New space",
                "Spaces group projects in the rail. Name this one.",
                body,
                row()
                    .gap(8.0)
                    .child(dialog_button(
                        "dialog-cancel",
                        "Cancel",
                        DialogButton::Secondary,
                        t,
                        |s: &mut State| {
                            close_dialog(s);
                        },
                    ))
                    .child(dialog_button(
                        "dialog-confirm",
                        if s.rest.space_busy {
                            "Creating…"
                        } else {
                            "Create space"
                        },
                        DialogButton::Primary,
                        t,
                        commit_new_space,
                    )),
                t,
            )
        }
        Some(Dialog::EditSpace { space_id, color }) => {
            // v1 SpaceEditor subset: name field + the eight
            // swatches; logo/icon grid owed. Save sends
            // `spaces.update`; Delete (non-default only)
            // opens the confirm.
            let space = s.rest.spaces.iter().find(|sp| &sp.id == space_id);
            let can_delete = space.is_some_and(|sp| !sp.is_default);
            let mut swatches = row().gap(8.0);
            for slug in SPACE_COLORS {
                let (fill, _) = space_swatch(slug);
                let picked = color == slug;
                swatches = swatches.child(
                    el().key(format!("space-swatch-{slug}"))
                        .role("button")
                        .label(format!("{slug} space colour"))
                        .a11y_selected(picked)
                        .size(28.0, 28.0)
                        .radius(14.0)
                        .fill(crate::hue(fill))
                        .border(
                            if picked { 2.0 } else { 1.0 },
                            if picked { t.text } else { t.wash(0.12) },
                        )
                        .hover(t.wash(0.08))
                        .on_press(move |s: &mut State| {
                            if let Some(Dialog::EditSpace { color, .. }) = &mut s.rest.dialog {
                                *color = slug.to_owned();
                            }
                        }),
                );
            }
            let mut body = col()
                .px(16.0)
                .pb(4.0)
                .gap(12.0)
                .child(
                    col()
                        .gap(6.0)
                        .child(label("Space name", 12.0, 500.0, t.dim(0.62)))
                        .child(
                            row()
                                .h(38.0)
                                .items_center()
                                .px(12.0)
                                .radius(9.0)
                                .fill(t.popover_field)
                                .border(1.0, t.wash(0.08))
                                .child(
                                    text_input(&s.rest.dialog_input, font(15.0, 400.0))
                                        .single_line()
                                        .key("edit-space-name")
                                        .label("Space name")
                                        .color(t.text)
                                        .placeholder("Name", t.dim(0.4))
                                        .on_edit(|s: &mut State| &mut s.rest.dialog_input)
                                        .on_submit(|s: &mut State, _| commit_edit_space(s))
                                        .grow(1.0)
                                        .shrink(),
                                ),
                        ),
                )
                .child(swatches)
                .child({
                    // v1 tile-menu Move up/down (disabled at
                    // the ends); the menu seam is owed, so
                    // they ride the editor secondary press
                    // already opens.
                    let index = s.rest.spaces.iter().position(|sp| &sp.id == space_id);
                    let up_id = space_id.clone();
                    let down_id = space_id.clone();
                    row()
                        .gap(8.0)
                        .child(dialog_button(
                            "space-move-up",
                            "Move up",
                            DialogButton::Secondary,
                            t,
                            move |s: &mut State| move_space(s, &up_id, -1),
                        ))
                        .child(dialog_button(
                            "space-move-down",
                            "Move down",
                            DialogButton::Secondary,
                            t,
                            move |s: &mut State| move_space(s, &down_id, 1),
                        ))
                        .child(label(
                            &match index {
                                Some(0) => "First on the rail".to_owned(),
                                Some(i) if i + 1 == s.rest.spaces.len() => {
                                    "Last on the rail".to_owned()
                                }
                                Some(i) => {
                                    format!("{} of {} on the rail", i + 1, s.rest.spaces.len())
                                }
                                None => String::new(),
                            },
                            12.5,
                            400.0,
                            t.dim(0.55),
                        ))
                });
            if let Some(error) = &s.rest.dialog_error {
                body = body.child(
                    label(error, 13.0, 400.0, t.red)
                        .key("edit-space-error")
                        .wrap(),
                );
            }
            let delete_id = space_id.clone();
            let mut footer = row().gap(8.0);
            if can_delete {
                footer = footer.child(dialog_button(
                    "dialog-delete-space",
                    "Delete space…",
                    DialogButton::Destructive,
                    t,
                    move |s: &mut State| {
                        s.rest.dialog_error = None;
                        s.rest.dialog = Some(Dialog::DeleteSpace {
                            space_id: delete_id.clone(),
                        });
                    },
                ));
            }
            footer = footer
                .child(dialog_button(
                    "dialog-cancel",
                    "Cancel",
                    DialogButton::Secondary,
                    t,
                    |s: &mut State| {
                        close_dialog(s);
                    },
                ))
                .child(dialog_button(
                    "dialog-confirm",
                    if s.rest.space_busy {
                        "Saving…"
                    } else {
                        "Save"
                    },
                    DialogButton::Primary,
                    t,
                    commit_edit_space,
                ));
            dialog_shell("Edit space", "Rename it or pick a colour.", body, footer, t)
        }
        Some(Dialog::DeleteSpace { space_id }) => {
            // v1 DeleteSpace copy: where its projects go.
            let space = s.rest.spaces.iter().find(|sp| &sp.id == space_id);
            let (title, desc) = match space {
                Some(space) => {
                    let target = space_delete_target(&s.rest.spaces, space_id)
                        .map_or_else(String::new, |sp| sp.name.clone());
                    let inside: Vec<&str> = s
                        .projects
                        .iter()
                        .filter(|p| p.space_id.as_deref() == Some(space_id.as_str()))
                        .map(|p| p.name.as_str())
                        .collect();
                    let desc = match inside.len() {
                        0 => "This space has no projects.".to_owned(),
                        1 => format!(
                            "{} moves to {target}, with its threads, notes and tasks.",
                            inside[0]
                        ),
                        n => format!(
                            "Its {n} projects move to {target}, with their threads, notes and tasks."
                        ),
                    };
                    (format!("Delete “{}”?", space.name), desc)
                }
                None => ("Delete space?".to_owned(), String::new()),
            };
            let mut body = col().px(16.0).pb(4.0);
            if let Some(error) = &s.rest.dialog_error {
                body = body.child(
                    label(error, 13.0, 400.0, t.red)
                        .key("delete-space-error")
                        .wrap(),
                );
            }
            dialog_shell(
                &title,
                &desc,
                body,
                row()
                    .gap(8.0)
                    .child(dialog_button(
                        "dialog-cancel",
                        "Cancel",
                        DialogButton::Secondary,
                        t,
                        |s: &mut State| {
                            close_dialog(s);
                        },
                    ))
                    .child(dialog_button(
                        "dialog-confirm",
                        if s.rest.space_busy {
                            "Deleting…"
                        } else {
                            "Delete space"
                        },
                        DialogButton::Destructive,
                        t,
                        commit_delete_space,
                    )),
                t,
            )
        }
        Some(Dialog::MoveProject { project_id }) => {
            // v1 MoveToSpace rows: every other space, tile
            // initials on its swatch, then "New space…"
            // (separator when 2+ spaces, v1).
            let project = s.projects.iter().find(|p| &p.id == project_id);
            let mut rows = col().px(8.0).pb(4.0);
            for space in
                s.rest.spaces.iter().filter(|sp| {
                    Some(sp.id.as_str()) != project.and_then(|p| p.space_id.as_deref())
                })
            {
                let (fill, ink) = space_swatch(&space.color);
                let initials = space_initials(&space.name);
                let pid = project_id.clone();
                let sid = space.id.clone();
                rows = rows.child(
                    row()
                        .key(format!("move-to-space-{}", space.id))
                        .role("button")
                        .label(space.name.clone())
                        .h(36.0)
                        .items_center()
                        .gap(10.0)
                        .px(10.0)
                        .radius(9.0)
                        .hover(t.wash(0.05))
                        .on_press(move |s: &mut State| {
                            move_project_to_space(s, &pid, &sid);
                        })
                        .child(
                            el().size(20.0, 20.0)
                                .radius(6.0)
                                .center()
                                .fill(crate::hue(fill))
                                .child(label(
                                    if initials.is_empty() { "?" } else { &initials },
                                    10.0,
                                    600.0,
                                    crate::hue(ink),
                                )),
                        )
                        .child(label(&space.name, 14.0, 400.0, t.text)),
                );
            }
            if s.rest.spaces.len() > 1 {
                rows = rows.child(el().h(1.0).mx(10.0).my(4.0).fill(t.wash(0.08)));
            }
            let pid = project_id.clone();
            rows = rows.child(
                row()
                    .key("move-to-new-space")
                    .role("button")
                    .label("New space…")
                    .h(36.0)
                    .items_center()
                    .gap(10.0)
                    .px(10.0)
                    .radius(9.0)
                    .hover(t.wash(0.05))
                    .on_press(move |s: &mut State| {
                        open_new_space_for_move(s, &pid);
                    })
                    .child(
                        el().size(20.0, 20.0)
                            .center()
                            .child(icon(&PLUS, 14.0).color(t.dim(0.7))),
                    )
                    .child(label("New space…", 14.0, 400.0, t.text)),
            );
            dialog_shell(
                "Move to space",
                &project.map_or_else(String::new, |p| p.name.clone()),
                rows,
                dialog_button(
                    "dialog-cancel",
                    "Cancel",
                    DialogButton::Secondary,
                    t,
                    |s: &mut State| {
                        close_dialog(s);
                    },
                ),
                t,
            )
        }
        Some(Dialog::AddSecret { project_name, .. }) => {
            // v1 `dialogs/AddSecret.tsx` on the overlay
            // Dialog (480, radius 24, scrim 0.6): pad
            // 20/20/20/16, gap 14; kit fields md 28 /
            // value lg 32; kit buttons md 28.
            let form = &s.rest.secret;
            let valid = secret_name_valid(&form.name.text);
            let field_fill = t.wash(if t.dark { 0.06 } else { 0.04 });
            let field_label = |text: &'static str| label(text, 12.0, 400.0, t.dim(0.68));
            let name_invalid = !form.name.text.is_empty() && !valid;
            let mut name_field = row()
                .h(28.0)
                .items_center()
                .gap(6.0)
                .px(10.0)
                .radius(9.0)
                .fill(field_fill)
                .child(label("$", 12.5, 400.0, t.dim(0.45)).font(font(12.5, 400.0).mono()))
                .child(
                    text_input(&form.name, font(13.0, 400.0).mono())
                        .single_line()
                        .key("add-secret-name")
                        .label("Variable name")
                        .color(t.text)
                        .placeholder("STRIPE_SECRET_KEY", t.dim(0.4))
                        .on_edit(|s: &mut State| &mut s.rest.secret.name)
                        .grow(1.0)
                        .shrink(),
                );
            if name_invalid {
                name_field = name_field.border(1.0, t.red);
            }
            let mut name_group = col()
                .gap(6.0)
                .child(field_label("Variable name"))
                .child(name_field);
            if name_invalid {
                name_group = name_group.child(
                    label(
                        "Use capital letters, digits and underscores, and do not start with a digit.",
                        12.0,
                        400.0,
                        t.red,
                    )
                    .key("add-secret-name-error")
                    .wrap(),
                );
            }
            let mut value_input = text_input(&form.value, font(14.0, 400.0))
                .single_line()
                .key("add-secret-value")
                .label("Secret value")
                .color(t.text)
                .on_edit(|s: &mut State| &mut s.rest.secret.value)
                .on_submit(|s: &mut State, _| commit_add_secret(s))
                .grow(1.0)
                .shrink();
            if !form.revealed {
                value_input = value_input.secure();
            }
            let subtitle = if project_name.is_empty() {
                "Koko writes it to the file. The agent never sees it.".to_owned()
            } else {
                format!("For {project_name}. Koko writes it to the file. The agent never sees it.")
            };
            let mut body = col()
                .gap(14.0)
                .px(20.0)
                .pt(20.0)
                .pb(16.0)
                .child(
                    col()
                        .gap(4.0)
                        .child(label("Add a secret", 17.0, 600.0, t.text))
                        .child(
                            label(&subtitle, 12.5, 400.0, t.dim(0.68))
                                .key("add-secret-subtitle")
                                .wrap(),
                        ),
                )
                .child(name_group)
                .child(
                    col().gap(6.0).child(field_label("Env file")).child(
                        row()
                            .h(28.0)
                            .items_center()
                            .px(10.0)
                            .radius(9.0)
                            .fill(field_fill)
                            .child(
                                text_input(&form.file, font(13.0, 400.0).mono())
                                    .single_line()
                                    .key("add-secret-file")
                                    .label("Env file")
                                    .color(t.text)
                                    .placeholder(".env", t.dim(0.4))
                                    .on_edit(|s: &mut State| &mut s.rest.secret.file)
                                    .grow(1.0)
                                    .shrink(),
                            ),
                    ),
                )
                .child(
                    col().gap(6.0).child(field_label("Value")).child(
                        row()
                            .h(32.0)
                            .items_center()
                            .gap(6.0)
                            .pl(12.0)
                            .pr(4.0)
                            .radius(9.0)
                            .fill(field_fill)
                            .child(value_input)
                            .child(
                                row()
                                    .key("add-secret-reveal")
                                    .role("button")
                                    .label(if form.revealed {
                                        "Hide value"
                                    } else {
                                        "Show value"
                                    })
                                    .h(24.0)
                                    .items_center()
                                    .px(8.0)
                                    .radius(8.0)
                                    .hover(t.wash(0.06))
                                    .press_fill(t.wash(0.09))
                                    .on_press(|s: &mut State| {
                                        s.rest.secret.revealed = !s.rest.secret.revealed;
                                    })
                                    .child(label(
                                        if form.revealed { "Hide" } else { "Show" },
                                        12.0,
                                        400.0,
                                        t.dim(0.68),
                                    )),
                            ),
                    ),
                );
            if let Some((message, failing)) = form.message() {
                body = body.child(
                    label(
                        &message,
                        12.0,
                        400.0,
                        if failing { t.red } else { t.dim(0.45) },
                    )
                    .key("add-secret-message")
                    .wrap(),
                );
            }
            if let Some(error) = &s.rest.dialog_error {
                body = body.child(
                    label(error, 12.0, 400.0, t.red)
                        .key("add-secret-error")
                        .wrap(),
                );
            }
            let can_save = form.can_save();
            let save_label = form.save_label();
            let button = |key: &'static str,
                          text: &'static str,
                          fill: Color,
                          ink: Color,
                          weight: f32,
                          on_press: fn(&mut State)| {
                row()
                    .key(key)
                    .role("button")
                    .label(text)
                    .h(28.0)
                    .items_center()
                    .px(12.0)
                    .radius(9.0)
                    .fill(fill)
                    .hover(t.wash(0.08))
                    .press_fill(t.wash(0.10))
                    .on_press(on_press)
                    .child(label(text, 13.0, weight, ink))
            };
            let footer = row()
                .justify_end()
                .items_center()
                .gap(8.0)
                .child(button(
                    "add-secret-cancel",
                    "Cancel",
                    t.wash(if t.dark { 0.075 } else { 0.05 }),
                    if form.busy { t.dim(0.45) } else { t.text },
                    400.0,
                    close_add_secret,
                ))
                .child(button(
                    "add-secret-save",
                    save_label,
                    if can_save {
                        t.accent().alpha(if t.dark { 0.16 } else { 0.11 })
                    } else {
                        t.wash(0.035)
                    },
                    if can_save { t.accent_fg() } else { t.dim(0.45) },
                    600.0,
                    commit_add_secret,
                ));
            let panel = col()
                .key("add-secret")
                .w(480.0)
                .radius(24.0)
                .fill(t.popover)
                .border(1.0, t.border_light())
                .shadow(
                    16.0,
                    50.0,
                    Color::BLACK.alpha(if t.dark { 0.7 } else { 0.34 }),
                )
                .clip_rounded(24.0)
                .child(body.child(footer));
            // Nav Dialog: a press outside the card closes
            // (busy save declines, value clears with the
            // form); the card swallows its own presses.
            col()
                .key("dialog-scrim")
                .w_full()
                .h_full()
                .center()
                .fill(Color::BLACK.alpha(0.6))
                .on_background_press(|s: &mut State| {
                    close_dialog(s);
                })
                .child(panel.on_background_press(|_: &mut State| {}))
                .absolute(0.0, 0.0)
        }
        None => el().size(0.0, 0.0),
    }
}

/// Agent CLIs the new-terminal menu offers (v1
/// `selectableProviders(providers).filter(available
/// && binary_path)`): Cursor's entry only where it
/// is still needed beside Grok Build.
fn agent_clis(catalog: &[crate::daemon::ProviderRow]) -> Vec<&crate::daemon::ProviderRow> {
    let grok = catalog.iter().find(|p| p.kind == "grok-build");
    catalog
        .iter()
        .filter(|p| {
            p.available
                && p.binary_path.as_deref().is_some_and(|b| !b.is_empty())
                && match grok {
                    None => true,
                    Some(grok) => p.kind != "cursor" || (p.available && !grok.available),
                }
        })
        .collect()
}

/// One keyboard step in a menu (v1 overlay `move`):
/// enabled rows only, wrapping; from no highlight
/// down lands first, up lands last.
fn menu_move(active: Option<usize>, enabled: &[bool], step: i32) -> Option<usize> {
    let rows: Vec<usize> = enabled
        .iter()
        .enumerate()
        .filter_map(|(i, on)| on.then_some(i))
        .collect();
    if rows.is_empty() {
        return None;
    }
    let at = active.and_then(|a| rows.iter().position(|r| *r == a));
    let next = match at {
        None if step > 0 => 0,
        None => rows.len() - 1,
        Some(at) if step > 0 => (at + 1) % rows.len(),
        Some(0) => rows.len() - 1,
        Some(at) => at - 1,
    };
    Some(rows[next])
}

/// Machines terminal Paste from… can read (v1
/// `clipboardSources(useMachines())`): online other
/// machines, live list only — seeded scenes paint
/// no row, like the composer + menu.
fn term_clipboard_sources(s: &State) -> Vec<crate::machines_rpc::ClipboardTarget> {
    if !s.rest.machines_live {
        return Vec::new();
    }
    let targets = crate::machines_rpc::clipboard_targets(s.rest.machines.iter().map(|m| {
        (
            m.id.as_str(),
            m.name.as_str(),
            m.online,
            m.local,
            m.paused,
            m.status.as_str(),
        )
    }));
    crate::machines_rpc::clipboard_sources(&targets)
}

/// Context-menu row enablement in paint order (v1
/// Terminal.tsx `ContextMenu`): Find, Command
/// history, Copy, Explain this, Fix this command,
/// Paste, Paste from… (only with clipboard
/// sources), Scroll to latest.
fn term_menu_enabled(s: &State) -> Vec<bool> {
    let explain =
        s.rest.term.scope_thread().is_some() && !s.rest.term.selected_text().trim().is_empty();
    let exited = s
        .rest
        .term
        .active_session()
        .is_some_and(|session| !session.info.alive);
    let mut enabled = vec![true, true, true, explain, explain, !exited];
    if !term_clipboard_sources(s).is_empty() {
        enabled.push(!exited);
    }
    enabled.push(true);
    enabled
}

/// Row index of Paste from… when it paints.
const TERM_PASTE_FROM_ROW: usize = 6;

/// Pick a context-menu row by index (pointer and
/// keyboard share it; v1 overlay `pick` closes
/// first, then runs the row). Paste from… opens
/// its submenu instead of closing (v1 `MenuSub`).
fn pick_term_menu(s: &mut State, tx: &mut rune::Tx, at: usize) {
    if !term_menu_enabled(s).get(at).copied().unwrap_or(false) {
        return;
    }
    if at == TERM_PASTE_FROM_ROW && !term_clipboard_sources(s).is_empty() {
        s.rest.term_paste_from_open = true;
        s.rest.term_paste_active = None;
        s.rest.term_menu_active = Some(at);
        return;
    }
    s.rest.term_menu = None;
    s.rest.term_menu_active = None;
    s.rest.term_paste_from_open = false;
    s.rest.term_paste_active = None;
    match at {
        0 => open_term_find(s, tx),
        1 => open_term_history(s, tx),
        2 => copy_term_selection(s, tx),
        3 => ask_term(s, crate::quote::Intent::Explain),
        4 => ask_term(s, crate::quote::Intent::Fix),
        5 => paste_term(s, tx),
        _ => term_latest(s, tx),
    }
}

/// Pick a Paste from… source (v1 `pasteFrom`):
/// menu closes, `clipboard.get` queues through the
/// machines leg, the settle pastes into the
/// session this menu opened on.
fn pick_term_paste_from(s: &mut State, tx: &mut rune::Tx, at: usize) {
    let Some(source) = term_clipboard_sources(s).into_iter().nth(at) else {
        return;
    };
    // Always the terminal leg, even with no session
    // (empty id pastes nowhere at settle, never the
    // composer draft).
    let terminal_id = Some(
        s.rest
            .term
            .active_session()
            .map(|session| session.info.id.clone())
            .unwrap_or_default(),
    );
    s.rest.term_menu = None;
    s.rest.term_menu_active = None;
    s.rest.term_paste_from_open = false;
    s.rest.term_paste_active = None;
    if !s.rest.queue_machine(MachineAction::ClipboardPaste {
        machine_id: source.id,
        name: source.name,
        terminal_id,
    }) {
        s.rest.notice = Some("Another machine change is in flight — try again in a moment.".into());
    }
    tx.focus("terminal-screen", false);
}

/// Pick a new-terminal row by index: 0 is the
/// shell, the rest are `agent_clis` in paint order.
fn pick_term_cli(s: &mut State, tx: &mut rune::Tx, at: usize) {
    let picked = if at == 0 {
        None
    } else {
        agent_clis(&s.catalog).get(at - 1).map(|p| {
            (
                p.kind.clone(),
                p.display_name.clone(),
                p.binary_path.clone().unwrap_or_default(),
            )
        })
    };
    if at > 0 && picked.is_none() {
        return;
    }
    s.rest.term_cli_menu = false;
    s.rest.term_cli_active = None;
    match picked {
        None => s.rest.term.create(),
        Some((kind, name, binary)) => s.rest.term.create_cli(&kind, &name, &binary),
    }
    tx.focus("terminal-screen", false);
}

/// Terminal menu keys (v1 overlay `onKeyDown`):
/// up/down move the highlight (macOS Ctrl+P/N too,
/// `isEmacsCtrl`), Enter/Space pick it, nothing
/// highlighted until a key or the pointer moves.
/// The open menu owns these keys; they never reach
/// the shell. Escape closes in `key` above.
fn term_menu_key(s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx) -> bool {
    if !s.rest.term_cli_menu && s.rest.term_menu.is_none() {
        return false;
    }
    let bare = !ev.mods.cmd && !ev.mods.ctrl && !ev.mods.alt && !ev.mods.shift;
    let emacs = cfg!(target_os = "macos") && ev.mods.ctrl && !ev.mods.alt && !ev.mods.shift;
    let step = match &ev.key {
        Key::Down if bare => Some(1),
        Key::Up if bare => Some(-1),
        Key::Text(text) if emacs && text == "n" => Some(1),
        Key::Text(text) if emacs && text == "p" => Some(-1),
        _ => None,
    };
    if let Some(step) = step {
        if s.rest.term_cli_menu {
            let enabled = vec![true; 1 + agent_clis(&s.catalog).len()];
            s.rest.term_cli_active = menu_move(s.rest.term_cli_active, &enabled, step);
        } else if s.rest.term_paste_from_open {
            let enabled = vec![true; term_clipboard_sources(s).len()];
            s.rest.term_paste_active = menu_move(s.rest.term_paste_active, &enabled, step);
        } else {
            s.rest.term_menu_active =
                menu_move(s.rest.term_menu_active, &term_menu_enabled(s), step);
        }
        return true;
    }
    // Submenu arrows (v1 overlay): Right on Paste
    // from… opens it, Left inside closes it and
    // hands the keys back to the root row.
    if bare && ev.key == Key::Right && s.rest.term_menu_active == Some(TERM_PASTE_FROM_ROW) {
        pick_term_menu(s, tx, TERM_PASTE_FROM_ROW);
        return true;
    }
    if bare && ev.key == Key::Left && s.rest.term_paste_from_open {
        s.rest.term_paste_from_open = false;
        s.rest.term_paste_active = None;
        return true;
    }
    let pick = bare && (ev.key == Key::Enter || matches!(&ev.key, Key::Text(text) if text == " "));
    if pick {
        if s.rest.term_cli_menu {
            if let Some(at) = s.rest.term_cli_active {
                pick_term_cli(s, tx, at);
            }
        } else if s.rest.term_paste_from_open {
            if let Some(at) = s.rest.term_paste_active {
                pick_term_paste_from(s, tx, at);
            }
        } else if let Some(at) = s.rest.term_menu_active {
            pick_term_menu(s, tx, at);
        }
        return true;
    }
    false
}

/// New-terminal menu (v1 tabs-add `AddMenu`, 216
/// wide): New terminal, then Agent CLIs when any
/// provider binary is available. Anchored under
/// the pane header's + (seeded window geometry,
/// like the context menu clamp).
fn term_cli_menu(s: &State, t: Tokens) -> Option<El> {
    if !s.rest.term_cli_menu {
        return None;
    }
    fn item(
        key: String,
        name: &str,
        leading: El,
        t: Tokens,
        at: usize,
        active: Option<usize>,
    ) -> El {
        let mut row_ = row()
            .key(key)
            .role("menuitem")
            .label(name.to_owned())
            .min_h(26.0)
            .items_center()
            .gap(8.0)
            .px(8.0)
            .py(1.0)
            .radius(8.0)
            .hover(t.wash(0.05))
            .on_hover_change(move |s: &mut State, hovered: bool, _tx: &mut rune::Tx| {
                if hovered {
                    s.rest.term_cli_active = Some(at);
                } else if s.rest.term_cli_active == Some(at) {
                    s.rest.term_cli_active = None;
                }
            })
            .on_press(move |s: &mut State, tx: &mut rune::Tx| pick_term_cli(s, tx, at))
            .child(leading)
            .child(
                label(name, 13.5, 400.0, t.text)
                    .grow(1.0)
                    .shrink()
                    .truncate(),
            );
        if active == Some(at) {
            row_ = row_.fill(t.wash(0.05));
        }
        row_
    }
    let active = s.rest.term_cli_active;
    let mut panel = col()
        .key("terminal-cli")
        .w(216.0)
        .padding(4.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
        .child(item(
            "terminal-cli-shell".to_owned(),
            "New terminal",
            icon(&TERM, 14.0).color(t.dim(0.65)),
            t,
            0,
            active,
        ));
    let clis = agent_clis(&s.catalog);
    if !clis.is_empty() {
        panel = panel
            .child(el().h(1.0).mx(8.0).my(4.0).fill(t.wash(0.08)))
            .child(
                label("Agent CLIs", 11.0, 500.0, t.dim(0.55))
                    .px(8.0)
                    .py(2.0),
            );
        for (i, provider) in clis.iter().enumerate() {
            panel = panel.child(item(
                format!("terminal-cli-{}", provider.kind),
                &provider.display_name,
                crate::settings::provider_mark(&provider.kind, 14.0, t),
                t,
                i + 1,
                active,
            ));
        }
    }
    Some(
        el().key("terminal-cli-scrim")
            .w_full()
            .h_full()
            .on_press(|s: &mut State| {
                s.rest.term_cli_menu = false;
                s.rest.term_cli_active = None;
            })
            .child(panel.absolute(1280.0 - 216.0 - 16.0, 92.0))
            .absolute(0.0, 0.0),
    )
}

/// Right-click context menu (v1 ContextMenu +
/// MenuItem at the pointer, 192 wide): Find,
/// Command history, Copy, Explain this, Fix this
/// command, Paste, Paste from… (216 submenu, only
/// with online clipboard sources), Scroll to
/// latest, with v1 shortcut labels and enablement.
fn term_menu(s: &State, t: Tokens) -> Option<El> {
    let (x, y) = s.rest.term_menu?;
    let mac = cfg!(target_os = "macos");
    let enabled = term_menu_enabled(s);
    let sources = term_clipboard_sources(s);
    let active = s.rest.term_menu_active;
    fn item(
        key: &str,
        name: &str,
        shortcut: &str,
        enabled: &[bool],
        t: Tokens,
        at: usize,
        active: Option<usize>,
    ) -> El {
        let enabled = enabled[at];
        let mut row_ = row()
            .key(key.to_owned())
            .role("menuitem")
            .label(name.to_owned())
            .min_h(26.0)
            .items_center()
            .gap(8.0)
            .px(8.0)
            .py(1.0)
            .radius(8.0)
            .child(
                label(
                    name,
                    13.5,
                    400.0,
                    if enabled { t.text } else { t.dim(0.45) },
                )
                .grow(1.0)
                .shrink()
                .truncate(),
            )
            .child(label(shortcut, 12.0, 500.0, t.dim(0.55)));
        if enabled {
            row_ = row_
                .hover(t.wash(0.05))
                .on_hover_change(move |s: &mut State, hovered: bool, _tx: &mut rune::Tx| {
                    if hovered {
                        s.rest.term_menu_active = Some(at);
                        // Hover opens Paste from… and
                        // closes it from any other row
                        // (v1 MenuSub hover intent, no
                        // corridor timer here).
                        let open =
                            at == TERM_PASTE_FROM_ROW && !term_clipboard_sources(s).is_empty();
                        if s.rest.term_paste_from_open != open {
                            s.rest.term_paste_from_open = open;
                            s.rest.term_paste_active = None;
                        }
                    } else if s.rest.term_menu_active == Some(at) && !s.rest.term_paste_from_open {
                        s.rest.term_menu_active = None;
                    }
                })
                .on_press(move |s: &mut State, tx: &mut rune::Tx| pick_term_menu(s, tx, at));
            if active == Some(at) {
                row_ = row_.fill(t.wash(0.05));
            }
        }
        row_
    }
    // v1 SHORTCUT spells the explain/fix chords with
    // the command glyph on every platform, though
    // the chord off macOS is Ctrl+Shift (keys.ts).
    let mut rows = vec![
        ("terminal-find", "Find", if mac { "⌘F" } else { "⌃⇧F" }),
        (
            "terminal-history-menu",
            "Command history",
            if mac { "⌘⇧H" } else { "⌃⇧H" },
        ),
        ("terminal-copy", "Copy", if mac { "⌘C" } else { "⌃⇧C" }),
        ("terminal-explain", "Explain this", "⌘⇧I"),
        ("terminal-fix", "Fix this command", "⌘⇧X"),
        ("terminal-paste", "Paste", if mac { "⌘V" } else { "⌃⇧V" }),
    ];
    if !sources.is_empty() {
        rows.push(("terminal-paste-from", "Paste from…", "›"));
    }
    rows.push((
        "terminal-bottom",
        "Scroll to latest",
        if mac { "⌘End" } else { "⌃⇧End" },
    ));
    let mut panel = col()
        .key("terminal-menu")
        .w(192.0)
        .padding(4.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    for (at, (key, name, shortcut)) in rows.iter().enumerate() {
        panel = panel.child(item(key, name, shortcut, &enabled, t, at, active));
    }
    // Opens down-right from the pointer, kept inside
    // the seeded window size like the field menu.
    #[expect(
        clippy::cast_precision_loss,
        reason = "menu row count is a handful of rows; f32 paint precision is enough"
    )]
    let rows_h = rows.len() as f32 * 28.0;
    let x = x.clamp(0.0, 1280.0 - 192.0 - 8.0);
    let y = y.clamp(0.0, 820.0 - rows_h - 20.0);
    let mut scrim = el()
        .key("terminal-menu-scrim")
        .w_full()
        .h_full()
        .on_press(|s: &mut State| {
            s.rest.term_menu = None;
            s.rest.term_menu_active = None;
            s.rest.term_paste_from_open = false;
            s.rest.term_paste_active = None;
        })
        .child(panel.absolute(x, y));
    if s.rest.term_paste_from_open && !sources.is_empty() {
        // Submenu beside its row (v1 MenuSub width
        // 216), flipping left at the window edge.
        let sub_x = if x + 192.0 + 4.0 + 216.0 <= 1280.0 - 8.0 {
            x + 192.0 + 4.0
        } else {
            (x - 216.0 - 4.0).max(8.0)
        };
        #[expect(
            clippy::cast_precision_loss,
            reason = "source count is a handful of machines; f32 paint precision is enough"
        )]
        let sub_h = sources.len() as f32 * 28.0 + 8.0;
        let sub_y = (y + 4.0 + 6.0 * 28.0).clamp(8.0, (820.0 - sub_h - 8.0).max(8.0));
        let mut sub = col()
            .key("terminal-paste-from-menu")
            .w(216.0)
            .padding(4.0)
            .radius(12.0)
            .fill(t.popover)
            .border(1.0, t.wash(0.10))
            .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
        for (at, source) in sources.iter().enumerate() {
            let mut row_ = row()
                .key(format!("terminal-paste-from-{}", source.id))
                .role("menuitem")
                .label(format!("Paste from {}", source.name))
                .min_h(26.0)
                .items_center()
                .gap(8.0)
                .px(8.0)
                .py(1.0)
                .radius(8.0)
                .hover(t.wash(0.05))
                .on_hover_change(move |s: &mut State, hovered: bool, _tx: &mut rune::Tx| {
                    if hovered {
                        s.rest.term_paste_active = Some(at);
                    } else if s.rest.term_paste_active == Some(at) {
                        s.rest.term_paste_active = None;
                    }
                })
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    pick_term_paste_from(s, tx, at);
                })
                .child(icon(&SERVER, 16.0).color(t.dim(0.65)))
                .child(
                    label(&source.name, 13.5, 400.0, t.text)
                        .grow(1.0)
                        .shrink()
                        .truncate(),
                );
            if s.rest.term_paste_active == Some(at) {
                row_ = row_.fill(t.wash(0.05));
            }
            sub = sub.child(row_);
        }
        scrim = scrim.child(sub.absolute(sub_x, sub_y));
    }
    Some(scrim.absolute(0.0, 0.0))
}

/// Quick capture (v1 `QuickNote`, notes/Overlays.tsx):
/// 576 card radius 18 at top 169 over dim 0.6, pad
/// 16/20/14, scope row, 18.3 title, body, Esc/Discard/
/// Save foot. Plain markdown fields (rich editor owed).
fn quick_note_view(s: &State, t: Tokens) -> El {
    let Some(quick) = s.dock.quick_note() else {
        return el().size(0.0, 0.0);
    };
    let Some((scope, busy, error)) = s.dock.quick_scope() else {
        return el().size(0.0, 0.0);
    };
    let mut card = col()
        .key("quick-note")
        .w(576.0)
        .radius(18.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(8.0, 40.0, Color::BLACK.alpha(0.25))
        .clip_rounded(18.0)
        .px(20.0)
        .pt(16.0)
        .pb(14.0)
        .child(
            row()
                .h(19.5)
                .items_center()
                .gap(6.0)
                .mb(10.0)
                .child(label("New note in", 13.0, 400.0, t.dim(0.55)))
                .child(
                    row()
                        .key("quick-note-scope")
                        .role("button")
                        .label(scope.to_owned())
                        .h(24.0)
                        .items_center()
                        .gap(4.0)
                        .px(8.0)
                        .radius(7.0)
                        .hover(t.wash(0.06))
                        .on_press(|s: &mut State| {
                            s.rest.quick_scope_open = !s.rest.quick_scope_open;
                        })
                        .child(label(scope, 13.0, 500.0, t.text))
                        .child(label("\u{2304}", 11.0, 400.0, t.dim(0.55))),
                ),
        );
    if s.rest.quick_scope_open {
        let mut menu = col().key("quick-note-scope-menu").pb(8.0).gap(2.0);
        let current = s.dock.quick_project().map(str::to_owned);
        let mut scopes: Vec<(Option<String>, String)> = vec![(None, "Global".to_owned())];
        for project in &s.projects {
            if !project.id.is_empty()
                && project.id != crate::daemon::FREE_CHAT_PROJECT_ID
                && s.project_in_space(project)
            {
                scopes.push((Some(project.id.clone()), project.name.clone()));
            }
        }
        for (id, name) in scopes {
            let checked = current == id;
            let pick_name = name.clone();
            menu = menu.child(
                row()
                    .key(format!(
                        "quick-note-scope-{}",
                        id.as_deref().unwrap_or("global")
                    ))
                    .role("menuitem")
                    .label(name.clone())
                    .h(28.0)
                    .items_center()
                    .gap(8.0)
                    .px(8.0)
                    .radius(7.0)
                    .hover(t.wash(0.06))
                    .on_press(move |s: &mut State| {
                        s.dock.quick_set_scope(id.clone(), pick_name.clone());
                        s.rest.quick_scope_open = false;
                    })
                    .child(
                        label(if checked { "\u{2713}" } else { "" }, 12.0, 500.0, t.text).w(14.0),
                    )
                    .child(label(&name, 13.0, 400.0, t.text)),
            );
        }
        card = card.child(menu);
    }
    card = card
        .child(
            text_input(&quick.title, font(18.31, 650.0).lh(23.8))
                .single_line()
                .key("quick-note-title")
                .label("Title")
                .color(t.text)
                .placeholder("Untitled", t.dim(0.35))
                .on_edit(|s: &mut State| s.dock.quick_title())
                .h(23.8),
        )
        .child(
            col().mt(6.0).min_h(96.0).child(
                text_input(&quick.body, font(16.15, 400.0).lh(25.85))
                    .key("quick-note-body")
                    .label("Note")
                    .color(t.text)
                    .placeholder("Write something. Type / for formatting", t.dim(0.35))
                    .on_edit(|s: &mut State| s.dock.quick_body())
                    .min_h(96.0),
            ),
        );
    if let Some(error) = error {
        card = card.child(
            label(
                &format!("Couldn\u{2019}t create the note. {error}"),
                12.0,
                400.0,
                t.red,
            )
            .key("quick-note-error")
            .pt(8.0)
            .wrap(),
        );
    }
    card = card.child(
        row()
            .h(28.0)
            .items_center()
            .gap(8.0)
            .mt(12.0)
            .child(
                row()
                    .items_center()
                    .gap(4.0)
                    .grow(1.0)
                    .child(label("Esc", 13.0, 500.0, t.dim(0.68)))
                    .child(label("saves and closes", 13.0, 400.0, t.dim(0.55))),
            )
            .child(dialog_button(
                "quick-note-discard",
                "Discard",
                DialogButton::Secondary,
                t,
                |s: &mut State| {
                    s.rest.quick_scope_open = false;
                    s.dock.quick_discard();
                },
            ))
            .child(dialog_button(
                "quick-note-save",
                if busy { "Saving\u{2026}" } else { "Save note" },
                DialogButton::Primary,
                t,
                |s: &mut State| s.dock.quick_save(),
            )),
    );
    col()
        .key("quick-note-scrim")
        .w_full()
        .h_full()
        .items_center()
        .fill(Color::BLACK.alpha(0.6))
        .child(card.mt(169.0))
        .absolute(0.0, 0.0)
}

/// Root overlay: onboarding > dialog > palette > find >
/// machine menu. Pages (tasks/machines/terminal) are laid out
/// by `view` in main.rs, not here.
pub fn overlay(s: &State, t: Tokens) -> Option<El> {
    if s.rest.onboard.is_some() {
        let layer = crate::onboarding::view(s, t);
        // Dialogs mount over the welcome in v1.
        if s.rest.dialog.is_some() {
            return Some(
                col()
                    .w_full()
                    .h_full()
                    .child(layer)
                    .child(dialog_view(s, t))
                    .absolute(0.0, 0.0),
            );
        }
        return Some(layer);
    }
    if s.rest.dialog.is_some() {
        return Some(dialog_view(s, t));
    }
    if s.dock.quick_note().is_some() {
        return Some(quick_note_view(s, t));
    }
    if s.sessions.open {
        return Some(crate::sessions::view(s, t));
    }
    if s.rest.palette_open {
        return Some(palette(s, t));
    }
    if s.rest.find_open {
        return Some(find_bar(s, t));
    }
    if let Some(menu) = sidebar_menu_view(s, t) {
        return Some(menu);
    }
    if let Some(menu) = term_cli_menu(s, t) {
        return Some(menu);
    }
    if let Some(menu) = term_menu(s, t) {
        return Some(menu);
    }
    if let Some(menu) = task_menu_view(s, t) {
        return Some(menu);
    }
    if let Some(menu) = task_quick_scope_view(s, t) {
        return Some(menu);
    }
    if s.rest.machine_menu_open {
        return Some(machine_menu(s, t));
    }
    None
}

/// Archive confirm: live queues `threads.archive` (the row
/// drops on its settle in main's Palette fold; a refusal
/// keeps it and names itself), seeded rows drop locally, as
/// seeded tasks do. A no-id row in a live session is not
/// the daemon's to archive: refuse by name instead of
/// dropping it locally and claiming success. A second
/// confirm while one is queued queues nothing twice.
pub(crate) fn confirm_archive(s: &mut State, idx: usize, thread_id: &str) {
    if s.client.is_some() {
        if thread_id.is_empty() {
            s.rest.notice =
                Some("Archive failed: this thread is not on the daemon.".to_owned());
        } else if !s.rest.palette_outbox.iter().any(|call| {
            matches!(call, PaletteCall::Archive { thread_id: queued } if queued == thread_id)
        }) {
            s.rest.palette_outbox.push(PaletteCall::Archive {
                thread_id: thread_id.to_owned(),
            });
        }
    } else if remove_thread_row(s, idx, thread_id) {
        s.rest.notice = Some("Thread archived.".to_owned());
    }
}

/// Drop the sidebar row at flat `idx` (projects then
/// recents), when it still names `thread_id` (an empty id
/// is a seeded row: the index is the identity). Selection
/// clamps onto the next row; the open thread stays on
/// screen, as v1 leaves an archived open thread showing.
/// Returns whether a row dropped.
pub(crate) fn remove_thread_row(s: &mut State, idx: usize, thread_id: &str) -> bool {
    if !thread_id.is_empty() && s.thread_at(idx).is_none_or(|th| th.id != thread_id) {
        // The lists moved under the dialog; drop by id.
        return match flat_thread_index(s, thread_id) {
            Some(at) => remove_thread_row(s, at, thread_id),
            None => false,
        };
    }
    let mut at = 0;
    let mut dropped = false;
    for p in &mut s.projects {
        if idx < at + p.threads.len() {
            p.threads.remove(idx - at);
            dropped = true;
            break;
        }
        at += p.threads.len();
    }
    if !dropped && idx - at < s.recents.len() {
        s.recents.remove(idx - at);
        dropped = true;
    }
    if dropped {
        if s.selected > idx {
            s.selected -= 1;
        }
        s.selected = s.selected.min(s.thread_count().saturating_sub(1));
    }
    dropped
}

/// Flat sidebar index of a daemon thread id, if listed.
pub(crate) fn flat_thread_index(s: &State, thread_id: &str) -> Option<usize> {
    s.projects
        .iter()
        .flat_map(|p| p.threads.iter())
        .chain(s.recents.iter())
        .position(|th| th.id == thread_id)
}

/// Which sidebar row a context menu was raised on
/// (v1 `ThreadRowContextMenu` / project `ContextMenu`).
/// The daemon id rides along so a list refresh under
/// the open menu cannot retarget the pick; empty id =
/// seeded row, the index is the identity.
#[derive(Debug, Clone, PartialEq)]
pub enum SidebarMenuKind {
    Thread { idx: usize, id: String },
    Project { pi: usize, id: String },
    Space { id: String },
}

/// Open sidebar context menu at a window point.
#[derive(Debug, Clone, PartialEq)]
pub struct SidebarMenu {
    pub kind: SidebarMenuKind,
    pub x: f32,
    pub y: f32,
    /// Highlighted row; none until pointer/key moves.
    pub active: Option<usize>,
}

/// Re-sort the project cards into the reader's
/// order (v1 `orderProjects`), keeping the
/// selection and any open project rename on
/// their rows across the shuffle.
pub(crate) fn resort_projects(s: &mut State) {
    let selected_id = s
        .thread_at(s.selected)
        .map(|th| th.id.clone())
        .filter(|id| !id.is_empty());
    let rename_id = s.rest.rename_project_id.clone();
    let order = s.projects_ui.project_order.clone();
    crate::projects::sort_projects(&mut s.projects, &order);
    if let Some(id) = selected_id
        && let Some(at) = flat_thread_index(s, &id)
    {
        s.selected = at;
    }
    if let Some(id) = rename_id {
        s.rest.rename_project = s.projects.iter().position(|p| p.id == id);
    }
}

/// Index one step from `at` in `len` items
/// (menu Move up/down offsets are -1/+1).
fn stepped(at: usize, offset: i32, len: usize) -> Option<usize> {
    let to = match offset {
        -1 => at.checked_sub(1)?,
        1 => at.checked_add(1)?,
        _ => return None,
    };
    (to < len).then_some(to)
}

/// Visible project indices in paint order (v1
/// `visibleProjects`): in the active space, on
/// the machine filter, and not filtered out.
fn visible_project_indices(s: &State) -> Vec<usize> {
    s.projects
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            p.id != crate::daemon::FREE_CHAT_PROJECT_ID
                && s.project_in_space(p)
                && s.project_on_machine(p)
                && crate::projects::project_visible(p, &s.projects_ui)
        })
        .map(|(pi, _)| pi)
        .collect()
}

/// Move a project one place among the projects
/// in its space (v1 project-menu `move`): the
/// order recomputes over every in-space project
/// (saved order first, unmentioned alphabetical),
/// swaps, and becomes the reader's order.
/// Seeded/optimistic cards (no daemon id) swap
/// in the vec only; nothing is persisted for
/// them.
fn move_project_at(s: &mut State, pi: usize, offset: i32) {
    let Some(project) = s.projects.get(pi) else {
        return;
    };
    let id = project.id.clone();
    if id.is_empty() {
        let visible = visible_project_indices(s);
        let Some(at) = visible.iter().position(|kept| *kept == pi) else {
            return;
        };
        let Some(to) = stepped(at, offset, visible.len()) else {
            return;
        };
        let other = visible[to];
        let selected_id = s.thread_at(s.selected).map(|th| th.id.clone());
        s.projects.swap(pi, other);
        if let Some(tid) = selected_id.filter(|tid| !tid.is_empty())
            && let Some(at) = flat_thread_index(s, &tid)
        {
            s.selected = at;
        }
        return;
    }
    let in_space: Vec<String> = s
        .projects
        .iter()
        .filter(|p| {
            p.id != crate::daemon::FREE_CHAT_PROJECT_ID && !p.id.is_empty() && s.project_in_space(p)
        })
        .map(|p| p.id.clone())
        .collect();
    let saved = &s.projects_ui.project_order;
    let mut order: Vec<String> = saved
        .iter()
        .filter(|kept| in_space.contains(kept))
        .cloned()
        .collect();
    let mut rest: Vec<&crate::Project> = s
        .projects
        .iter()
        .filter(|p| in_space.contains(&p.id) && !saved.contains(&p.id))
        .collect();
    rest.sort_by_key(|p| p.name.to_lowercase());
    order.extend(rest.iter().map(|p| p.id.clone()));
    let Some(from) = order.iter().position(|kept| kept == &id) else {
        return;
    };
    let Some(to) = stepped(from, offset, order.len()) else {
        return;
    };
    s.projects_ui.project_order = crate::projects::move_project_order(&order, &order, &id, to);
    resort_projects(s);
}

/// Raise the space context menu (v1 rail tile
/// aux-click, `RailSpaces` menu).
pub fn open_space_menu(s: &mut State, space_id: &str, x: f32, y: f32) {
    if !s.rest.spaces.iter().any(|sp| sp.id == space_id) {
        return;
    }
    s.rest.sidebar_menu = Some(SidebarMenu {
        kind: SidebarMenuKind::Space {
            id: space_id.to_owned(),
        },
        x,
        y,
        active: None,
    });
}

/// Move a space one place up/down the rail (v1
/// `moveSpace`): optimistic swap, live
/// `spaces.reorder {space_ids}` queued, refusal
/// rolls back in `apply_palette`. Seeded/no
/// client swaps locally.
fn move_space_at(s: &mut State, space_id: &str, offset: i32) {
    let ids: Vec<String> = s.rest.spaces.iter().map(|sp| sp.id.clone()).collect();
    let Some(from) = ids.iter().position(|id| id == space_id) else {
        return;
    };
    let Some(to) = stepped(from, offset, ids.len()) else {
        return;
    };
    let mut next = ids.clone();
    next.swap(from, to);
    s.rest.spaces.swap(from, to);
    if s.client.is_some() {
        // Coalesce a queued reorder: the latest
        // order wins, rollback stays the original.
        let queued = s
            .rest
            .palette_outbox
            .iter_mut()
            .find_map(|call| match call {
                PaletteCall::ReorderSpaces { space_ids, .. } => Some(space_ids),
                _ => None,
            });
        match queued {
            Some(space_ids) => *space_ids = next,
            None => s.rest.palette_outbox.push(PaletteCall::ReorderSpaces {
                space_ids: next,
                previous: ids,
            }),
        }
    }
}

/// Raise the thread context menu (v1 aux-click on a
/// thread row). The row is not selected first: v1
/// menus act on the row under the pointer.
pub fn open_thread_menu(s: &mut State, idx: usize, x: f32, y: f32) {
    let Some(th) = s.thread_at(idx) else { return };
    let id = th.id.clone();
    s.rest.sidebar_menu = Some(SidebarMenu {
        kind: SidebarMenuKind::Thread { idx, id },
        x,
        y,
        active: None,
    });
}

/// Raise the project context menu (v1 aux-click on a
/// project card header).
pub fn open_project_menu(s: &mut State, pi: usize, x: f32, y: f32) {
    let Some(p) = s.projects.get(pi) else { return };
    let id = p.id.clone();
    s.rest.sidebar_menu = Some(SidebarMenu {
        kind: SidebarMenuKind::Project { pi, id },
        x,
        y,
        active: None,
    });
}

/// One painted menu row; `action` is the pick key.
struct SidebarMenuRow {
    key: &'static str,
    label: String,
    glyph: &'static Icon,
    enabled: bool,
    destructive: bool,
    separator_before: bool,
    shortcut: &'static str,
    /// v1 `MenuLabel`: a quiet note row, no glyph,
    /// never picks.
    note: bool,
}

fn menu_row(key: &'static str, label: &str, glyph: &'static Icon) -> SidebarMenuRow {
    SidebarMenuRow {
        key,
        label: label.to_owned(),
        glyph,
        enabled: true,
        destructive: false,
        separator_before: false,
        shortcut: "",
        note: false,
    }
}

/// Rows for the open menu, in v1 order. Only rows with
/// a real backing action paint — handoff, migrate,
/// split-open and the rest of v1's long menu stay
/// owed rather than inert.
fn sidebar_menu_rows(s: &State) -> Vec<SidebarMenuRow> {
    let Some(menu) = &s.rest.sidebar_menu else {
        return Vec::new();
    };
    match &menu.kind {
        SidebarMenuKind::Thread { idx, id } => {
            let idx = if id.is_empty() {
                Some(*idx)
            } else {
                flat_thread_index(s, id)
            };
            let Some(th) = idx.and_then(|at| s.thread_at(at)) else {
                return Vec::new();
            };
            let mut rows = vec![
                menu_row("thread-menu-rename", "Rename thread", &PENCIL),
                SidebarMenuRow {
                    shortcut: "T",
                    ..menu_row("thread-menu-tags", "Tags…", &crate::projects::TAG)
                },
            ];
            // v1 settleAction: settled rows reopen, idle
            // rows settle; running/waiting rows carry no
            // settle row at all.
            if th.settled {
                rows.push(menu_row("thread-menu-settlement", "Reopen thread", &UNDO));
            } else if !matches!(th.status, Status::Running | Status::Pending) {
                rows.push(menu_row(
                    "thread-menu-settlement",
                    "Settle thread",
                    &CHECK_CIRCLE,
                ));
            }
            rows.push(menu_row(
                "thread-menu-pin",
                if th.pinned { "Unpin" } else { "Pin" },
                &PIN,
            ));
            // v1 SnoozeMenuItems, inline after Pin: while
            // snoozed a "Snoozed <wake>" label + Wake,
            // then the preset section (labelled Snooze /
            // Change time), Custom… opening the dialog
            // on this row, and a separator.
            let now = crate::daemon::now_unix();
            if th.snoozed {
                rows.push(SidebarMenuRow {
                    enabled: false,
                    note: true,
                    ..menu_row(
                        "thread-menu-snoozed-label",
                        &format!("Snoozed {}", wake_label(WakeUntil::of(th), now)),
                        &MOON,
                    )
                });
                rows.push(menu_row("thread-menu-wake", "Wake", &ALARM));
            }
            rows.push(SidebarMenuRow {
                enabled: false,
                note: true,
                ..menu_row(
                    "thread-menu-snooze-label",
                    if th.snoozed { "Change time" } else { "Snooze" },
                    &MOON,
                )
            });
            const SNOOZE_KEYS: [&str; 6] = [
                "thread-menu-snooze-30m",
                "thread-menu-snooze-1h",
                "thread-menu-snooze-2h",
                "thread-menu-snooze-tomorrow",
                "thread-menu-snooze-next-week",
                "thread-menu-snooze-indefinitely",
            ];
            for (preset, key) in SNOOZE_KEYS.iter().enumerate() {
                rows.push(menu_row(key, &snooze_preset_label(preset, now), &MOON));
            }
            rows.push(menu_row("thread-menu-snooze-custom", "Custom…", &ALARM));
            rows.push(SidebarMenuRow {
                enabled: !th.unread,
                separator_before: true,
                ..menu_row("thread-menu-mark-unread", "Mark unread", &MAIL)
            });
            if !th.id.is_empty() {
                rows.push(menu_row(
                    "thread-menu-copy-reference",
                    "Copy reference",
                    &COPY,
                ));
                rows.push(menu_row("thread-menu-export", "Export thread…", &DOWNLOAD));
            }
            rows.push(SidebarMenuRow {
                destructive: true,
                separator_before: true,
                ..menu_row("thread-menu-archive", "Archive", &ARCHIVE)
            });
            rows
        }
        SidebarMenuKind::Project { pi, id } => {
            let pi = if id.is_empty() {
                Some(*pi)
            } else {
                s.projects.iter().position(|p| &p.id == id)
            };
            let Some(p) = pi.and_then(|at| s.projects.get(at)) else {
                return Vec::new();
            };
            let mut rows = vec![
                menu_row("project-menu-new", "New thread", &CHAT_PLUS),
                menu_row("project-menu-rename", "Rename project", &PENCIL),
            ];
            // v1 Move up/down: painted when either
            // direction is possible among the
            // visible projects, disabled at its end.
            let visible = visible_project_indices(s);
            if let Some(at) = pi.and_then(|pi| visible.iter().position(|kept| *kept == pi))
                && visible.len() >= 2
            {
                rows.push(SidebarMenuRow {
                    enabled: at > 0,
                    separator_before: true,
                    ..menu_row("project-menu-up", "Move up", &ARROW_UP_MENU)
                });
                rows.push(SidebarMenuRow {
                    enabled: at + 1 < visible.len(),
                    ..menu_row("project-menu-down", "Move down", &ARROW_DOWN_MENU)
                });
            }
            if s.rest.spaces.len() >= 2
                && !p.id.is_empty()
                && p.id != crate::daemon::FREE_CHAT_PROJECT_ID
            {
                rows.push(menu_row("project-menu-move", "Move to space…", &FOLDER));
            }
            rows.push(SidebarMenuRow {
                destructive: true,
                separator_before: true,
                ..menu_row("project-menu-remove", "Remove project", &ARCHIVE)
            });
            rows
        }
        SidebarMenuKind::Space { id } => {
            let Some(at) = s.rest.spaces.iter().position(|sp| &sp.id == id) else {
                return Vec::new();
            };
            let space = &s.rest.spaces[at];
            let mut rows = vec![
                menu_row("space-menu-edit", "Edit space…", &PENCIL),
                SidebarMenuRow {
                    enabled: at > 0,
                    separator_before: true,
                    ..menu_row("space-menu-up", "Move up", &ARROW_UP_MENU)
                },
                SidebarMenuRow {
                    enabled: at + 1 < s.rest.spaces.len(),
                    ..menu_row("space-menu-down", "Move down", &ARROW_DOWN_MENU)
                },
                SidebarMenuRow {
                    enabled: !space.is_default,
                    destructive: !space.is_default,
                    separator_before: true,
                    ..menu_row("space-menu-delete", "Delete space…", &TRASH_MENU)
                },
            ];
            if space.is_default {
                rows.push(SidebarMenuRow {
                    enabled: false,
                    note: true,
                    ..menu_row(
                        "space-menu-default-note",
                        "Your default space can't be deleted.",
                        &PENCIL,
                    )
                });
            }
            rows
        }
    }
}

/// Resolve a menu target thread to its current flat
/// index (by daemon id when it has one).
fn menu_thread_idx(s: &State, idx: usize, id: &str) -> Option<usize> {
    if id.is_empty() {
        s.thread_at(idx).map(|_| idx)
    } else {
        flat_thread_index(s, id)
    }
}

/// Begin the inline rename on a specific row (v1
/// `rename.begin`); the palette/F2 entry is this on
/// the selected row.
pub fn start_rename_at(s: &mut State, idx: usize) {
    let Some(th) = s.thread_at(idx) else { return };
    let (title, id) = (th.title.clone(), th.id.clone());
    s.rest.tag_thread = None;
    s.rest.tag_id = None;
    if s.rest.rename_thread != Some(idx) {
        s.rest.rename_thread = Some(idx);
        s.rest.rename_id = (!id.is_empty()).then_some(id);
        s.rest.rename_input = TextEdit::new(&title);
    }
    s.rest.rename_input.anchor = 0;
    s.rest.rename_input.focus = s.rest.rename_input.text.len();
}

/// Begin the inline tag edit on a specific row (v1
/// `startTagging`).
pub fn start_tags_at(s: &mut State, idx: usize) {
    let Some(th) = s.thread_at(idx) else { return };
    let (tags, id) = (th.tags.join(", "), th.id.clone());
    s.rest.rename_thread = None;
    s.rest.rename_id = None;
    if s.rest.tag_thread != Some(idx) {
        s.rest.tag_thread = Some(idx);
        s.rest.tag_id = (!id.is_empty()).then_some(id);
        s.rest.tag_input = TextEdit::new(&tags);
    }
    s.rest.tag_input.anchor = 0;
    s.rest.tag_input.focus = s.rest.tag_input.text.len();
}

/// Settle or reopen a specific row (v1
/// `setThreadSettled`): optimistic flag, live
/// `threads.update {settle|move_out_of_older}` queued,
/// refusal rolls back in main's Palette fold. Settling
/// also unpins, as v1's settle patch does.
pub(crate) fn settle_at(s: &mut State, idx: usize) {
    let Some(th) = s.thread_at(idx) else { return };
    let (settled, id, title, pinned) = (th.settled, th.id.clone(), th.title.clone(), th.pinned);
    if s.client.is_some() && id.is_empty() {
        s.rest.notice = Some("Settle failed: this thread is not on the daemon.".to_owned());
        return;
    }
    if let Some(th) = s.thread_at_mut(idx) {
        th.settled = !settled;
        if !settled {
            th.unread = false;
            th.pinned = false;
            if th.status == Status::Pinned {
                th.status = Status::Idle;
            }
        }
    }
    if s.client.is_some() {
        if settled {
            s.rest
                .palette_outbox
                .push(PaletteCall::Reopen { thread_id: id });
        } else {
            if pinned {
                s.rest.palette_outbox.push(PaletteCall::Pin {
                    thread_id: id.clone(),
                    pinned: false,
                    previous: true,
                });
            }
            s.rest
                .palette_outbox
                .push(PaletteCall::Settle { thread_id: id });
        }
    } else {
        s.rest.notice = Some(if settled {
            format!("“{title}” reopened.")
        } else {
            format!("“{title}” settled.")
        });
    }
}

/// Pin/unpin a specific row (v1 `togglePin`):
/// optimistic, live `threads.update {pinned}` queued
/// (coalesced), refusal restores the prior state.
pub(crate) fn toggle_pin_at(s: &mut State, idx: usize) {
    let Some(th) = s.thread_at(idx) else { return };
    let (id, previous) = (th.id.clone(), th.pinned);
    let pinned = !previous;
    if s.client.is_some() && id.is_empty() {
        s.rest.notice = Some(format!(
            "{} failed: this thread is not on the daemon.",
            if pinned { "Pin" } else { "Unpin" }
        ));
        return;
    }
    if let Some(th) = s.thread_at_mut(idx) {
        th.pinned = pinned;
        if !pinned && th.status == Status::Pinned {
            th.status = Status::Idle;
        }
    }
    if s.client.is_some() {
        let queued = s
            .rest
            .palette_outbox
            .iter_mut()
            .find_map(|call| match call {
                PaletteCall::Pin {
                    thread_id: queued,
                    pinned: queued_pinned,
                    ..
                } if *queued == id => Some(queued_pinned),
                _ => None,
            });
        match queued {
            Some(queued_pinned) => *queued_pinned = pinned,
            None => s.rest.palette_outbox.push(PaletteCall::Pin {
                thread_id: id,
                pinned,
                previous,
            }),
        }
    } else {
        s.rest.notice = Some(
            if pinned {
                "Thread pinned"
            } else {
                "Thread unpinned"
            }
            .to_owned(),
        );
    }
}

/// Mark a specific row unread (v1 `markThreadUnread`):
/// lifts any attention dismissal, un-settles.
fn mark_unread_at(s: &mut State, idx: usize) {
    if let Some(id) = s.thread_at(idx).map(|th| th.id.clone()) {
        s.projects_ui.dismissals.remove(&id);
    }
    if let Some(th) = s.thread_at_mut(idx) {
        th.unread = true;
        th.settled = false;
    }
}

/// Begin a new chat scoped to a project (v1
/// `newThread(project.id)`): the draft project rides
/// the send as `threads.create {project_id}` and the
/// scope headline names the project. A seeded project
/// (no daemon id) still scopes locally; its send is a
/// free chat, as seeded sends never dial.
pub fn new_thread_in_project(s: &mut State, pi: usize) {
    let Some(p) = s.projects.get(pi) else { return };
    let project_id = p.id.clone();
    s.record_nav();
    s.rest.page = Page::Home;
    s.settings.open = false;
    s.settings.schedules_open = false;
    crate::enter_new_chat(s);
    s.draft_project = (!project_id.is_empty()).then_some(project_id);
    s.pals_ui.close_group();
    s.interaction = s.draft_interaction;
    s.transcript.clear();
    s.picker_open = false;
    s.perm_open = false;
    s.interaction_open = false;
    follow_space(s);
}

/// Begin the inline project rename in the card header
/// (v1 `startProjectRename`): name seeded selected
/// whole.
pub fn start_rename_project(s: &mut State, pi: usize) {
    let Some(p) = s.projects.get(pi) else { return };
    let (name, id) = (p.name.clone(), p.id.clone());
    if s.rest.rename_project != Some(pi) {
        s.rest.rename_project = Some(pi);
        s.rest.rename_project_id = (!id.is_empty()).then_some(id);
        s.rest.rename_project_input = TextEdit::new(&name);
    }
    s.rest.rename_project_input.anchor = 0;
    s.rest.rename_project_input.focus = s.rest.rename_project_input.text.len();
}

/// Commit the inline project rename (v1
/// `renameProject`): optimistic name, live
/// `projects.update {name}` queued (refusal restores
/// the prior name, named); seeded cards rename
/// locally; empty/unchanged sends nothing.
pub fn commit_rename_project(s: &mut State) {
    let Some(pi) = s.rest.rename_project.take() else {
        return;
    };
    let rename_id = s.rest.rename_project_id.take();
    let name = s.rest.rename_project_input.text.trim().to_owned();
    if name.is_empty() {
        return;
    }
    let pi = match &rename_id {
        Some(id) => match s.projects.iter().position(|p| &p.id == id) {
            Some(at) => at,
            None => {
                s.rest.notice =
                    Some("Rename project failed: this project is no longer listed.".to_owned());
                return;
            }
        },
        None => pi,
    };
    let Some(p) = s.projects.get(pi) else { return };
    let (project_id, previous) = (p.id.clone(), p.name.clone());
    if name == previous {
        return;
    }
    if s.client.is_some() && project_id.is_empty() {
        s.rest.notice =
            Some("Rename project failed: this project is not on the daemon.".to_owned());
        return;
    }
    if let Some(p) = s.projects.get_mut(pi) {
        p.name.clone_from(&name);
    }
    if s.client.is_some() {
        let queued = s
            .rest
            .palette_outbox
            .iter_mut()
            .find_map(|call| match call {
                PaletteCall::RenameProject {
                    project_id: queued,
                    name: queued_name,
                    ..
                } if *queued == project_id => Some(queued_name),
                _ => None,
            });
        match queued {
            Some(queued_name) => *queued_name = name,
            None => s.rest.palette_outbox.push(PaletteCall::RenameProject {
                project_id,
                name,
                previous,
            }),
        }
    }
}

/// Remove a project (v1 `removeProject`, no confirm):
/// live queues `projects.remove` and the card drops
/// on its settle (refusal keeps it, named); a seeded
/// card drops locally. Selection clamps onto the
/// remaining rows.
fn remove_project_at(s: &mut State, pi: usize) {
    let Some(p) = s.projects.get(pi) else { return };
    let (project_id, name) = (p.id.clone(), p.name.clone());
    if s.client.is_some() {
        if project_id.is_empty() {
            s.rest.notice = Some(
                "Remove project failed: this project is not on the daemon."
                    .to_owned(),
            );
        } else if !s.rest.palette_outbox.iter().any(|call| {
            matches!(call, PaletteCall::RemoveProject { project_id: queued, .. } if queued == &project_id)
        }) {
            s.rest.palette_outbox.push(PaletteCall::RemoveProject {
                project_id,
                name,
            });
        }
        return;
    }
    drop_project(s, pi);
    s.rest.notice = Some(format!("Removed {name}"));
}

/// Drop the project card at `pi`, clamping selection
/// onto the rows that remain.
pub(crate) fn drop_project(s: &mut State, pi: usize) {
    if pi >= s.projects.len() {
        return;
    }
    let first: usize = s.projects[..pi].iter().map(|p| p.threads.len()).sum();
    let removed = s.projects.remove(pi).threads.len();
    if s.selected >= first + removed {
        s.selected -= removed;
    } else if s.selected >= first {
        s.selected = first;
    }
    s.selected = s.selected.min(s.thread_count().saturating_sub(1));
    if s.rest.rename_project == Some(pi) {
        s.rest.rename_project = None;
        s.rest.rename_project_id = None;
    }
}

/// Pick a sidebar-menu row by index (pointer and
/// keyboard share it; v1 overlay `pick` closes first,
/// then runs the row).
fn pick_sidebar_menu(s: &mut State, tx: &mut rune::Tx, at: usize) {
    let rows = sidebar_menu_rows(s);
    let Some(row) = rows.get(at) else { return };
    if !row.enabled {
        return;
    }
    let key = row.key;
    let Some(menu) = s.rest.sidebar_menu.take() else {
        return;
    };
    match menu.kind {
        SidebarMenuKind::Thread { idx, id } => {
            let Some(idx) = menu_thread_idx(s, idx, &id) else {
                return;
            };
            match key {
                "thread-menu-rename" => {
                    start_rename_at(s, idx);
                    tx.focus("thread-rename-input", false);
                }
                "thread-menu-tags" => {
                    start_tags_at(s, idx);
                    tx.focus("thread-tags-input", false);
                }
                "thread-menu-settlement" => settle_at(s, idx),
                "thread-menu-pin" => toggle_pin_at(s, idx),
                "thread-menu-wake" => wake_at(s, idx),
                "thread-menu-snooze-30m" => snooze_preset_at(s, idx, 0),
                "thread-menu-snooze-1h" => snooze_preset_at(s, idx, 1),
                "thread-menu-snooze-2h" => snooze_preset_at(s, idx, 2),
                "thread-menu-snooze-tomorrow" => snooze_preset_at(s, idx, 3),
                "thread-menu-snooze-next-week" => snooze_preset_at(s, idx, 4),
                "thread-menu-snooze-indefinitely" => snooze_preset_at(s, idx, 5),
                "thread-menu-snooze-custom" => open_snooze_dialog(s, idx),
                "thread-menu-mark-unread" => mark_unread_at(s, idx),
                "thread-menu-copy-reference" => copy_reference_at(s, idx),
                "thread-menu-export" => {
                    if let Some(th) = s.thread_at(idx) {
                        let (thread_id, machine, title) =
                            (th.id.clone(), th.machine_id.clone(), th.title.clone());
                        s.features.open_export(thread_id, machine, title);
                    }
                }
                // v1 menu Archive is direct (no confirm);
                // the palette entry keeps its confirm.
                "thread-menu-archive" => confirm_archive(s, idx, &id),
                _ => {}
            }
        }
        SidebarMenuKind::Project { pi, id } => {
            let pi = if id.is_empty() {
                s.projects.get(pi).map(|_| pi)
            } else {
                s.projects.iter().position(|p| p.id == id)
            };
            let Some(pi) = pi else { return };
            match key {
                "project-menu-new" => new_thread_in_project(s, pi),
                "project-menu-rename" => {
                    start_rename_project(s, pi);
                    tx.focus("project-rename-input", false);
                }
                "project-menu-move" => {
                    s.rest.dialog = Some(Dialog::MoveProject { project_id: id });
                }
                "project-menu-up" => move_project_at(s, pi, -1),
                "project-menu-down" => move_project_at(s, pi, 1),
                "project-menu-remove" => remove_project_at(s, pi),
                _ => {}
            }
        }
        SidebarMenuKind::Space { id } => match key {
            "space-menu-edit" => open_edit_space(s, &id),
            "space-menu-up" => move_space_at(s, &id, -1),
            "space-menu-down" => move_space_at(s, &id, 1),
            "space-menu-delete" => {
                s.rest.dialog_error = None;
                s.rest.dialog = Some(Dialog::DeleteSpace { space_id: id });
            }
            _ => {}
        },
    }
}

/// Sidebar-menu keys (v1 overlay `onKeyDown`):
/// up/down move the highlight, Enter/Space pick it.
/// Escape closes in `key` above.
fn sidebar_menu_key(s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx) -> bool {
    if s.rest.sidebar_menu.is_none() {
        return false;
    }
    let bare = !ev.mods.cmd && !ev.mods.ctrl && !ev.mods.alt && !ev.mods.shift;
    let step = match &ev.key {
        Key::Down if bare => Some(1),
        Key::Up if bare => Some(-1),
        _ => None,
    };
    if let Some(step) = step {
        let enabled: Vec<bool> = sidebar_menu_rows(s).iter().map(|row| row.enabled).collect();
        if let Some(menu) = &mut s.rest.sidebar_menu {
            menu.active = menu_move(menu.active, &enabled, step);
        }
        return true;
    }
    let pick = bare && (ev.key == Key::Enter || matches!(&ev.key, Key::Text(text) if text == " "));
    if pick {
        if let Some(at) = s.rest.sidebar_menu.as_ref().and_then(|m| m.active) {
            pick_sidebar_menu(s, tx, at);
        }
        return true;
    }
    false
}

/// Sidebar context menu paint (v1 `ContextMenu` +
/// `MenuItem` at the pointer, 224 wide): glyph +
/// label rows, shortcut at the right, destructive
/// row in red under a separator.
fn sidebar_menu_view(s: &State, t: Tokens) -> Option<El> {
    let menu = s.rest.sidebar_menu.as_ref()?;
    let rows = sidebar_menu_rows(s);
    if rows.is_empty() {
        return None;
    }
    let active = menu.active;
    let mut panel = col()
        .key(match menu.kind {
            SidebarMenuKind::Thread { .. } => "thread-menu",
            SidebarMenuKind::Project { .. } => "project-menu",
            SidebarMenuKind::Space { .. } => "space-menu",
        })
        .w(224.0)
        .padding(4.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    for (at, row) in rows.iter().enumerate() {
        if row.separator_before {
            panel = panel.child(el().h(1.0).mx(8.0).my(4.0).fill(t.wash(0.08)));
        }
        let ink = if !row.enabled {
            t.dim(0.45)
        } else if row.destructive {
            t.red
        } else {
            t.text
        };
        let mut item = rune::row()
            .key(row.key.to_owned())
            .role("menuitem")
            .label(row.label.clone())
            .min_h(26.0)
            .items_center()
            .gap(8.0)
            .px(8.0)
            .py(1.0)
            .radius(8.0)
            .child(if row.note {
                el().size(0.0, 0.0)
            } else {
                icon(row.glyph, 16.0).color(if row.enabled { t.dim(0.65) } else { t.dim(0.4) })
            })
            .child(
                label(&row.label, if row.note { 12.0 } else { 13.5 }, 400.0, ink)
                    .grow(1.0)
                    .shrink()
                    .truncate(),
            );
        if !row.shortcut.is_empty() {
            item = item.child(label(row.shortcut, 12.0, 500.0, t.dim(0.55)));
        }
        if row.enabled {
            item = item
                .hover(t.wash(0.05))
                .on_hover_change(move |s: &mut State, hovered: bool, _tx: &mut rune::Tx| {
                    if let Some(menu) = &mut s.rest.sidebar_menu {
                        if hovered {
                            menu.active = Some(at);
                        } else if menu.active == Some(at) {
                            menu.active = None;
                        }
                    }
                })
                .on_press(move |s: &mut State, tx: &mut rune::Tx| pick_sidebar_menu(s, tx, at));
            if active == Some(at) {
                item = item.fill(t.wash(0.05));
            }
        }
        panel = panel.child(item);
    }
    // Opens down-right from the pointer, kept inside
    // the seeded window size like the terminal menu.
    #[expect(
        clippy::cast_precision_loss,
        reason = "menu row count is a handful of rows; f32 paint precision is enough"
    )]
    let rows_h = rows.len() as f32 * 28.0 + 16.0;
    let x = menu.x.clamp(0.0, 1280.0 - 224.0 - 8.0);
    let y = menu.y.clamp(0.0, (820.0 - rows_h - 8.0).max(0.0));
    Some(
        el().key("sidebar-menu-scrim")
            .w_full()
            .h_full()
            .on_press(|s: &mut State| s.rest.sidebar_menu = None)
            .child(panel.absolute(x, y))
            .absolute(0.0, 0.0),
    )
}

/// Commit the inline thread rename (v1 row rename):
/// optimistic local title, live `threads.update {title}`
/// queued (refusal rolls the title back, named); seeded
/// rows rename locally only. An unchanged or empty title
/// sends nothing. The target resolves by the daemon id
/// captured at entry, so a list refresh under the edit
/// cannot rename the row that slid into its index; a
/// no-id row in a live session refuses by name instead of
/// painting a title the daemon never heard. A rename
/// queued but not yet drained coalesces: the newest title
/// rides the first call, whose `previous` stays the
/// rollback target.
pub fn commit_rename(s: &mut State) {
    let Some(idx) = s.rest.rename_thread.take() else {
        return;
    };
    let rename_id = s.rest.rename_id.take();
    let name = s.rest.rename_input.text.trim().to_owned();
    if name.is_empty() {
        return;
    }
    let idx = match &rename_id {
        Some(id) => match flat_thread_index(s, id) {
            Some(at) => at,
            None => {
                s.rest.notice = Some("Rename failed: this thread is no longer listed.".to_owned());
                return;
            }
        },
        None => idx,
    };
    let Some(th) = s.thread_at(idx) else {
        return;
    };
    let (thread_id, previous) = (th.id.clone(), th.title.clone());
    if name == previous {
        return;
    }
    if s.client.is_some() && thread_id.is_empty() {
        s.rest.notice = Some("Rename failed: this thread is not on the daemon.".to_owned());
        return;
    }
    if let Some(th) = s.thread_at_mut(idx) {
        th.title = name.clone();
    }
    if s.client.is_some() {
        let queued = s
            .rest
            .palette_outbox
            .iter_mut()
            .find_map(|call| match call {
                PaletteCall::Rename {
                    thread_id: queued,
                    title,
                    ..
                } if *queued == thread_id => Some(title),
                _ => None,
            });
        match queued {
            Some(title) => *title = name,
            None => s.rest.palette_outbox.push(PaletteCall::Rename {
                thread_id,
                title: name,
                previous,
            }),
        }
    }
}

/// Commit the inline tag edit (v1 `commitTags`):
/// parse the comma field through the daemon's bounds
/// (`normalize_tags`), paint optimistically, queue
/// `threads.update {tags}` live (refusal rolls back,
/// named); seeded rows tag locally only. Unchanged
/// sends nothing; identity resolves by captured id
/// like rename, and a queued edit coalesces.
pub fn commit_tags(s: &mut State) {
    let Some(idx) = s.rest.tag_thread.take() else {
        return;
    };
    let tag_id = s.rest.tag_id.take();
    let next = crate::daemon::normalize_tags(s.rest.tag_input.text.split(',').collect());
    let idx = match &tag_id {
        Some(id) => match flat_thread_index(s, id) {
            Some(at) => at,
            None => {
                s.rest.notice = Some("Tags failed: this thread is no longer listed.".to_owned());
                return;
            }
        },
        None => idx,
    };
    let Some(th) = s.thread_at(idx) else {
        return;
    };
    let (thread_id, previous) = (th.id.clone(), th.tags.clone());
    if next == previous {
        return;
    }
    if s.client.is_some() && thread_id.is_empty() {
        s.rest.notice = Some("Tags failed: this thread is not on the daemon.".to_owned());
        return;
    }
    if let Some(th) = s.thread_at_mut(idx) {
        th.tags.clone_from(&next);
    }
    // A filter on a tag this edit removed would hide
    // the row just edited; v1 keeps the filter (the
    // row leaves), so keep it here too.
    if s.client.is_some() {
        let queued = s
            .rest
            .palette_outbox
            .iter_mut()
            .find_map(|call| match call {
                PaletteCall::Tags {
                    thread_id: queued,
                    tags,
                    ..
                } if *queued == thread_id => Some(tags),
                _ => None,
            });
        match queued {
            Some(tags) => *tags = next,
            None => s.rest.palette_outbox.push(PaletteCall::Tags {
                thread_id,
                tags: next,
                previous,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_find_page_matches_r5_ref_rows() {
        let mut rest = Rest {
            find_query: TextEdit::new("compare-and-swap"),
            ..Rest::default()
        };
        rest.seed_find();
        let page = rest.find.data().expect("seeded page settled");
        assert_eq!(page.total, Some(2));
        assert_eq!(page.hits.len(), 2);
        assert_eq!(page.hits[0].when_label(), "Dec 9, 2026");
        assert!(page.hits[1].snippet.contains("retry safe"));
        // Keyed to the seeded criteria, so the bar paints it;
        // an edited query no longer matches the key.
        assert_eq!(
            rest.find_key.as_ref().map(|key| key.1.as_str()),
            Some("compare-and-swap")
        );
    }

    #[test]
    fn seeded_tasks_cover_v1_status_order() {
        let mut rest = Rest::default();
        assert!(rest.tasks.is_empty(), "live starts empty");
        rest.seed_scene();
        for status in [
            TaskStatus::Running,
            TaskStatus::NeedsReview,
            TaskStatus::Todo,
            TaskStatus::Inbox,
            TaskStatus::Done,
        ] {
            assert!(rest.tasks.iter().any(|t| t.status == status), "{status:?}");
        }
        assert_eq!(rest.machines.len(), 2);
        assert!(!rest.term.sessions[0].lines.is_empty());
    }

    #[test]
    fn status_menu_stays_user_settable() {
        assert_eq!(
            TaskStatus::USER,
            [
                TaskStatus::Inbox,
                TaskStatus::Todo,
                TaskStatus::Done,
                TaskStatus::Canceled
            ]
        );
    }

    #[test]
    fn filter_matches_v1_labels() {
        assert_eq!(TaskFilter::Done.label(), "Recently done");
        assert_eq!(TaskFilter::All.label(), "All tasks");
    }

    #[test]
    fn task_search_ranks_key_title_body() {
        let mut s = State::default();
        let row = |key: &str, title: &str, body: &str| {
            let mut task = live_task(key, 1, "2026-12-09T10:00:00Z");
            task.key = key.to_owned();
            task.title = title.to_owned();
            task.body = body.to_owned();
            task
        };
        s.rest.tasks = vec![
            row("TSK-9", "Unrelated", "the needle hides here"),
            row("TSK-8", "A needle in title", ""),
            row("NEEDLE-2", "Key prefix", ""),
            row("TSK-7", "Needle first", ""),
            row("needle", "Exact key", ""),
            row("TSK-6", "Nothing", "nothing either"),
        ];
        // No query: manual ordering, rank (all 0) then
        // key, prefix then number (v1 sortTasks).
        assert_eq!(visible_tasks(&s), [4, 2, 5, 3, 1, 0]);
        s.rest.task_query.text = "  Needle ".to_owned();
        // Exact key, key prefix, title prefix, title
        // substring, body substring; non-match drops out.
        assert_eq!(visible_tasks(&s), [4, 2, 3, 1, 0]);
    }

    #[test]
    fn quick_add_scope_chip_seeds_picks_and_submits() {
        let mut s = State::default();
        s.projects[0].id = "p-alpha".to_owned();
        s.projects[0].space_id = Some("sp-work".to_owned());
        s.projects[1].id = "p-beta".to_owned();
        s.projects[1].space_id = Some("sp-play".to_owned());
        s.projects[2].id = crate::daemon::FREE_CHAT_PROJECT_ID.to_owned();
        s.rest.active_space = Some("sp-work".to_owned());
        // v1 quickAdd home: selected thread's project,
        // Global filter forces global.
        open_quick_add(&mut s);
        assert_eq!(s.rest.task_quick_project.as_deref(), Some("p-alpha"));
        assert_eq!(quick_scope_name(&s), s.projects[0].name);
        s.rest.task_filter = TaskFilter::Global;
        open_quick_add(&mut s);
        assert_eq!(s.rest.task_quick_project, None);
        assert_eq!(quick_scope_name(&s), "Global");
        // Menu rows: Global + active space's projects only,
        // free chat never a second global row.
        let rows = quick_scope_rows(&s);
        assert_eq!(
            rows,
            vec![
                (None, "Global".to_owned()),
                (Some("p-alpha".to_owned()), s.projects[0].name.clone()),
            ]
        );
        // A pick that no longer resolves reads "Project"
        // and still submits its id (v1 QuickAdd).
        s.rest.task_quick_project = Some("p-gone".to_owned());
        assert_eq!(quick_scope_name(&s), "Project");
        // Chip pick wins over the filter at submit (live).
        s.rest.task_quick_project = Some("p-beta".to_owned());
        s.rest.task_quick = TextEdit::new("  Ship it  ");
        s.rest.task_quick_scope_open = true;
        submit_quick(&mut s);
        assert_eq!(
            s.rest.task_outbox,
            vec![TaskCall::Create {
                title: "Ship it".to_owned(),
                project_id: Some("p-beta".to_owned()),
            }]
        );
        // Seeded submit carries the pick's id + name and
        // closes row and menu. The live create above
        // settles first (task_creating clears on settle).
        s.rest.task_creating = false;
        s.rest.tasks_seeded = true;
        s.rest.task_quick = TextEdit::new("Local");
        submit_quick(&mut s);
        let task = s.rest.tasks.last().expect("seeded create");
        assert_eq!(task.project_id, "p-beta");
        assert_eq!(task.project, s.projects[1].name);
        assert!(!s.rest.task_quick_open && !s.rest.task_quick_scope_open);
    }

    fn live_task(id: &str, revision: i64, updated_at: &str) -> Task {
        Task {
            id: id.to_owned(),
            key: "TSK-1".to_owned(),
            title: "Loose".to_owned(),
            status: TaskStatus::Inbox,
            priority: 0,
            project_id: String::new(),
            project: "Global".to_owned(),
            when: "now".to_owned(),
            body: String::new(),
            criteria: Vec::new(),
            revision,
            rank: 0.0,
            created_at: "2026-12-09T09:00:00Z".to_owned(),
            updated_at: updated_at.to_owned(),
            status_changed_at: updated_at.to_owned(),
            note_ids: Vec::new(),
            source_note_id: None,
            pending_followup: None,
            run: None,
        }
    }

    #[test]
    fn live_list_failure_and_retry_states() {
        let mut rest = Rest::default();
        assert!(!rest.task_loaded && rest.task_error.is_none(), "loading");
        rest.apply_task_failed(
            &TaskCall::List {
                all_machines: false,
            },
            "Too many concurrent requests; retry after pending requests finish".into(),
        );
        assert!(!rest.task_loaded, "first-load failure, not empty");
        assert_eq!(
            rest.task_error.as_ref().unwrap().load_desc(),
            "Koko was busy with other requests. Try again in a moment."
        );
        // Retry keeps the error (busy button), deduped.
        rest.queue_task_list();
        rest.queue_task_list();
        assert_eq!(rest.task_outbox.len(), 1);
        assert!(rest.task_loading && rest.task_error.is_some());
        rest.apply_task_list(vec![live_task("k1", 1, "2026-12-09T10:00:00Z")], None);
        assert!(rest.task_loaded && rest.task_error.is_none());
        // Refresh failure keeps rows + problem line state.
        rest.queue_task_list();
        assert!(rest.task_error.is_none(), "loaded retry clears first");
        rest.apply_task_failed(
            &TaskCall::List {
                all_machines: false,
            },
            "boom".into(),
        );
        assert_eq!(rest.tasks.len(), 1, "rows stay painted");
        assert!(rest.task_loaded && rest.task_error.is_some());
    }

    #[test]
    fn task_problem_copy_matches_v1() {
        // Structured busy (v1 loadFailure.test): plain words,
        // raw daemon text never paints.
        let busy = TaskFailure {
            message: "Too many calls in flight on this connection; try again in a moment"
                .to_owned(),
            code: Some(-32014),
            problem: Some(Box::new(TaskProblem {
                kind: "conflict".to_owned(),
                subject: Some("busy".to_owned()),
                title: None,
                hint: None,
            })),
        };
        assert_eq!(
            busy.load_desc(),
            "Koko was busy with other requests. Try again in a moment."
        );
        assert_eq!(
            busy.sentence("save the task"),
            "Couldn’t save the task. Koko is busy with other work. Try again in a moment."
        );
        // Internal raw text stays detail-only (v1 sqlite case).
        let locked = TaskFailure {
            message: "sqlite: database is locked (code 5)".to_owned(),
            code: Some(-32603),
            problem: None,
        };
        assert_eq!(
            locked.load_desc(),
            "Something went wrong. Try again in a moment."
        );
        assert_eq!(
            locked.sentence("delete the task"),
            "Couldn’t delete the task. Try again."
        );
        // Structured kind beats message sorting; a plain
        // daemon sentence is the body (v1 conflict arm).
        let stale = TaskFailure {
            message: "The task changed since you opened it".to_owned(),
            code: Some(-32004),
            problem: Some(Box::new(TaskProblem {
                kind: "conflict".to_owned(),
                subject: Some("revision".to_owned()),
                title: None,
                hint: None,
            })),
        };
        assert_eq!(
            stale.sentence("save the task"),
            "Couldn’t save the task. The task changed since you opened it."
        );
        // Legacy sorting: offline names the machine, code
        // sorts when the text says nothing (v1 kindForCode).
        assert_eq!(
            TaskFailure::from("SatyaMas is offline. Try again when it reconnects.").load_desc(),
            "Koko can’t reach SatyaMas. Check that it’s on and connected, then try again."
        );
        assert_eq!(
            TaskFailure::from("connection lost while loading").load_desc(),
            "Koko can’t reach this computer. Check that it’s on and connected, then try again."
        );
        let gone = TaskFailure {
            message: "gone".to_owned(),
            code: Some(-32003),
            problem: None,
        };
        assert_eq!(
            gone.sentence("save the task"),
            "Couldn’t save the task. It may have been deleted or moved. Refresh, then try again."
        );
        // Tool/sign-in subjects name the fix (task send).
        let missing = TaskFailure {
            message: "run codex: program not found".to_owned(),
            code: None,
            problem: Some(Box::new(TaskProblem {
                kind: "tool_missing".to_owned(),
                subject: Some("codex".to_owned()),
                title: None,
                hint: None,
            })),
        };
        assert_eq!(
            missing.sentence("send the task to an agent"),
            "Install Codex to send the task to an agent. Codex isn't installed on this computer, or Koko can't find it."
        );
    }

    #[test]
    fn upsert_and_changed_freshness_guards() {
        let mut rest = Rest::default();
        rest.apply_task_list(vec![live_task("k1", 3, "2026-12-09T10:00:00Z")], None);
        rest.task_open = Some(0);
        // Stale settle never overwrites the fresher row.
        let mut stale = live_task("k1", 2, "2026-12-09T11:00:00Z");
        stale.title = "Stale".to_owned();
        rest.apply_task(stale);
        assert_eq!(rest.tasks[0].title, "Loose");
        // Changed fold: equal revision, newer updated_at wins.
        let mut fresh = live_task("k1", 3, "2026-12-09T12:00:00Z");
        fresh.title = "Fresh".to_owned();
        rest.apply_task_changed(Some(fresh), None);
        assert_eq!(rest.tasks[0].title, "Fresh");
        // Delete fold closes the open detail.
        rest.apply_task_changed(None, Some("k1".to_owned()));
        assert!(rest.tasks.is_empty() && rest.task_open.is_none());
    }

    #[test]
    fn mutation_settles_and_failures() {
        let mut rest = Rest::default();
        rest.apply_task_list(Vec::new(), None);
        rest.task_quick_open = true;
        rest.task_quick = TextEdit::new("Loose");
        rest.task_creating = true;
        // Create failure keeps the draft (v1 restores title).
        rest.apply_task_failed(
            &TaskCall::Create {
                title: "Loose".to_owned(),
                project_id: None,
            },
            "nope".into(),
        );
        assert!(!rest.task_creating && rest.task_quick_open);
        assert_eq!(rest.task_quick.text, "Loose");
        assert!(
            rest.task_problem
                .as_deref()
                .unwrap()
                .contains("add “Loose”")
        );
        // Create settle upserts, clears, closes.
        rest.task_creating = true;
        rest.apply_task_settled(
            &TaskCall::Create {
                title: "Loose".to_owned(),
                project_id: None,
            },
            Some(live_task("k1", 1, "2026-12-09T10:00:00Z")),
            None,
        );
        assert_eq!(rest.tasks.len(), 1);
        assert!(!rest.task_quick_open && rest.task_problem.is_none());
        // Delete settle drops + offers Undo; restore clears it.
        rest.apply_task_settled(
            &TaskCall::Delete {
                id: "k1".to_owned(),
            },
            None,
            None,
        );
        assert!(rest.tasks.is_empty());
        assert_eq!(rest.task_deleted, vec!["k1".to_owned()]);
        rest.apply_task_settled(
            &TaskCall::Restore {
                id: "k1".to_owned(),
            },
            Some(live_task("k1", 2, "2026-12-09T11:00:00Z")),
            None,
        );
        assert_eq!(rest.tasks.len(), 1);
        assert!(rest.task_deleted.is_empty());
    }

    #[test]
    fn run_send_and_followup_settles() {
        let mut rest = Rest::default();
        let mut task = live_task("k1", 1, "2026-12-09T10:00:00Z");
        task.key = "TSK-1".to_owned();
        task.note_ids = vec!["n1".to_owned(), "n2".to_owned()];
        task.source_note_id = Some("n1".to_owned());
        assert_eq!(task.run_note_ids(), vec!["n1", "n2"], "deduped, order kept");
        assert!(!task.followup_default(), "no run: new run");
        rest.apply_task_list(vec![task], None);
        // Send settle: upsert, composer closes, draft clears,
        // v1 toast copy as the notice.
        rest.task_run_open = Some("k1".to_owned());
        rest.task_run_draft = TextEdit::new("do it");
        rest.task_run_busy = true;
        let mut started = live_task("k1", 2, "2026-12-09T11:00:00Z");
        started.status = TaskStatus::Running;
        started.run = Some(TaskRun {
            number: 1,
            state: "running".to_owned(),
            thread_id: "t1".to_owned(),
            provider_kind: "codex".to_owned(),
            model: None,
        });
        assert!(started.followup_default(), "live run: follow up");
        rest.apply_task_settled(
            &TaskCall::Send {
                id: "k1".to_owned(),
                key: "TSK-1".to_owned(),
                provider_kind: "codex".to_owned(),
                provider_instance: "default".to_owned(),
                model: None,
                effort: None,
                permission_mode: "supervised".to_owned(),
                use_worktree: false,
                base_branch: None,
                project_id: Some("p1".to_owned()),
                prompt: "do it".to_owned(),
                note_ids: vec!["n1".to_owned()],
                prefs_key: "p1".to_owned(),
                prefs: TaskSendPrefs::default(),
            },
            Some(started),
            None,
        );
        assert_eq!(rest.notice.as_deref(), Some("TSK-1 started"));
        assert!(rest.task_run_open.is_none() && !rest.task_run_busy);
        assert_eq!(rest.task_run_draft.text, "");
        assert_eq!(rest.tasks[0].status, TaskStatus::Running);
        // Follow-up into the live run: Queued copy.
        rest.task_run_open = Some("k1".to_owned());
        rest.task_run_busy = true;
        let followup = |pending_before: Option<String>| TaskCall::Followup {
            id: "k1".to_owned(),
            run_number: 1,
            live: true,
            pending_before,
            text: "also this".to_owned(),
        };
        rest.apply_task_settled(
            &followup(None),
            Some(live_task("k1", 3, "2026-12-09T12:00:00Z")),
            None,
        );
        assert_eq!(rest.notice.as_deref(), Some("Queued for Run 1"));
        // Saved for the next run: pending grew past the call's.
        let mut saved = live_task("k1", 4, "2026-12-09T13:00:00Z");
        saved.pending_followup = Some("also this".to_owned());
        rest.apply_task_settled(&followup(None), Some(saved), None);
        assert_eq!(rest.notice.as_deref(), Some("Saved for the next run"));
        // Send failure keeps composer + draft, names the action.
        rest.task_run_open = Some("k1".to_owned());
        rest.task_run_draft = TextEdit::new("retry me");
        rest.task_run_busy = true;
        rest.apply_task_failed(&followup(None), "boom".into());
        assert!(!rest.task_run_busy);
        assert_eq!(rest.task_run_open.as_deref(), Some("k1"));
        assert_eq!(rest.task_run_draft.text, "retry me");
        assert!(
            rest.task_problem
                .as_deref()
                .unwrap()
                .contains("send the follow-up")
        );
    }

    #[test]
    fn hints_pref_parse_and_seeded_guard() {
        assert_eq!(
            task_hints_pref(&serde_json::json!({ "showHints": false })),
            Some(false)
        );
        assert_eq!(task_hints_pref(&serde_json::json!({})), None);
        assert_eq!(
            task_hints_pref(&serde_json::json!({ "showHints": "no" })),
            None,
            "junk keeps the default (v1 flag rule)"
        );
        // Seeded scenes flip in memory only: no load, no write.
        let mut rest = Rest {
            tasks_seeded: true,
            ..Rest::default()
        };
        assert!(rest.task_show_hints, "v1 default");
        rest.hide_task_hints();
        assert!(!rest.task_show_hints);
        assert!(!rest.task_hints_loaded, "persistence never arms seeded");
        rest.load_task_hints_once();
        assert!(!rest.task_hints_loaded);
    }

    #[test]
    fn display_ordering_show_canceled_and_drag_rule() {
        // v1 sortTasks + DisplayMenu defaults: manual,
        // done shown, canceled hidden.
        let mut s = State::default();
        s.rest.page = Page::Tasks;
        assert_eq!(s.rest.task_ordering, TaskOrdering::Manual);
        assert!(s.rest.task_show_done && !s.rest.task_show_canceled);
        let row = |id: &str, key: &str, status: TaskStatus, priority: usize, rank: f64| {
            let mut task = live_task(id, 1, "2026-12-09T10:00:00Z");
            task.key = key.to_owned();
            task.status = status;
            task.priority = priority;
            task.rank = rank;
            task
        };
        let mut old_done = row("d1", "TSK-1", TaskStatus::Done, 0, 0.0);
        old_done.status_changed_at = "2026-12-01T10:00:00Z".to_owned();
        let mut new_done = row("d2", "TSK-2", TaskStatus::Done, 0, 99.0);
        new_done.status_changed_at = "2026-12-08T10:00:00Z".to_owned();
        let mut fresh = row("t3", "TSK-10", TaskStatus::Todo, 0, 30.0);
        fresh.updated_at = "2026-12-09T12:00:00Z".to_owned();
        s.rest.tasks = vec![
            row("t1", "TSK-9", TaskStatus::Todo, 4, 10.0),
            row("t2", "TSK-2", TaskStatus::Todo, 1, 20.0),
            fresh,
            old_done,
            new_done,
            row("c1", "TSK-3", TaskStatus::Canceled, 0, 0.0),
        ];
        let keys = |s: &State| {
            visible_tasks(s)
                .iter()
                .map(|i| s.rest.tasks[*i].id.clone())
                .collect::<Vec<_>>()
        };
        // Manual: rank in group; done newest change first
        // despite rank; canceled hidden.
        assert_eq!(keys(&s), ["t1", "t2", "t3", "d2", "d1"]);
        s.rest.task_ordering = TaskOrdering::Priority;
        // Urgent, low, none last; done still by change.
        assert_eq!(keys(&s), ["t2", "t1", "t3", "d2", "d1"]);
        s.rest.task_ordering = TaskOrdering::Updated;
        assert_eq!(keys(&s)[0], "t3", "newest update first");
        // Show canceled folds it in; external rank change
        // repaints manual order without a vec move.
        s.rest.task_ordering = TaskOrdering::Manual;
        let mut moved = s.rest.tasks[0].clone();
        moved.revision = 2;
        moved.rank = 25.0;
        s.rest.apply_task_changed(Some(moved), None);
        assert_eq!(keys(&s)[..3], ["t2", "t1", "t3"]);
        // Seeded from here: toggles flip in memory only,
        // never write the real prefs file from a test.
        s.rest.tasks_seeded = true;
        s.rest.toggle_task_show_canceled();
        assert!(keys(&s).contains(&"c1".to_owned()));
        // Pref words round-trip; junk keeps manual (v1).
        assert_eq!(TaskOrdering::from_wire("priority"), TaskOrdering::Priority);
        assert_eq!(TaskOrdering::from_wire("junk"), TaskOrdering::Manual);
        assert_eq!(TaskOrdering::Updated.label(), "Last updated");
        // Non-manual same-status drag lands nothing;
        // cross-status still moves with no before.
        s.rest.task_ordering = TaskOrdering::Priority;
        begin_task_drag(&mut s, 1, 20.0);
        track_task_drag(&mut s, 0.0, -50.0);
        end_task_drag(&mut s, crate::pals_ui::DragEnd::Commit);
        assert!(
            s.rest.task_outbox.is_empty(),
            "priority order is not draggable"
        );
    }

    #[test]
    fn all_machines_toggle_clears_open_and_queues_merged_read() {
        let mut rest = Rest {
            tasks_seeded: true,
            ..Rest::default()
        };
        rest.tasks = vec![live_task("k1", 1, "2026-12-09T10:00:00Z")];
        rest.task_open = Some(0);
        rest.task_selected = vec!["k1".to_owned()];
        // Seeded: flips in memory, queues nothing, writes nothing.
        rest.set_task_all_machines(crate::settings::On::Yes);
        assert!(rest.task_all_machines);
        assert!(rest.task_open.is_none() && rest.task_selected.is_empty());
        assert!(rest.task_outbox.is_empty() && !rest.task_hints_loaded);
        // Live: the re-read asks merged; footer folds only
        // while all-machines is on.
        rest.tasks_seeded = false;
        rest.task_hints_loaded = true;
        rest.set_task_all_machines(crate::settings::On::No);
        rest.set_task_all_machines(crate::settings::On::Yes);
        assert_eq!(
            rest.task_outbox,
            vec![
                TaskCall::List {
                    all_machines: false
                },
                TaskCall::List { all_machines: true },
            ]
        );
        rest.apply_task_list(
            vec![live_task("k9", 1, "2026-12-09T10:00:00Z")],
            Some("satyamas offline; its tasks are not included.".to_owned()),
        );
        assert_eq!(
            rest.task_federation_footer.as_deref(),
            Some("satyamas offline; its tasks are not included.")
        );
        rest.set_task_all_machines(crate::settings::On::No);
        assert!(rest.task_federation_footer.is_none());
    }

    #[test]
    fn criteria_split_and_toggle() {
        let body = "Prose.\n\n- [ ] First\n- [x] Second\nTail.";
        let (prose, criteria) = split_criteria(body);
        assert_eq!(prose, "Prose.\n\nTail.");
        assert_eq!(
            criteria,
            vec![("First".to_owned(), false), ("Second".to_owned(), true)]
        );
        assert_eq!(
            toggle_criterion(body, 0).unwrap(),
            "Prose.\n\n- [x] First\n- [x] Second\nTail."
        );
        assert!(toggle_criterion(body, 2).is_none());
        // v1 composeTaskBody: prose + checklist + trailing
        // newline; empty criteria/body drop out.
        assert_eq!(
            compose_task_body("  Prose. ", &criteria),
            "Prose.\n\n- [ ] First\n- [x] Second\n"
        );
        assert_eq!(compose_task_body("", &[]), "");
        assert_eq!(normalize_task_title("  a \n b\tc "), "a b c");
    }

    #[test]
    fn task_detail_inplace_edit_commits_serialized() {
        let mut rest = Rest::default();
        let mut task = live_task("k1", 3, "2026-12-09T10:00:00Z");
        task.body = "Old prose.\n\n- [ ] First\n- [x] Second\n".to_owned();
        task.criteria = split_criteria(&task.body).1;
        rest.apply_task_list(vec![task], None);
        rest.task_open = Some(0);
        assert!(rest.sync_task_edit(), "open seeds buffers");
        assert_eq!(rest.task_title_edit.text, "Loose");
        assert_eq!(rest.task_desc_edit.text, "Old prose.");
        // Clean commit sends nothing; Escape reverts title.
        rest.commit_task_edit();
        assert!(rest.task_outbox.is_empty());
        rest.task_title_edit = TextEdit::new("Typed over");
        rest.revert_task_title();
        assert_eq!(rest.task_title_edit.text, "Loose");
        // Both fields dirty: title queues normalized, the
        // description defers behind its revision guard.
        rest.task_title_edit = TextEdit::new("  Ship   it ");
        rest.task_desc_edit = TextEdit::new("New prose.");
        rest.commit_task_edit();
        assert_eq!(rest.task_title_edit.text, "Ship it");
        assert_eq!(
            rest.task_outbox,
            vec![TaskCall::SetTitle {
                id: "k1".to_owned(),
                title: "Ship it".to_owned(),
                expected_revision: 3,
            }]
        );
        assert_eq!(rest.task_edit_deferred, Some(TaskEditField::Description));
        // Deferred flush waits for the settle (detail
        // closed meanwhile, v1 flush on unmount), then
        // queues the recomposed body at the fresh revision.
        rest.task_open = None;
        assert!(!rest.sync_task_edit());
        let title_call = rest.task_outbox.remove(0);
        let mut settled = live_task("k1", 4, "2026-12-09T11:00:00Z");
        settled.title = "Ship it".to_owned();
        settled.body = "Old prose.\n\n- [ ] First\n- [x] Second\n".to_owned();
        settled.criteria = split_criteria(&settled.body).1;
        rest.apply_task_settled(&title_call, Some(settled), None);
        assert!(rest.sync_task_edit(), "deferred description flushes");
        assert_eq!(
            rest.task_outbox,
            vec![TaskCall::SetBody {
                id: "k1".to_owned(),
                body: "New prose.\n\n- [ ] First\n- [x] Second\n".to_owned(),
                expected_revision: 4,
            }]
        );
        // Failure keeps the typed description dirty for a
        // manual retry and names the problem; no auto-loop.
        let body_call = rest.task_outbox.remove(0);
        rest.apply_task_failed(&body_call, "boom".into());
        assert_eq!(rest.task_desc_edit.text, "New prose.");
        assert_eq!(rest.task_edit_saved.1, "Old prose.");
        assert!(
            rest.task_problem
                .as_deref()
                .unwrap()
                .contains("save the task")
        );
        assert!(!rest.sync_task_edit(), "failure never auto-retries");
        assert!(rest.task_outbox.is_empty());
        // Reopening keeps the dirty description draft.
        rest.task_open = Some(0);
        assert!(!rest.sync_task_edit());
        assert_eq!(rest.task_desc_edit.text, "New prose.");
        // External change reseeds a clean title, never a
        // dirty description.
        let mut external = live_task("k1", 5, "2026-12-09T12:00:00Z");
        external.title = "Renamed elsewhere".to_owned();
        external.body = "Their prose.\n\n- [ ] First\n- [x] Second\n".to_owned();
        external.criteria = split_criteria(&external.body).1;
        rest.apply_task_changed(Some(external), None);
        assert!(rest.sync_task_edit());
        assert_eq!(rest.task_title_edit.text, "Renamed elsewhere");
        assert_eq!(rest.task_desc_edit.text, "New prose.", "dirty wins");
    }

    #[test]
    fn task_detail_inplace_edit_seeded_local() {
        let mut rest = Rest {
            tasks_seeded: true,
            ..Rest::default()
        };
        let mut task = live_task("", 0, "");
        task.body = "Seed prose.\n\n- [ ] First\n".to_owned();
        task.criteria = split_criteria(&task.body).1;
        rest.tasks = vec![task];
        rest.task_open = Some(0);
        assert!(rest.sync_task_edit());
        rest.task_title_edit = TextEdit::new("Local title");
        rest.task_desc_edit = TextEdit::new("");
        rest.commit_task_edit();
        assert!(rest.task_outbox.is_empty(), "seeded never dials");
        assert_eq!(rest.tasks[0].title, "Local title");
        assert_eq!(rest.tasks[0].body, "- [ ] First\n");
        assert_eq!(rest.tasks[0].criteria, vec![("First".to_owned(), false)]);
    }

    #[test]
    fn relative_when_matches_v1() {
        // 2026-12-09T09:00:00Z epoch.
        let at = rfc3339_secs("2026-12-09T09:00:00Z").unwrap();
        assert_eq!(relative_when("2026-12-09T09:00:00Z", at + 10), "now");
        assert_eq!(relative_when("2026-12-09T09:00:00Z", at + 12 * 60), "12m");
        assert_eq!(relative_when("2026-12-09T09:00:00Z", at + 3 * 3600), "3h");
        assert_eq!(relative_when("2026-12-09T09:00:00Z", at + 2 * 86_400), "2d");
        assert_eq!(
            relative_when("2026-12-09T09:00:00Z", at + 40 * 86_400),
            "Dec 9"
        );
        assert_eq!(relative_when("junk", at), "");
        // Zone offsets fold to the same instant.
        assert_eq!(
            rfc3339_secs("2026-12-09T16:00:00+07:00"),
            rfc3339_secs("2026-12-09T09:00:00Z")
        );
    }

    fn archived_row(id: &str) -> ArchivedRow {
        ArchivedRow {
            id: id.to_owned(),
            project_id: "p1".to_owned(),
            title: id.to_owned(),
            updated_at: "2026-12-09T00:00:00Z".to_owned(),
            matched_seq: None,
            matched_item_id: None,
        }
    }

    #[test]
    fn palette_archived_debounces_and_drops_stale() {
        let mut rest = Rest::default();
        rest.open_palette();
        rest.palette_tab = PaletteTab::Archived;
        // Browsing (no query) fetches immediately, once.
        assert!(rest.tick(0.0, Link::Online, ""));
        assert_eq!(
            rest.take_pending(),
            [SearchFetch::Archived {
                query: String::new()
            }]
        );
        assert!(!rest.tick(0.1, Link::Online, ""), "in flight, no requeue");
        // Typing debounces 180ms (v1).
        rest.palette_query = TextEdit::new("webhook");
        assert!(!rest.tick(1.0, Link::Online, ""));
        assert!(rest.needs_tick(Link::Online));
        assert!(!rest.tick(1.1, Link::Online, ""));
        assert!(rest.tick(1.2, Link::Online, ""));
        let pending = rest.take_pending();
        assert_eq!(
            pending,
            [SearchFetch::Archived {
                query: "webhook".to_owned()
            }]
        );
        // The browsing answer is stale now and drops.
        rest.apply(
            &SearchFetch::Archived {
                query: String::new(),
            },
            Ok(SearchData::Archived(vec![archived_row("stale")])),
        );
        assert!(rest.archived.data().is_none(), "stale answer dropped");
        rest.apply(
            &pending[0],
            Ok(SearchData::Archived(vec![archived_row("hit")])),
        );
        assert_eq!(rest.archived.data().unwrap()[0].id, "hit");
        // Active without a query never fetches (v1).
        let mut rest = Rest::default();
        rest.open_palette();
        assert!(!rest.tick(0.0, Link::Online, ""));
        assert!(rest.take_pending().is_empty());
        // Seeded (no client) never fetches.
        rest.palette_tab = PaletteTab::Archived;
        assert!(!rest.tick(0.0, Link::Offline, ""));
        assert!(rest.take_pending().is_empty());
    }

    #[test]
    fn find_close_restores_reader_unless_scrolled() {
        // v1 useFindJump: opening freezes the reader
        // position, closing returns there; a hand scroll
        // while open (noteScroll) cancels the return, a
        // programmatic jump reveal does not. A position
        // from another thread never restores.
        let pos = |offset: f32, source: rune::ScrollSource| {
            rune::ScrollPos::from_parts(
                [0.0, offset],
                [0.0, 900.0],
                [0.0, 600.0],
                [0.0, 600.0],
                rune::Direction::Ltr,
                source,
            )
        };
        let mut rest = Rest::default();
        rest.note_transcript_scroll("t1", pos(300.0, rune::ScrollSource::Direct));
        assert_eq!(
            rest.transcript_viewport_h, 600.0,
            "viewport tracked for placement"
        );
        rest.open_find("t1");
        assert_eq!(rest.find_restore, Some((300.0, false)));
        // Jump reveal (programmatic) keeps the restore.
        rest.note_transcript_scroll("t1", pos(50.0, rune::ScrollSource::Programmatic));
        assert!(!rest.find_moved);
        // Re-press while open keeps the first save.
        rest.open_find("t1");
        assert_eq!(rest.find_restore, Some((300.0, false)));
        rest.close_find(&mut rune::Tx::default());
        assert_eq!(rest.find_restore, None);
        assert!(!rest.find_open);
        // Tail position + hand scroll cancels.
        rest.note_transcript_scroll("t1", pos(900.0, rune::ScrollSource::None));
        rest.open_find("t1");
        assert_eq!(rest.find_restore, Some((900.0, true)));
        rest.note_transcript_scroll("t1", pos(400.0, rune::ScrollSource::Direct));
        assert!(rest.find_moved);
        rest.close_find(&mut rune::Tx::default());
        assert!(!rest.find_moved, "moved resets on close");
        // Another thread's position is not frozen.
        rest.note_transcript_scroll("t2", pos(120.0, rune::ScrollSource::Direct));
        rest.open_find("t1");
        assert_eq!(rest.find_restore, None);
        // Scroll-to-bottom visibility (v1 atTail): no
        // report = tail, a flip reports a change once,
        // another thread's scroll-up never shows here.
        let mut rest = Rest::default();
        assert!(!rest.transcript_scrolled_up("t1"));
        assert!(rest.note_transcript_tail_gap("t1", TailGap::ScrolledUp));
        assert!(rest.transcript_scrolled_up("t1"));
        assert!(!rest.note_transcript_tail_gap("t1", TailGap::ScrolledUp));
        assert!(!rest.transcript_scrolled_up("t2"));
        assert!(rest.note_transcript_tail_gap("t1", TailGap::AtTail));
        assert!(!rest.transcript_scrolled_up("t1"));
    }

    #[test]
    fn find_closes_when_pane_thread_switches() {
        // v1 useFindJump: the bar on another thread than
        // the pane's closes; it does not follow the reader
        // re-searching on the new thread. The close
        // deletes the session (v1 `closeFind`), criteria
        // included: the next open starts empty.
        let mut rest = Rest::default();
        rest.open_find("t1");
        rest.find_query = TextEdit::new("swap");
        assert!(rest.tick(0.0, Link::Online, "t2"), "close is a view change");
        assert!(!rest.find_open);
        assert_eq!(rest.find_query.text, "");
        assert!(rest.take_pending().is_empty(), "no re-search queued");
        // Same-thread tick leaves an open bar alone.
        rest.open_find("t2");
        assert!(rest.find_open);
        rest.tick(1.0, Link::Online, "t2");
        assert!(rest.find_open);
        assert!(
            rest.take_pending().is_empty(),
            "empty criteria search nothing"
        );
    }

    #[test]
    fn find_close_deletes_the_session_like_v1() {
        // v1 `closeFind` deletes the session, clears its
        // timer and request: reopening starts empty
        // (no stale page, index, wash or count), a
        // queued fetch never sends, and an answer
        // already in flight settles stale.
        let mut rest = Rest::default();
        rest.open_find("t1");
        rest.find_query = TextEdit::new("swap");
        rest.find_from = TextEdit::new("2026-12-01");
        rest.tick(0.0, Link::Online, "t1");
        assert!(rest.tick(0.13, Link::Online, "t1"));
        let pending = rest.take_pending();
        assert_eq!(pending.len(), 1);
        let hit = FindHit {
            seq: 1,
            item_id: None,
            part: "message".to_owned(),
            snippet: "swap".to_owned(),
            role: Some("user".to_owned()),
            at: None,
        };
        rest.apply(
            &pending[0],
            Ok(SearchData::Find(FindPage {
                hits: vec![hit],
                truncated: false,
                total: Some(1),
            })),
        );
        assert!(rest.find.data().is_some());
        assert!(rest.find_target.is_some());
        // A further page queued, then close: it drops.
        rest.queue_find(500);
        assert_eq!(rest.pending.len(), 1);
        rest.close_find(&mut rune::Tx::default());
        assert!(!rest.find_open);
        assert!(rest.take_pending().is_empty(), "queued fetch dropped");
        assert_eq!(rest.find_query.text, "");
        assert_eq!(rest.find_from.text, "");
        assert!(rest.find.data().is_none());
        assert!(rest.find_target.is_none());
        assert!(rest.find_mark().is_none());
        // The in-flight answer lands stale.
        rest.apply(&pending[0], Ok(SearchData::Find(FindPage::default())));
        assert!(rest.find.data().is_none(), "stale settle dropped");
        // Reopen: empty bar, nothing searches.
        rest.open_find("t1");
        assert!(rest.find_open);
        assert_eq!(rest.find_query.text, "");
        rest.tick(1.0, Link::Online, "t1");
        assert!(rest.take_pending().is_empty());
    }

    #[test]
    fn find_step_searches_unsearched_criteria_instead_of_stale_page() {
        // v1 stepFind: criteria not searched yet (or a
        // failed search) search now; the stale page a
        // refresh/failure kept painted never steps, and
        // no criteria steps nothing.
        let mut rest = Rest::default();
        rest.open_find("t1");
        rest.find_query = TextEdit::new("swap");
        rest.tick(0.0, Link::Online, "t1");
        assert!(rest.tick(0.13, Link::Online, "t1"));
        let pending = rest.take_pending();
        let hit = |seq: i64| FindHit {
            seq,
            item_id: None,
            part: "message".to_owned(),
            snippet: "swap".to_owned(),
            role: Some("user".to_owned()),
            at: None,
        };
        rest.apply(
            &pending[0],
            Ok(SearchData::Find(FindPage {
                hits: vec![hit(1), hit(2)],
                truncated: false,
                total: Some(2),
            })),
        );
        assert_eq!(rest.find_index, 1, "tail-default first jump");
        // Typing a new query then Enter inside the
        // debounce: search the new criteria now, index
        // and target stay on the old page until settle.
        rest.find_query = TextEdit::new("other");
        assert!(!rest.step_find(Step::Next, 0), "no reveal owed");
        assert_eq!(rest.find_index, 1, "stale page not stepped");
        let pending = rest.take_pending();
        assert_eq!(
            pending,
            [SearchFetch::Find {
                thread_id: "t1".to_owned(),
                query: "other".to_owned(),
                from: String::new(),
                to: String::new(),
                offset: 0,
            }],
            "unsearched criteria search now"
        );
        // While that search is in flight, stepping waits
        // for its settle instead of walking the old page.
        assert!(!rest.step_find(Step::Next, 0));
        assert!(rest.take_pending().is_empty(), "no duplicate search");
        assert_eq!(rest.find_index, 1);
        // A failed search keeps its page painted, but a
        // step retries the search (v1 status failed).
        rest.apply(&pending[0], Err("boom".to_owned()));
        assert!(rest.find.error().is_some());
        assert!(!rest.step_find(Step::Next, 0));
        assert_eq!(rest.take_pending().len(), 1, "failed search retries");
        assert_eq!(rest.find_index, 1, "failed page not stepped");
        // No criteria: nothing steps, nothing queues.
        let _ = rest.take_pending();
        rest.find_query = TextEdit::default();
        assert!(!rest.step_find(Step::Next, 0));
        assert!(rest.take_pending().is_empty());
    }

    #[test]
    fn find_first_jump_goes_forward_from_reading_row() {
        // v1 firstIndexFrom over the reading seq: the
        // first settle lands on the first hit at/after
        // the topmost visible turn, not the tail.
        let mut rest = Rest::default();
        rest.note_turn_visible("t1", 10, true);
        rest.note_turn_visible("t1", 20, true);
        rest.note_turn_visible("t1", 30, true);
        rest.note_turn_visible("t1", 10, false);
        assert_eq!(rest.reading_seq("t1"), Some(20), "topmost visible wins");
        assert_eq!(rest.reading_seq("t2"), None, "another thread: no position");
        rest.open_find("t1");
        rest.find_query = TextEdit::new("swap");
        rest.tick(0.0, Link::Online, "t1");
        assert!(rest.tick(0.13, Link::Online, "t1"));
        let pending = rest.take_pending();
        let hit = |seq: i64| FindHit {
            seq,
            item_id: None,
            part: "message".to_owned(),
            snippet: "swap".to_owned(),
            role: Some("user".to_owned()),
            at: None,
        };
        rest.apply(
            &pending[0],
            Ok(SearchData::Find(FindPage {
                hits: vec![hit(5), hit(15), hit(25), hit(35)],
                truncated: false,
                total: Some(4),
            })),
        );
        assert_eq!(rest.find_index, 2, "first hit at/after reading seq 20");
        assert_eq!(rest.find_target.as_ref().map(|t| t.seq), Some(25));
        // A report for another thread resets the set:
        // its stale seqs never aim this thread's jump.
        rest.note_turn_visible("t2", 99, true);
        assert_eq!(rest.reading_seq("t1"), None);
        assert_eq!(rest.reading_seq("t2"), Some(99));
    }

    #[test]
    fn find_debounces_commits_days_and_pages() {
        let mut rest = Rest::default();
        rest.open_find("t1");
        rest.find_query = TextEdit::new("swap");
        assert!(!rest.tick(0.0, Link::Online, "t1"));
        assert!(!rest.tick(0.1, Link::Online, "t1"), "120ms debounce");
        assert!(rest.tick(0.13, Link::Online, "t1"));
        let pending = rest.take_pending();
        assert_eq!(
            pending,
            [SearchFetch::Find {
                thread_id: "t1".to_owned(),
                query: "swap".to_owned(),
                from: String::new(),
                to: String::new(),
                offset: 0,
            }]
        );
        let hit = |seq: i64| FindHit {
            seq,
            item_id: None,
            part: "message".to_owned(),
            snippet: "swap".to_owned(),
            role: Some("user".to_owned()),
            at: None,
        };
        rest.apply(
            &pending[0],
            Ok(SearchData::Find(FindPage {
                hits: vec![hit(1), hit(2)],
                truncated: true,
                total: Some(3),
            })),
        );
        // Settle lands on the tail-default first jump
        // (last hit) and publishes its exact target; the
        // wash reads the searched query, not the field.
        assert_eq!(rest.find_index, 1);
        assert!(
            rest.find_reveal_pending(),
            "first settle owes the transcript a scroll (v1 useFindJump)"
        );
        let target = rest.find_target.clone().expect("target published");
        assert_eq!((target.seq, target.occurrence), (2, 0));
        let mark = rest.find_mark().expect("exact mark");
        assert_eq!(mark.query, "swap");
        assert_eq!(mark.target, Some(target.clone()));
        assert_eq!(mark.local_index, None);
        // Stepping past the loaded page loads the next one.
        rest.step_find(Step::Next, 0);
        let pending = rest.take_pending();
        assert_eq!(
            pending,
            [SearchFetch::Find {
                thread_id: "t1".to_owned(),
                query: "swap".to_owned(),
                from: String::new(),
                to: String::new(),
                offset: 2,
            }],
            "paging by offset instead of wrapping"
        );
        rest.apply(
            &pending[0],
            Ok(SearchData::Find(FindPage {
                hits: vec![hit(3)],
                truncated: false,
                total: Some(3),
            })),
        );
        assert_eq!(rest.find_index, 2, "lands on first new hit");
        assert_eq!(rest.find.data().unwrap().hits.len(), 3);
        assert_eq!(
            rest.find_target.as_ref().map(|t| t.seq),
            Some(3),
            "paging landing publishes the new target"
        );
        // Picking a row re-publishes with a fresh generation
        // so re-jumping to the same match scrolls again.
        rest.select_find(0);
        let picked = rest.find_target.clone().expect("picked target");
        assert_eq!((picked.seq, picked.occurrence), (1, 0));
        assert!(picked.generation > target.generation);
        // Stepping wraps and re-targets.
        rest.step_find(Step::Prev, 0);
        assert_eq!(rest.find_index, 2);
        assert_eq!(rest.find_target.as_ref().map(|t| t.seq), Some(3));
        // Invalid day text never commits; a real day does.
        rest.find_from = TextEdit::new("2026-13-40");
        rest.tick(1.0, Link::Online, "t1");
        assert_eq!(rest.find_from_day, "");
        rest.find_from = TextEdit::new("2026-12-01");
        rest.tick(1.1, Link::Online, "t1");
        assert_eq!(rest.find_from_day, "2026-12-01");
        // Clearing criteria clears results (v1).
        rest.find_query = TextEdit::default();
        rest.find_from = TextEdit::default();
        rest.tick(1.2, Link::Online, "t1");
        assert!(rest.find.data().is_none());
        assert!(rest.find_key.is_none());
        assert!(rest.find_target.is_none(), "clear drops the target");
        assert!(rest.find_mark().is_none(), "clear drops the wash");
    }

    #[test]
    fn archived_hit_jump_probes_and_resolves() {
        let hit = |seq: i64, part: &str| FindHit {
            seq,
            item_id: None,
            part: part.to_owned(),
            snippet: "swap".to_owned(),
            role: Some("assistant".to_owned()),
            at: None,
        };
        let page = |hits: Vec<FindHit>, truncated: bool, total: Option<u64>| {
            Ok(SearchData::Find(FindPage {
                hits,
                truncated,
                total,
            }))
        };
        let jump = |seq: i64| SearchJumpTarget {
            query: "swap".to_owned(),
            matched_seq: seq,
            matched_item_id: "m1".to_owned(),
        };
        // First page resolves: session seeded, target exact.
        let mut rest = Rest::default();
        rest.jump_to_search_hit("t9", jump(7));
        assert!(rest.find_open);
        assert_eq!(rest.find_query.text, "swap");
        let pending = rest.take_pending();
        assert_eq!(
            pending,
            [SearchFetch::Find {
                thread_id: "t9".to_owned(),
                query: "swap".to_owned(),
                from: String::new(),
                to: String::new(),
                offset: 0,
            }]
        );
        rest.apply(&pending[0], page(vec![hit(7, "message")], false, Some(1)));
        assert_eq!(rest.find_target.as_ref().map(|t| t.seq), Some(7));
        assert!(rest.find_reveal_pending(), "reveal owed");
        assert_eq!(rest.find_searched, "swap");
        // A reasoning hit at the matched seq is not the
        // message the snippet promised: probing continues
        // to the last page, then binary-searches.
        let mut rest = Rest::default();
        rest.jump_to_search_hit("t9", jump(900));
        let first = rest.take_pending();
        rest.apply(
            &first[0],
            page(vec![hit(1, "message"), hit(2, "message")], true, Some(1000)),
        );
        let pending = rest.take_pending();
        assert_eq!(
            pending,
            [SearchFetch::Find {
                thread_id: "t9".to_owned(),
                query: "swap".to_owned(),
                from: String::new(),
                to: String::new(),
                offset: 500,
            }],
            "last page probed second (newest snippet)"
        );
        rest.apply(
            &pending[0],
            page(
                vec![hit(800, "message"), hit(900, "reasoning")],
                false,
                Some(1000),
            ),
        );
        // Only reasoning at the matched seq and no further
        // pages: the message part is gone, so the jump
        // fails named and the first page paints.
        assert!(
            rest.notice
                .as_deref()
                .is_some_and(|n| n.contains("Couldn't jump"))
        );
        assert_eq!(rest.find.data().unwrap().hits.len(), 2);
        assert_eq!(rest.find_hits_offset, 0);
        assert!(rest.find_target.is_none());
        // Binary search: matched seq between pages.
        let mut rest = Rest::default();
        rest.jump_to_search_hit("t9", jump(450));
        let first = rest.take_pending();
        rest.apply(&first[0], page(vec![hit(1, "message")], true, Some(1000)));
        let last = rest.take_pending();
        // Total grew between probes, so the last page is
        // truncated and binary search engages (v1 order).
        rest.apply(&last[0], page(vec![hit(900, "message")], true, Some(1500)));
        let mid = rest.take_pending();
        assert_eq!(
            mid,
            [SearchFetch::Find {
                thread_id: "t9".to_owned(),
                query: "swap".to_owned(),
                from: String::new(),
                to: String::new(),
                offset: 250,
            }],
            "binary probe between ruled-out ranks"
        );
        rest.apply(
            &mid[0],
            page(
                vec![hit(450, "message"), hit(451, "message")],
                true,
                Some(1000),
            ),
        );
        assert_eq!(rest.find_hits_offset, 250);
        assert_eq!(rest.find_index, 0);
        assert_eq!(rest.find_target.as_ref().map(|t| t.seq), Some(450));
        // Stepping prev from the window start loads the page
        // before it and lands on its last new hit.
        rest.step_find(Step::Prev, 0);
        let prev = rest.take_pending();
        assert_eq!(
            prev,
            [SearchFetch::Find {
                thread_id: "t9".to_owned(),
                query: "swap".to_owned(),
                from: String::new(),
                to: String::new(),
                offset: 0,
            }]
        );
        rest.apply(
            &prev[0],
            page(vec![hit(1, "message"), hit(2, "message")], true, Some(1000)),
        );
        assert_eq!(rest.find_hits_offset, 0);
        assert_eq!(rest.find.data().unwrap().hits.len(), 4);
        assert_eq!(rest.find_index, 1, "last prepended hit active");
        // Uncounting daemon walks forward, bounded.
        let mut rest = Rest::default();
        rest.jump_to_search_hit("t9", jump(50));
        let first = rest.take_pending();
        rest.apply(&first[0], page(vec![hit(1, "message")], true, None));
        let walk = rest.take_pending();
        assert_eq!(
            walk,
            [SearchFetch::Find {
                thread_id: "t9".to_owned(),
                query: "swap".to_owned(),
                from: String::new(),
                to: String::new(),
                offset: 1,
            }]
        );
        rest.apply(&walk[0], page(vec![hit(50, "message")], false, None));
        assert_eq!(rest.find_hits_offset, 1);
        assert_eq!(rest.find_target.as_ref().map(|t| t.seq), Some(50));
        // Probe failure before any page: find failure +
        // named jump failure; criteria edit cancels probing.
        let mut rest = Rest::default();
        rest.jump_to_search_hit("t9", jump(50));
        let first = rest.take_pending();
        rest.apply(&first[0], Err("connection lost".to_owned()));
        assert_eq!(rest.find.error(), Some("connection lost"));
        assert!(rest.notice.is_some());
        let mut rest = Rest::default();
        rest.jump_to_search_hit("t9", jump(50));
        let _ = rest.take_pending();
        rest.find_query = TextEdit::new("other");
        rest.tick(1.0, Link::Online, "t9");
        assert!(rest.find_jump.is_none(), "criteria edit cancels");
        // A query the matcher cannot take fails named, no fetch.
        let mut rest = Rest::default();
        rest.jump_to_search_hit(
            "t9",
            SearchJumpTarget {
                query: "a\nb".to_owned(),
                matched_seq: 1,
                matched_item_id: "m".to_owned(),
            },
        );
        assert!(rest.take_pending().is_empty());
        assert!(rest.notice.is_some());
    }

    #[test]
    fn keyboard_entry_opens_and_steps() {
        use rune::Mods;
        let cmd = |c: char| KeyEvent {
            key: Key::Command(c),
            mods: Mods {
                cmd: true,
                ctrl: true,
                ..Mods::default()
            },
        };
        let mut s = State::default();
        let mut tx = rune::Tx::default();
        assert!(key(&mut s, &cmd('k'), &mut tx), "cmd-K consumed");
        assert!(s.rest.palette_open);
        assert_eq!(s.rest.palette_tab, PaletteTab::Active);
        // Ctrl+Tab steps tabs, clamped; Escape closes.
        let tab = KeyEvent {
            key: Key::Tab,
            mods: Mods {
                ctrl: true,
                ..Mods::default()
            },
        };
        assert!(key(&mut s, &tab, &mut tx));
        assert_eq!(s.rest.palette_tab, PaletteTab::Archived);
        assert!(key(&mut s, &tab, &mut tx));
        assert!(key(&mut s, &tab, &mut tx));
        assert_eq!(s.rest.palette_tab, PaletteTab::All, "clamped");
        let esc = KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        };
        assert!(key(&mut s, &esc, &mut tx));
        assert!(!s.rest.palette_open);
        // Cmd-F seeded (no client) opens the local fold;
        // Escape closes it. Plain typing is never consumed.
        s.rest.find_query = TextEdit::new("swap");
        assert!(key(&mut s, &cmd('f'), &mut tx));
        assert!(s.rest.find_open);
        assert_eq!(
            (s.rest.find_query.anchor, s.rest.find_query.focus),
            (0, 4),
            "open selects the query whole (v1 focusGeneration)"
        );
        // F2 yields while the find bar is open (v1).
        let f2 = KeyEvent {
            key: Key::Function(2),
            mods: Mods::default(),
        };
        assert!(!key(&mut s, &f2, &mut tx));
        assert!(s.rest.rename_thread.is_none());
        assert!(key(&mut s, &esc, &mut tx));
        assert!(!s.rest.find_open);
        // F2 renames the open thread: title seeded and
        // selected whole; a second F2 keeps the draft;
        // Escape cancels.
        assert!(key(&mut s, &f2, &mut tx));
        assert_eq!(s.rest.rename_thread, Some(s.selected));
        assert_eq!(
            (s.rest.rename_input.anchor, s.rest.rename_input.focus),
            (0, s.rest.rename_input.text.len())
        );
        s.rest.rename_input = TextEdit::new("draft name");
        assert!(key(&mut s, &f2, &mut tx));
        assert_eq!(s.rest.rename_input.text, "draft name", "draft kept");
        assert!(key(&mut s, &esc, &mut tx));
        assert!(s.rest.rename_thread.is_none(), "Escape cancels");
        // F2 yields to a focused terminal and off Home.
        s.rest.term_focused = true;
        assert!(!key(&mut s, &f2, &mut tx));
        s.rest.term_focused = false;
        s.rest.page = Page::Tasks;
        assert!(!key(&mut s, &f2, &mut tx));
        s.rest.page = Page::Home;
        let plain = KeyEvent {
            key: Key::Text("k".to_owned()),
            mods: Mods::default(),
        };
        assert!(!key(&mut s, &plain, &mut tx));
    }

    #[test]
    fn select_popover_typeahead_matches_v1() {
        use rune::Mods;
        // v1 kit Select `typeahead`: single char
        // searches after the highlight and wraps,
        // a grown prefix includes the highlight,
        // case folds, no match keeps the highlight.
        let labels = ["Alpha", "Alpine", "Beta", "alphabet"];
        assert_eq!(typeahead_hit(&labels, 0, "a"), Some(1));
        assert_eq!(typeahead_hit(&labels, 3, "a"), Some(0), "wraps");
        assert_eq!(typeahead_hit(&labels, 1, "al"), Some(1), "prefix keeps");
        assert_eq!(typeahead_hit(&labels, 0, "ALP"), Some(0));
        assert_eq!(typeahead_hit(&labels, 0, "b"), Some(2));
        assert_eq!(typeahead_hit(&labels, 0, "z"), None);
        assert_eq!(typeahead_hit(&labels, 0, ""), None);
        // Buffer: <500 ms extends, later or another
        // popover starts over (v1 `typed`).
        let mut rest = Rest::default();
        assert_eq!(rest.typeahead_query("m", 'a', 1_000), "a");
        assert_eq!(rest.typeahead_query("m", 'l', 1_499), "al");
        assert_eq!(rest.typeahead_query("m", 'b', 1_999), "b", "500 ms resets");
        assert_eq!(rest.typeahead_query("other", 'x', 2_000), "x");
        // Key path: dynamic Projects popover moves
        // the highlight, never picks; Cmd/Ctrl keys
        // are not type-ahead (v1 `printable`).
        let mut s = State::default();
        let mut tx = rune::Tx::default();
        s.settings.open = true;
        s.settings.toggle_dynamic_select_menu(
            crate::settings::SelectMenu::ProjectPick,
            vec![
                ("a".to_owned(), "Alpha".to_owned()),
                ("b".to_owned(), "Beta".to_owned()),
                ("c".to_owned(), "Alpine".to_owned()),
            ],
            0,
            String::new(),
            0.0,
        );
        let text = |t: &str, mods: Mods| KeyEvent {
            key: Key::Text(t.to_owned()),
            mods,
        };
        assert!(key(&mut s, &text("a", Mods::default()), &mut tx));
        assert_eq!(s.settings.select_active, 2, "next A after Alpha");
        assert!(s.settings.select_menu.is_some(), "type-ahead never picks");
        let _ = key(
            &mut s,
            &text(
                "b",
                Mods {
                    ctrl: true,
                    ..Mods::default()
                },
            ),
            &mut tx,
        );
        assert_eq!(s.settings.select_active, 2, "ctrl chord ignored");
        // Memory scope popover type-aheads over the
        // painted titles ("About you" first).
        s.settings.select_menu = None;
        s.settings.memory.scopes = vec![
            crate::pals_memory::ScopeInfo {
                scope: crate::pals_memory::Scope::User,
                label: "ignored".to_owned(),
                entries: 0,
                index_bytes: 0,
                enabled: true,
            },
            crate::pals_memory::ScopeInfo {
                scope: crate::pals_memory::Scope::Pal("p1".to_owned()),
                label: "Miso".to_owned(),
                entries: 0,
                index_bytes: 0,
                enabled: true,
            },
        ];
        s.settings.memory.scope_menu_open = true;
        s.settings.memory.scope_active = 0;
        assert!(key(&mut s, &text("m", Mods::default()), &mut tx));
        assert_eq!(s.settings.memory.scope_active, 1);
        assert!(s.settings.memory.scope_menu_open, "still open");
        // Static General popover type-aheads over its
        // painted labels too (r58 labels seam).
        s.settings.memory.scope_menu_open = false;
        s.settings
            .toggle_select_menu(crate::settings::SelectMenu::DefaultPermission);
        s.settings.select_active = 0;
        assert!(key(&mut s, &text("f", Mods::default()), &mut tx));
        assert_eq!(s.settings.select_active, 3, "Full access");
        assert!(s.settings.select_menu.is_some(), "never picks");
    }

    #[test]
    fn space_digit_keys_mirror_v1_cases() {
        use rune::Mods;
        // v1 spaces/keys.test.ts, case for case.
        assert_eq!(space_for_digit(1, 3), Some(0));
        assert_eq!(space_for_digit(3, 3), Some(2));
        assert_eq!(space_for_digit(5, 3), None);
        assert_eq!(space_for_digit(9, 3), Some(2));
        assert_eq!(space_for_digit(9, 12), Some(11));
        assert_eq!(space_for_digit(0, 3), None);

        let press = |digit: char, mods: Mods| KeyEvent {
            key: Key::Text(digit.to_string()),
            mods,
        };
        let ctrl = Mods {
            ctrl: true,
            ..Mods::default()
        };
        let mut s = State::default();
        s.rest.spaces = ["s1", "s2", "s3"]
            .iter()
            .enumerate()
            .map(|(index, id)| Space {
                id: (*id).to_owned(),
                name: (*id).to_owned(),
                color: "blue".to_owned(),
                is_default: index == 0,
            })
            .collect();
        s.rest.active_space = Some("s1".to_owned());
        // macOS: Ctrl+2 picks the second, Ctrl+9 the last,
        // a digit beyond the list is not consumed.
        assert!(space_key_on(&mut s, &press('2', ctrl), true));
        assert_eq!(s.rest.active_space.as_deref(), Some("s2"));
        assert!(space_key_on(&mut s, &press('9', ctrl), true));
        assert_eq!(s.rest.active_space.as_deref(), Some("s3"));
        assert!(!space_key_on(&mut s, &press('5', ctrl), true));
        assert_eq!(s.rest.active_space.as_deref(), Some("s3"));
        // Other modifiers are left alone.
        for mods in [
            Mods {
                ctrl: true,
                shift: true,
                ..Mods::default()
            },
            Mods {
                cmd: true,
                ..Mods::default()
            },
            Mods {
                ctrl: true,
                alt: true,
                ..Mods::default()
            },
            Mods::default(),
        ] {
            assert!(!space_key_on(&mut s, &press('1', mods), true));
        }
        assert_eq!(s.rest.active_space.as_deref(), Some("s3"));
        // A focused terminal keeps the keys.
        s.rest.term_focused = true;
        assert!(!space_key_on(&mut s, &press('1', ctrl), true));
        s.rest.term_focused = false;
        assert!(space_key_on(&mut s, &press('1', ctrl), true));
        assert_eq!(s.rest.active_space.as_deref(), Some("s1"));
        // One space: not ours.
        s.rest.spaces.truncate(1);
        assert!(!space_key_on(&mut s, &press('1', ctrl), true));
        // Off macOS Alt+digit picks; Ctrl+digit stays with
        // the tabs and AltGr (Ctrl+Alt) never matches.
        s.rest.spaces = ["s1", "s2", "s3"]
            .iter()
            .enumerate()
            .map(|(index, id)| Space {
                id: (*id).to_owned(),
                name: (*id).to_owned(),
                color: "blue".to_owned(),
                is_default: index == 0,
            })
            .collect();
        let alt = Mods {
            alt: true,
            ..Mods::default()
        };
        assert!(!space_key_on(&mut s, &press('2', ctrl), false));
        assert!(space_key_on(&mut s, &press('2', alt), false));
        assert_eq!(s.rest.active_space.as_deref(), Some("s2"));
        assert!(!space_key_on(
            &mut s,
            &press(
                '3',
                Mods {
                    ctrl: true,
                    alt: true,
                    ..Mods::default()
                },
            ),
            false,
        ));
        s.rest.term_focused = true;
        assert!(!space_key_on(&mut s, &press('3', alt), false));
        s.rest.term_focused = false;
        // Root entry consumes it on this platform too.
        let mut tx = rune::Tx::default();
        let mods = if crate::keybindings::is_mac() {
            ctrl
        } else {
            alt
        };
        assert!(key(&mut s, &press('3', mods), &mut tx));
        assert_eq!(s.rest.active_space.as_deref(), Some("s3"));
    }

    #[test]
    fn palette_spoken_mirrors_v1_cases() {
        // v1 paletteSpoken.test.ts, case for case.
        let empty = "No matches. Try a thread title or a project name.";
        let settled = ArchivedLoad::Settled;
        assert_eq!(palette_spoken("fix", 1, settled, empty), "1 result.");
        assert_eq!(palette_spoken("fix", 12, settled, empty), "12 results.");
        assert_eq!(palette_spoken("zzz", 0, settled, empty), empty);
        assert_eq!(
            palette_spoken("", 0, settled, "No archived threads."),
            "No archived threads."
        );
        assert_eq!(
            palette_spoken("", 0, ArchivedLoad::Loading, empty),
            "Loading archived threads."
        );
        assert_eq!(palette_spoken("", 40, settled, empty), "");
        assert_eq!(palette_spoken("  ", 40, settled, empty), "");
    }
    #[test]
    fn tasks_keyboard_moves_opens_and_menus() {
        use rune::Mods;
        let text = |t: &str| KeyEvent {
            key: Key::Text(t.to_owned()),
            mods: Mods::default(),
        };
        let plain = |key: Key| KeyEvent {
            key,
            mods: Mods::default(),
        };
        let cmd = |key: Key| KeyEvent {
            key,
            mods: Mods {
                cmd: true,
                ctrl: true,
                ..Mods::default()
            },
        };
        let mut s = State::default();
        let mut tx = rune::Tx::default();
        s.rest.seed_scene();
        // Off the tasks page the keys are not ours.
        assert!(!key(&mut s, &text("j"), &mut tx));
        s.rest.page = Page::Tasks;
        // Sequence is painted order: Running, NeedsReview,
        // Todo, Todo, Inbox (Done collapsed out).
        assert_eq!(task_sequence(&s), vec![0, 1, 2, 3, 4]);
        assert!(key(&mut s, &text("j"), &mut tx));
        assert_eq!(s.rest.task_focused, Some(0), "down from none: first");
        assert!(key(&mut s, &plain(Key::Down), &mut tx));
        assert_eq!(s.rest.task_focused, Some(1));
        assert!(key(&mut s, &text("k"), &mut tx));
        assert_eq!(s.rest.task_focused, Some(0));
        assert!(key(&mut s, &text("k"), &mut tx));
        assert_eq!(s.rest.task_focused, Some(0), "clamped at the top");
        // Enter opens; j in the detail opens the next task.
        assert!(key(&mut s, &plain(Key::Enter), &mut tx));
        assert_eq!(s.rest.task_open, Some(0));
        assert!(key(&mut s, &text("j"), &mut tx));
        assert_eq!(s.rest.task_open, Some(1));
        // S opens the status menu, P switches to priority,
        // Esc closes it; neither mutates by itself.
        let (status, priority) = (s.rest.tasks[1].status, s.rest.tasks[1].priority);
        assert!(key(&mut s, &text("s"), &mut tx));
        assert_eq!(s.rest.task_menu, Some(TaskMenu::Status));
        assert!(key(&mut s, &text("p"), &mut tx));
        assert_eq!(s.rest.task_menu, Some(TaskMenu::Priority));
        assert!(key(&mut s, &plain(Key::Escape), &mut tx));
        assert_eq!(s.rest.task_menu, None);
        assert_eq!(
            (s.rest.tasks[1].status, s.rest.tasks[1].priority),
            (status, priority)
        );
        // Esc leaves the detail, focus kept; Esc again clears it.
        assert!(key(&mut s, &plain(Key::Escape), &mut tx));
        assert_eq!(s.rest.task_open, None);
        assert_eq!(s.rest.task_focused, Some(1));
        assert!(key(&mut s, &plain(Key::Escape), &mut tx));
        assert_eq!(s.rest.task_focused, None);
        // Up from no focus lands on the last painted row.
        assert!(key(&mut s, &plain(Key::Up), &mut tx));
        assert_eq!(s.rest.task_focused, Some(4));
        // Typing in a tasks field yields plain keys.
        s.rest.task_typing = true;
        assert!(!key(&mut s, &text("j"), &mut tx));
        assert_eq!(s.rest.task_focused, Some(4));
        s.rest.task_typing = false;
        // C and Cmd+N open quick-add; plain keys then yield.
        assert!(key(&mut s, &text("c"), &mut tx));
        assert!(s.rest.task_quick_open);
        assert!(!key(&mut s, &text("j"), &mut tx));
        s.rest.task_quick_open = false;
        assert!(key(&mut s, &cmd(Key::Command('n')), &mut tx));
        assert!(s.rest.task_quick_open);
        s.rest.task_quick_open = false;
        // Cmd+Enter opens the detail with the run composer.
        assert!(key(&mut s, &cmd(Key::Enter), &mut tx));
        assert_eq!(s.rest.task_open, Some(4));
        assert!(s.rest.task_run_open.is_some());
        // Cmd+Backspace asks the delete confirm for it.
        s.rest.task_run_open = None;
        assert!(key(&mut s, &cmd(Key::Backspace), &mut tx));
        assert!(matches!(
            s.rest.dialog,
            Some(Dialog::Confirm {
                drop_task: Some(4),
                ..
            })
        ));
        s.rest.dialog = None;
        s.rest.task_open = None;
        // Board: sequence is columns left to right, arrows cross.
        s.rest.task_view = TaskView::Board;
        s.rest.task_focused = Some(4);
        assert_eq!(task_sequence(&s)[0], 4, "Inbox column first");
        assert!(key(&mut s, &plain(Key::Right), &mut tx));
        assert_eq!(
            s.rest.tasks[s.rest.task_focused.unwrap()].status,
            TaskStatus::Todo
        );
        assert!(key(&mut s, &plain(Key::Left), &mut tx));
        assert_eq!(s.rest.task_focused, Some(4));
    }

    #[test]
    fn tasks_selection_batch_menus_and_delete() {
        use rune::Mods;
        let text = |t: &str| KeyEvent {
            key: Key::Text(t.to_owned()),
            mods: Mods::default(),
        };
        let mut s = State::default();
        let mut tx = rune::Tx::default();
        s.rest.seed_scene();
        s.rest.page = Page::Tasks;
        // x toggles the focused row; Shift+j range-picks.
        s.rest.task_focused = Some(0);
        assert!(key(&mut s, &text("x"), &mut tx));
        assert_eq!(selected_task_indices(&s), vec![0]);
        let shift_j = KeyEvent {
            key: Key::Text("J".to_owned()),
            mods: Mods::SHIFT,
        };
        assert!(key(&mut s, &shift_j, &mut tx));
        assert_eq!(selected_task_indices(&s), vec![0, 1]);
        assert!(key(&mut s, &shift_j, &mut tx));
        assert_eq!(selected_task_indices(&s), vec![0, 1, 2]);
        // Batch status/priority apply to the selection only.
        let targets = selected_task_indices(&s);
        set_task_status_many(&mut s, &targets, TaskStatus::Todo);
        assert!(
            s.rest.tasks[..3]
                .iter()
                .all(|t| t.status == TaskStatus::Todo)
        );
        assert_eq!(s.rest.tasks[3].status, TaskStatus::Todo);
        set_task_priority_many(&mut s, &targets, 1);
        assert!(s.rest.tasks[..3].iter().all(|t| t.priority == 1));
        // Esc clears selection before focus.
        assert!(key(
            &mut s,
            &KeyEvent {
                key: Key::Escape,
                mods: Mods::default()
            },
            &mut tx
        ));
        assert!(s.rest.task_selected.is_empty());
        assert!(s.rest.task_focused.is_some());
        // Cmd+A selects the painted sequence (Done collapsed out).
        let cmd_a = KeyEvent {
            key: Key::Command('a'),
            mods: Mods {
                cmd: true,
                ctrl: true,
                ..Mods::default()
            },
        };
        assert!(key(&mut s, &cmd_a, &mut tx));
        assert_eq!(selected_task_indices(&s), task_sequence(&s));
        // Cmd+Backspace deletes the selection at once (seeded).
        let before = s.rest.tasks.len();
        let cmd_bs = KeyEvent {
            key: Key::Backspace,
            mods: Mods {
                cmd: true,
                ctrl: true,
                ..Mods::default()
            },
        };
        assert!(key(&mut s, &cmd_bs, &mut tx));
        assert_eq!(s.rest.tasks.len(), before - 5);
        assert!(s.rest.task_selected.is_empty());
        assert!(s.rest.dialog.is_none(), "no confirm for a selection");
        // Live batch: one update/delete call per row queued.
        let mut live = State::default();
        live.rest.page = Page::Tasks;
        live.rest.apply_task_list(
            vec![
                live_task("k1", 1, "2026-12-09T10:00:00Z"),
                live_task("k2", 1, "2026-12-09T10:00:00Z"),
            ],
            None,
        );
        live.rest.task_selected = vec!["k1".to_owned(), "k2".to_owned()];
        let targets = selected_task_indices(&live);
        set_task_priority_many(&mut live, &targets, 2);
        delete_tasks_many(&mut live, &targets);
        assert_eq!(
            live.rest.task_outbox,
            vec![
                TaskCall::SetPriority {
                    id: "k1".to_owned(),
                    priority: 2
                },
                TaskCall::SetPriority {
                    id: "k2".to_owned(),
                    priority: 2
                },
                TaskCall::Delete {
                    id: "k1".to_owned()
                },
                TaskCall::Delete {
                    id: "k2".to_owned()
                },
            ]
        );
        // Both delete settles land under one Undo list.
        for id in ["k1", "k2"] {
            live.rest
                .apply_task_settled(&TaskCall::Delete { id: id.to_owned() }, None, None);
        }
        assert!(live.rest.tasks.is_empty());
        assert_eq!(
            live.rest.task_deleted,
            vec!["k1".to_owned(), "k2".to_owned()]
        );
    }

    #[test]
    fn task_drag_reorder_status_send_and_pick() {
        use rune::Mods;
        // Seeded layout: Running 0-81, NeedsReview 81-171,
        // Todo 171-301 (BET-7 221, BET-6 261), Inbox
        // 301-391, Done header 391-441.
        let mut s = State::default();
        s.rest.seed_scene();
        s.rest.page = Page::Tasks;
        // Under the 5px threshold nothing lifts or suppresses.
        begin_task_drag(&mut s, 3, 20.0);
        track_task_drag(&mut s, 0.0, 3.0);
        assert!(!s.rest.task_drag.as_ref().unwrap().active);
        end_task_drag(&mut s, crate::pals_ui::DragEnd::Commit);
        assert!(s.rest.task_drag_suppress.is_none());
        // BET-6 up before BET-7: seeded reorder in place.
        begin_task_drag(&mut s, 3, 20.0);
        track_task_drag(&mut s, 0.0, -50.0);
        let drag = s.rest.task_drag.as_ref().unwrap();
        assert!(drag.active);
        assert_eq!(
            drag.target,
            Some(TaskDrop {
                status: TaskStatus::Todo,
                before: Some("BET-7".to_owned()),
                action: TaskDropAction::Move,
            })
        );
        end_task_drag(&mut s, crate::pals_ui::DragEnd::Commit);
        assert_eq!(s.rest.tasks[2].key, "BET-6");
        assert_eq!(s.rest.tasks[3].key, "BET-7");
        assert!(s.rest.task_outbox.is_empty(), "seeded never dials");
        // The release press is eaten once, then plain opens.
        press_task_row(&mut s, 2, Mods::default());
        assert!(s.rest.task_open.is_none(), "drop press eaten");
        press_task_row(&mut s, 2, Mods::default());
        assert_eq!(s.rest.task_open, Some(2));
        s.rest.task_open = None;
        // GAM-3 (Inbox) onto Todo's tail: status + end slot.
        begin_task_drag(&mut s, 4, 20.0);
        track_task_drag(&mut s, 0.0, -80.0);
        end_task_drag(&mut s, crate::pals_ui::DragEnd::Commit);
        let gam = s.rest.tasks.iter().find(|t| t.key == "GAM-3").unwrap();
        assert_eq!(gam.status, TaskStatus::Todo);
        assert_eq!(s.rest.tasks[4].key, "GAM-3", "after the Todo rows");
        // Onto Done's header: move, no before (rank dead).
        begin_task_drag(&mut s, 2, 20.0);
        track_task_drag(&mut s, 0.0, 130.0);
        assert_eq!(
            s.rest.task_drag.as_ref().unwrap().target,
            Some(TaskDrop {
                status: TaskStatus::Done,
                before: None,
                action: TaskDropAction::Move,
            })
        );
        // Escape cancels: nothing lands.
        let mut tx = rune::Tx::default();
        assert!(key(
            &mut s,
            &KeyEvent {
                key: Key::Escape,
                mods: Mods::default()
            },
            &mut tx
        ));
        assert!(s.rest.task_drag.is_none());
        assert_eq!(s.rest.tasks[2].status, TaskStatus::Todo);
        // Onto Running: Send opens the run composer.
        begin_task_drag(&mut s, 2, 20.0);
        track_task_drag(&mut s, 0.0, -200.0);
        assert_eq!(
            s.rest
                .task_drag
                .as_ref()
                .unwrap()
                .target
                .as_ref()
                .unwrap()
                .action,
            TaskDropAction::Send
        );
        end_task_drag(&mut s, crate::pals_ui::DragEnd::Commit);
        assert_eq!(s.rest.task_open, Some(2));
        assert!(s.rest.task_run_open.is_some());
        s.rest.task_open = None;
        s.rest.task_run_open = None;
        // Onto Needs review: cannot drop, nothing changes.
        begin_task_drag(&mut s, 2, 20.0);
        track_task_drag(&mut s, 0.0, -110.0);
        assert_eq!(
            s.rest
                .task_drag
                .as_ref()
                .unwrap()
                .target
                .as_ref()
                .unwrap()
                .action,
            TaskDropAction::None
        );
        end_task_drag(&mut s, crate::pals_ui::DragEnd::Commit);
        assert_eq!(s.rest.tasks[2].status, TaskStatus::Todo);
        assert!(s.rest.task_run_open.is_none());
        // Cmd-click toggles the pick, Shift-click ranges.
        s.rest.task_drag_suppress = None;
        press_task_row(
            &mut s,
            2,
            Mods {
                cmd: true,
                ..Mods::default()
            },
        );
        assert_eq!(selected_task_indices(&s), vec![2]);
        assert!(s.rest.task_open.is_none());
        press_task_row(&mut s, 4, Mods::SHIFT);
        assert_eq!(selected_task_indices(&s), vec![2, 3, 4]);

        // Live: home slot sends nothing; a real move queues
        // one update and the settle repositions the vec.
        let mut live = State::default();
        live.rest.page = Page::Tasks;
        let rows: Vec<Task> = ["k1", "k2", "k3"]
            .iter()
            .map(|id| {
                let mut task = live_task(id, 1, "2026-12-09T10:00:00Z");
                task.key = id.to_uppercase();
                task.status = TaskStatus::Todo;
                task
            })
            .collect();
        live.rest.apply_task_list(rows, None);
        begin_task_drag(&mut live, 1, 20.0);
        track_task_drag(&mut live, 0.0, 10.0);
        end_task_drag(&mut live, crate::pals_ui::DragEnd::Commit);
        assert!(live.rest.task_outbox.is_empty(), "home slot is a no-op");
        begin_task_drag(&mut live, 1, 20.0);
        track_task_drag(&mut live, 0.0, -50.0);
        end_task_drag(&mut live, crate::pals_ui::DragEnd::Commit);
        assert_eq!(
            live.rest.task_outbox,
            vec![TaskCall::Move {
                id: "k2".to_owned(),
                status: TaskStatus::Todo,
                before_id: Some("k1".to_owned()),
            }]
        );
        assert_eq!(live.rest.tasks[0].id, "k1", "nothing paints before settle");
        let call = live.rest.task_outbox.remove(0);
        let mut moved = live_task("k2", 2, "2026-12-09T11:00:00Z");
        moved.key = "K2".to_owned();
        moved.status = TaskStatus::Todo;
        moved.rank = -1024.0;
        live.rest.apply_task_settled(&call, Some(moved), None);
        assert_eq!(
            live.rest
                .tasks
                .iter()
                .map(|t| t.id.as_str())
                .collect::<Vec<_>>(),
            ["k2", "k1", "k3"]
        );
        // Failure names the save, order untouched.
        live.rest.apply_task_failed(
            &TaskCall::Move {
                id: "k2".to_owned(),
                status: TaskStatus::Done,
                before_id: None,
            },
            TaskFailure::from("boom"),
        );
        assert!(
            live.rest
                .task_problem
                .as_deref()
                .unwrap()
                .contains("save the task")
        );
        assert_eq!(live.rest.tasks[0].id, "k2");
    }

    #[test]
    fn task_batch_composer_opens_submits_and_settles() {
        let mut s = State::default();
        s.rest.page = Page::Tasks;
        let mut k1 = live_task("k1", 1, "2026-12-09T10:00:00Z");
        k1.key = "TSK-1".to_owned();
        k1.project_id = "p1".to_owned();
        k1.note_ids = vec!["n1".to_owned()];
        let mut k2 = live_task("k2", 1, "2026-12-09T10:00:00Z");
        k2.key = "TSK-2".to_owned();
        k2.project_id = "p2".to_owned();
        k2.note_ids = vec!["n1".to_owned(), "n2".to_owned()];
        s.rest.apply_task_list(vec![k1, k2], None);
        s.rest.task_selected = vec!["k1".to_owned(), "k2".to_owned()];
        // Open on the selection: batch composer, separate
        // mode, fresh draft. Reopen of the same set keeps
        // the draft (v1 draft key).
        open_task_composer(&mut s, vec!["k1".to_owned(), "k2".to_owned()]);
        assert_eq!(s.rest.task_run_batch, ["k1", "k2"]);
        assert!(!s.rest.task_run_combined);
        s.rest.task_run_draft = TextEdit::new("do both");
        open_task_composer(&mut s, vec!["k1".to_owned(), "k2".to_owned()]);
        assert_eq!(s.rest.task_run_draft.text, "do both");
        // Combined across projects refuses in v1's words,
        // nothing queued, composer + draft kept.
        s.rest.task_run_combined = true;
        submit_task_batch(&mut s);
        assert!(s.rest.task_outbox.is_empty());
        assert!(
            s.rest
                .task_problem
                .as_deref()
                .unwrap()
                .contains("same project")
        );
        assert_eq!(s.rest.task_run_draft.text, "do both");
        // Separate submits one send_batch: ids in order,
        // notes unioned deduped.
        s.rest.task_run_combined = false;
        submit_task_batch(&mut s);
        assert!(s.rest.task_run_busy);
        assert_eq!(s.rest.task_outbox.len(), 1, "one send_batch queued");
        assert!(matches!(s.rest.task_outbox[0], TaskCall::SendBatch { .. }));
        if let TaskCall::SendBatch {
            ids,
            combined,
            prompt,
            note_ids,
            ..
        } = &s.rest.task_outbox[0]
        {
            assert_eq!(ids, &["k1".to_owned(), "k2".to_owned()]);
            assert!(!combined);
            assert_eq!(prompt, "do both");
            assert_eq!(note_ids, &["n1".to_owned(), "n2".to_owned()]);
        }
        // Settle: started upserts, skipped stays selected,
        // composer closes, v1 toast copy as the notice.
        let call = s.rest.task_outbox.remove(0);
        let mut started = live_task("k1", 2, "2026-12-09T11:00:00Z");
        started.key = "TSK-1".to_owned();
        started.status = TaskStatus::Running;
        s.rest.apply_task_settled(
            &call,
            None,
            Some(TaskBatchSettle {
                started: vec![started],
                skipped: vec![("k2".to_owned(), "already running".to_owned())],
            }),
        );
        assert_eq!(s.rest.tasks[0].status, TaskStatus::Running);
        assert_eq!(s.rest.task_selected, ["k2"]);
        assert!(s.rest.task_run_batch.is_empty() && !s.rest.task_run_busy);
        assert_eq!(s.rest.task_run_draft.text, "");
        assert_eq!(
            s.rest.notice.as_deref(),
            Some("1 tasks started · TSK-2: already running")
        );
        // Removing a task drops it from batch + selection;
        // removing the last closes the composer (v1
        // removeFromRun).
        s.rest.task_selected = vec!["k1".to_owned(), "k2".to_owned()];
        open_task_composer(&mut s, vec!["k1".to_owned(), "k2".to_owned()]);
        remove_from_task_batch(&mut s, "k1");
        assert_eq!(s.rest.task_run_batch, ["k2"]);
        assert_eq!(s.rest.task_selected, ["k2"]);
        remove_from_task_batch(&mut s, "k2");
        assert!(s.rest.task_run_batch.is_empty());
        assert!(s.rest.task_selected.is_empty());
        // Failure keeps composer + draft, names the action.
        open_task_composer(&mut s, vec!["k1".to_owned(), "k2".to_owned()]);
        s.rest.task_run_draft = TextEdit::new("retry");
        s.rest.task_run_busy = true;
        s.rest.apply_task_failed(
            &TaskCall::SendBatch {
                ids: vec!["k1".to_owned(), "k2".to_owned()],
                combined: false,
                provider_kind: "codex".to_owned(),
                provider_instance: "default".to_owned(),
                model: None,
                effort: None,
                permission_mode: "supervised".to_owned(),
                use_worktree: false,
                base_branch: None,
                project_id: None,
                prompt: "retry".to_owned(),
                note_ids: Vec::new(),
                prefs_key: "global".to_owned(),
                prefs: TaskSendPrefs::default(),
            },
            "No tasks started.".into(),
        );
        assert!(!s.rest.task_run_busy);
        assert_eq!(s.rest.task_run_batch, ["k1", "k2"]);
        assert_eq!(s.rest.task_run_draft.text, "retry");
        assert!(
            s.rest
                .task_problem
                .as_deref()
                .unwrap()
                .contains("send the tasks to an agent")
        );
    }

    #[test]
    fn task_batch_chip_menus_toggle_pick_and_keep_open() {
        use rune::Mods;
        let mut s = State::default();
        s.rest.page = Page::Tasks;
        let mut k1 = live_task("k1", 1, "2026-12-09T10:00:00Z");
        k1.key = "TSK-1".to_owned();
        let mut k2 = live_task("k2", 1, "2026-12-09T10:00:00Z");
        k2.key = "TSK-2".to_owned();
        s.rest.apply_task_list(vec![k1, k2], None);
        open_task_composer(&mut s, vec!["k1".to_owned(), "k2".to_owned()]);
        assert_eq!(s.rest.task_batch_chip, None);
        // Chip press toggles; the sibling chip replaces.
        toggle_task_batch_chip(&mut s, TaskBatchChip::Tasks);
        assert_eq!(s.rest.task_batch_chip, Some(TaskBatchChip::Tasks));
        toggle_task_batch_chip(&mut s, TaskBatchChip::Mode);
        assert_eq!(s.rest.task_batch_chip, Some(TaskBatchChip::Mode));
        toggle_task_batch_chip(&mut s, TaskBatchChip::Mode);
        assert_eq!(s.rest.task_batch_chip, None);
        // Mode pick sets and closes (v1 PickerItem).
        toggle_task_batch_chip(&mut s, TaskBatchChip::Mode);
        pick_task_batch_mode(&mut s, TaskBatchMode::Combined);
        assert!(s.rest.task_run_combined);
        assert_eq!(s.rest.task_batch_chip, None);
        // Escape closes the menu only, composer stays.
        toggle_task_batch_chip(&mut s, TaskBatchChip::Tasks);
        let esc = KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        };
        assert!(tasks_key(&mut s, &esc));
        assert_eq!(s.rest.task_batch_chip, None);
        assert_eq!(s.rest.task_run_batch, ["k1", "k2"]);
        // Removal keeps the tasks menu open (keepOpen);
        // removing the last closes composer + menu.
        toggle_task_batch_chip(&mut s, TaskBatchChip::Tasks);
        remove_from_task_batch(&mut s, "k1");
        assert_eq!(s.rest.task_batch_chip, Some(TaskBatchChip::Tasks));
        remove_from_task_batch(&mut s, "k2");
        assert_eq!(s.rest.task_batch_chip, None);
        assert!(s.rest.task_run_batch.is_empty());
    }

    #[test]
    fn task_tray_picks_resolve_and_send_prefs_persist() {
        use crate::daemon::{ModelRow, ProviderRow};
        // Prefs file: per-project entries coexist, junk
        // fields read as unset (v1 load/save record).
        let root =
            std::env::temp_dir().join(format!("koko-rune-send-prefs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let saved = TaskSendPrefs {
            provider: Some(("codex".to_owned(), "work".to_owned())),
            model: Some("gpt-x".to_owned()),
            effort: Some("high".to_owned()),
            permission: Some("auto".to_owned()),
            use_worktree: Some(false),
            base_branch: Some("main".to_owned()),
        };
        save_task_send_prefs(&root, "p1", &saved).unwrap();
        save_task_send_prefs(&root, "global", &TaskSendPrefs::default()).unwrap();
        assert_eq!(load_task_send_prefs(&root, "p1"), saved);
        assert_eq!(
            load_task_send_prefs(&root, "missing"),
            TaskSendPrefs::default()
        );
        std::fs::write(
            root.join("task-send-prefs.json"),
            "{\"p1\":{\"provider\":{\"kind\":\" codex \"},\"model\":7,\"permissionMode\":\"bogus\",\"useWorktree\":\"yes\"}}",
        )
        .unwrap();
        let junk = load_task_send_prefs(&root, "p1");
        assert_eq!(
            junk.provider,
            Some(("codex".to_owned(), "default".to_owned()))
        );
        assert_eq!(junk.model, None);
        assert_eq!(junk.permission, None);
        assert_eq!(junk.use_worktree, None);
        let _ = std::fs::remove_dir_all(&root);

        // Tray resolution against a catalog + git project.
        let mut s = State::default();
        s.rest.page = Page::Tasks;
        s.projects[0].id = "p1".to_owned();
        s.projects[0].is_git = true;
        s.projects[1].id = "p2".to_owned();
        let provider = |kind: &str, models: Vec<ModelRow>| ProviderRow {
            kind: kind.to_owned(),
            display_name: kind.to_owned(),
            available: true,
            unavailable_reason: None,
            version: None,
            binary_path: None,
            supported_efforts: Vec::new(),
            models,
            instances: vec!["default".to_owned()],
        };
        let model = |id: &str| ModelRow {
            id: id.to_owned(),
            display_name: id.to_owned(),
            description: String::new(),
            efforts: Vec::new(),
            provider: None,
            default_effort: Some("high".to_owned()),
            is_default: false,
        };
        s.catalog = vec![
            provider("codex", vec![model("gpt-x"), model("gpt-y")]),
            provider("antigravity", Vec::new()),
        ];
        s.agent = 0;
        let mut task = live_task("k1", 1, "2026-12-09T10:00:00Z");
        task.project_id = "p1".to_owned();
        s.rest.apply_task_list(vec![task], None);
        open_task_run(&mut s, 0);
        assert_eq!(s.rest.task_send_project, "p1", "own project seeds tray");
        // Open loaded any real saved prefs; pin the
        // defaults this test resolves against.
        s.rest.task_send_choices = TaskSendPrefs::default();
        // Defaults: fallback provider, worktree on (git).
        let resolved = resolve_task_send(&s, &[]).unwrap();
        assert_eq!(resolved.provider_kind, "codex");
        assert!(resolved.use_worktree);
        assert_eq!(resolved.prefs_key, "p1");
        // Model cycle: Default -> gpt-x (effort rides) -> gpt-y -> Default.
        cycle_task_send_model(&mut s);
        assert_eq!(s.rest.task_send_choices.model.as_deref(), Some("gpt-x"));
        assert_eq!(s.rest.task_send_choices.effort.as_deref(), Some("high"));
        cycle_task_send_model(&mut s);
        assert_eq!(s.rest.task_send_choices.model.as_deref(), Some("gpt-y"));
        cycle_task_send_model(&mut s);
        assert_eq!(s.rest.task_send_choices.model, None);
        // Permission cycle + worktree toggle feed the send.
        cycle_task_send_permission(&mut s);
        toggle_task_send_worktree(&mut s);
        s.rest.task_run_draft = TextEdit::new("go");
        submit_task_run(&mut s, 0);
        let (provider_kind, permission_mode, use_worktree, prefs) = match &s.rest.task_outbox[0] {
            TaskCall::Send {
                provider_kind,
                permission_mode,
                use_worktree,
                prefs,
                ..
            } => (
                provider_kind.clone(),
                permission_mode.clone(),
                *use_worktree,
                prefs.clone(),
            ),
            _ => (String::new(), String::new(), true, TaskSendPrefs::default()),
        };
        assert_eq!(provider_kind, "codex", "send queued");
        assert_eq!(permission_mode, "accept-edits");
        assert!(!use_worktree);
        assert_eq!(prefs.permission.as_deref(), Some("accept-edits"));
        assert_eq!(
            prefs.provider,
            Some(("codex".to_owned(), "default".to_owned())),
            "snapshot carries resolved provider (v1 save)"
        );
        // Antigravity locks permission to full-access and
        // its chip is inert; a saved-but-unavailable kind
        // falls back instead of sending a dead provider.
        s.rest.task_outbox.clear();
        s.rest.task_run_busy = false;
        cycle_task_send_provider(&mut s);
        assert_eq!(
            s.rest.task_send_choices.provider.as_ref().unwrap().0,
            "antigravity"
        );
        let resolved = resolve_task_send(&s, &[]).unwrap();
        assert_eq!(resolved.permission_mode, "full-access");
        cycle_task_send_permission(&mut s);
        assert_eq!(
            resolve_task_send(&s, &[]).unwrap().permission_mode,
            "full-access"
        );
        s.rest.task_send_choices.provider = Some(("gone".to_owned(), "default".to_owned()));
        assert_eq!(
            resolve_task_send(&s, &[]).unwrap().provider_kind,
            "codex",
            "unavailable saved kind falls back"
        );
        // Global task with no tray project refuses in v1's
        // words; project cycle moves the pick + choices key.
        s.rest.task_send_project = String::new();
        let mut global = s.rest.tasks[0].clone();
        global.project_id = String::new();
        let global = [global];
        assert_eq!(
            resolve_task_send(&s, &global).err(),
            Some("Choose a project to run these tasks in.")
        );
        cycle_task_send_project(&mut s);
        assert_eq!(s.rest.task_send_project, "p1");
        cycle_task_send_project(&mut s);
        assert_eq!(s.rest.task_send_project, "p2");
        assert!(
            !resolve_task_send(&s, &global).unwrap().use_worktree,
            "non-git project never worktrees"
        );
    }

    #[test]
    fn terminal_header_collapse_keeps_shell_close_kills_it() {
        use crate::terminal::{In, Info, Out};
        let info = |id: &str| Info {
            id: id.to_owned(),
            thread_id: Some("t1".to_owned()),
            cwd: "/home/grope/koko".to_owned(),
            cols: 69,
            rows: 24,
            title: "zsh".to_owned(),
            alive: true,
            exit_code: None,
        };
        let mut s = State::default();
        s.rest.terminal_open = true;
        s.rest.term.open(Some("t1".to_owned()));
        s.rest
            .term
            .apply(In::Listed(Ok(vec![info("term-1"), info("term-2")])));
        s.rest.term.outbox.clear();
        // Collapse (v1 dock-collapse): pane hides, both
        // shells live, nothing queued, no closed tab.
        collapse_terminal_pane(&mut s);
        assert!(!s.rest.terminal_open);
        assert_eq!(s.rest.term.sessions.len(), 2);
        assert!(s.rest.term.outbox.is_empty());
        assert!(s.rest.closed_pane.is_none());
        // Header ✕ (v1 dock-tab close): active shell
        // closes with the tab, pane hides, the other
        // session stays listed as the fallback, and no
        // fresh shell is created (that is the per-tab ✕).
        s.rest.terminal_open = true;
        close_terminal_pane(&mut s);
        assert!(!s.rest.terminal_open);
        assert_eq!(s.rest.term.sessions.len(), 1);
        assert_eq!(s.rest.term.active.as_deref(), Some("term-2"));
        assert_eq!(
            s.rest.term.outbox,
            [Out::Close {
                terminal_id: "term-1".to_owned()
            }]
        );
        assert!(matches!(s.rest.closed_pane, Some(ClosedPane::Terminal)));
    }

    #[test]
    fn terminal_pane_keys_reach_daemon_and_history_wires() {
        use crate::terminal::{HistoryEntry, HistoryPage, HistoryPick, In, Info, Out};
        use rune::Mods;
        let ev = |key: Key, mods: Mods| KeyEvent { key, mods };
        let ctrl = Mods {
            ctrl: true,
            cmd: true,
            ..Mods::default()
        };
        let mut s = State::default();
        let mut tx = rune::Tx::default();
        s.rest.terminal_open = true;
        s.rest.term.open(Some("t1".to_owned()));
        s.rest.term.apply(In::Listed(Ok(vec![Info {
            id: "term-1".to_owned(),
            thread_id: Some("t1".to_owned()),
            cwd: "/home/grope/koko".to_owned(),
            cols: 69,
            rows: 24,
            title: "zsh".to_owned(),
            alive: true,
            exit_code: None,
        }])));
        s.rest.term.outbox.clear();
        let sent = |s: &State| -> Vec<u8> {
            s.rest
                .term
                .outbox
                .iter()
                .flat_map(|out| match out {
                    Out::Input { bytes, .. } => bytes.clone(),
                    _ => Vec::new(),
                })
                .collect()
        };
        // Raw keys from the pane: Ctrl-C/D/Z, arrow, Tab,
        // text, Backspace queue their xterm bytes in order.
        for event in [
            ev(Key::Command('c'), ctrl),
            ev(Key::Command('d'), ctrl),
            ev(Key::Command('z'), ctrl),
            ev(Key::Up, Mods::default()),
            ev(Key::Tab, Mods::default()),
            ev(Key::Text("x".to_owned()), Mods::default()),
            ev(Key::Backspace, Mods::default()),
        ] {
            assert!(terminal_key(&mut s, &event, &mut tx), "{event:?}");
        }
        assert_eq!(sent(&s), b"\x03\x04\x1a\x1b[A\tx\x7f");
        // Shift+PageUp is viewport scroll, not shell input.
        s.rest.term.outbox.clear();
        assert!(!terminal_key(
            &mut s,
            &ev(Key::PageUp, Mods::SHIFT),
            &mut tx
        ));
        assert!(s.rest.term.outbox.is_empty());
        // Plain Ctrl+V belongs to the shell; the shifted
        // chord is paste. History chord opens the panel.
        assert_eq!(terminal_command(&ev(Key::Command('v'), ctrl)), None);
        let shifted = if cfg!(target_os = "macos") {
            Mods {
                logo: true,
                cmd: true,
                shift: true,
                ..Mods::default()
            }
        } else {
            Mods {
                shift: true,
                ..ctrl
            }
        };
        assert_eq!(
            terminal_command(&ev(Key::Command('v'), shifted)),
            Some(TermCommand::Paste)
        );
        assert_eq!(
            terminal_command(&ev(Key::End, shifted)),
            Some(TermCommand::Latest)
        );
        assert!(terminal_key(
            &mut s,
            &ev(Key::Command('h'), shifted),
            &mut tx
        ));
        assert!(s.rest.term_history_open);
        assert_eq!(
            s.rest.term.outbox.last().map(Out::call),
            Some((
                "terminals.history.list",
                serde_json::json!({
                    "thread_id": "t1", "failures_only": false, "limit": 100
                })
            ))
        );
        // Answer folds; ↑↓ move, Shift+Enter runs + closes.
        let entry = |command: &str| HistoryEntry {
            terminal_id: "term-1".to_owned(),
            command: command.to_owned(),
            display_command: command.to_owned(),
            exit_code: Some(0),
            project_name: Some("koko".to_owned()),
            cwd: "/home/grope/koko".to_owned(),
            secret_like: false,
            started_at: "2026-12-23T00:00:00Z".to_owned(),
            finished: true,
        };
        s.rest.term.apply(In::History(Ok(HistoryPage {
            entries: vec![entry("git status"), entry("cargo test")],
            total: 2,
            cap: 500,
        })));
        assert!(term_history_key(
            &mut s,
            &ev(Key::Down, Mods::default()),
            &mut tx
        ));
        assert_eq!(s.rest.term.history_index, 1);
        assert!(term_history_key(
            &mut s,
            &ev(Key::Up, Mods::default()),
            &mut tx
        ));
        assert_eq!(s.rest.term.history_index, 0);
        s.rest.term.outbox.clear();
        assert!(term_history_key(
            &mut s,
            &ev(Key::Enter, Mods::SHIFT),
            &mut tx
        ));
        assert_eq!(sent(&s), b"git status\r");
        assert!(!s.rest.term_history_open, "pick closes the panel");
        // Search debounces 120 ms in tick, then asks.
        open_term_history(&mut s, &mut tx);
        s.rest.term.outbox.clear();
        s.rest.term_history_query = TextEdit::new("git");
        s.rest.tick(10.0, Link::Online, "t1");
        s.rest.tick(10.05, Link::Online, "t1");
        assert!(s.rest.term.outbox.is_empty(), "still debouncing");
        s.rest.tick(10.13, Link::Online, "t1");
        assert_eq!(
            s.rest.term.outbox.last().map(Out::call),
            Some((
                "terminals.history.list",
                serde_json::json!({
                    "thread_id": "t1", "query": "git",
                    "failures_only": false, "limit": 100
                })
            ))
        );
        // Scope toggle carries the typed query in one ask;
        // Escape closes; insert sends no newline.
        s.rest.term_history_query = TextEdit::new("ls");
        sync_term_history_query(&mut s);
        s.rest.term.toggle_history_scope();
        assert_eq!(
            s.rest.term.outbox.last().map(Out::call),
            Some((
                "terminals.history.list",
                serde_json::json!({
                    "query": "ls", "failures_only": false, "limit": 100
                })
            ))
        );
        s.rest.term.outbox.clear();
        pick_term_history(&mut s, 1, HistoryPick::Insert, &mut tx);
        assert_eq!(sent(&s), b"cargo test");
        assert!(!s.rest.term_history_open);
        // Root palette chords yield while the screen holds
        // focus, and work again once it blurs.
        s.rest.term_focused = true;
        assert!(!key(&mut s, &ev(Key::Command('c'), shifted), &mut tx));
        assert!(!key(&mut s, &ev(Key::Left, Mods::ALT), &mut tx));
        s.rest.term_focused = false;
        assert!(key(&mut s, &ev(Key::Left, Mods::ALT), &mut tx));
        // A stranded typed line runs on Enter, box clears.
        s.rest.term.outbox.clear();
        s.rest.term_input = TextEdit::new("ls -la");
        assert!(terminal_key(
            &mut s,
            &ev(Key::Enter, Mods::default()),
            &mut tx
        ));
        assert_eq!(sent(&s), b"ls -la\r");
        assert!(s.rest.term_input.text.is_empty());
        // Exited session swallows shell keys; seeded scene
        // leaves them to the line box.
        s.rest.term.apply(In::Exited {
            terminal_id: "term-1".to_owned(),
            exit_code: Some(0),
        });
        s.rest.term.outbox.clear();
        assert!(terminal_key(
            &mut s,
            &ev(Key::Text("x".to_owned()), Mods::default()),
            &mut tx
        ));
        assert!(s.rest.term.outbox.is_empty());
        let mut seeded = State::default();
        seeded.rest.term.seed(vec!["% ls".to_owned()]);
        assert!(!terminal_key(
            &mut seeded,
            &ev(Key::Text("x".to_owned()), Mods::default()),
            &mut tx
        ));
        // Meta line: project · folder · when · masked.
        let mut masked = entry("export TOKEN=…");
        masked.secret_like = true;
        let at = rfc3339_secs("2026-12-23T01:00:00Z").unwrap();
        assert_eq!(history_meta(&masked, at), "koko · koko · 1h ago · masked");
        assert_eq!(history_when("2026-12-01T00:00:00Z", at), "Dec 1");
    }

    #[test]
    fn terminal_copy_find_select_all_chords() {
        use crate::terminal::{In, Info};
        use rune::Mods;
        let ev = |key: Key, mods: Mods| KeyEvent { key, mods };
        let shifted = if cfg!(target_os = "macos") {
            Mods {
                logo: true,
                cmd: true,
                shift: true,
                ..Mods::default()
            }
        } else {
            Mods {
                ctrl: true,
                cmd: true,
                shift: true,
                ..Mods::default()
            }
        };
        let mut s = State::default();
        let mut tx = rune::Tx::default();
        s.rest.terminal_open = true;
        s.rest.term.open(Some("t1".to_owned()));
        s.rest.term.apply(In::Listed(Ok(vec![Info {
            id: "term-1".to_owned(),
            thread_id: Some("t1".to_owned()),
            cwd: "/home/grope/koko".to_owned(),
            cols: 69,
            rows: 24,
            title: "zsh".to_owned(),
            alive: true,
            exit_code: None,
        }])));
        s.rest.term.apply(In::Output {
            terminal_id: "term-1".into(),
            bytes: b"alpha line\r\nbeta line".to_vec(),
            replay: false,
        });
        // Select-all chord selects (exact ⌘A on macOS,
        // Ctrl+Shift+A elsewhere), copy chord claims with
        // a selection (clipboard write rides Tx), typing
        // clears the selection (v1).
        let select_all = if cfg!(target_os = "macos") {
            Mods {
                logo: true,
                cmd: true,
                ..Mods::default()
            }
        } else {
            shifted
        };
        assert!(terminal_key(
            &mut s,
            &ev(Key::Command('a'), select_all),
            &mut tx
        ));
        assert_eq!(s.rest.term.selected_text(), "alpha line\nbeta line");
        assert!(terminal_key(
            &mut s,
            &ev(Key::Command('c'), shifted),
            &mut tx
        ));
        assert!(s.rest.notice.is_none(), "copy success is silent");
        assert!(terminal_key(
            &mut s,
            &ev(Key::Text("x".to_owned()), Mods::default()),
            &mut tx
        ));
        assert_eq!(s.rest.term.selected_text(), "");
        // Find chord opens the bar; tick live-searches from
        // the top; Enter steps; Escape closes.
        assert!(terminal_key(
            &mut s,
            &ev(Key::Command('f'), shifted),
            &mut tx
        ));
        assert!(s.rest.term_find_open);
        s.rest.term_find_query = TextEdit::new("LINE");
        assert!(s.rest.tick(1.0, Link::Online, "t1"));
        assert_eq!(s.rest.term.active_session().unwrap().find_match, Some(0));
        // The keystroke search owes the pane a scroll to
        // the match (v1 scrolls per keystroke); the poll
        // drains it once.
        assert_eq!(s.rest.term_find_reveal, Some(0));
        assert!(s.rest.take_term_find_reveal(&mut tx));
        assert!(!s.rest.take_term_find_reveal(&mut tx), "drained once");
        // A keystroke with no match owes no scroll.
        s.rest.term_find_query = TextEdit::new("zzz");
        assert!(s.rest.tick(1.1, Link::Online, "t1"));
        assert_eq!(s.rest.term.active_session().unwrap().find_match, None);
        assert_eq!(s.rest.term_find_reveal, None);
        s.rest.term_find_query = TextEdit::new("LINE");
        assert!(s.rest.tick(1.2, Link::Online, "t1"));
        assert_eq!(s.rest.term.active_session().unwrap().find_match, Some(0));
        step_term_find(&mut s, crate::terminal::FindDir::Forward, &mut tx);
        assert_eq!(s.rest.term.active_session().unwrap().find_match, Some(1));
        step_term_find(&mut s, crate::terminal::FindDir::Backward, &mut tx);
        assert_eq!(s.rest.term.active_session().unwrap().find_match, Some(0));
        close_term_find(&mut s, &mut tx);
        assert!(!s.rest.term_find_open);
        // Latest chord claims and queues no shell bytes.
        s.rest.term.outbox.clear();
        assert!(terminal_key(&mut s, &ev(Key::End, shifted), &mut tx));
        assert!(s.rest.term.outbox.is_empty());
    }
    #[test]
    fn network_and_outbox_pushes_follow_v1() {
        use crate::machines_rpc::{MachineRow, NetworkStatus};
        let status = |name: &str| NetworkStatus {
            enabled: true,
            machines: vec![MachineRow {
                id: "m-self".into(),
                name: name.into(),
                detail: "This computer".into(),
                status: "Online".into(),
                online: true,
                local: true,
                paused: false,
                version: None,
                ts_name: None,
                update: None,
                update_progress: false,
                online_ratio_7d: None,
            }],
            found: Vec::new(),
            tailscale_note: None,
            tailscale_missing: false,
            follow_updates: Some(true),
            tailscale: None,
            outbox_queued: 0,
        };
        let mut rest = Rest {
            machine_code: Some("KOKO-9876".into()),
            machines_problem: Some("old problem".into()),
            ..Rest::default()
        };
        // Whole-status push applies as-is even pane-closed
        // (no RPC), clears the problem, keeps the code.
        rest.network_changed(Some(status("Pushed")), MachinesPane::Hidden);
        assert_eq!(rest.machines[0].name, "Pushed");
        assert!(rest.machines_live && rest.machines_problem.is_none());
        assert_eq!(rest.machine_code.as_deref(), Some("KOKO-9876"));
        assert!(rest.machines_outbox.is_empty(), "push never re-reads");
        // A read queued before a push answers stale: its
        // status drops whole, the push stands (v1 pushes).
        assert!(rest.queue_machine(MachineAction::Refresh));
        rest.network_changed(Some(status("Newer")), MachinesPane::Showing);
        rest.apply_machines(
            &MachineAction::Refresh,
            Ok(MachineOutcome::Status(Box::new(status("Stale")))),
        );
        assert_eq!(rest.machines[0].name, "Newer");
        assert_eq!(rest.machine_code.as_deref(), Some("KOKO-9876"));
        // A read queued after the push applies normally.
        rest.machines_outbox.clear();
        assert!(rest.queue_machine(MachineAction::Refresh));
        rest.apply_machines(
            &MachineAction::Refresh,
            Ok(MachineOutcome::Status(Box::new(status("Fresh")))),
        );
        assert_eq!(rest.machines[0].name, "Fresh");
        // Status-less push: re-read only while showing,
        // coalesced with a waiting read.
        rest.machines_outbox.clear();
        rest.network_changed(None, MachinesPane::Hidden);
        assert!(rest.machines_outbox.is_empty(), "closed pane: no tick");
        rest.network_changed(None, MachinesPane::Showing);
        rest.network_changed(None, MachinesPane::Showing);
        assert_eq!(rest.machines_outbox, vec![MachineAction::Refresh]);
        // Outbox push: status + outbox re-reads while
        // showing (Refresh coalesces), nothing closed.
        rest.outbox_changed(MachinesPane::Showing);
        assert_eq!(
            rest.machines_outbox,
            vec![MachineAction::Refresh, MachineAction::OutboxList]
        );
        // Drain drops the waiting read unsent (offline):
        // stamp leaves with it.
        rest.drop_machine_call(&MachineAction::Refresh);
        rest.machines_outbox.clear();
        rest.outbox_changed(MachinesPane::Hidden);
        assert!(rest.machines_outbox.is_empty());
        // Dropped-unsent refresh keeps stamps aligned: the
        // next read is not judged against the dropped one.
        assert!(rest.queue_machine(MachineAction::Refresh));
        rest.drop_machine_call(&MachineAction::Refresh);
        rest.network_changed(Some(status("Pushed2")), MachinesPane::Hidden);
        assert!(rest.queue_machine(MachineAction::Refresh));
        rest.apply_machines(
            &MachineAction::Refresh,
            Ok(MachineOutcome::Status(Box::new(status("Fresh2")))),
        );
        assert_eq!(rest.machines[0].name, "Fresh2");
    }

    #[test]
    fn machines_live_fold_and_single_flight() {
        use crate::machines_rpc::{MachineRow, NetworkStatus};
        let mut rest = Rest::default();
        assert!(rest.machines.is_empty() && !rest.machines_loaded);
        // Mutations are single-flight; refresh never blocks.
        let join = MachineAction::Join {
            code: "KOKO-1234".into(),
            address: "100.64.0.2:4173".into(),
        };
        rest.dialog = Some(Dialog::AddMachine);
        assert!(rest.queue_machine(join.clone()));
        assert!(rest.join_busy && rest.machines_busy);
        assert!(
            !rest.queue_machine(MachineAction::ShowCode),
            "no twin mutation"
        );
        assert!(rest.queue_machine(MachineAction::Refresh));
        assert!(
            rest.intents.iter().all(|i| !i.contains("KOKO-1234")),
            "pairing code never lands in the intent log"
        );
        // Join failure keeps the dialog + names the error.
        rest.apply_machines(&join, Err("code expired".to_owned()));
        assert!(!rest.join_busy && !rest.machines_busy);
        assert_eq!(rest.dialog, Some(Dialog::AddMachine));
        assert_eq!(rest.dialog_error.as_deref(), Some("code expired"));
        // Join success folds status and closes the dialog.
        assert!(rest.queue_machine(join.clone()));
        rest.apply_machines(
            &join,
            Ok(MachineOutcome::Status(Box::new(NetworkStatus {
                enabled: true,
                machines: vec![MachineRow {
                    id: "m-self".into(),
                    name: "Desk".into(),
                    detail: "This computer · Windows".into(),
                    status: "Online".into(),
                    online: true,
                    local: true,
                    paused: false,
                    version: None,
                    ts_name: None,
                    update: None,
                    update_progress: false,
                    online_ratio_7d: None,
                }],
                found: Vec::new(),
                tailscale_note: None,
                tailscale_missing: false,
                follow_updates: None,
                tailscale: None,
                outbox_queued: 0,
            }))),
        );
        assert!(rest.dialog.is_none() && rest.dialog_error.is_none());
        assert!(rest.machines_loaded && rest.machines_live && rest.network_enabled);
        assert_eq!(rest.machines.len(), 1);
        // A refused refresh keeps the cached list under the
        // problem; a shown code survives only until a status.
        rest.apply_machines(
            &MachineAction::ShowCode,
            Ok(MachineOutcome::Code {
                code: "KOKO-9876".into(),
                endpoints: vec!["100.64.0.9:4173".into()],
            }),
        );
        assert_eq!(rest.machine_code.as_deref(), Some("KOKO-9876"));
        rest.apply_machines(&MachineAction::Refresh, Err("status down".to_owned()));
        assert_eq!(rest.machines.len(), 1, "cache kept");
        assert_eq!(rest.machines_problem.as_deref(), Some("status down"));
        assert_eq!(rest.machine_code.as_deref(), Some("KOKO-9876"));
        // Doctor: busy while flying, report stays, a refused
        // check names the problem and keeps the last report.
        assert!(rest.queue_machine(MachineAction::Doctor));
        assert!(rest.doctor_busy && rest.machines_busy);
        rest.apply_machines(
            &MachineAction::Doctor,
            Ok(MachineOutcome::Doctor(Box::new(DoctorReport {
                checks: Vec::new(),
            }))),
        );
        assert!(!rest.doctor_busy && rest.doctor_report.is_some());
        assert!(rest.machines_problem.is_none());
        assert!(rest.queue_machine(MachineAction::Doctor));
        rest.apply_machines(&MachineAction::Doctor, Err("doctor down".to_owned()));
        assert!(rest.doctor_report.is_some(), "last report kept");
        assert_eq!(rest.machines_problem.as_deref(), Some("doctor down"));
        // Outbox list is a silent read: failure keeps the
        // cache and paints no problem (v1 loadOutbox catch).
        rest.outbox_items = vec![OutboxItem {
            id: "o1".into(),
            target: "vps".into(),
            kind: "thread_send".into(),
            state: "queued".into(),
            attempts: 0,
            last_error: None,
            edit_text: None,
        }];
        rest.machines_problem = None;
        assert!(rest.queue_machine(MachineAction::OutboxList));
        assert!(!rest.machines_busy, "list never busy-guards");
        rest.apply_machines(&MachineAction::OutboxList, Err("no outbox".to_owned()));
        assert_eq!(rest.outbox_items.len(), 1);
        assert!(rest.machines_problem.is_none());
        // Retry busy names the item; its settle re-reads.
        let retry = MachineAction::OutboxRetry { id: "o1".into() };
        assert!(rest.queue_machine(retry.clone()));
        assert_eq!(rest.outbox_busy.as_deref(), Some("o1"));
        rest.machines_outbox.clear();
        rest.apply_machines(
            &retry,
            Ok(MachineOutcome::OutboxSettled(Box::new(
                rest.outbox_items[0].clone(),
            ))),
        );
        assert!(rest.outbox_busy.is_none());
        assert_eq!(rest.machines_outbox, vec![MachineAction::OutboxList]);
        // Clipboard auto: unknown until status answers; a
        // failed read is off with no problem (v1 catch);
        // the toggle flips only on its settle (v1 then),
        // a refusal keeps the reported state + problem.
        rest.machines_outbox.clear();
        assert_eq!(rest.clipboard_auto, None);
        assert!(rest.queue_machine(MachineAction::ClipboardStatus));
        assert!(!rest.machines_busy, "status never busy-guards");
        rest.apply_machines(
            &MachineAction::ClipboardStatus,
            Err("no clipboard".to_owned()),
        );
        assert_eq!(rest.clipboard_auto, Some(false));
        assert!(rest.machines_problem.is_none());
        rest.apply_machines(
            &MachineAction::ClipboardStatus,
            Ok(MachineOutcome::ClipboardAuto(true)),
        );
        assert_eq!(rest.clipboard_auto, Some(true));
        let off = MachineAction::SetClipboardAuto {
            machine_id: "mac".into(),
            allowed: false,
        };
        assert!(rest.queue_machine(off.clone()));
        assert!(rest.clipboard_auto_busy && rest.machines_busy);
        assert_eq!(rest.clipboard_auto, Some(true), "no optimistic flip");
        rest.apply_machines(&off, Err("allow refused".to_owned()));
        assert!(!rest.clipboard_auto_busy);
        assert_eq!(rest.clipboard_auto, Some(true), "refusal keeps state");
        assert_eq!(rest.machines_problem.as_deref(), Some("allow refused"));
        assert!(rest.queue_machine(off.clone()));
        rest.apply_machines(&off, Ok(MachineOutcome::ClipboardAutoSettled));
        assert_eq!(rest.clipboard_auto, Some(false));
        assert!(rest.machines_problem.is_none());
        // Explicit send/paste (v1 clipboard.ts): settle
        // notices on the pill, paste text held for main,
        // empty/refused named, pane problem untouched.
        let send = MachineAction::ClipboardSend {
            machine_id: "studio".into(),
            name: "Studio".into(),
            text: "hello".into(),
        };
        assert!(rest.queue_machine(send.clone()));
        assert!(rest.machines_busy);
        rest.machines_outbox.clear();
        rest.apply_machines(
            &send,
            Ok(MachineOutcome::ClipboardSent {
                stored: "system".into(),
                bytes: 5,
            }),
        );
        assert_eq!(
            rest.notice.as_deref(),
            Some("Sent clipboard to Studio · 5 B")
        );
        let paste = MachineAction::ClipboardPaste {
            machine_id: "studio".into(),
            name: "Studio".into(),
            terminal_id: None,
        };
        rest.apply_machines(&paste, Ok(MachineOutcome::ClipboardText("hi".into())));
        assert_eq!(rest.clipboard_paste_pending.as_deref(), Some("hi"));
        rest.clipboard_paste_pending = None;
        rest.apply_machines(&paste, Ok(MachineOutcome::ClipboardText(String::new())));
        assert!(rest.clipboard_paste_pending.is_none());
        assert_eq!(
            rest.notice.as_deref(),
            Some("Studio has nothing to paste · Its clipboard has no text.")
        );
        rest.apply_machines(&paste, Err("peer refused".to_owned()));
        assert_eq!(
            rest.notice.as_deref(),
            Some("Unable to paste from Studio: peer refused")
        );
        assert!(rest.machines_problem.is_none());
        // Get Tailscale queues the v1 download URL.
        assert_eq!(TAILSCALE_DOWNLOAD, "https://tailscale.com/download");
    }

    #[test]
    fn ssh_add_validates_and_settle_folds() {
        let mut s = State::default();
        open_add_ssh(&mut s);
        assert!(matches!(
            s.rest.dialog,
            Some(Dialog::AddSshMachine { advanced: false })
        ));
        // Blank name, then a bad target: named inside the
        // dialog, no probe spawned.
        submit_add_ssh(&mut s);
        assert!(!s.rest.ssh_busy);
        assert!(
            s.rest
                .dialog_error
                .as_deref()
                .is_some_and(|e| e.contains("1\u{2013}80"))
        );
        s.rest.dialog_input = TextEdit::new("Dev server");
        s.rest.dialog_address = TextEdit::new("a@b@c");
        submit_add_ssh(&mut s);
        assert!(!s.rest.ssh_busy);
        assert!(
            s.rest
                .dialog_error
                .as_deref()
                .is_some_and(|e| e.contains("user@host"))
        );
        // Busy refuses close; the tick folds the settle.
        s.rest.ssh_busy = true;
        assert!(close_dialog(&mut s));
        assert!(s.rest.dialog.is_some(), "probe in flight keeps dialog");
        *s.rest.ssh_result.lock().unwrap() = Some(Ok(()));
        s.rest.tick(0.0, Link::Offline, "");
        assert!(!s.rest.ssh_busy && s.rest.ssh_connected);
        assert!(
            s.rest
                .dialog_error
                .as_deref()
                .is_some_and(|e| e.contains("not in this build yet")),
            "install/pair legs named, never faked as added"
        );
    }

    #[test]
    fn remove_machine_dialog_stolen_also_and_settle() {
        use crate::machines_rpc::{MachineRow, NetworkStatus};
        let machine = |id: &str, name: &str, local: bool| Machine {
            id: id.into(),
            name: name.into(),
            detail: String::new(),
            status: "Online".into(),
            online: true,
            local,
            paused: false,
            version: None,
            update: None,
            update_progress: false,
            online_ratio_7d: None,
        };
        let mut rest = Rest {
            machines: vec![
                machine("m-self", "Desk", true),
                machine("m-studio", "Studio", false),
                machine("m-vps", "VPS", false),
            ],
            machines_live: true,
            ..Rest::default()
        };
        // Ticked out of member order, plus a stale id and
        // the target itself: the wire list is the other
        // members in member order (v1 filters `others`).
        rest.dialog = Some(Dialog::RemoveMachine {
            machine_id: "m-studio".into(),
            name: "Studio".into(),
            stolen: true,
            also_remove: vec![
                "m-vps".into(),
                "m-gone".into(),
                "m-studio".into(),
                "m-self".into(),
            ],
        });
        assert!(rest.confirm_remove_machine());
        assert!(rest.machines_busy);
        assert!(
            matches!(rest.dialog, Some(Dialog::RemoveMachine { .. })),
            "live dialog stays open busy until the settle"
        );
        assert!(!rest.confirm_remove_machine(), "no twin remove");
        let action = rest.machines_outbox.last().unwrap().clone();
        assert_eq!(
            action,
            MachineAction::Remove {
                machine_id: "m-studio".into(),
                stolen: true,
                also_remove: vec!["m-self".into(), "m-vps".into()],
            }
        );
        // Refusal names itself inside the dialog, not the
        // pane problem; the list stands.
        rest.apply_machines(&action, Err("machine is busy".into()));
        assert!(!rest.machines_busy);
        assert_eq!(rest.dialog_error.as_deref(), Some("machine is busy"));
        assert!(rest.machines_problem.is_none());
        assert_eq!(rest.machines.len(), 3);
        // Retry settles: fresh status folds, dialog closes.
        assert!(rest.confirm_remove_machine());
        let action = rest.machines_outbox.last().unwrap().clone();
        rest.apply_machines(
            &action,
            Ok(MachineOutcome::Status(Box::new(NetworkStatus {
                enabled: true,
                machines: vec![MachineRow {
                    id: "m-self".into(),
                    name: "Desk".into(),
                    detail: String::new(),
                    status: "Online".into(),
                    online: true,
                    local: true,
                    paused: false,
                    version: None,
                    ts_name: None,
                    update: None,
                    update_progress: false,
                    online_ratio_7d: None,
                }],
                found: Vec::new(),
                tailscale_note: None,
                tailscale_missing: false,
                follow_updates: None,
                tailscale: None,
                outbox_queued: 0,
            }))),
        );
        assert!(rest.dialog.is_none() && rest.dialog_error.is_none());
        assert_eq!(rest.machines.len(), 1);
        // Seeded/offline: rows drop locally, dialog closes.
        rest.machines_live = false;
        rest.machines = vec![
            machine("m-self", "Desk", true),
            machine("m-studio", "Studio", false),
            machine("m-vps", "VPS", false),
        ];
        rest.dialog = Some(Dialog::RemoveMachine {
            machine_id: "m-studio".into(),
            name: "Studio".into(),
            stolen: false,
            also_remove: vec!["m-vps".into()],
        });
        assert!(rest.confirm_remove_machine());
        assert!(rest.dialog.is_none());
        assert_eq!(
            rest.machines
                .iter()
                .map(|m| m.id.as_str())
                .collect::<Vec<_>>(),
            ["m-self"]
        );
    }

    #[test]
    fn update_all_begins_accepts_fails_and_retry_reconciles() {
        use crate::machines_rpc::{UpdateAllResult, UpdateSkipped};
        use crate::update_run::{DaemonUpdate, UpdatePhase};
        let machine = |id: &str, name: &str, local: bool, progress: bool| Machine {
            id: id.into(),
            name: name.into(),
            detail: String::new(),
            status: "Online".into(),
            online: true,
            local,
            paused: false,
            version: Some("0.5.1".into()),
            update: None,
            update_progress: progress,
            online_ratio_7d: None,
        };
        let mut rest = Rest {
            update_error: Some("old refusal".into()),
            machines: vec![
                machine("m-self", "Desk", true, true),
                machine("m-studio", "Studio", false, false),
            ],
            ..Rest::default()
        };
        // Queue clears the old error, begins Checking rows
        // synchronously, busy-guards twins (v1).
        assert!(rest.queue_machine(MachineAction::UpdateAll));
        assert!(rest.update_busy && rest.machines_busy);
        assert!(rest.update_error.is_none());
        assert_eq!(rest.update_run.len(), 2);
        assert!(
            rest.update_run
                .iter()
                .all(|row| row.phase == UpdatePhase::Checking)
        );
        assert!(!rest.queue_machine(MachineAction::UpdateAll));
        rest.apply_machines(
            &MachineAction::UpdateAll,
            Ok(MachineOutcome::UpdateAll(Box::new(UpdateAllResult {
                started: vec!["m-studio".into()],
                skipped: vec![UpdateSkipped {
                    machine_id: "m-self".into(),
                    reason: "Already up to date".into(),
                }],
            }))),
        );
        assert!(!rest.update_busy && !rest.machines_busy);
        // Legacy member one-shot; skip explains version.
        let studio = rest
            .update_run
            .iter()
            .find(|row| row.machine_id == "m-studio")
            .expect("studio row");
        assert_eq!(studio.phase, UpdatePhase::Legacy);
        assert_eq!(studio.text, "Update started");
        let desk = rest
            .update_run
            .iter()
            .find(|row| row.machine_id == "m-self")
            .expect("desk row");
        assert_eq!(desk.text, "Already on 0.5.1");
        assert!(rest.machines_problem.is_none());
        // Refusal lands on the Updates summary and checking
        // rows fail actionable (v1 error || summary + fail).
        assert!(rest.queue_machine(MachineAction::UpdateAll));
        rest.apply_machines(&MachineAction::UpdateAll, Err("daemon is busy".into()));
        assert_eq!(rest.update_error.as_deref(), Some("daemon is busy"));
        assert!(
            rest.update_run
                .iter()
                .all(|row| row.phase == UpdatePhase::Failed)
        );
        assert!(rest.machines_problem.is_none());
        // Retry begins only that machine; its answer
        // reconciles into the row, the other stands.
        assert!(rest.queue_machine(MachineAction::RetryUpdate {
            machine_id: "m-studio".into(),
        }));
        assert_eq!(
            rest.update_run
                .iter()
                .find(|row| row.machine_id == "m-studio")
                .expect("studio row")
                .phase,
            UpdatePhase::Checking
        );
        assert_eq!(
            rest.update_run
                .iter()
                .find(|row| row.machine_id == "m-self")
                .expect("desk row")
                .phase,
            UpdatePhase::Failed
        );
        rest.apply_machines(
            &MachineAction::RetryUpdate {
                machine_id: "m-studio".into(),
            },
            Ok(MachineOutcome::RetryUpdate(Box::new(DaemonUpdate {
                update_id: Some("attempt-2".into()),
                target_version: Some("0.5.2".into()),
                download_percent: Some(40.0),
                busy_thread: None,
                status: "updating".into(),
                message: "Downloading".into(),
                current_version: "0.5.1".into(),
                latest_version: Some("0.5.2".into()),
            }))),
        );
        let studio = rest
            .update_run
            .iter()
            .find(|row| row.machine_id == "m-studio")
            .expect("studio row");
        assert_eq!(studio.phase, UpdatePhase::Downloading);
        assert_eq!(studio.progress, Some(40.0));
        assert!(rest.update_has_run());
        assert_eq!(rest.update_paint_rows().len(), 2);
    }

    #[test]
    fn update_run_persists_and_restores_from_disk() {
        let dir = std::env::temp_dir().join(format!("koko-rune-update-run-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        let path = dir.join("machine-updates.json");
        let mut rest = Rest::default();
        rest.load_update_run_from(path.clone());
        assert!(rest.update_run.is_empty());
        rest.machines = vec![Machine {
            id: "m-self".into(),
            name: "Desk".into(),
            detail: String::new(),
            status: "Online".into(),
            online: true,
            local: true,
            paused: false,
            version: Some("0.5.1".into()),
            update: None,
            update_progress: true,
            online_ratio_7d: None,
        }];
        assert!(rest.queue_machine(MachineAction::UpdateAll));
        let mut reloaded = Rest::default();
        reloaded.load_update_run_from(path);
        assert_eq!(reloaded.update_run.len(), 1);
        assert_eq!(
            reloaded.update_run[0].phase,
            crate::update_run::UpdatePhase::Checking
        );
        drop(std::fs::remove_dir_all(&dir));
    }

    #[test]
    fn name_your_machines_hint_renames_and_dismisses() {
        let machine = |id: &str, name: &str, local: bool| Machine {
            id: id.into(),
            name: name.into(),
            detail: String::new(),
            status: "Online".into(),
            online: true,
            local,
            paused: false,
            version: None,
            update: None,
            update_progress: false,
            online_ratio_7d: None,
        };
        let mut rest = Rest {
            machines: vec![
                machine("m-self", "srv1544252", true),
                machine("m-studio", "Studio Mac", false),
                machine("m-vps", "VM-3-60-ubuntu", false),
            ],
            ..Rest::default()
        };
        // Only generated names are offered, member order.
        assert_eq!(
            rest.unnamed_machines()
                .iter()
                .map(|m| m.id.as_str())
                .collect::<Vec<_>>(),
            ["m-self", "m-vps"]
        );
        // Blank draft is a no-op; a typed one queues the
        // card rename, trimmed, busy named.
        assert!(!rest.save_name_hint("m-self"));
        rest.name_hint_input_mut("m-self").text = "  Studio PC  ".into();
        assert!(rest.save_name_hint("m-self"));
        assert_eq!(rest.name_hint_busy.as_deref(), Some("m-self"));
        assert_eq!(
            rest.machines_outbox,
            vec![MachineAction::Rename {
                machine_id: "m-self".into(),
                name: "Studio PC".into(),
            }]
        );
        // Single-flight: a second hint save drops, no busy
        // steal; the refusal settle clears busy + problems.
        rest.name_hint_input_mut("m-vps").text = "Build box".into();
        assert!(!rest.save_name_hint("m-vps"));
        assert_eq!(rest.name_hint_busy.as_deref(), Some("m-self"));
        let rename = rest.machines_outbox[0].clone();
        rest.apply_machines(&rename, Err("rename refused".into()));
        assert!(rest.name_hint_busy.is_none());
        assert_eq!(rest.machines_problem.as_deref(), Some("rename refused"));
        // Dismissal persists beside the device prefs and
        // reloads; the hint then offers nothing.
        let dir = std::env::temp_dir().join(format!("koko-rune-names-hint-{}", std::process::id()));
        let path = dir.join("machine-names-hint.json");
        let mut fresh = Rest::default();
        fresh.load_names_hint_from(path.clone());
        assert!(!fresh.names_hint_dismissed, "missing file = show");
        fresh.machines.clone_from(&rest.machines);
        fresh.dismiss_names_hint();
        assert!(fresh.unnamed_machines().is_empty());
        let mut reloaded = Rest::default();
        reloaded.load_names_hint_from(path);
        assert!(reloaded.names_hint_dismissed);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn machine_glyph_letters_persist_across_renames() {
        use crate::machines_rpc::{MachineRow, NetworkStatus};
        let row = |id: &str, name: &str, local: bool| MachineRow {
            id: id.into(),
            name: name.into(),
            detail: String::new(),
            status: "Online".into(),
            online: true,
            local,
            paused: false,
            version: None,
            ts_name: None,
            update: None,
            update_progress: false,
            online_ratio_7d: None,
        };
        let status = |machines: Vec<MachineRow>| NetworkStatus {
            enabled: true,
            machines,
            found: Vec::new(),
            tailscale_note: None,
            tailscale_missing: false,
            follow_updates: Some(true),
            tailscale: None,
            outbox_queued: 0,
        };
        let dir = std::env::temp_dir().join(format!("koko-rune-glyphs-{}", std::process::id()));
        let path = dir.join("machine-glyphs.json");
        let mut rest = Rest::default();
        rest.load_machine_glyphs_from(path.clone());
        assert!(
            rest.machine_glyphs.is_empty(),
            "missing file = none assigned"
        );
        // v1's own pair: satyamas and srv1544252 show S
        // and Sr, assigned in id order on the first fold
        // and written beside the device prefs.
        rest.network_changed(
            Some(status(vec![
                row("m1", "satyamas", true),
                row("m2", "srv1544252", false),
            ])),
            MachinesPane::Hidden,
        );
        assert_eq!(rest.machine_glyphs["m1"], "S");
        assert_eq!(rest.machine_glyphs["m2"], "Sr");
        assert!(path.exists(), "fresh letters persist");
        // Renames never reshuffle (v1 record.glyph); a
        // new same-initial machine takes the next free
        // candidate instead of stealing S.
        rest.network_changed(
            Some(status(vec![
                row("m1", "renamed", true),
                row("m2", "zebra", false),
                row("m3", "sierra", false),
            ])),
            MachinesPane::Hidden,
        );
        assert_eq!(rest.machine_glyphs["m1"], "S");
        assert_eq!(rest.machine_glyphs["m2"], "Sr");
        assert_eq!(rest.machine_glyphs["m3"], "Si");
        // Reload keeps every letter; a damaged file
        // restores none, never a guessed letter.
        let mut reloaded = Rest::default();
        reloaded.load_machine_glyphs_from(path.clone());
        assert_eq!(reloaded.machine_glyphs, rest.machine_glyphs);
        std::fs::write(&path, "not json").unwrap();
        let mut damaged = Rest::default();
        damaged.load_machine_glyphs_from(path);
        assert!(damaged.machine_glyphs.is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn palette_suggested_matches_v1_order_and_actions() {
        let mut state = State::default();
        state.rest.open_palette();
        let items = palette_items(&state);
        let labels: Vec<&str> = items.iter().take(10).map(|i| i.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "Resume session",
                "New thread",
                "Toggle right sidebar",
                "Split right",
                "Go back",
                "Settle thread",
                "Snooze thread",
                "Mark thread unread",
                "Next thread needing attention",
                "Copy link or path of this surface",
            ]
        );
        assert_eq!(items[1].keys, ["Ctrl", "N"]);
        assert_eq!(items[6].keys, ["Ctrl", "Shift", "Z"]);
        assert_eq!(items[7].keys, ["Ctrl", "Shift", "U"]);
        // Snoozed open thread flips the row to Wake, no caps.
        state.thread_at_mut(state.selected).unwrap().snoozed = true;
        let items = palette_items(&state);
        assert_eq!(items[6].label, "Wake thread");
        assert!(items[6].keys.is_empty());
        state.thread_at_mut(state.selected).unwrap().snoozed = false;
        // The seed failure's claim expired with its
        // 2026-12-09 stamp (v1 four-hour bound), so next
        // attention finds nothing until it is fresh;
        // then it lands on the failed Beta thread (flat
        // index 3, after the selected Alpha row).
        run_palette(&mut state, PaletteAction::NextAttention);
        assert_eq!(state.selected, 2);
        state.projects[1].threads[0].updated_at =
            crate::daemon::rfc3339_utc(crate::daemon::now_unix());
        run_palette(&mut state, PaletteAction::NextAttention);
        assert_eq!(state.selected, 3);
        assert!(!state.rest.palette_open);
        // Settle is real locally (seeded): flag + notice,
        // no intent recorded. New space opens its dialog.
        run_palette(&mut state, PaletteAction::SettleThread);
        assert!(state.thread_at(3).is_some_and(|th| th.settled));
        run_palette(&mut state, PaletteAction::NewSpace);
        assert_eq!(state.rest.dialog, Some(Dialog::NewSpace));
        assert!(state.rest.intents.is_empty());
    }

    #[test]
    fn add_secret_sheet_checks_then_saves() {
        // v1 AddSecret: palette row after New space,
        // name uppercased, target check debounced 200 ms,
        // save blocked until a clean check + value, the
        // settle closes with the saved notice.
        let mut s = State::default();
        s.rest.open_palette();
        let items = palette_items(&s);
        let at = items
            .iter()
            .position(|i| i.label == "Add a secret to this workspace")
            .expect("secret-add row paints with a selected thread");
        assert_eq!(items[at - 1].label, "New space\u{2026}");
        // New-chat surface: no draft project, no row.
        s.new_chat = true;
        assert!(
            palette_items(&s)
                .iter()
                .all(|i| i.label != "Add a secret to this workspace")
        );
        s.new_chat = false;
        run_palette(&mut s, PaletteAction::AddSecret);
        assert!(matches!(s.rest.dialog, Some(Dialog::AddSecret { .. })));
        assert_eq!(s.rest.secret.file.text, ".env");
        // Typing lower-case uppercases in tick; no check
        // queues inside the debounce, none while invalid.
        s.rest.secret.name = TextEdit::new("stripe_key");
        s.rest.tick(10.0, Link::Online, "");
        assert_eq!(s.rest.secret.name.text, "STRIPE_KEY");
        assert!(s.rest.palette_outbox.is_empty(), "debounce holds");
        s.rest.tick(10.3, Link::Online, "");
        assert_eq!(s.rest.palette_outbox.len(), 1);
        let check = s.rest.palette_outbox.remove(0);
        assert!(matches!(
            check,
            PaletteCall::SecretTarget { ref env_key, ref file, .. }
                if env_key == "STRIPE_KEY" && file == ".env"
        ));
        // Unchecked: save blocked even with a value.
        s.rest.secret.value = TextEdit::new("sk-test");
        commit_add_secret(&mut s);
        assert!(s.rest.palette_outbox.is_empty());
        // Tracked file: guidance paints red, save blocked.
        s.rest.apply_palette(
            &check,
            Ok(PaletteOutcome {
                secret_target: Some(SecretTarget {
                    file: ".env".into(),
                    replaces: false,
                    ignored: false,
                    tracked: true,
                    exists: true,
                }),
                ..PaletteOutcome::default()
            }),
        );
        assert_eq!(
            s.rest.secret.message(),
            Some((
                "Git tracks .env, so it can't hold a key. Choose another file.".into(),
                true
            ))
        );
        commit_add_secret(&mut s);
        assert!(s.rest.palette_outbox.is_empty());
        // Clean check replacing an existing key: Replace
        // label, save queues secrets.add, busy refuses
        // close, settle closes + notices + clears value.
        s.rest.secret.check = Some(Ok(SecretTarget {
            file: ".env".into(),
            replaces: true,
            ignored: true,
            tracked: false,
            exists: true,
        }));
        assert_eq!(s.rest.secret.save_label(), "Replace");
        commit_add_secret(&mut s);
        assert_eq!(s.rest.palette_outbox.len(), 1);
        let add = s.rest.palette_outbox.remove(0);
        assert!(matches!(add, PaletteCall::SecretAdd { .. }));
        assert!(!format!("{add:?}").contains("sk-test"));
        close_add_secret(&mut s);
        assert!(s.rest.dialog.is_some(), "busy refuses close");
        s.rest.apply_palette(
            &add,
            Ok(PaletteOutcome {
                secret_saved: Some(("STRIPE_KEY".into(), ".env".into(), true)),
                ..PaletteOutcome::default()
            }),
        );
        assert!(s.rest.dialog.is_none());
        assert_eq!(
            s.rest.notice.as_deref(),
            Some("Saved STRIPE_KEY to .env. It replaced the current value.")
        );
        assert!(s.rest.secret.value.text.is_empty(), "value cleared");
        // Refusal keeps the sheet open, error inline.
        run_palette(&mut s, PaletteAction::AddSecret);
        s.rest.secret.name = TextEdit::new("K");
        s.rest.secret.value = TextEdit::new("v");
        s.rest.secret.check = Some(Ok(SecretTarget {
            file: ".env".into(),
            replaces: false,
            ignored: true,
            tracked: false,
            exists: false,
        }));
        commit_add_secret(&mut s);
        let add = s.rest.palette_outbox.remove(0);
        s.rest.apply_palette(
            &add,
            Err("Not connected to kokod — change not sent.".into()),
        );
        assert!(s.rest.dialog.is_some());
        assert!(!s.rest.secret.busy);
        assert!(s.rest.dialog_error.is_some());
        // Name rule edges (v1 NAME_RULE).
        assert!(secret_name_valid("_A1"));
        assert!(!secret_name_valid("1A"));
        assert!(!secret_name_valid("A-B"));
        assert!(!secret_name_valid(""));
    }

    #[test]
    fn dialog_escape_close_mirrors_cancel_busy_guards() {
        // v1 kit AlertDialog/Sheet: Escape closes at once;
        // busy writes refuse (each Cancel's guard).
        let mut s = State::default();
        assert!(!close_dialog(&mut s), "no dialog, key not claimed");
        for dialog in [
            Dialog::Confirm {
                title: "Delete?".into(),
                desc: String::new(),
                action: "Delete".into(),
                intent: String::new(),
                drop_task: None,
                archive_thread: None,
            },
            Dialog::Snooze {
                idx: 0,
                id: String::new(),
            },
            Dialog::MoveProject {
                project_id: "p".into(),
            },
            Dialog::RemoveMachine {
                machine_id: "m".into(),
                name: "Mac".into(),
                stolen: false,
                also_remove: Vec::new(),
            },
        ] {
            s.rest.dialog = Some(dialog);
            s.rest.dialog_error = Some("stale".into());
            assert!(close_dialog(&mut s));
            assert!(s.rest.dialog.is_none() && s.rest.dialog_error.is_none());
        }
        // Busy join/space writes refuse, key still claimed;
        // clearing busy lets the same close through.
        s.rest.dialog = Some(Dialog::AddMachine);
        s.rest.join_busy = true;
        assert!(close_dialog(&mut s) && s.rest.dialog.is_some());
        s.rest.join_busy = false;
        assert!(close_dialog(&mut s) && s.rest.dialog.is_none());
        s.rest.dialog = Some(Dialog::NewSpace);
        s.rest.new_space_move = Some("p-alpha".into());
        s.rest.space_busy = true;
        assert!(close_dialog(&mut s) && s.rest.dialog.is_some());
        s.rest.space_busy = false;
        assert!(close_dialog(&mut s) && s.rest.dialog.is_none());
        assert!(s.rest.new_space_move.is_none(), "move dropped on close");
        // Add-secret routes through its own busy guard and
        // clears the value with the form.
        s.rest.dialog = Some(Dialog::AddSecret {
            thread_id: None,
            project_id: Some("p".into()),
            project_name: String::new(),
        });
        s.rest.secret.value = TextEdit::new("sk-test");
        s.rest.secret.busy = true;
        assert!(close_dialog(&mut s) && s.rest.dialog.is_some());
        s.rest.secret.busy = false;
        assert!(close_dialog(&mut s) && s.rest.dialog.is_none());
        assert!(s.rest.secret.value.text.is_empty());
    }

    #[test]
    fn palette_ranking_tiers_keywords_and_highlights() {
        // v1 paletteSearch.test.ts shape (9d88482): title
        // matches ahead of project-name matches, exact
        // accents ahead of folded-only, input order
        // inside a tier. Input is reverse tier order.
        let mut state = State::default();
        state.rest.open_palette();
        let project = state.projects[0].clone();
        let thread = state.projects[0].threads[0].clone();
        let row = |title: &str, name: &str| {
            let mut p = project.clone();
            p.name = name.to_owned();
            let mut th = thread.clone();
            th.id = title.to_owned();
            th.title = title.to_owned();
            p.threads = vec![th];
            p
        };
        state.projects = vec![
            row("other", "Café"),
            row("café notes", "Zed"),
            row("plain", "Cafe"),
            row("cafe notes", "Zed"),
            row("cafe second", "Zed"),
        ];
        state.recents.clear();
        state.rest.tasks.clear();
        let threads = |state: &State| {
            palette_items(state)
                .into_iter()
                .filter(|i| i.group == "Threads")
                .collect::<Vec<_>>()
        };
        state.rest.palette_query.text = "cafe".to_owned();
        let items = threads(&state);
        let labels: Vec<&str> = items.iter().map(|i| i.label.as_str()).collect();
        assert_eq!(
            labels,
            ["cafe notes", "cafe second", "plain", "café notes", "other"],
            "exact label, exact project, folded label, folded project"
        );
        assert_eq!(items[0].keywords, "cafe notes Zed");
        assert_eq!(items[0].highlights, [(0, 4)]);
        assert!(items[2].highlights.is_empty(), "project-only: no highlight");
        assert_eq!(items[3].highlights, [(0, 5)], "folded label range");
        assert!(items[4].highlights.is_empty());
        // Exact-accent query flips which rows are exact:
        // the accented title/project lead, the plain
        // spellings follow as folded-only.
        state.rest.palette_query.text = "café".to_owned();
        let items = threads(&state);
        let labels: Vec<&str> = items.iter().map(|i| i.label.as_str()).collect();
        assert_eq!(
            labels,
            ["café notes", "other", "cafe notes", "cafe second", "plain"]
        );
        assert_eq!(items[0].highlights, [(0, 5)]);
        // Project-only matches list at all (pre-delta they
        // did not): query the project name alone.
        state.rest.palette_query.text = "zed".to_owned();
        assert_eq!(threads(&state).len(), 3);
    }

    #[test]
    fn sidebar_thread_menu_acts_on_the_row_not_the_selection() {
        // Seeded: selected is flat 2; the menu raised on
        // flat 1 (idle) pins/settles/archives that row.
        let mut s = State::default();
        let mut tx = rune::Tx::default();
        open_thread_menu(&mut s, 1, 40.0, 40.0);
        let labels: Vec<String> = sidebar_menu_rows(&s)
            .iter()
            .map(|row| row.label.clone())
            .collect();
        // v1 order with the inline snooze section after
        // Pin; seeded row: no copy-reference/export
        // without a daemon id. Next week's label carries
        // its date, so it is checked by prefix.
        assert_eq!(
            labels[..11],
            [
                "Rename thread",
                "Tags\u{2026}",
                "Settle thread",
                "Pin",
                "Snooze",
                "30 minutes",
                "1 hour",
                "2 hours",
                "Tomorrow morning",
                labels[9].as_str(),
                "Indefinitely",
            ]
        );
        assert!(labels[9].starts_with("Next week \u{b7} "), "{}", labels[9]);
        assert_eq!(labels[11..], ["Custom\u{2026}", "Mark unread", "Archive"]);
        pick_sidebar_menu(&mut s, &mut tx, 3);
        assert!(s.thread_at(1).is_some_and(|th| th.pinned), "pin lands");
        assert_eq!(s.selected, 2, "selection untouched");
        assert!(s.rest.sidebar_menu.is_none(), "pick closes");
        // Settling unpins (v1 settle patch) and the row
        // then offers Reopen.
        open_thread_menu(&mut s, 1, 40.0, 40.0);
        pick_sidebar_menu(&mut s, &mut tx, 2);
        let th = s.thread_at(1).expect("row stays listed");
        assert!(th.settled && !th.pinned, "settle unpins");
        open_thread_menu(&mut s, 1, 40.0, 40.0);
        assert!(
            sidebar_menu_rows(&s)
                .iter()
                .any(|row| row.label == "Reopen thread")
        );
        // Mark unread un-settles; a second menu disables
        // the row while unread (v1).
        let at = sidebar_menu_rows(&s)
            .iter()
            .position(|row| row.label == "Mark unread")
            .expect("mark unread row");
        pick_sidebar_menu(&mut s, &mut tx, at);
        let th = s.thread_at(1).expect("row stays listed");
        assert!(th.unread && !th.settled);
        open_thread_menu(&mut s, 1, 40.0, 40.0);
        assert!(
            sidebar_menu_rows(&s)
                .iter()
                .any(|row| row.label == "Mark unread" && !row.enabled)
        );
        // Archive is direct from the menu (v1): the
        // seeded row drops, no confirm dialog.
        let before = s.thread_count();
        let at = sidebar_menu_rows(&s)
            .iter()
            .position(|row| row.label == "Archive")
            .expect("archive row");
        pick_sidebar_menu(&mut s, &mut tx, at);
        assert_eq!(s.thread_count(), before - 1);
        assert!(s.rest.dialog.is_none());
    }

    #[test]
    fn sidebar_project_menu_rename_remove_and_scoped_new_thread() {
        let mut s = State::default();
        let mut tx = rune::Tx::default();
        // New thread scopes the draft to the project;
        // a plain new-chat entry clears the scope.
        s.projects[0].id = "p-alpha".to_owned();
        open_project_menu(&mut s, 0, 40.0, 40.0);
        let labels: Vec<String> = sidebar_menu_rows(&s)
            .iter()
            .map(|row| row.label.clone())
            .collect();
        assert_eq!(
            labels,
            [
                "New thread",
                "Rename project",
                "Move up",
                "Move down",
                "Remove project"
            ],
            "no Move-to-space row without spaces; move rows paint"
        );
        pick_sidebar_menu(&mut s, &mut tx, 0);
        assert!(s.new_chat);
        assert_eq!(s.draft_project.as_deref(), Some("p-alpha"));
        crate::enter_new_chat(&mut s);
        assert_eq!(s.draft_project, None, "free entry clears scope");
        // Inline rename commits locally on a seeded card.
        open_project_menu(&mut s, 0, 40.0, 40.0);
        pick_sidebar_menu(&mut s, &mut tx, 1);
        assert_eq!(s.rest.rename_project, Some(0));
        s.rest.rename_project_input = TextEdit::new("Alpha Prime");
        commit_rename_project(&mut s);
        assert_eq!(s.projects[0].name, "Alpha Prime");
        // Remove drops the card and clamps selection.
        let before = s.projects.len();
        open_project_menu(&mut s, 0, 40.0, 40.0);
        let at = sidebar_menu_rows(&s)
            .iter()
            .position(|row| row.label == "Remove project")
            .expect("remove row");
        pick_sidebar_menu(&mut s, &mut tx, at);
        assert_eq!(s.projects.len(), before - 1);
        assert!(s.selected < s.thread_count());
    }

    #[test]
    fn project_move_and_space_menu_reorder() {
        let mut s = State::default();
        let mut tx = rune::Tx::default();
        for (p, id) in s.projects.iter_mut().zip(["p-a", "p-b", "p-c"]) {
            p.id = id.to_owned();
            for (i, th) in p.threads.iter_mut().enumerate() {
                th.id = format!("{id}-t{i}");
            }
        }
        // First card: Move up disabled, Move down live.
        open_project_menu(&mut s, 0, 40.0, 40.0);
        let rows = sidebar_menu_rows(&s);
        let up = rows.iter().find(|r| r.label == "Move up").expect("up row");
        let down = rows
            .iter()
            .find(|r| r.label == "Move down")
            .expect("down row");
        assert!(!up.enabled && down.enabled);
        let selected_id = s.thread_at(s.selected).map(|th| th.id.clone());
        let at = rows
            .iter()
            .position(|r| r.label == "Move down")
            .expect("down at");
        pick_sidebar_menu(&mut s, &mut tx, at);
        assert_eq!(
            s.projects.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
            ["p-b", "p-a", "p-c"],
            "swap paints at once"
        );
        assert_eq!(s.projects_ui.project_order, ["p-b", "p-a", "p-c"]);
        assert_eq!(
            s.thread_at(s.selected).map(|th| th.id.clone()),
            selected_id,
            "selection follows its thread"
        );
        // Space menu: edit/move/delete rows, default
        // space cannot delete (v1 RailSpaces).
        s.rest.spaces = vec![
            Space {
                id: "sp-1".into(),
                name: "One".into(),
                color: "blue".into(),
                is_default: true,
            },
            Space {
                id: "sp-2".into(),
                name: "Two".into(),
                color: "green".into(),
                is_default: false,
            },
        ];
        open_space_menu(&mut s, "sp-1", 40.0, 40.0);
        let rows = sidebar_menu_rows(&s);
        let labels: Vec<&str> = rows.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "Edit space\u{2026}",
                "Move up",
                "Move down",
                "Delete space\u{2026}",
                "Your default space can't be deleted."
            ]
        );
        assert!(!rows[1].enabled && rows[2].enabled && !rows[3].enabled);
        // Seeded move swaps locally, queues nothing.
        pick_sidebar_menu(&mut s, &mut tx, 2);
        assert_eq!(
            s.rest
                .spaces
                .iter()
                .map(|sp| sp.id.as_str())
                .collect::<Vec<_>>(),
            ["sp-2", "sp-1"]
        );
        assert!(s.rest.palette_outbox.is_empty());
        // A refused live reorder rolls the rail back.
        let call = PaletteCall::ReorderSpaces {
            space_ids: vec!["sp-2".into(), "sp-1".into()],
            previous: vec!["sp-1".into(), "sp-2".into()],
        };
        s.rest.apply_palette(&call, Err("nope".to_owned()));
        assert_eq!(
            s.rest
                .spaces
                .iter()
                .map(|sp| sp.id.as_str())
                .collect::<Vec<_>>(),
            ["sp-1", "sp-2"]
        );
        assert_eq!(s.rest.notice.as_deref(), Some("Move space failed: nope"));
        // Delete opens the confirm dialog.
        open_space_menu(&mut s, "sp-2", 40.0, 40.0);
        let at = sidebar_menu_rows(&s)
            .iter()
            .position(|r| r.label == "Delete space\u{2026}")
            .expect("delete row");
        pick_sidebar_menu(&mut s, &mut tx, at);
        assert_eq!(
            s.rest.dialog,
            Some(Dialog::DeleteSpace {
                space_id: "sp-2".to_owned()
            })
        );
    }

    #[test]
    fn palette_browse_limit_and_search_all() {
        let mut state = State::default();
        state.rest.open_palette();
        let thread = state.projects[0].threads[0].clone();
        state.projects[0].threads = (0..45)
            .map(|i| {
                let mut th = thread.clone();
                th.id = format!("t{i}");
                th.title = if i == 44 {
                    "needle past slice".to_owned()
                } else {
                    format!("thread {i}")
                };
                th
            })
            .collect();
        state.projects.truncate(1);
        state.recents.clear();
        state.rest.tasks.clear();
        let count = |state: &State| {
            palette_items(state)
                .iter()
                .filter(|i| i.group == "Threads")
                .count()
        };
        assert_eq!(count(&state), PALETTE_THREAD_BROWSE_LIMIT, "browse caps");
        state.rest.palette_query.text = "needle".to_owned();
        let items = palette_items(&state);
        let found: Vec<&str> = items
            .iter()
            .filter(|i| i.group == "Threads")
            .map(|i| i.label.as_str())
            .collect();
        assert_eq!(found, ["needle past slice"], "search sees past the slice");
    }

    #[test]
    fn palette_newest_first_within_tiers_and_all_mix() {
        // v1 62b5248: threads sort `updated_at` desc
        // before tier ranking (input order inside a tier
        // is newest-first), the browse slice is the most
        // recent, and All mixes active + archived by
        // activity (`byPaletteActivity`).
        let mut state = State::default();
        state.rest.open_palette();
        let project = state.projects[0].clone();
        let thread = state.projects[0].threads[0].clone();
        let row = |title: &str, name: &str, at: &str| {
            let mut p = project.clone();
            p.name = name.to_owned();
            let mut th = thread.clone();
            th.id = title.to_owned();
            th.title = title.to_owned();
            th.updated_at = at.to_owned();
            p.threads = vec![th];
            p
        };
        state.projects = vec![
            row("cafe old", "Zed", "2026-12-01T09:00:00Z"),
            row("cafe new", "Zed", "2026-12-03T09:00:00Z"),
            row("other", "Cafe", "2026-12-04T09:00:00Z"),
            row("cafe mid", "Zed", "2026-12-02T09:00:00Z"),
        ];
        state.recents.clear();
        state.rest.tasks.clear();
        let labels = |state: &State, group: &str| {
            palette_items(state)
                .into_iter()
                .filter(|i| i.group == group)
                .map(|i| i.label)
                .collect::<Vec<_>>()
        };
        // Browsing: pure newest-first.
        assert_eq!(
            labels(&state, "Threads"),
            ["other", "cafe new", "cafe mid", "cafe old"]
        );
        // Query: exact-label tier newest-first, then the
        // project-name-only row despite being newest.
        state.rest.palette_query.text = "cafe".to_owned();
        assert_eq!(
            labels(&state, "Threads"),
            ["cafe new", "cafe mid", "cafe old", "other"]
        );
        // All: archived rows interleave by activity.
        state.rest.palette_query.text.clear();
        state.rest.palette_tab = PaletteTab::All;
        state.rest.archived_key = Some(String::new());
        state.rest.archived = Load::Ready(vec![ArchivedRow {
            id: "arch-1".to_owned(),
            project_id: String::new(),
            title: "archived between".to_owned(),
            updated_at: "2026-12-02T12:00:00Z".to_owned(),
            matched_seq: None,
            matched_item_id: None,
        }]);
        assert_eq!(
            labels(&state, "Threads"),
            [
                "other",
                "cafe new",
                "archived between",
                "cafe mid",
                "cafe old"
            ]
        );
        // Archived tab: archived only, no other groups.
        state.rest.palette_tab = PaletteTab::Archived;
        let items = palette_items(&state);
        assert!(items.iter().all(|i| i.group == "Threads"));
        assert_eq!(labels(&state, "Threads"), ["archived between"]);
    }

    #[test]
    fn palette_notes_themes_groups_and_task_order() {
        // v1 group order Suggested / Threads / Notes /
        // Tasks / Projects / Themes; task rows newest
        // first with key/status keywords.
        let mut state = State::default();
        state.rest.open_palette();
        state.rest.tasks = vec![
            live_task("a", 1, "2026-12-01T09:00:00Z"),
            live_task("b", 1, "2026-12-03T09:00:00Z"),
        ];
        state.rest.tasks[0].title = "older task".to_owned();
        state.rest.tasks[0].key = "TSK-1".to_owned();
        state.rest.tasks[1].title = "newer task".to_owned();
        state.rest.tasks[1].key = "TSK-2".to_owned();
        state.rest.tasks[1].status = TaskStatus::Running;
        let items = palette_items(&state);
        let mut groups: Vec<&str> = Vec::new();
        for item in &items {
            if groups.last() != Some(&item.group) {
                groups.push(item.group);
            }
        }
        assert_eq!(
            groups,
            [
                "Suggested",
                "Threads",
                "Notes",
                "Tasks",
                "Projects",
                "Themes"
            ]
        );
        let notes: Vec<&str> = items
            .iter()
            .filter(|i| i.group == "Notes")
            .map(|i| i.label.as_str())
            .collect();
        assert_eq!(notes, ["New note", "Capture note\u{2026}", "Open Notes"]);
        let tasks: Vec<&PaletteItem> = items.iter().filter(|i| i.group == "Tasks").collect();
        assert_eq!(tasks[0].label, "newer task");
        assert_eq!(tasks[0].keywords, "TSK-2 TSK 2 Running");
        assert_eq!(tasks[1].label, "older task");
        // Keyword search reaches notes commands and tasks
        // by spaced key / status (v1 keywords).
        state.rest.palette_query.text = "jot".to_owned();
        assert!(
            palette_items(&state)
                .iter()
                .any(|i| i.label == "Capture note\u{2026}")
        );
        state.rest.palette_query.text = "tsk 2".to_owned();
        assert!(
            palette_items(&state)
                .iter()
                .any(|i| i.label == "newer task")
        );
        // Themes toggle flips mode + settings slot, meta
        // naming the destination.
        state.rest.palette_query.text.clear();
        let theme = palette_items(&state)
            .into_iter()
            .find(|i| i.group == "Themes")
            .expect("themes row");
        assert_eq!(theme.label, "Toggle theme");
        assert_eq!(theme.meta, "Switch to dark");
        run_palette(&mut state, PaletteAction::ToggleTheme);
        assert_eq!(state.mode, crate::Mode::Dark);
        assert_eq!(state.settings.theme, 1);
        let theme = palette_items(&state)
            .into_iter()
            .find(|i| i.group == "Themes")
            .expect("themes row");
        assert_eq!(theme.meta, "Switch to light");
        // Note rows: newest first, deleted out, untitled
        // labelled, preview in keywords (v1 noteItems).
        let row = |id: &str, title: &str, preview: &str, updated: &str, deleted: bool| {
            crate::dock_rpc::NoteRow {
                id: id.to_owned(),
                scope: "global".to_owned(),
                project_id: None,
                thread_id: None,
                title: title.to_owned(),
                preview: preview.to_owned(),
                checklist: (0, 0),
                pinned: false,
                revision: 1,
                updated_at: updated.to_owned(),
                deleted,
                created_by_thread: None,
                category: None,
                stale_path: None,
                undated: false,
            }
        };
        state.dock.set_notes_for_test(vec![
            row("n-old", "Old note", "alpha", "2026-12-01T09:00:00Z", false),
            row("n-new", "", "beta preview", "2026-12-03T09:00:00Z", false),
            row("n-del", "Gone", "gamma", "2026-12-04T09:00:00Z", true),
        ]);
        let items = palette_items(&state);
        let notes: Vec<&str> = items
            .iter()
            .filter(|i| i.group == "Notes")
            .map(|i| i.label.as_str())
            .collect();
        assert_eq!(
            notes,
            [
                "New note",
                "Capture note\u{2026}",
                "Open Notes",
                "Untitled",
                "Old note"
            ]
        );
        state.rest.palette_query.text = "beta".to_owned();
        assert!(
            palette_items(&state).iter().any(|i| i.label == "Untitled"),
            "preview keyword reaches the row"
        );
        state.rest.palette_query.text.clear();
        // Capture opens the quick overlay, no notice fake.
        run_palette(&mut state, PaletteAction::CaptureNote);
        assert!(state.dock.quick_note().is_some());
        assert!(state.rest.notice.is_none());
        state.dock.quick_discard();
        // Open Notes selects the dock Notes tab.
        run_palette(&mut state, PaletteAction::OpenNotes);
        assert!(state.dock.open);
        assert_eq!(state.dock.active, Some(crate::dock::Tab::Notes));
        assert!(!state.rest.palette_open);
    }

    #[test]
    fn palette_theme_preset_and_clear_background_rows() {
        // v1 themeItems (8b581ff): Toggle theme, then
        // `Theme: {name}` per catalog theme of the current
        // variant (Active meta on the active one), then
        // Clear background only while a backdrop is set.
        // No Live background row: live backdrops are not
        // ported, so the item would be dead.
        let mut state = State::default();
        state.rest.open_palette();
        state.settings.theme_studio.persist = false;
        let themes: Vec<(String, String)> = palette_items(&state)
            .into_iter()
            .filter(|i| i.group == "Themes")
            .map(|i| (i.label, i.meta))
            .collect();
        // Light variant by default: toggle + 18 catalog rows.
        assert_eq!(
            themes.len(),
            1 + crate::theme::list(crate::theme::Variant::Light).len()
        );
        assert_eq!(themes[0].0, "Toggle theme");
        assert_eq!(
            themes[1],
            ("Theme: Koko Bone".to_owned(), "Active".to_owned())
        );
        assert!(
            themes
                .iter()
                .any(|(label, _)| label == "Theme: Catppuccin Latte")
        );
        assert!(
            !themes
                .iter()
                .any(|(label, _)| label.contains("Live background"))
        );
        assert!(!themes.iter().any(|(label, _)| label == "Clear background"));
        // Keyword search reaches a preset by id/category.
        state.rest.palette_query.text = "catppuccin editor".to_owned();
        assert!(
            palette_items(&state)
                .iter()
                .any(|i| i.label == "Theme: Catppuccin Latte"),
            "id + category keywords must hit"
        );
        state.rest.palette_query.text = "catppuccin".to_owned();
        let hits: Vec<String> = palette_items(&state)
            .into_iter()
            .filter(|i| i.group == "Themes")
            .map(|i| i.label)
            .collect();
        assert_eq!(hits, ["Theme: Catppuccin Latte"]);
        // Selecting applies + records like the picker.
        state.rest.palette_query.text.clear();
        run_palette(&mut state, PaletteAction::SelectTheme("catppuccin"));
        assert_eq!(state.settings.theme_studio.light_id, "catppuccin");
        assert_eq!(state.settings.theme_studio.dark_id, "koko");
        let active: Vec<String> = palette_items(&state)
            .into_iter()
            .filter(|i| i.group == "Themes" && i.meta == "Active")
            .map(|i| i.label)
            .collect();
        assert_eq!(active, ["Theme: Catppuccin Latte"]);
        // A stored backdrop adds Clear background; running
        // it clears the kind and the row goes away.
        state.settings.theme_studio = crate::theme::ThemeState::parse(
            &serde_json::json!({ "backgrounds": { "light": { "kind": "gradient" } } }),
        );
        state.settings.theme_studio.persist = false;
        assert!(
            palette_items(&state)
                .iter()
                .any(|i| i.label == "Clear background")
        );
        run_palette(&mut state, PaletteAction::ClearBackground);
        assert_eq!(
            state
                .settings
                .theme_studio
                .background_kind(crate::theme::Variant::Light),
            None
        );
        assert!(
            !palette_items(&state)
                .iter()
                .any(|i| i.label == "Clear background")
        );
    }

    #[test]
    fn palette_fold_and_non_thread_single_tier() {
        assert_eq!(fold_palette("Café Œuvre ß İ"), "cafe oeuvre ss i");
        assert_eq!(fold_palette("cafe\u{301}"), "cafe", "decomposed accent");
        assert_eq!(
            PaletteQuery::new("cafe").label_ranges("cafe\u{301} x"),
            [(0, 6)],
            "combining mark rides the highlight"
        );
        assert!(
            PaletteQuery::new("cafe").label_ranges("plain").is_empty(),
            "no label match, no ranges (keywords never consulted)"
        );
        // Non-thread groups keep one tier: a folded-only
        // task ahead of an exact one stays ahead.
        let mut state = State::default();
        state.rest.open_palette();
        state.projects.clear();
        state.recents.clear();
        state.rest.tasks = vec![
            live_task("a", 1, "2026-12-09T09:00:00Z"),
            live_task("b", 1, "2026-12-09T09:00:00Z"),
        ];
        state.rest.tasks[0].title = "café task".to_owned();
        state.rest.tasks[1].title = "cafe task".to_owned();
        state.rest.palette_query.text = "cafe".to_owned();
        let items = palette_items(&state);
        let labels: Vec<&str> = items
            .iter()
            .filter(|i| i.group == "Tasks")
            .map(|i| i.label.as_str())
            .collect();
        assert_eq!(labels, ["café task", "cafe task"]);
        let suggested = items.iter().find(|i| i.group == "Suggested");
        assert!(suggested.is_none(), "no suggested row matches cafe");
    }

    #[test]
    fn palette_split_right_mirrors_then_focus_swaps() {
        let mut s = State {
            transcript: vec![crate::transcript::Turn {
                user: "hi".to_owned(),
                ..crate::transcript::Turn::default()
            }],
            ..State::default()
        };
        run_palette(&mut s, PaletteAction::SplitRight);
        assert_eq!(s.rest.panes, vec![2, 2]);
        assert_eq!(s.rest.active_pane, 1);
        assert_eq!(s.rest.split_cache.len(), 1, "inactive pane cached");
        // Picking another thread loads the active pane.
        s.select_thread(3);
        assert_eq!(s.rest.panes, vec![2, 3]);
        s.transcript.clear(); // pane 3 loaded (no turns)
        // Header focus swaps back to the cached thread.
        focus_split(&mut s);
        assert_eq!(s.selected, 2);
        assert_eq!(s.rest.active_pane, 0);
        assert_eq!(s.transcript.len(), 1);
        assert!(s.rest.split_cache.is_empty());
        close_split(&mut s);
        assert!(s.rest.panes.is_empty());
    }

    #[test]
    fn palette_go_back_walks_threads_and_pages() {
        let mut s = State::default();
        s.select_thread(3);
        s.select_thread(8);
        run_palette(&mut s, PaletteAction::OpenTasks);
        assert_eq!(s.rest.page, Page::Tasks);
        run_palette(&mut s, PaletteAction::GoBack);
        assert_eq!(s.rest.page, Page::Home);
        assert_eq!(s.selected, 8);
        go_back(&mut s);
        assert_eq!(s.selected, 3);
        go_back(&mut s);
        assert_eq!(s.selected, 2);
        go_back(&mut s);
        assert_eq!(s.selected, 2, "empty stack is a no-op");
    }

    #[test]
    fn rebindable_long_tail_dispatches_through_table() {
        use rune::Mods;
        let cmd_shift = |c: char| KeyEvent {
            key: Key::Command(c),
            mods: Mods {
                cmd: true,
                ctrl: !crate::keybindings::is_mac(),
                shift: true,
                ..Mods::default()
            },
        };
        let cmd = |c: char| KeyEvent {
            key: Key::Command(c),
            mods: Mods {
                cmd: true,
                ctrl: !crate::keybindings::is_mac(),
                ..Mods::default()
            },
        };
        let mut s = State::default();
        let mut tx = rune::Tx::default();
        // New chat ships on mod+n; unbinding kills it,
        // rebinding search to alt+k moves the palette.
        assert!(key(&mut s, &cmd('n'), &mut tx));
        assert!(s.new_chat);
        s.new_chat = false;
        s.settings.keybindings.set("new-chat", None);
        assert!(!key(&mut s, &cmd('n'), &mut tx));
        s.settings
            .keybindings
            .set("open-search", crate::keybindings::parse_chord("alt+k"));
        assert!(!key(&mut s, &cmd('k'), &mut tx), "default moved");
        let alt_k = KeyEvent {
            key: Key::Text("k".to_owned()),
            mods: Mods {
                alt: true,
                ..Mods::default()
            },
        };
        assert!(key(&mut s, &alt_k, &mut tx));
        assert!(s.rest.palette_open);
        assert!(key(&mut s, &alt_k, &mut tx));
        assert!(!s.rest.palette_open);
        // Back/forward walk the history stack.
        s.select_thread(3);
        s.select_thread(8);
        let back = if crate::keybindings::is_mac() {
            cmd('[')
        } else {
            KeyEvent {
                key: Key::Left,
                mods: Mods {
                    alt: true,
                    ..Mods::default()
                },
            }
        };
        let forward = if crate::keybindings::is_mac() {
            cmd(']')
        } else {
            KeyEvent {
                key: Key::Right,
                mods: Mods {
                    alt: true,
                    ..Mods::default()
                },
            }
        };
        assert!(key(&mut s, &back, &mut tx));
        assert_eq!(s.selected, 3);
        assert!(key(&mut s, &forward, &mut tx));
        assert_eq!(s.selected, 8);
        // Split down, close pane, reopen tab.
        assert!(key(&mut s, &cmd_shift('\\'), &mut tx));
        assert_eq!(s.rest.panes.len(), 2);
        assert!(s.rest.split_down);
        assert!(key(&mut s, &cmd_shift('w'), &mut tx));
        assert!(s.rest.panes.is_empty());
        assert!(key(&mut s, &cmd_shift('t'), &mut tx));
        assert_eq!(s.rest.panes.len(), 2);
        assert!(s.rest.split_down, "orientation restored");
        close_split(&mut s);
        // Snooze opens the dialog; unread marks.
        assert!(key(&mut s, &cmd_shift('z'), &mut tx));
        assert!(matches!(s.rest.dialog, Some(Dialog::Snooze { .. })));
        s.rest.dialog = None;
        assert!(key(&mut s, &cmd_shift('u'), &mut tx));
        assert!(s.thread_at(s.selected).is_some_and(|th| th.unread));
        // Parent: only a subagent thread has one.
        let parent_key = if crate::keybindings::is_mac() {
            KeyEvent {
                key: Key::Up,
                mods: Mods {
                    cmd: true,
                    ..Mods::default()
                },
            }
        } else {
            KeyEvent {
                key: Key::Up,
                mods: Mods {
                    alt: true,
                    ..Mods::default()
                },
            }
        };
        assert!(!key(&mut s, &parent_key, &mut tx), "no parent");
        s.projects[0].threads[0].id = "parent-1".to_owned();
        let at = s.selected;
        if let Some(th) = s.thread_at_mut(at) {
            th.subagent = true;
            th.parent_thread_id = Some("parent-1".to_owned());
        }
        assert!(key(&mut s, &parent_key, &mut tx));
        assert_eq!(s.selected, 0);
        // Queued: edit newest into the composer, send
        // oldest as a steer.
        let item = |id: &str, text: &str| crate::features::QueuedItem {
            id: id.to_owned(),
            thread_id: String::new(),
            message: format!(r#"{{"parts":[{{"type":"text","text":"{text}"}}]}}"#),
            paused: false,
            blocked_reason: None,
        };
        s.features.queued = vec![item("q1", "oldest"), item("q2", "newest")];
        s.features.queued_thread = crate::current_thread_id(&s);
        assert!(key(&mut s, &cmd_shift('e'), &mut tx));
        assert_eq!(s.draft.text, "newest");
        assert_eq!(
            s.features.queued_editing.as_ref().map(|e| e.id.as_str()),
            Some("q2")
        );
        let send_oldest = KeyEvent {
            key: Key::Enter,
            mods: Mods {
                cmd: true,
                ctrl: !crate::keybindings::is_mac(),
                shift: true,
                ..Mods::default()
            },
        };
        assert!(key(&mut s, &send_oldest, &mut tx));
        assert_eq!(s.features.queued.len(), 1);
        assert_eq!(s.features.queued[0].id, "q2");
        assert!(matches!(
            s.features.outbox.last(),
            Some(crate::features::Call::QueueSteer { id, .. }) if id == "q1"
        ));
        // Recorder: capture, conflict holds, Escape.
        s.settings.open = true;
        s.settings.kb_recording = Some("new-chat");
        assert!(key(&mut s, &cmd_shift('k'), &mut tx));
        assert!(s.settings.kb_recording.is_none());
        assert!(s.settings.keybindings.customized("new-chat"));
        s.settings.kb_recording = Some("open-search");
        assert!(key(&mut s, &cmd_shift('k'), &mut tx));
        assert!(s.settings.kb_pending.is_some(), "conflict held");
        s.settings.kb_pending = None;
        s.settings.kb_recording = Some("open-search");
        let esc = KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        };
        assert!(key(&mut s, &esc, &mut tx));
        assert!(s.settings.kb_recording.is_none());
        // Terminal ownership: shipped mod+n stays the
        // shell's off macOS; a custom binding reaches.
        s.settings.open = false;
        s.settings.keybindings.reset_all();
        s.rest.term_focused = true;
        if !crate::keybindings::is_mac() {
            assert!(!key(&mut s, &cmd('n'), &mut tx));
            s.settings
                .keybindings
                .set("new-chat", crate::keybindings::parse_chord("mod+n"));
            assert!(key(&mut s, &cmd('n'), &mut tx));
            assert!(s.new_chat);
        }
    }

    #[test]
    fn palette_unread_and_next_attention_v1_order() {
        let mut s = State::default();
        // Mark unread sets the signal; selecting clears it.
        run_palette(&mut s, PaletteAction::MarkUnread);
        assert!(s.thread_at(2).is_some_and(|th| th.unread));
        s.select_thread(3);
        s.select_thread(2);
        assert!(!s.thread_at(2).is_some_and(|th| th.unread));
        // Order: pending (5) > failed (3) > unread (8),
        // cycling after current in that list, wrapping.
        // The seed failure is stamped 2026-12-09, past
        // v1's four-hour claim; a fresh stamp claims.
        s.projects[1].threads[0].updated_at = crate::daemon::rfc3339_utc(crate::daemon::now_unix());
        s.projects[1].threads[2].status = Status::Pending; // flat 5
        s.recents[0].unread = true; // flat 8
        run_palette(&mut s, PaletteAction::NextAttention);
        assert_eq!(s.selected, 5, "blocked first");
        run_palette(&mut s, PaletteAction::NextAttention);
        assert_eq!(s.selected, 3, "then failed");
        run_palette(&mut s, PaletteAction::NextAttention);
        assert_eq!(s.selected, 8, "then unread");
        assert!(!s.thread_at(8).is_some_and(|th| th.unread), "select reads");
        run_palette(&mut s, PaletteAction::NextAttention);
        assert_eq!(s.selected, 5, "wraps");
        // Mark-all-read clears every signal.
        s.recents[1].unread = true;
        mark_all_read(&mut s);
        assert!(!s.thread_at(9).is_some_and(|th| th.unread));
    }

    #[test]
    fn mark_all_read_scope_matches_v1_targets() {
        let mut s = State::default();
        for th in s
            .projects
            .iter_mut()
            .flat_map(|p| &mut p.threads)
            .chain(&mut s.recents)
        {
            th.unread = true;
        }
        let total = mark_all_read_count(&s);
        assert!(total > 3);
        // Snoozed, other-machine and child rows keep
        // their marks (v1 markAllReadTargets).
        s.projects[0].threads[0].snoozed = true;
        s.projects[0].threads[1].machine_id = Some("m2".to_owned());
        s.projects[0].threads[2].parent_thread_id = Some("p".to_owned());
        assert_eq!(mark_all_read_count(&s), total - 3);
        mark_all_read(&mut s);
        assert_eq!(mark_all_read_count(&s), 0);
        assert!(s.projects[0].threads[0].unread, "snoozed kept");
        assert!(s.projects[0].threads[1].unread, "remote kept");
        assert!(s.projects[0].threads[2].unread, "child kept");
    }

    #[test]
    fn palette_settle_refusals_and_live_outbox_rollback() {
        let mut s = State::default();
        s.projects[0].threads[2].status = Status::Pending;
        run_palette(&mut s, PaletteAction::SettleThread);
        assert!(!s.thread_at(2).is_some_and(|th| th.settled));
        assert!(
            s.rest
                .notice
                .as_deref()
                .is_some_and(|n| n.contains("waiting"))
        );
        s.projects[0].threads[2].status = Status::Idle;
        run_palette(&mut s, PaletteAction::SettleThread);
        assert!(s.thread_at(2).is_some_and(|th| th.settled));
        run_palette(&mut s, PaletteAction::SettleThread);
        assert!(
            s.rest
                .notice
                .as_deref()
                .is_some_and(|n| n.contains("already settled"))
        );
        // Live: optimistic flag + queued threads.update,
        // daemon error rolls it back with the notice named.
        let (cmd_tx, _cmd_rx) = std::sync::mpsc::channel();
        let (_ev_tx, ev_rx) = std::sync::mpsc::channel();
        s.client = Some(crate::daemon::Handle {
            events: ev_rx,
            commands: cmd_tx,
        });
        s.projects[1].threads[1].id = "t-live".to_owned(); // flat 4
        s.select_thread(4);
        run_palette(&mut s, PaletteAction::SettleThread);
        assert!(s.thread_at(4).is_some_and(|th| th.settled));
        assert_eq!(
            s.rest.palette_outbox,
            vec![PaletteCall::Settle {
                thread_id: "t-live".to_owned()
            }]
        );
        s.apply(crate::daemon::Event::Palette {
            call: Box::new(PaletteCall::Settle {
                thread_id: "t-live".to_owned(),
            }),
            result: Err("refused".to_owned()),
        });
        assert!(!s.thread_at(4).is_some_and(|th| th.settled), "rolled back");
        assert!(
            s.rest
                .notice
                .as_deref()
                .is_some_and(|n| n.contains("Settle failed"))
        );
    }

    #[test]
    fn archive_and_rename_queue_live_and_roll_back() {
        let mut s = State::default();
        // Seeded rename: local title, nothing queued/recorded.
        s.rest.rename_thread = Some(2);
        s.rest.rename_input = TextEdit::new("Seeded name");
        commit_rename(&mut s);
        assert_eq!(s.thread_at(2).unwrap().title, "Seeded name");
        assert!(s.rest.palette_outbox.is_empty() && s.rest.intents.is_empty());
        // Unchanged title sends nothing even live.
        let (cmd_tx, _cmd_rx) = std::sync::mpsc::channel();
        let (_ev_tx, ev_rx) = std::sync::mpsc::channel();
        s.client = Some(crate::daemon::Handle {
            events: ev_rx,
            commands: cmd_tx,
        });
        s.projects[0].threads[2].id = "t-live".to_owned(); // flat 2
        s.rest.rename_thread = Some(2);
        s.rest.rename_input = TextEdit::new("Seeded name");
        commit_rename(&mut s);
        assert!(s.rest.palette_outbox.is_empty(), "unchanged is a no-op");
        // Live rename: optimistic title + queued update; a
        // refusal restores the previous title, named.
        s.rest.rename_thread = Some(2);
        s.rest.rename_input = TextEdit::new("Live name");
        commit_rename(&mut s);
        assert_eq!(s.thread_at(2).unwrap().title, "Live name");
        assert_eq!(
            s.rest.palette_outbox,
            vec![PaletteCall::Rename {
                thread_id: "t-live".to_owned(),
                title: "Live name".to_owned(),
                previous: "Seeded name".to_owned(),
            }]
        );
        s.rest.palette_outbox.clear();
        s.apply(crate::daemon::Event::Palette {
            call: Box::new(PaletteCall::Rename {
                thread_id: "t-live".to_owned(),
                title: "Live name".to_owned(),
                previous: "Seeded name".to_owned(),
            }),
            result: Err("refused".to_owned()),
        });
        assert_eq!(s.thread_at(2).unwrap().title, "Seeded name", "rolled back");
        assert!(
            s.rest
                .notice
                .as_deref()
                .is_some_and(|n| n.contains("Rename failed"))
        );
        // Live archive: dialog captures the id, confirm queues
        // threads.archive and keeps the row until it settles;
        // the settle drops the row, selection clamps.
        s.select_thread(2);
        run_palette(&mut s, PaletteAction::ArchiveThread);
        assert!(matches!(
            s.rest.dialog,
            Some(Dialog::Confirm {
                archive_thread: Some((2, ref id)),
                ..
            }) if id == "t-live"
        ));
        let count = s.thread_count();
        s.rest.dialog = None;
        confirm_archive(&mut s, 2, "t-live");
        assert_eq!(
            s.rest.palette_outbox,
            vec![PaletteCall::Archive {
                thread_id: "t-live".to_owned()
            }]
        );
        s.rest.palette_outbox.clear();
        assert_eq!(s.thread_count(), count, "row stays until settle");
        s.apply(crate::daemon::Event::Palette {
            call: Box::new(PaletteCall::Archive {
                thread_id: "t-live".to_owned(),
            }),
            result: Ok(Vec::new().into()),
        });
        assert_eq!(s.thread_count(), count - 1, "row dropped on settle");
        assert!(flat_thread_index(&s, "t-live").is_none());
        assert_eq!(s.rest.notice.as_deref(), Some("Thread archived."));
        // Refused archive keeps the row and names itself.
        s.apply(crate::daemon::Event::Palette {
            call: Box::new(PaletteCall::Archive {
                thread_id: "t-other".to_owned(),
            }),
            result: Err("new activity".to_owned()),
        });
        assert_eq!(s.thread_count(), count - 1);
        assert!(
            s.rest
                .notice
                .as_deref()
                .is_some_and(|n| n.contains("Archive failed"))
        );
        // Seeded archive drops the row locally by index.
        let mut seeded = State::default();
        let seeded_count = seeded.thread_count();
        confirm_archive(&mut seeded, 2, "");
        assert_eq!(seeded.thread_count(), seeded_count - 1);
        assert_eq!(seeded.rest.notice.as_deref(), Some("Thread archived."));
        assert!(!remove_thread_row(&mut seeded, 999, ""));
    }

    #[test]
    fn tag_edit_parses_queues_live_and_rolls_back() {
        let mut s = State::default();
        // Palette entry seeds the comma field from the
        // selected thread's tags (v1 startTagging).
        s.projects[0].threads[2].tags = vec!["urgent".to_owned(), "waiting".to_owned()];
        s.select_thread(2);
        run_palette(&mut s, PaletteAction::TagThread);
        assert_eq!(s.rest.tag_thread, Some(2));
        assert_eq!(s.rest.tag_input.text, "urgent, waiting");
        // Seeded commit: normalized parse (trim, collapse,
        // case-insensitive dedupe), local only.
        s.rest.tag_input = TextEdit::new(" Urgent  now , urgent now, beta ");
        commit_tags(&mut s);
        assert_eq!(
            s.thread_at(2).unwrap().tags,
            vec!["Urgent now".to_owned(), "beta".to_owned()]
        );
        assert!(s.rest.palette_outbox.is_empty());
        // Live commit queues threads.update {tags};
        // unchanged sends nothing; refusal rolls back.
        let (cmd_tx, _cmd_rx) = std::sync::mpsc::channel();
        let (_ev_tx, ev_rx) = std::sync::mpsc::channel();
        s.client = Some(crate::daemon::Handle {
            events: ev_rx,
            commands: cmd_tx,
        });
        s.projects[0].threads[2].id = "t-live".to_owned();
        s.rest.tag_thread = Some(2);
        s.rest.tag_id = Some("t-live".to_owned());
        s.rest.tag_input = TextEdit::new("Urgent now, beta");
        commit_tags(&mut s);
        assert!(s.rest.palette_outbox.is_empty(), "unchanged is a no-op");
        s.rest.tag_thread = Some(2);
        s.rest.tag_id = Some("t-live".to_owned());
        s.rest.tag_input = TextEdit::new("ship it");
        commit_tags(&mut s);
        assert_eq!(s.thread_at(2).unwrap().tags, vec!["ship it".to_owned()]);
        assert_eq!(
            s.rest.palette_outbox,
            vec![PaletteCall::Tags {
                thread_id: "t-live".to_owned(),
                tags: vec!["ship it".to_owned()],
                previous: vec!["Urgent now".to_owned(), "beta".to_owned()],
            }]
        );
        s.rest.palette_outbox.clear();
        s.apply(crate::daemon::Event::Palette {
            call: Box::new(PaletteCall::Tags {
                thread_id: "t-live".to_owned(),
                tags: vec!["ship it".to_owned()],
                previous: vec!["Urgent now".to_owned(), "beta".to_owned()],
            }),
            result: Err("refused".to_owned()),
        });
        assert_eq!(
            s.thread_at(2).unwrap().tags,
            vec!["Urgent now".to_owned(), "beta".to_owned()],
            "rolled back"
        );
        assert!(
            s.rest
                .notice
                .as_deref()
                .is_some_and(|n| n.contains("Tags failed"))
        );
    }

    #[test]
    fn archive_and_rename_refuse_no_id_rows_live() {
        let mut s = State::default();
        let (cmd_tx, _cmd_rx) = std::sync::mpsc::channel();
        let (_ev_tx, ev_rx) = std::sync::mpsc::channel();
        s.client = Some(crate::daemon::Handle {
            events: ev_rx,
            commands: cmd_tx,
        });
        // Live session, seeded (no-id) row: neither write
        // fakes a local success.
        let count = s.thread_count();
        let title = s.thread_at(2).unwrap().title.clone();
        confirm_archive(&mut s, 2, "");
        assert_eq!(s.thread_count(), count, "row kept");
        assert!(s.rest.palette_outbox.is_empty());
        assert!(
            s.rest
                .notice
                .as_deref()
                .is_some_and(|n| n.contains("Archive failed"))
        );
        s.rest.rename_thread = Some(2);
        s.rest.rename_input = TextEdit::new("Demo name");
        commit_rename(&mut s);
        assert_eq!(s.thread_at(2).unwrap().title, title, "title unpainted");
        assert!(s.rest.palette_outbox.is_empty());
        assert!(
            s.rest
                .notice
                .as_deref()
                .is_some_and(|n| n.contains("Rename failed"))
        );
        // A queued archive confirms once, however often the
        // dialog is confirmed before the drain.
        confirm_archive(&mut s, 2, "t-live");
        confirm_archive(&mut s, 2, "t-live");
        assert_eq!(s.rest.palette_outbox.len(), 1);
        s.rest.palette_outbox.clear();
        // Rename resolves by captured id after the list
        // shifts under the edit, and a second commit before
        // the drain coalesces onto the first call.
        s.projects[0].threads[2].id = "t-live".to_owned(); // flat 2
        let before = s.thread_at(2).unwrap().title.clone();
        s.rest.rename_thread = Some(0);
        s.rest.rename_id = Some("t-live".to_owned());
        s.rest.rename_input = TextEdit::new("First name");
        commit_rename(&mut s);
        assert_eq!(s.thread_at(2).unwrap().title, "First name");
        s.rest.rename_thread = Some(2);
        s.rest.rename_id = Some("t-live".to_owned());
        s.rest.rename_input = TextEdit::new("Second name");
        commit_rename(&mut s);
        assert_eq!(
            s.rest.palette_outbox,
            vec![PaletteCall::Rename {
                thread_id: "t-live".to_owned(),
                title: "Second name".to_owned(),
                previous: before,
            }],
            "coalesced, rollback target is the original title"
        );
        // A captured id that left the list refuses by name.
        s.rest.palette_outbox.clear();
        s.rest.rename_thread = Some(2);
        s.rest.rename_id = Some("t-gone".to_owned());
        s.rest.rename_input = TextEdit::new("Nowhere");
        commit_rename(&mut s);
        assert!(
            s.rest
                .notice
                .as_deref()
                .is_some_and(|n| n.contains("no longer listed"))
        );
        // Archive settle invalidates the Archived-tab cache.
        s.rest.archived_key = Some(String::new());
        s.rest.archived = Load::Ready(Vec::new());
        s.rest.apply_palette(
            &PaletteCall::Archive {
                thread_id: "t-live".to_owned(),
            },
            Ok(Vec::new().into()),
        );
        assert!(s.rest.archived_key.is_none());
        assert!(matches!(s.rest.archived, Load::Idle));
    }

    #[test]
    fn snooze_advances_wrapping_and_wake_flips_back() {
        let mut s = State::default();
        // Selected 2 snoozes -> advance to 3.
        let selected = s.selected;
        snooze_preset_at(&mut s, selected, 1);
        assert!(s.thread_at(2).is_some_and(|th| th.snoozed));
        assert_eq!(s.selected, 3);
        // Wake from the palette row action.
        s.select_thread(2);
        run_palette(&mut s, PaletteAction::WakeThread);
        assert!(!s.thread_at(2).is_some_and(|th| th.snoozed));
        // Preset deadlines: elapsed + indefinite.
        assert_eq!(
            snooze_until(0, 1_700_000_000).as_deref(),
            Some("2023-11-14T22:43:20Z")
        );
        assert_eq!(snooze_until(5, 1_700_000_000), None);
        // 9am presets are local wall-clock (v1
        // morningAfter): 2023-11-14T22:13Z is Nov 15
        // 07:13 in Tokyo, so tomorrow morning is Nov 16
        // 09:00 JST = Nov 16 00:00Z; at UTC-5 it is
        // Nov 14 17:13, so Nov 15 09:00-05:00 = 14:00Z.
        assert_eq!(
            snooze_until_at(3, 1_700_000_000, |_| 9 * 3600).as_deref(),
            Some("2023-11-16T00:00:00Z")
        );
        assert_eq!(
            snooze_until_at(3, 1_700_000_000, |_| -5 * 3600).as_deref(),
            Some("2023-11-15T14:00:00Z")
        );
        assert_eq!(
            snooze_until_at(4, 1_700_000_000, |_| 0).as_deref(),
            Some("2023-11-21T09:00:00Z")
        );
        // Across the US spring-forward (2026-03-08
        // 07:00Z, -5 -> -4) tomorrow 9am holds wall
        // time: Mar 8 09:00 EDT = 13:00Z.
        let dst_start = crate::features::parse_iso_unix("2026-03-08T07:00:00Z").expect("instant");
        let mar7 = crate::features::parse_iso_unix("2026-03-07T17:00:00Z").expect("instant");
        assert_eq!(
            snooze_until_at(3, mar7, |secs| if secs < dst_start {
                -5 * 3600
            } else {
                -4 * 3600
            })
            .as_deref(),
            Some("2026-03-08T13:00:00Z")
        );
        // v1 snoozePresetLabel: a week out names the
        // local date, near presets stay short.
        let dec22 = crate::features::parse_iso_unix("2026-12-22T12:00:00Z").expect("instant");
        assert_eq!(
            snooze_preset_label_at(4, dec22, |_| 0),
            "Next week \u{b7} Dec 29"
        );
        assert_eq!(snooze_preset_label_at(3, dec22, |_| 0), "Tomorrow morning");
        assert_eq!(snooze_preset_label_at(5, dec22, |_| 0), "Indefinitely");
    }

    #[test]
    fn thread_menu_snooze_wake_custom_and_copy_reference() {
        let mut s = State::default();
        let mut tx = rune::Tx::default();
        // Snooze a non-selected row from its menu: the
        // row snoozes, selection stays (v1 advance is
        // for the open thread only).
        open_thread_menu(&mut s, 1, 40.0, 40.0);
        let at = sidebar_menu_rows(&s)
            .iter()
            .position(|row| row.label == "1 hour")
            .expect("preset row");
        pick_sidebar_menu(&mut s, &mut tx, at);
        let th = s.thread_at(1).expect("row");
        assert!(th.snoozed && !th.snoozed_indefinitely && th.snoozed_until.is_some());
        assert_eq!(s.selected, 2, "selection untouched");
        // Reopened menu: Snoozed label + Wake + Change
        // time; Wake clears every snooze field.
        open_thread_menu(&mut s, 1, 40.0, 40.0);
        let labels: Vec<String> = sidebar_menu_rows(&s)
            .iter()
            .map(|row| row.label.clone())
            .collect();
        assert!(
            labels.iter().any(|l| l.starts_with("Snoozed until ")),
            "{labels:?}"
        );
        assert!(labels.iter().any(|l| l == "Change time"));
        let at = labels.iter().position(|l| l == "Wake").expect("wake row");
        pick_sidebar_menu(&mut s, &mut tx, at);
        let th = s.thread_at(1).expect("row");
        assert!(!th.snoozed && th.snoozed_until.is_none() && !th.snoozed_indefinitely);
        // Custom… opens the dialog on that row; an
        // unreadable value errors and snoozes nothing,
        // a duration snoozes it.
        open_thread_menu(&mut s, 1, 40.0, 40.0);
        let at = sidebar_menu_rows(&s)
            .iter()
            .position(|row| row.label == "Custom\u{2026}")
            .expect("custom row");
        pick_sidebar_menu(&mut s, &mut tx, at);
        assert!(matches!(s.rest.dialog, Some(Dialog::Snooze { idx: 1, .. })));
        s.rest.dialog_input = TextEdit::new("whenever lol");
        commit_custom_snooze(&mut s);
        assert!(s.rest.dialog.is_some() && s.rest.dialog_error.is_some());
        assert!(!s.thread_at(1).is_some_and(|th| th.snoozed));
        s.rest.dialog_input = TextEdit::new("45m");
        commit_custom_snooze(&mut s);
        assert!(s.rest.dialog.is_none());
        assert!(s.thread_at(1).is_some_and(|th| th.snoozed));
        // Custom parsing (v1 parseCustomSnooze cases).
        let now = 1_700_000_000;
        assert_eq!(parse_custom_snooze("indefinitely", now), Some(None));
        assert_eq!(
            parse_custom_snooze("2 hours", now).flatten().as_deref(),
            Some("2023-11-15T00:13:20Z")
        );
        assert_eq!(
            parse_custom_snooze_at("tomorrow 9am", now, |_| 0)
                .flatten()
                .as_deref(),
            Some("2023-11-15T09:00:00Z")
        );
        // Bare instant is local wall-clock: 09:00 in
        // Tokyo is 00:00Z.
        assert_eq!(
            parse_custom_snooze_at("2023-11-16 09:00", now, |_| 9 * 3600)
                .flatten()
                .as_deref(),
            Some("2023-11-16T00:00:00Z")
        );
        assert_eq!(parse_custom_snooze("", now), None);
        assert_eq!(parse_custom_snooze("0m", now), None);
        assert_eq!(parse_custom_snooze("2020-01-01 09:00", now), None, "past");
        // Wake labels (v1 wakeLabel) + preset date.
        assert_eq!(
            wake_label_at(WakeUntil::Indefinitely, now, |_| 0),
            "indefinitely"
        );
        assert_eq!(
            wake_label_at(WakeUntil::At(Some("2023-11-14T23:30:00Z")), now, |_| 0),
            "until 11:30 PM"
        );
        assert_eq!(
            wake_label_at(WakeUntil::At(Some("2023-11-15T09:00:00Z")), now, |_| 0),
            "until tomorrow 9:00 AM"
        );
        assert_eq!(
            wake_label_at(WakeUntil::At(Some("2023-11-17T09:00:00Z")), now, |_| 0),
            "until Fri 9:00 AM"
        );
        assert_eq!(
            wake_label_at(WakeUntil::At(Some("2023-11-22T09:00:00Z")), now, |_| 0),
            "until Nov 22 9:00 AM"
        );
        assert_eq!(
            snooze_preset_label_at(4, now, |_| 0),
            "Next week \u{b7} Nov 21"
        );
        assert_eq!(snooze_preset_label_at(0, now, |_| 0), "30 minutes");
        // Copy reference text (v1 threadCopyReference),
        // machine-scoped link for remote rows.
        let th = s.thread_at_mut(1).expect("row");
        th.id = "t-1".to_owned();
        th.title = "  Fix   the thing ".to_owned();
        th.cwd = "/w/app".to_owned();
        th.provider_kind = "codex".to_owned();
        th.model = "gpt-x".to_owned();
        th.machine_id = Some("mac-1".to_owned());
        assert_eq!(
            thread_copy_reference(s.thread_at(1).expect("row")),
            "\u{201c}Fix the thing\u{201d} (thread t-1)\nFolder: /w/app\nAgent: Codex \u{b7} gpt-x\nkoko://thread/mac-1/t-1"
        );
        open_thread_menu(&mut s, 1, 40.0, 40.0);
        assert!(
            sidebar_menu_rows(&s)
                .iter()
                .any(|row| row.label == "Copy reference"),
            "daemon row carries copy reference"
        );
    }

    #[test]
    fn palette_new_space_dialog_local_and_live() {
        let mut s = State::default();
        run_palette(&mut s, PaletteAction::NewSpace);
        assert_eq!(s.rest.dialog, Some(Dialog::NewSpace));
        // Empty name: error named, dialog stays, no space.
        commit_new_space(&mut s);
        assert!(s.rest.spaces.is_empty());
        assert!(s.rest.dialog_error.is_some());
        s.rest.dialog_input = TextEdit::new("  Work  ");
        commit_new_space(&mut s);
        assert_eq!(s.rest.spaces.len(), 1);
        assert_eq!(s.rest.spaces[0].name, "Work");
        assert_eq!(s.rest.active_space.as_deref(), Some("local-space-1"));
        assert!(s.rest.dialog.is_none());
        // Live: commit queues spaces.create busy; the settle
        // folds the daemon space and closes the dialog.
        let (cmd_tx, _cmd_rx) = std::sync::mpsc::channel();
        let (_ev_tx, ev_rx) = std::sync::mpsc::channel();
        s.client = Some(crate::daemon::Handle {
            events: ev_rx,
            commands: cmd_tx,
        });
        open_new_space(&mut s);
        assert_eq!(s.rest.palette_outbox, vec![PaletteCall::ListSpaces]);
        s.rest.palette_outbox.clear();
        s.rest.dialog_input = TextEdit::new("Play");
        commit_new_space(&mut s);
        assert!(s.rest.space_busy);
        commit_new_space(&mut s);
        assert_eq!(s.rest.palette_outbox.len(), 1, "no twin create");
        s.rest.apply_palette(
            &PaletteCall::CreateSpace {
                name: "Play".to_owned(),
                move_project: None,
            },
            Ok(vec![Space {
                id: "sp2".to_owned(),
                name: "Play".to_owned(),
                color: "green".to_owned(),
                is_default: false,
            }]
            .into()),
        );
        assert!(!s.rest.space_busy && s.rest.dialog.is_none());
        assert_eq!(s.rest.active_space.as_deref(), Some("sp2"));
        assert!(s.rest.spaces.iter().any(|sp| sp.id == "sp2"));
    }

    #[test]
    fn space_filter_scopes_sidebar_palette_and_attention() {
        let mut s = State::default();
        // Seed projects join spaces; ids make them known.
        s.projects[0].id = "p-alpha".to_owned();
        s.projects[0].space_id = Some("sp-work".to_owned());
        s.projects[1].id = "p-beta".to_owned();
        s.projects[1].space_id = Some("sp-play".to_owned());
        s.projects[2].id = "p-gamma".to_owned();
        // No spaces known: everything shows (feature off).
        assert!(s.projects.iter().all(|p| s.project_in_space(p)));
        // The list fold activates the first space (v1
        // `currentSpaceId`), then keeps a valid active one.
        s.rest.apply_palette(
            &PaletteCall::ListSpaces,
            Ok(vec![
                Space {
                    id: "sp-work".to_owned(),
                    name: "Work".to_owned(),
                    color: "blue".to_owned(),
                    is_default: true,
                },
                Space {
                    id: "sp-play".to_owned(),
                    name: "Play".to_owned(),
                    color: "pink".to_owned(),
                    is_default: false,
                },
            ]
            .into()),
        );
        assert_eq!(s.rest.active_space.as_deref(), Some("sp-work"));
        assert!(s.project_in_space(&s.projects[0]));
        assert!(!s.project_in_space(&s.projects[1]));
        assert!(!s.project_in_space(&s.projects[2]), "no space_id hides");
        // Free chat / global / unknown always show (v1
        // `inSpace`).
        assert!(s.project_id_in_space(""));
        assert!(s.project_id_in_space(crate::daemon::FREE_CHAT_PROJECT_ID));
        assert!(s.project_id_in_space("p-not-loaded"));
        assert!(!s.project_id_in_space("p-beta"));
        // Palette threads/projects scope to Work; recents
        // (free chat) stay.
        let labels: Vec<String> = palette_items(&s).iter().map(|i| i.label.clone()).collect();
        assert!(labels.iter().any(|l| l == "Alpha Service"));
        assert!(!labels.iter().any(|l| l == "Beta Mobile"));
        assert!(
            labels
                .iter()
                .any(|l| l == "Brainstorm names for the release")
        );
        // Next attention skips the other space's failure:
        // Beta's failed thread (flat 3) is out, so the
        // unread recent wins; in Play it would be first.
        s.recents[0].unread = true;
        s.selected = 2;
        run_palette(&mut s, PaletteAction::NextAttention);
        assert_eq!(s.selected, 8, "free-chat unread, not Beta failed");
        // A re-list without the active space falls back to
        // the first remaining space, never to all-spaces.
        s.rest.active_space = Some("sp-gone".to_owned());
        s.rest.apply_palette(
            &PaletteCall::ListSpaces,
            Ok(vec![Space {
                id: "sp-play".to_owned(),
                name: "Play".to_owned(),
                color: "pink".to_owned(),
                is_default: true,
            }]
            .into()),
        );
        assert_eq!(s.rest.active_space.as_deref(), Some("sp-play"));
        assert!(s.project_in_space(&s.projects[1]));
    }

    fn space(id: &str, name: &str, color: &str) -> Space {
        Space {
            id: id.to_owned(),
            name: name.to_owned(),
            color: color.to_owned(),
            is_default: false,
        }
    }

    fn default_space(id: &str, name: &str, color: &str) -> Space {
        Space {
            is_default: true,
            ..space(id, name, color)
        }
    }

    #[test]
    fn space_reorder_swap_adopt_and_rollback() {
        // v1 moveSpace: swap one place, spaces.reorder
        // {space_ids}, adopt the answered list; ends inert.
        let spaces = vec![
            default_space("a", "Personal", "blue"),
            space("b", "Work", "green"),
            space("c", "Play", "pink"),
        ];
        assert_eq!(
            reordered_space_ids(&spaces, "b", -1).unwrap(),
            ["b", "a", "c"]
        );
        assert_eq!(
            reordered_space_ids(&spaces, "b", 1).unwrap(),
            ["a", "c", "b"]
        );
        assert!(reordered_space_ids(&spaces, "a", -1).is_none());
        assert!(reordered_space_ids(&spaces, "c", 1).is_none());
        assert!(reordered_space_ids(&spaces, "gone", 1).is_none());

        let mut s = State::default();
        s.rest.spaces = spaces;
        // No client: named refusal, order untouched.
        move_space(&mut s, "b", -1);
        assert_eq!(s.rest.spaces[0].id, "a");
        assert!(s.rest.palette_outbox.is_empty());
        assert!(s.rest.dialog_error.is_some());

        // Optimistic swap already painted; refusal rolls
        // back to `previous`, success adopts the answer.
        s.rest.spaces.swap(0, 1);
        s.rest.space_busy = true;
        let call = PaletteCall::ReorderSpaces {
            space_ids: vec!["b".into(), "a".into(), "c".into()],
            previous: vec!["a".into(), "b".into(), "c".into()],
        };
        s.rest.apply_palette(&call, Err("offline".to_owned()));
        assert_eq!(
            s.rest
                .spaces
                .iter()
                .map(|sp| sp.id.as_str())
                .collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
        assert!(!s.rest.space_busy);
        s.rest.apply_palette(
            &call,
            Ok(vec![
                space("b", "Work", "green"),
                default_space("a", "Personal", "blue"),
                space("c", "Play", "pink"),
            ]
            .into()),
        );
        assert_eq!(s.rest.spaces[0].id, "b");
    }

    #[test]
    fn space_helpers_match_v1() {
        // spaceInitials / nextSpaceColor / deleteTarget.
        assert_eq!(space_initials("Side Projects"), "SP");
        assert_eq!(space_initials("Work"), "W");
        assert_eq!(space_initials("  my-cool_space.name "), "MC");
        assert_eq!(space_initials("🎉 party"), "P");
        assert_eq!(space_initials("🎉"), "");
        let spaces = vec![
            default_space("a", "Personal", "blue"),
            space("b", "Work", "green"),
        ];
        assert_eq!(next_space_color(&spaces), "purple");
        assert_eq!(
            space_delete_target(&spaces, "b").map(|sp| sp.id.as_str()),
            Some("a")
        );
        assert!(space_delete_target(&spaces, "a").is_none());
        assert!(space_delete_target(&spaces[..1], "a").is_none());
        // Unknown colour paints blue (v1 SpaceLogo).
        assert_eq!(space_swatch("chartreuse"), space_swatch("blue"));
        assert_eq!(space_swatch("amber").1, 0x001F_1405);
    }

    #[test]
    fn space_editor_delete_and_move_refuse_seeded_and_fold_live() {
        let mut s = State::default();
        s.rest.spaces = vec![
            default_space("sp-home", "Personal", "blue"),
            space("sp-work", "Work", "green"),
        ];
        s.rest.active_space = Some("sp-work".to_owned());
        s.projects[0].id = "p-alpha".to_owned();
        s.projects[0].space_id = Some("sp-work".to_owned());
        // Seeded/no-client: rename, delete and move refuse
        // named; nothing changes, nothing queues.
        open_edit_space(&mut s, "sp-work");
        s.rest.dialog_input = TextEdit::new("Job");
        commit_edit_space(&mut s);
        assert!(s.rest.dialog_error.is_some());
        assert_eq!(s.rest.spaces[1].name, "Work");
        s.rest.dialog = Some(Dialog::DeleteSpace {
            space_id: "sp-work".to_owned(),
        });
        commit_delete_space(&mut s);
        assert!(s.rest.dialog_error.is_some());
        assert_eq!(s.rest.spaces.len(), 2);
        move_project_to_space(&mut s, "p-alpha", "sp-home");
        assert_eq!(s.projects[0].space_id.as_deref(), Some("sp-work"));
        assert!(s.rest.palette_outbox.is_empty());
        assert!(s.rest.notice.is_some());
        // Default space never deletes, even live.
        let (cmd_tx, _cmd_rx) = std::sync::mpsc::channel();
        let (_ev_tx, ev_rx) = std::sync::mpsc::channel();
        s.client = Some(crate::daemon::Handle {
            events: ev_rx,
            commands: cmd_tx,
        });
        s.rest.dialog = Some(Dialog::DeleteSpace {
            space_id: "sp-home".to_owned(),
        });
        commit_delete_space(&mut s);
        assert!(s.rest.palette_outbox.is_empty());
        // Live rename/recolor queues spaces.update; the
        // settle adopts the daemon row and closes.
        open_edit_space(&mut s, "sp-work");
        s.rest.dialog_input = TextEdit::new("  Job  ");
        if let Some(Dialog::EditSpace { color, .. }) = &mut s.rest.dialog {
            *color = "pink".to_owned();
        }
        commit_edit_space(&mut s);
        assert!(s.rest.space_busy);
        assert_eq!(
            s.rest.palette_outbox,
            vec![PaletteCall::UpdateSpace {
                space_id: "sp-work".to_owned(),
                name: "Job".to_owned(),
                color: "pink".to_owned(),
            }]
        );
        s.rest.palette_outbox.clear();
        s.rest.apply_palette(
            &PaletteCall::UpdateSpace {
                space_id: "sp-work".to_owned(),
                name: "Job".to_owned(),
                color: "pink".to_owned(),
            },
            Ok(vec![space("sp-work", "Job", "pink")].into()),
        );
        assert!(!s.rest.space_busy && s.rest.dialog.is_none());
        assert_eq!(s.rest.spaces[1].name, "Job");
        assert_eq!(s.rest.spaces[1].color, "pink");
        // A refused update keeps the editor open, named.
        open_edit_space(&mut s, "sp-work");
        s.rest.apply_palette(
            &PaletteCall::UpdateSpace {
                space_id: "sp-work".to_owned(),
                name: "Job".to_owned(),
                color: "pink".to_owned(),
            },
            Err("You already have a space named Job.".to_owned()),
        );
        assert!(s.rest.dialog.is_some());
        assert!(s.rest.dialog_error.is_some());
        // Live move: optimistic, queues spaces.place shape
        // (no self machine known -> fallback fields), the
        // settle notices; already-there is a no-op.
        s.rest.dialog = None;
        move_project_to_space(&mut s, "p-alpha", "sp-home");
        assert_eq!(s.projects[0].space_id.as_deref(), Some("sp-home"));
        assert!(matches!(
            s.rest.palette_outbox.as_slice(),
            [PaletteCall::PlaceProject { machine_id: None, previous: Some(prev), .. }]
                if prev == "sp-work"
        ));
        let call = s.rest.palette_outbox.remove(0);
        s.rest.apply_palette(&call, Ok(PaletteOutcome::default()));
        assert_eq!(
            s.rest.notice.as_deref(),
            Some("Moved Alpha Service to Personal")
        );
        move_project_to_space(&mut s, "p-alpha", "sp-home");
        assert!(s.rest.palette_outbox.is_empty());
        // Live delete settle: space drops, active settles
        // on moved_to, notice names it.
        s.projects[0].space_id = Some("sp-work".to_owned());
        s.rest.dialog = Some(Dialog::DeleteSpace {
            space_id: "sp-work".to_owned(),
        });
        commit_delete_space(&mut s);
        let call = s.rest.palette_outbox.remove(0);
        s.rest.apply_palette(
            &call,
            Ok(PaletteOutcome {
                spaces: Vec::new(),
                moved_to: Some("sp-home".to_owned()),
                ..PaletteOutcome::default()
            }),
        );
        assert_eq!(s.rest.spaces.len(), 1);
        assert_eq!(s.rest.active_space.as_deref(), Some("sp-home"));
        assert_eq!(s.rest.notice.as_deref(), Some("Deleted Job"));
        assert!(s.rest.dialog.is_none());
    }

    #[test]
    fn move_to_new_space_and_undo_notice() {
        let mut s = State::default();
        s.rest.spaces = vec![
            default_space("sp-home", "Personal", "blue"),
            space("sp-work", "Work", "green"),
        ];
        s.rest.active_space = Some("sp-work".to_owned());
        s.projects[0].id = "p-alpha".to_owned();
        s.projects[0].space_id = Some("sp-work".to_owned());
        let (cmd_tx, _cmd_rx) = std::sync::mpsc::channel();
        let (_ev_tx, ev_rx) = std::sync::mpsc::channel();
        s.client = Some(crate::daemon::Handle {
            events: ev_rx,
            commands: cmd_tx,
        });
        // Move settles with Undo offered (origin exists);
        // pressing it moves back, offering no Undo itself.
        move_project_to_space(&mut s, "p-alpha", "sp-home");
        let call = s.rest.palette_outbox.remove(0);
        s.rest.apply_palette(&call, Ok(PaletteOutcome::default()));
        assert_eq!(
            s.rest
                .notice_undo
                .as_ref()
                .map(|u| u.origin_space_id.as_str()),
            Some("sp-work")
        );
        undo_notice_move(&mut s);
        assert_eq!(s.projects[0].space_id.as_deref(), Some("sp-work"));
        assert!(s.rest.notice.is_none() && s.rest.notice_undo.is_none());
        let call = s.rest.palette_outbox.remove(0);
        assert!(matches!(
            call,
            PaletteCall::PlaceProject {
                offer_undo: false,
                ..
            }
        ));
        s.rest.apply_palette(&call, Ok(PaletteOutcome::default()));
        assert_eq!(
            s.rest.notice.as_deref(),
            Some("Moved Alpha Service to Work")
        );
        assert!(s.rest.notice_undo.is_none(), "no Undo chain");
        // A stale Undo (notice replaced) is inert.
        s.rest.notice_undo = Some(NoticeUndo {
            project_id: "p-alpha".to_owned(),
            origin_space_id: "sp-home".to_owned(),
            notice: "Moved Alpha Service to Work".to_owned(),
        });
        s.rest.notice = Some("something else".to_owned());
        undo_notice_move(&mut s);
        assert_eq!(s.projects[0].space_id.as_deref(), Some("sp-work"));
        assert!(s.rest.palette_outbox.is_empty());
        // "New space…" opens the entry carrying the move;
        // live commit queues create with it, settle folds
        // the space active with no created notice (the
        // follow-up move toasts in main's fold).
        open_new_space_for_move(&mut s, "p-alpha");
        assert_eq!(s.rest.dialog, Some(Dialog::NewSpace));
        s.rest.palette_outbox.clear();
        s.rest.dialog_input = TextEdit::new("Play");
        commit_new_space(&mut s);
        assert_eq!(
            s.rest.palette_outbox,
            vec![PaletteCall::CreateSpace {
                name: "Play".to_owned(),
                move_project: Some("p-alpha".to_owned()),
            }]
        );
        let call = s.rest.palette_outbox.remove(0);
        s.rest
            .apply_palette(&call, Ok(vec![space("sp-play", "Play", "purple")].into()));
        assert_eq!(s.rest.active_space.as_deref(), Some("sp-play"));
        assert!(s.rest.new_space_move.is_none());
        assert_eq!(s.rest.notice.as_deref(), Some("something else"));
        // Seeded create-then-move lands the project in the
        // new active space; notice is the move's.
        s.client = None;
        open_new_space_for_move(&mut s, "p-alpha");
        s.rest.dialog_input = TextEdit::new("Side");
        commit_new_space(&mut s);
        let created = s.rest.active_space.clone().unwrap();
        assert_eq!(s.projects[0].space_id.as_deref(), Some(created.as_str()));
        assert_eq!(
            s.rest.notice.as_deref(),
            Some("Moved Alpha Service to Side")
        );
        // Plain open clears a pending move.
        open_new_space_for_move(&mut s, "p-alpha");
        open_new_space(&mut s);
        assert!(s.rest.new_space_move.is_none());
    }

    #[test]
    fn palette_space_switch_and_rename_rows() {
        let mut s = State::default();
        // No spaces: no rows (seeded palette unchanged).
        let labels: Vec<String> = palette_items(&s).iter().map(|i| i.label.clone()).collect();
        assert!(!labels.iter().any(|l| l.starts_with("Switch to")));
        assert!(!labels.iter().any(|l| l == "Rename space…"));
        s.rest.spaces = vec![
            default_space("sp-home", "Personal", "blue"),
            space("sp-work", "Work", "green"),
        ];
        s.rest.active_space = Some("sp-home".to_owned());
        let labels: Vec<String> = palette_items(&s).iter().map(|i| i.label.clone()).collect();
        assert!(labels.iter().any(|l| l == "Switch to Work"));
        assert!(!labels.iter().any(|l| l == "Switch to Personal"));
        assert!(labels.iter().any(|l| l == "Rename space…"));
        run_palette(&mut s, PaletteAction::SwitchSpace("sp-work".to_owned()));
        assert_eq!(s.rest.active_space.as_deref(), Some("sp-work"));
        run_palette(&mut s, PaletteAction::RenameSpace);
        assert!(matches!(
            s.rest.dialog,
            Some(Dialog::EditSpace { ref space_id, .. }) if space_id == "sp-work"
        ));
    }

    #[test]
    fn active_space_prefs_roundtrip_and_tolerant_read() {
        let dir =
            std::env::temp_dir().join(format!("koko-rune-space-prefs-{}", std::process::id()));
        let path = dir.join("space-prefs.json");
        assert_eq!(load_space_prefs_from(&path), (None, Vec::new()));
        let views = vec![
            ("sp-work".to_owned(), SpaceView::Thread("t-1".to_owned())),
            (
                "sp-play".to_owned(),
                SpaceView::Draft(Some("p-beta".to_owned())),
            ),
            ("sp-home".to_owned(), SpaceView::Draft(None)),
        ];
        save_space_prefs_to(&path, Some("sp-work"), &views).unwrap();
        assert_eq!(
            load_space_prefs_from(&path),
            (Some("sp-work".to_owned()), views)
        );
        save_space_prefs_to(&path, None, &[]).unwrap();
        assert_eq!(load_space_prefs_from(&path), (None, Vec::new()));
        std::fs::write(&path, "not json").unwrap();
        assert_eq!(load_space_prefs_from(&path), (None, Vec::new()));
        std::fs::write(&path, r#"{"space-id": "  "}"#).unwrap();
        assert_eq!(load_space_prefs_from(&path), (None, Vec::new()));
        // Malformed remembered chats drop, well-formed keep.
        std::fs::write(
            &path,
            r#"{"space-id":"a","space-views":{"a":{"kind":"thread","id":"t-9"},"b":{"kind":"thread"},"c":{"kind":"page"},"d":{"kind":"draft","project-id":null}}}"#,
        )
        .unwrap();
        let (active, views) = load_space_prefs_from(&path);
        assert_eq!(active.as_deref(), Some("a"));
        assert_eq!(views.len(), 2);
        assert!(views.contains(&("a".to_owned(), SpaceView::Thread("t-9".to_owned()))));
        assert!(views.contains(&("d".to_owned(), SpaceView::Draft(None))));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn space_switch_remembers_chat_and_follow_activates() {
        // v1 spaces/current.ts: switch keeps the page and
        // swaps the chat behind it; each space remembers
        // its chat; opening another space's thread makes
        // that space active; the active tile goes Home.
        let mut s = State::default();
        s.projects[0].id = "p-alpha".to_owned();
        s.projects[0].space_id = Some("sp-work".to_owned());
        s.projects[0].threads[0].id = "t-a0".to_owned();
        s.projects[0].threads[1].id = "t-a1".to_owned();
        s.projects[1].id = "p-beta".to_owned();
        s.projects[1].space_id = Some("sp-play".to_owned());
        s.projects[1].threads[0].id = "t-b0".to_owned();
        s.rest.spaces = vec![
            default_space("sp-work", "Work", "blue"),
            space("sp-play", "Play", "pink"),
        ];
        s.rest.active_space = Some("sp-work".to_owned());
        s.selected = 0;
        s.rest.page = Page::Tasks;
        // No remembered chat in Play: its first project's
        // draft, behind the Tasks page.
        assert!(switch_space(&mut s, "sp-play"));
        assert_eq!(s.rest.page, Page::Tasks);
        assert!(s.new_chat);
        assert_eq!(s.draft_project.as_deref(), Some("p-beta"));
        assert_eq!(
            s.rest.space_views.first(),
            Some(&("sp-work".to_owned(), SpaceView::Thread("t-a0".to_owned())))
        );
        // Opening Play's thread remembers it for Play.
        s.select_thread(3);
        assert_eq!(s.rest.page, Page::Home);
        s.rest.page = Page::Tasks;
        assert!(switch_space(&mut s, "sp-work"));
        assert_eq!(s.selected, 0, "Work's remembered thread");
        assert!(!s.new_chat);
        assert_eq!(s.rest.page, Page::Tasks, "page stays");
        assert!(switch_space(&mut s, "sp-play"));
        assert_eq!(s.selected, 3, "Play's remembered thread");
        // Active tile goes Home; same-space switch is a
        // no-op, unknown space too.
        assert!(!switch_space(&mut s, "sp-play"));
        assert!(!switch_space(&mut s, "sp-gone"));
        activate_space(&mut s, "sp-play");
        assert_eq!(s.rest.page, Page::Home);
        // Follow: opening Work's thread activates Work.
        s.select_thread(1);
        assert_eq!(s.rest.active_space.as_deref(), Some("sp-work"));
        // A stale remembered thread falls back to the
        // first project's draft.
        s.rest.space_views.retain(|(id, _)| id != "sp-play");
        s.rest
            .space_views
            .push(("sp-play".to_owned(), SpaceView::Thread("gone".to_owned())));
        assert!(switch_space(&mut s, "sp-play"));
        assert!(s.new_chat);
        assert_eq!(s.draft_project.as_deref(), Some("p-beta"));
    }

    #[test]
    fn palette_copy_surface_payload_per_surface() {
        let mut s = State::default();
        s.projects[0].threads[2].id = "t-42".to_owned();
        assert_eq!(
            run_palette(&mut s, PaletteAction::CopySurface).as_deref(),
            Some("koko://thread/t-42")
        );
        run_palette(&mut s, PaletteAction::OpenTasks);
        assert_eq!(
            run_palette(&mut s, PaletteAction::CopySurface).as_deref(),
            Some("koko://tasks")
        );
        s.settings.open = true;
        assert!(
            run_palette(&mut s, PaletteAction::CopySurface)
                .is_some_and(|text| text.starts_with("koko://settings/"))
        );
        // No intent is recorded for a real copy.
        assert!(s.rest.intents.is_empty());
    }

    #[test]
    fn terminal_explain_fix_staging_and_secret_hold() {
        use crate::terminal::{HistoryEntry, HistoryPage, In, Info, Out};
        use rune::Mods;
        let ev = |key: Key, mods: Mods| KeyEvent { key, mods };
        let shifted = if cfg!(target_os = "macos") {
            Mods {
                logo: true,
                cmd: true,
                shift: true,
                ..Mods::default()
            }
        } else {
            Mods {
                ctrl: true,
                cmd: true,
                shift: true,
                ..Mods::default()
            }
        };
        let mut s = State::default();
        let mut tx = rune::Tx::default();
        s.rest.terminal_open = true;
        s.rest.term.open(Some("t1".to_owned()));
        s.rest.term.apply(In::Listed(Ok(vec![Info {
            id: "term-1".to_owned(),
            thread_id: Some("t1".to_owned()),
            cwd: "/home/grope/koko".to_owned(),
            cols: 69,
            rows: 24,
            title: "zsh".to_owned(),
            alive: true,
            exit_code: None,
        }])));
        s.rest.term.apply(In::Output {
            terminal_id: "term-1".into(),
            bytes: b"error: boom\r\nsecond".to_vec(),
            replay: false,
        });
        // Blank selection: explain does nothing.
        assert!(terminal_key(
            &mut s,
            &ev(Key::Command('i'), shifted),
            &mut tx
        ));
        assert!(s.quotes.is_empty() && s.rest.term_ask_pending.is_none());
        // Select all, explain: history leg queues with
        // v1's stageAsk shape, chip waits for it.
        s.rest.term.select_all();
        s.rest.term.outbox.clear();
        assert!(terminal_key(
            &mut s,
            &ev(Key::Command('i'), shifted),
            &mut tx
        ));
        assert!(matches!(
            s.rest.term.outbox.last(),
            Some(Out::AskHistory { thread_id }) if thread_id == "t1"
        ));
        assert!(s.quotes.is_empty(), "nothing staged before history");
        // History answers: latest entry for this
        // terminal rides as context, chip lands.
        stage_term_ask(
            &mut s,
            Some(HistoryPage {
                entries: vec![
                    HistoryEntry {
                        terminal_id: "other".to_owned(),
                        command: "ls".to_owned(),
                        display_command: "ls".to_owned(),
                        exit_code: Some(0),
                        project_name: None,
                        cwd: "/elsewhere".to_owned(),
                        secret_like: false,
                        started_at: String::new(),
                        finished: true,
                    },
                    HistoryEntry {
                        terminal_id: "term-1".to_owned(),
                        command: "cargo test".to_owned(),
                        display_command: "cargo test".to_owned(),
                        exit_code: Some(101),
                        project_name: None,
                        cwd: "/home/grope/koko".to_owned(),
                        secret_like: false,
                        started_at: String::new(),
                        finished: true,
                    },
                ],
                total: 2,
                cap: 500,
            }),
        );
        assert_eq!(s.quotes.len(), 1);
        let quote = &s.quotes[0];
        assert_eq!(quote.thread_id, "t1");
        assert_eq!(quote.command.as_deref(), Some("cargo test"));
        assert_eq!(quote.exit_code, Some(101));
        assert!(quote.serialize().contains("> error: boom"));
        assert_eq!(
            s.rest.notice.as_deref(),
            Some("Explain added to the draft, review and send when ready")
        );
        // Secret-looking selection: held, not staged,
        // until Add to draft anyway.
        let key = format!("ghp_{}", "a".repeat(36));
        s.rest.term.apply(In::Output {
            terminal_id: "term-1".into(),
            bytes: format!("\r\n{key}").into_bytes(),
            replay: false,
        });
        s.rest.term.select_all();
        ask_term(&mut s, crate::quote::Intent::Fix);
        let hold = s.rest.term_secret_hold.as_ref().expect("held");
        assert_eq!(hold.provider, "GitHub");
        assert_eq!(s.quotes.len(), 1, "held selection not staged");
        // Menu paints only when open; explain row
        // enablement follows selection + thread.
        assert!(term_menu(&s, Tokens::of(crate::Mode::Light)).is_none());
        s.rest.term_menu = Some((900.0, 300.0));
        assert!(term_menu(&s, Tokens::of(crate::Mode::Light)).is_some());
    }

    #[test]
    fn terminal_menu_keyboard_nav_skips_disabled_and_picks() {
        // v1 overlay move: enabled only, wrapping,
        // from none down is first and up is last.
        let enabled = [true, true, true, false, false, true, true];
        assert_eq!(menu_move(None, &enabled, 1), Some(0));
        assert_eq!(menu_move(None, &enabled, -1), Some(6));
        assert_eq!(menu_move(Some(2), &enabled, 1), Some(5));
        assert_eq!(menu_move(Some(5), &enabled, -1), Some(2));
        assert_eq!(menu_move(Some(6), &enabled, 1), Some(0));
        assert_eq!(menu_move(None, &[false], 1), None);
        // Keys own the open context menu: Enter with
        // no highlight picks nothing, down+Enter
        // opens find and closes the menu.
        let mut s = State::default();
        let mut tx = rune::Tx::default();
        let press = |s: &mut State, tx: &mut rune::Tx, k: Key| {
            key(
                s,
                &KeyEvent {
                    key: k,
                    mods: rune::Mods::default(),
                },
                tx,
            )
        };
        s.rest.term_menu = Some((900.0, 300.0));
        assert!(press(&mut s, &mut tx, Key::Enter));
        assert!(s.rest.term_menu.is_some(), "no highlight, no pick");
        assert!(press(&mut s, &mut tx, Key::Down));
        assert_eq!(s.rest.term_menu_active, Some(0));
        assert!(press(&mut s, &mut tx, Key::Up));
        assert_eq!(s.rest.term_menu_active, Some(6));
        assert!(press(&mut s, &mut tx, Key::Down));
        assert_eq!(s.rest.term_menu_active, Some(0));
        assert!(press(&mut s, &mut tx, Key::Enter));
        assert!(s.rest.term_menu.is_none());
        assert_eq!(s.rest.term_menu_active, None);
        assert!(s.rest.term_find_open, "Find row picked");
        // Agent menu: down past the shell wraps with
        // an empty catalog, Space picks the shell.
        s.rest.term_find_open = false;
        s.rest.term_cli_menu = true;
        assert!(press(&mut s, &mut tx, Key::Down));
        assert_eq!(s.rest.term_cli_active, Some(0));
        assert!(press(&mut s, &mut tx, Key::Text(" ".to_owned())));
        assert!(!s.rest.term_cli_menu);
        assert_eq!(s.rest.term_cli_active, None);
    }

    #[test]
    fn terminal_paste_from_submenu_sources_pick_and_settle() {
        // v1 Terminal.tsx: Paste from… paints only
        // with online clipboard sources, between Paste
        // and Scroll to latest; the settle pastes into
        // the session the menu opened on.
        let machine = |id: &str, name: &str, online: bool, local: bool| Machine {
            id: id.into(),
            name: name.into(),
            detail: String::new(),
            status: if online { "Online" } else { "Offline" }.into(),
            online,
            local,
            paused: false,
            version: None,
            update: None,
            update_progress: false,
            online_ratio_7d: None,
        };
        let mut s = State::default();
        let mut tx = rune::Tx::default();
        s.rest.machines = vec![
            machine("m-self", "Desk", true, true),
            machine("m-studio", "Studio", true, false),
            machine("m-vps", "VPS", false, false),
        ];
        // Seeded/offline list: no row (7 rows).
        assert_eq!(term_menu_enabled(&s).len(), 7);
        s.rest.machines_live = true;
        assert_eq!(term_menu_enabled(&s).len(), 8);
        let sources = term_clipboard_sources(&s);
        assert_eq!(sources.len(), 1, "online others only");
        assert_eq!(sources[0].name, "Studio");
        // A live session for the menu to open on.
        s.rest
            .term
            .sessions
            .push(crate::terminal::Session::embedded(crate::terminal::Info {
                id: "term-1".into(),
                thread_id: None,
                cwd: "/work".into(),
                cols: 80,
                rows: 24,
                title: String::new(),
                alive: true,
                exit_code: None,
            }));
        s.rest.term.active = Some("term-1".into());
        // Picking the row opens the submenu, menu stays.
        s.rest.term_menu = Some((900.0, 300.0));
        pick_term_menu(&mut s, &mut tx, TERM_PASTE_FROM_ROW);
        assert!(s.rest.term_menu.is_some() && s.rest.term_paste_from_open);
        assert!(term_menu(&s, Tokens::of(crate::Mode::Light)).is_some());
        // Keyboard: down highlights the source, Enter
        // queues clipboard.get for this session.
        let press = |s: &mut State, tx: &mut rune::Tx, k: Key| {
            key(
                s,
                &KeyEvent {
                    key: k,
                    mods: rune::Mods::default(),
                },
                tx,
            )
        };
        assert!(press(&mut s, &mut tx, Key::Down));
        assert_eq!(s.rest.term_paste_active, Some(0));
        assert!(press(&mut s, &mut tx, Key::Enter));
        assert!(s.rest.term_menu.is_none() && !s.rest.term_paste_from_open);
        let action = s.rest.machines_outbox.last().unwrap().clone();
        assert_eq!(
            action,
            MachineAction::ClipboardPaste {
                machine_id: "m-studio".into(),
                name: "Studio".into(),
                terminal_id: Some("term-1".into()),
            }
        );
        // Settle: text pastes (newlines to CR), never
        // the composer pending slot.
        s.rest.apply_machines(
            &action,
            Ok(MachineOutcome::ClipboardText("echo a\necho b".into())),
        );
        assert!(s.rest.clipboard_paste_pending.is_none());
        assert_eq!(
            s.rest.term.outbox,
            [crate::terminal::Out::Input {
                terminal_id: "term-1".into(),
                bytes: b"echo a\recho b".to_vec(),
                restore: None,
            }]
        );
        // Escape closes the submenu before the root.
        s.rest.term_menu = Some((900.0, 300.0));
        s.rest.term_paste_from_open = true;
        assert!(press(&mut s, &mut tx, Key::Escape));
        assert!(s.rest.term_menu.is_some() && !s.rest.term_paste_from_open);
        assert!(press(&mut s, &mut tx, Key::Escape));
        assert!(s.rest.term_menu.is_none());
    }

    #[test]
    fn agent_cli_menu_filter_and_find_back_guard() {
        use crate::daemon::ProviderRow;
        let row = |kind: &str, available: bool, binary: Option<&str>| ProviderRow {
            kind: kind.to_owned(),
            display_name: kind.to_owned(),
            available,
            unavailable_reason: None,
            version: None,
            binary_path: binary.map(str::to_owned),
            supported_efforts: Vec::new(),
            models: Vec::new(),
            instances: Vec::new(),
        };
        // Available + binary only; Cursor drops out
        // beside an available Grok Build (v1
        // `selectableProviders`), stays without it.
        let catalog = vec![
            row("codex", true, Some("/bin/codex")),
            row("claude-code", false, Some("/bin/claude")),
            row("pi", true, None),
            row("cursor", true, Some("/bin/cursor")),
            row("grok-build", true, Some("/bin/grok")),
        ];
        let kinds: Vec<&str> = agent_clis(&catalog)
            .iter()
            .map(|p| p.kind.as_str())
            .collect();
        assert_eq!(kinds, ["codex", "grok-build"]);
        let no_grok = vec![row("cursor", true, Some("/bin/cursor"))];
        assert_eq!(agent_clis(&no_grok).len(), 1);
        // Menu paints only when open.
        let mut s = State::default();
        assert!(term_cli_menu(&s, Tokens::of(crate::Mode::Light)).is_none());
        s.catalog = catalog;
        s.rest.term_cli_menu = true;
        assert!(term_cli_menu(&s, Tokens::of(crate::Mode::Light)).is_some());
        // Escape closes it (v1 Menu).
        let mut tx = rune::Tx::default();
        let esc = KeyEvent {
            key: Key::Escape,
            mods: rune::Mods::default(),
        };
        assert!(key(&mut s, &esc, &mut tx));
        assert!(!s.rest.term_cli_menu);
        // ⇧⌘G steps back only outside the terminal:
        // a focused terminal keeps the key (v1
        // `findPane`), find index untouched there.
        s.rest.find_open = true;
        s.rest.find_index = 2;
        let back = KeyEvent {
            key: Key::Command('g'),
            mods: rune::Mods {
                cmd: true,
                shift: true,
                ..rune::Mods::default()
            },
        };
        s.rest.term_focused = true;
        assert!(!key(&mut s, &back, &mut tx), "terminal keeps ⇧⌘G");
        assert_eq!(s.rest.find_index, 2);
        s.rest.term_focused = false;
        assert!(key(&mut s, &back, &mut tx), "pane steps back");
    }
}
