//! R3 dock: v1 (`b482d8f`) right panel — tab strip over the
//! chosen pane, inline inside the content card at the default
//! 538px width (`dock/store.ts`: min 416, overlay only when the
//! chat would drop under 320). Panes ported here: Changes
//! (environment + file list, Commit source = commit history),
//! Explorer, file editor tab, PRs & issues, Artifacts, Notes.
//! Other v1 panels (Lineage, Activity, Tasks, Devices, Review,
//! side chat, browser/terminal documents) are not claimed.
//!
//! Seeded scenes mirror the fakedaemon R3 dock seed
//! (xtask/src/seed_dock.rs, docs/refs-dock-b482d8f.md):
//! one Alpha workspace behind the transcript fixture thread,
//! painted from the consts below and never fetched, so parity
//! snaps stay byte-stable. Live panes read the real kokod
//! through the daemon client (`crate::dock_rpc` records the
//! v1 `b482d8f` calls): honest loading skeletons, v1 empty
//! copy, and error lines with retry — never seeded data
//! standing in for a live answer.

use std::collections::HashMap;

use rune::{
    Color, El, Icon, Key, KeyEvent, LiveRegion, Mods, ScrollSpec, Span, TextEdit, col, el, icon,
    rich, row, text_input,
};

use crate::diff_comments::{self, DiffComment, LineKind, Side};
use crate::dock_rpc::{
    ArchiveListing, ArtifactRow, ArtifactStatus, BASE_PAGE_SIZE, BlobOutcome, BlobSide, BlobWant,
    BranchRow, ChangeRow, ChangesData, CheckBucket, CheckGroup, CheckRows, ChecksSummary,
    CommitRow, DiffSettings, DiffSource, DockData, DockFetch, EntryRow, FIND_FILE_CAP, FileData,
    FileVerb, FindLineKind, FindMatch, GitAction, GitFileStatus, GitRow, IssueDetail, LINKED_SORTS,
    LinkedSort, LinksData, LinksKind, NoteDetail, NoteRow, PatchRow, PrDetail, PrLabel, PrTimeline,
    ReasonTone, ReportArtifact, ReportFile, SelectionClick, TIMELINE_LIMIT, TimelineCounts,
    TimelineEvent, Truncated, TurnRow, append_issues_page, append_timeline_page, base_matches,
    batch_verb_label, binary_status_label, cap_report_headings, commit_date, diff_file_open,
    diff_range_for, discard_batch_warning, discard_warning, find_count_text,
    find_in_visible_patches, format_byte_delta, format_bytes, format_hex_rows, git_write_blocker,
    group_checks, hide_whitespace_only, hunk_patch, hunk_stageable, issue_matches,
    line_range_patch, next_file_selection, parse_hex, parse_patch_rows, patch_copy_verdict,
    picked_rows, pr_relative_time, prune_file_selection, pull_matches, relative_time, repo_label,
    report_artifact_label, report_file_label, report_kind_word, report_size, same_github_repo,
    save_conflicted, save_convert_encoding, selected_batch_paths, selection_blocker_line,
    set_all_diff_files_open, sort_linked_pulls, staging_blocker, title_from_text,
    toggle_diff_file_open, whitespace_hidden_label,
};
use crate::file_preview::{
    CellSelection, HtmlBlock, PreviewKind, SortDir, TABLE_PAGE_ROWS, parse_html_preview,
    parse_rtf_preview, parse_table, preview_kind, selected_cells_tsv, sort_table_rows,
};
use crate::front_matter::{self, EntryKind as FmKind};
use crate::markdown_preview::{self, Expected, MoveKey, Segment};
use crate::notes_tabs::NotesTabs;
use crate::spoken::{
    ArtifactsPane, BranchSearch, NotesPane, NotesPaneGroup, announcer, artifacts_spoken,
    branch_spoken, notes_pane_spoken, notes_pane_spoken_key, notes_pane_spoken_sections,
};
use crate::{ALERT, ARCHIVE, CHECK, SPINNER, State, Tokens, font, glyph, hue, label};

/// Dock width at the 1280x820 parity size (v1 default 538,
/// geometry clamp in `dockGeometry`).
pub const WIDTH: f32 = 538.0;

/// Editor autosave delay (v1 `dock/autosave.ts`):
/// default 2s, clamped 0.5-10s in half-second steps.
pub const AUTOSAVE_DEFAULT_MS: u32 = 2000;
pub const AUTOSAVE_MIN_MS: u32 = 500;
pub const AUTOSAVE_MAX_MS: u32 = 10_000;

/// v1 `normalizeAutosaveDelay`: a finite number clamps
/// and rounds to the step; anything else defaults.
pub fn normalize_autosave_delay(value: Option<f64>) -> u32 {
    match value {
        Some(ms) if ms.is_finite() => {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "clamped to 500..=10000 before the cast"
            )]
            let stepped =
                ((ms.clamp(f64::from(AUTOSAVE_MIN_MS), f64::from(AUTOSAVE_MAX_MS)) / 500.0).round()
                    * 500.0) as u32;
            stepped
        }
        _ => AUTOSAVE_DEFAULT_MS,
    }
}

/// Row flag (clippy: no raw bool params in this crate, same
/// shape as settings' switch `On`).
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

/// Hunk write scope (v1 `actOnHunk`): the whole hunk
/// fragment, or only the picked lines.
#[derive(Clone, Copy, PartialEq, Eq)]
enum HunkPick {
    Whole,
    Lines,
}

/// Fetch freshness: serve the painted answer, re-read, or
/// re-read as an explicit user action (Retry/Refresh), which
/// also bypasses the negative cache (#479).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Refresh {
    Cached,
    Force,
    Explicit,
}

impl Refresh {
    fn force(self) -> bool {
        self != Self::Cached
    }

    fn explicit(self) -> bool {
        self == Self::Explicit
    }
}

/// Daemon link state for `set_context`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Link {
    /// Connected: panes may read.
    Online,
    /// Not connected: PRs shows v1's offline empty state.
    Offline,
}

macro_rules! glyphs {
    ($($name:ident = $body:literal;)*) => {$(
        static $name: Icon = glyph(stringify!($name), $body);
    )*};
}

glyphs! {
    DIFF = r##"<path d="M6 3.5h8L19 8.5V20a1.5 1.5 0 0 1-1.5 1.5h-11A1.5 1.5 0 0 1 5 20V5A1.5 1.5 0 0 1 6.5 3.5Z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/><path d="M8.5 12h7M8.5 15.5h7" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"##;
    FOLDER = r##"<path d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/>"##;
    // Expanded tree folder: open flap (6b5042c files
    // refs paint the inner flap line on src/payments;
    // the closed glyph was painted for both states).
    FOLDER_OPEN = r##"<path d="M5 20 A2 2 0 0 1 3 18 V7 A2 2 0 0 1 5 5 H9 L11 7 H17 A2 2 0 0 1 19 9 V11.5" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/><path d="M5 20 L7.18 12.58 A1.5 1.5 0 0 1 8.62 11.5 L19.5 11.5 A1.5 1.5 0 0 1 20.93 13.42 L19.42 18.56 A2 2 0 0 1 17.5 20 Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"##;
    PR = r##"<circle cx="6" cy="5.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.8"/><circle cx="6" cy="18.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.8"/><circle cx="18" cy="18.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M6 8.1v7.8M18 15.9V7.8M14.8 10.8l3.2-3.2 3.2 3.2" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"##;
    // Lucide git-merge (v1 `git-merge` merged reason, #2439).
    MERGE = r##"<circle cx="18" cy="18" r="3" fill="none" stroke="currentColor" stroke-width="1.8"/><circle cx="6" cy="6" r="3" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M6 21V9a9 9 0 0 0 9 9" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"##;
    // Lucide monitor-smartphone + book-marked (49fe014
    // environment rows: monitor with phone at lower
    // right; book with bookmark ribbon, not a laptop/doc).
    MONITOR = r#"<path d="M18 6.5V4.5a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h8" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path d="M10 17.5v-4M7 17.5h6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/><rect x="16" y="10.5" width="6" height="10" rx="2" fill="none" stroke="currentColor" stroke-width="1.8"/>"#;
    BOOK = r#"<path d="M10 2v8l3-3 3 3V2" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path d="M4 18v-13.5A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v16.5a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-3.5H20" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CUBE = r#"<path d="m12 2.8 8.5 4.7v9L12 21.2l-8.5-4.7v-9Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/><path d="M3.5 7.5 12 12l8.5-4.5M12 12v9.2" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/>"#;
    PLUS = r#"<path d="M12 5v14M5 12h14" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#;
    PANEL_R = r#"<rect x="3" y="3" width="18" height="18" rx="2" fill="none" stroke="currentColor" stroke-width="2"/><path d="M15 3v18" stroke="currentColor" stroke-width="2"/>"#;
    CHEV_R = r#"<path d="m9.5 5.5 6.5 6.5-6.5 6.5" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>"#;
    SEARCH = r##"<circle cx="11" cy="11" r="6.5" fill="none" stroke="currentColor" stroke-width="1.6"/><path d="m20 20-4.3-4.3" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>"##;
    // Branch: circles top-left/top-right/bottom-left
    // with the curve dropping from the top-right circle
    // (4f45f35 env row); the bottom-right-circle variant
    // painted a top bar the refs do not have.
    BRANCH = r##"<circle cx="6" cy="5.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.8"/><circle cx="6" cy="18.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.8"/><circle cx="18" cy="5.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M6 8.1v7.8M18 8.1v1.4a7 7 0 0 1-7 7H8.8" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"##;
    COMMIT = r##"<circle cx="12" cy="12" r="3.8" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M2 12h6.2M15.8 12h6.2" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"##;
    ARROW_UP = r#"<path d="M12 20V4.5M5.5 11 12 4.5 18.5 11" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#;
    // Two-row sliders (4f45f35 history ref ink x1242-1255
    // y437-448, knob centres ~(1245,440)/(1253,446)):
    // knob left on top, right below, one-sided tracks —
    // not the three-row variant.
    SLIDERS = r#"<path d="M9.5 10h11M3.5 18.5h10" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><circle cx="5.5" cy="10" r="3.8" fill="none" stroke="currentColor" stroke-width="1.7"/><circle cx="17" cy="18.5" r="3.8" fill="none" stroke="currentColor" stroke-width="1.7"/>"#;
    REFRESH = r#"<path d="M20 12a8 8 0 1 1-2.3-5.6M20 3.5V8h-4.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#;
    PENCIL = r##"<path d="M16.5 4.5a2.1 2.1 0 0 1 3 3L8 19l-4 1 1-4Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/>"##;
    CLOCK = r##"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="2.1"/><path d="M12 7v5l3.5 2" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"##;
    // Concentric target (v1 issue open `target-01`).
    TARGET = r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="2.1"/><circle cx="12" cy="12" r="4.5" fill="none" stroke="currentColor" stroke-width="2.1"/><circle cx="12" cy="12" r="1.2" fill="currentColor"/>"#;
    CHECK_CIRCLE = r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="2.1"/><path d="m8.5 12.5 2.5 2.5 4.5-5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#;
    X_CIRCLE = r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="2.1"/><path d="m9.5 9.5 5 5m0-5-5 5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#;
    // Lucide circle-slash (v1 check `skip` glyph) and
    // copy (v1 `copy-01` head-copy button).
    SKIP = r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="2.1"/><path d="m6 6 12 12" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#;
    COPY = r#"<rect x="9" y="9" width="11" height="11" rx="2" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#;
    WARN = r#"<path d="M12 4 21 20H3Z" fill="currentColor" fill-opacity="0.85" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/><path d="M12 10v4.5" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/><circle cx="12" cy="17.2" r="0.9" fill="currentColor"/>"#;
    // Lucide list-tree (49fe014 tab icon: tree branches
    // left of three bars, no list dots).
    LIST_TREE = r#"<path d="M21 12h-8M21 6H8M21 18h-8M3 6v4c0 1.1.9 2 2 2h3M3 10v6c0 1.1.9 2 2 2h3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#;
    // Header dots stroke split (r45 vs 9f61367 editor
    // refs): ref dots 16px ink vs ours 12px in both
    // themes at stroke 3; measured box fails dark
    // 20 -> 14 at 3.5 (3.25: 22, 3.75: 22), light
    // 16 -> 13 at 3.25 (3.5: 17, 3.75: 26), so the
    // stroke splits by theme like the dim tokens.
    // Close-x 2.5 netted zero dock-wide, reverted.
    X = r#"<path d="m6 6 12 12M18 6 6 18" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/>"#;
    MORE_DARK = r#"<path d="M5 12h.01M12 12h.01M19 12h.01" fill="none" stroke="currentColor" stroke-width="3.5" stroke-linecap="round"/>"#;
    MORE_LIGHT = r#"<path d="M5 12h.01M12 12h.01M19 12h.01" fill="none" stroke="currentColor" stroke-width="3.25" stroke-linecap="round"/>"#;
    CHEV_D = r#"<path d="m6 9.5 6 6 6-6" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CHEV_U = r#"<path d="m6 14.5 6-6 6 6" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>"#;
    FEATHER = r#"<path d="M20 4c-6 0-12 6-13.5 13.5L4 20l2.5-2.5C14 16 20 10 20 4Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/><path d="M20 4C14 10 9 15 4 20" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#;
    GLOBE = r#"<circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M3 12h18M12 3c2.5 2.6 3.8 5.7 3.8 9S14.5 18.4 12 21c-2.5-2.6-3.8-5.7-3.8-9S9.5 5.6 12 3Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>"#;
    NOTE_ADD = r#"<path d="M6 3h8l4 4v14H6Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/><path d="M14 3v4h4M12 11v6M9 14h6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#;
    // v1 `renameTitle` = `edit-03` artwork
    // (actionGlyphs.ts): the title pencil.
    RENAME_TITLE = r#"<path d="M3.78181 16.3092L3 21L7.69086 20.2182C8.50544 20.0825 9.25725 19.6956 9.84119 19.1116L20.4198 8.53288C21.1934 7.75922 21.1934 6.5049 20.4197 5.73126L18.2687 3.58024C17.495 2.80658 16.2406 2.80659 15.4669 3.58027L4.88841 14.159C4.30447 14.7429 3.91757 15.4947 3.78181 16.3092Z" stroke-linecap="round" stroke-linejoin="round" fill="currentColor" opacity="0.34" stroke="none"/><path d="M3.78181 16.3092L3 21L7.69086 20.2182C8.50544 20.0825 9.25725 19.6956 9.84119 19.1116L20.4198 8.53288C21.1934 7.75922 21.1934 6.5049 20.4197 5.73126L18.2687 3.58024C17.495 2.80658 16.2406 2.80659 15.4669 3.58027L4.88841 14.159C4.30447 14.7429 3.91757 15.4947 3.78181 16.3092Z" stroke-linecap="round" stroke-linejoin="round" fill="none" stroke="currentColor" stroke-width="2.66"/><path d="M14 6L18 10" stroke-linecap="round" stroke-linejoin="round" fill="none" stroke="currentColor" stroke-width="2.66"/>"#;
}

/// One dock tab. `File` is the seeded webhook.rs document tab
/// (v1 `file:project:src/payments/webhook.rs`, preview tab).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Changes,
    /// Open-all diff tab (v1 `diff:` / `diff:<path>`):
    /// every changed file as an expandable patch card, or
    /// the one file a change row opened.
    Diff,
    Explorer,
    File,
    Links,
    Artifacts,
    Notes,
    /// Agent browser (v1 `agent-browser` panel, fcd3d08).
    AgentBrowser,
}

impl Tab {
    fn label(self, dock: &Dock) -> String {
        match self {
            Self::Changes => "Changes".into(),
            // v1 dock document label: the focused file's
            // basename, else All changes.
            Self::Diff => dock
                .diff_view
                .focus
                .as_deref()
                .and_then(|path| path.rsplit('/').next())
                .filter(|name| !name.is_empty())
                .unwrap_or("All changes")
                .to_owned(),
            Self::Explorer => "Explorer".into(),
            Self::File => dock
                .file_path
                .rsplit('/')
                .next()
                .filter(|name| !name.is_empty())
                .unwrap_or("File")
                .to_owned(),
            Self::Links => "PRs & issues".into(),
            Self::Artifacts => "Artifacts".into(),
            Self::Notes => "Notes".into(),
            Self::AgentBrowser => "Agent browser".into(),
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Changes => "changes",
            Self::Diff => "diff",
            Self::Explorer => "explorer",
            Self::File => "file",
            Self::Links => "links",
            Self::Artifacts => "artifacts",
            Self::Notes => "notes",
            Self::AgentBrowser => "agent-browser",
        }
    }

    fn icon(self) -> &'static Icon {
        match self {
            Self::Changes | Self::Diff => &DIFF,
            Self::Explorer | Self::File => &LIST_TREE,
            Self::Links => &PR,
            Self::Artifacts => &CUBE,
            Self::Notes => &FEATHER,
            Self::AgentBrowser => &GLOBE,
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

/// One strip chip the tab menu acts on (v1 `DockTab`): a
/// panel tab, or one file document tab by path.
#[derive(Debug, Clone, PartialEq, Eq)]
enum TabRef {
    Panel(Tab),
    File(String),
}

impl TabRef {
    /// Label-override key, matching the chip's strip key.
    fn key(&self) -> String {
        match self {
            Self::Panel(tab) => tab.key().to_owned(),
            Self::File(path) => format!("file-{path}"),
        }
    }
}

/// Open tab context menu (v1 `DockTabMenu`): the chip it
/// acts on, plus the rename field once Rename tab… picks
/// (the menu swaps for the rename dialog, v1 `editing`).
struct TabMenuState {
    target: TabRef,
    /// Rename picked: the menu swaps for the dialog,
    /// editing `Dock::tab_rename` (v1 `editing`).
    renaming: bool,
}

/// Bulk-close scope (v1 Close others / to the right /
/// all): `Others`/`Right` keep the menu's chip, `All`
/// keeps nothing.
enum BulkClose<'a> {
    All,
    Others(&'a TabRef),
    Right(&'a TabRef),
}

/// A renamed tab label, capped at 80 UTF-16 units without
/// splitting a character (v1 `dockTabLabel`, fa16153).
fn dock_tab_label(name: &str) -> String {
    crate::text::grapheme_prefix_within_units(name.trim(), 80).to_owned()
}

/// A stored document path v1 `dockDocument` accepts:
/// relative, no drive, no `..` segment, no NUL.
fn valid_document_path(path: &str) -> bool {
    if path.is_empty() || path.contains('\0') || path.starts_with(['/', '\\']) {
        return false;
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return false;
    }
    !path.split(['/', '\\']).any(|segment| segment == "..")
}

/// A stored tab v1 keeps but Rune has no pane for
/// yet (v1 `restoreChoice` TABS + side/browser/
/// terminal documents, `file:thread:` documents):
/// preserved verbatim through saves, never painted.
fn foreign_dock_tab(id: &str, owner: &str) -> bool {
    if matches!(
        id,
        "agents"
            | "swarm"
            | "side"
            | "activity"
            | "project"
            | "map"
            | "tasks"
            | "devices"
            | "review"
    ) {
        return true;
    }
    let word = |text: &str| {
        !text.is_empty()
            && text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    };
    if let Some(side) = id.strip_prefix("side:") {
        return side != owner && word(side);
    }
    if let Some(browser) = id.strip_prefix("browser:") {
        return word(browser);
    }
    if let Some(path) = id.strip_prefix("file:thread:") {
        return valid_document_path(path);
    }
    if let Some(terminal) = id.strip_prefix("terminal:") {
        // v1: `terminal:<id>` or `terminal:<machine>/<id>`.
        let parts: Vec<&str> = terminal.split('/').collect();
        return !terminal.contains('\0')
            && (1..=2).contains(&parts.len())
            && parts.iter().all(|part| !part.is_empty());
    }
    false
}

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
    /// Source strip caption (v1 `sourceLabel`); seeded scenes
    /// keep the reference wording (Turn 2, branch main).
    fn label(self, dock: &Dock) -> String {
        match self {
            Self::Thread => "Thread changes: everything since this thread started".into(),
            Self::Turn => {
                if dock.seeded {
                    "Turn 2 \u{2014} only what that turn changed".into()
                } else if let Some(index) = dock.turn_index() {
                    format!("Turn {} \u{2014} only what that turn changed", index + 1)
                } else {
                    "No turns yet".into()
                }
            }
            Self::Uncommitted => {
                "Uncommitted \u{2014} working tree against HEAD, untracked files included".into()
            }
            Self::Staged => {
                "Staged \u{2014} the index against HEAD, unstaged and untracked excluded".into()
            }
            Self::Branch => {
                let base = if dock.seeded {
                    "main".to_owned()
                } else {
                    dock.base_picker
                        .branch_base
                        .clone()
                        .or_else(|| dock.changes.data().and_then(|data| data.base.clone()))
                        .unwrap_or_else(|| "the base branch".into())
                };
                format!("Branch against {base} \u{2014} merge-base to working tree")
            }
            Self::Commit => "One commit against its parent".into(),
        }
    }

    /// Wire source once its picker data exists; `None` while a
    /// Turn/Commit source still waits for checkpoints/history
    /// (v1 waits instead of diffing the wrong thing).
    fn diff_source(self, dock: &Dock) -> Option<DiffSource> {
        match self {
            Self::Thread => Some(DiffSource::Thread),
            Self::Turn => dock
                .turn_id
                .clone()
                .map(|turn_id| DiffSource::Turn { turn_id }),
            Self::Uncommitted => Some(DiffSource::Uncommitted),
            Self::Staged => Some(DiffSource::Staged),
            Self::Branch => Some(DiffSource::Branch {
                base: dock.base_picker.branch_base.clone(),
            }),
            Self::Commit => dock
                .commit_hash
                .clone()
                .map(|commit| DiffSource::Commit { commit }),
        }
    }
}

/// One pane's daemon load: previous data rides through a
/// refresh/failure so rows never blank under the reader (v1
/// keeps the last diff/list while refetching).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) enum Load<T> {
    #[default]
    Idle,
    Loading(Option<T>),
    Ready(T),
    Failed(String, Option<T>),
}

impl<T> Load<T> {
    pub(crate) fn data(&self) -> Option<&T> {
        match self {
            Self::Idle => None,
            Self::Loading(data) | Self::Failed(_, data) => data.as_ref(),
            Self::Ready(data) => Some(data),
        }
    }

    pub(crate) fn error(&self) -> Option<&str> {
        match self {
            Self::Failed(reason, _) => Some(reason),
            _ => None,
        }
    }

    pub(crate) fn loading(&self) -> bool {
        matches!(self, Self::Loading(_))
    }

    /// Starts a (re)fetch, keeping any current data painted.
    pub(crate) fn begin(&mut self) {
        let data = match std::mem::replace(self, Self::Idle) {
            Self::Ready(data) => Some(data),
            Self::Loading(data) | Self::Failed(_, data) => data,
            Self::Idle => None,
        };
        *self = Self::Loading(data);
    }

    pub(crate) fn fail(&mut self, reason: String) {
        let data = match std::mem::replace(self, Self::Idle) {
            Self::Ready(data) => Some(data),
            Self::Loading(data) | Self::Failed(_, data) => data,
            Self::Idle => None,
        };
        *self = Self::Failed(reason, data);
    }
}

/// Which pane an error line's Try again refetches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Retry {
    Changes,
    History,
    Tree,
    Search,
    File,
    FileSave,
    Links,
    LinksMore,
    PullDetail,
    IssueDetail,
    PullTimeline,
    Artifacts,
    Notes,
    ContentSearch,
}

/// The open file's edit buffer (v1 `fileBuffers.ts`
/// `FileBuffer`, one open file here; dirty buffers of files
/// switched away from wait in `Dock::stash`). `base` is the
/// disk text the edits are based on; dirty is derived, never
/// stored, so typing back to `base` is clean again (v1
/// `setBufferText`).
#[derive(Clone)]
struct FileBuffer {
    base: String,
    edit: TextEdit,
    /// Disk version `base` came from; sent as
    /// `expected_version` so a newer file is never
    /// overwritten silently.
    version: Option<String>,
    /// Legacy encoding read in; save writes back in it.
    encoding: Option<String>,
    /// The file changed on disk under unsaved edits: the
    /// disk's current read, for Overwrite / Reload.
    conflict: Option<FileData>,
    /// Save refused: (encoding, text) the convert bar asks
    /// about. Editing past that text re-arms saving.
    convert: Option<(String, String)>,
    saving: bool,
    /// The save that failed, in the daemon's words.
    error: Option<String>,
    /// Reload clicked once: discarding edits needs the
    /// second, explicit click (v1 #296).
    confirm_reload: bool,
    /// The edits came back from the kept local copy after
    /// a crash or kill, not from typing in this session
    /// (v1 `restored`): the header reads "Restored draft"
    /// instead of "Unsaved" until a save settles clean.
    restored: bool,
}

impl FileBuffer {
    fn from_read(data: &FileData) -> Self {
        Self {
            base: data.content.clone(),
            edit: TextEdit::new(&data.content),
            version: data.version.clone(),
            encoding: data.encoding.clone(),
            conflict: None,
            convert: None,
            saving: false,
            error: None,
            confirm_reload: false,
            restored: false,
        }
    }

    fn dirty(&self) -> bool {
        self.edit.text != self.base
    }

    /// Show text that came from disk (v1 FileEditor
    /// `replace`): one recorded edit of the changed span
    /// (common prefix/suffix, v1 `textEdit`), so the
    /// caret and selection stay where they were —
    /// shifted when the change was before them, clamped
    /// to the span start when it was inside it — and
    /// undo brings the previous text back. Replacing
    /// the whole field instead threw the caret to the
    /// end on every external change a clean buffer
    /// followed, and on a conflict Reload.
    fn show_disk_text(&mut self, next: &str) {
        let before = &self.edit.text;
        if before == next {
            return;
        }
        let mut start = before
            .bytes()
            .zip(next.bytes())
            .take_while(|(a, b)| a == b)
            .count();
        while !before.is_char_boundary(start) || !next.is_char_boundary(start) {
            start -= 1;
        }
        let (mut end, mut tail) = (before.len(), next.len());
        while end > start && tail > start && before.as_bytes()[end - 1] == next.as_bytes()[tail - 1]
        {
            end -= 1;
            tail -= 1;
        }
        while !before.is_char_boundary(end) || !next.is_char_boundary(tail) {
            end += 1;
            tail += 1;
        }
        let shift = |at: usize| {
            let at = at.min(before.len());
            let moved = if at <= start {
                at
            } else {
                at.saturating_add(tail - start)
                    .saturating_sub(end - start)
                    .max(start)
            }
            .min(next.len());
            // A caret inside the changed span can land
            // mid-character in the new text; step back
            // to its boundary.
            (0..=moved)
                .rev()
                .find(|at| next.is_char_boundary(*at))
                .unwrap_or(0)
        };
        let (anchor, focus) = (shift(self.edit.anchor), shift(self.edit.focus));
        self.edit.replace_text_recorded(next.to_owned());
        self.edit.anchor = anchor;
        self.edit.focus = focus;
    }

    /// Empty buffer, only as the field's edit target when
    /// no read has landed (the field paints only with a
    /// buffer, so this is unreachable in practice).
    fn empty() -> Self {
        Self {
            base: String::new(),
            edit: TextEdit::default(),
            version: None,
            encoding: None,
            conflict: None,
            convert: None,
            saving: false,
            error: None,
            confirm_reload: false,
            restored: false,
        }
    }
}

/// One kept copy of unsaved edits (v1 `KeptDraft` in
/// `fileBuffers.ts`): the unsaved text, the disk version
/// it was based on, and when it was written (epoch ms).
/// Kept locally so a crash or kill does not lose edits;
/// never sent anywhere.
#[derive(Clone, PartialEq)]
struct KeptDraft {
    text: String,
    base_version: Option<String>,
    at: u64,
}

/// Kept-draft bounds (v1): at most 20 copies and 8 MiB
/// of text (UTF-16 units, as v1 counts), oldest dropped
/// first; copies older than 30 days prune on first read.
const DRAFT_KEEP: usize = 20;
const DRAFT_TOTAL_UNITS: usize = 8 * 1024 * 1024;
const DRAFT_MAX_AGE_MS: u64 = 30 * 24 * 60 * 60 * 1000;
/// Typing pauses this long before the copy is written
/// (v1 `DRAFT_WRITE_MS`), so a large file is not
/// serialized per keystroke.
const DRAFT_WRITE_SECS: f64 = 0.3;

/// Kept-draft key (v1 `bufferKey`): owner, NUL, path.
/// The port's editor reads project files only, so the
/// owner is always the project leg (`p:<id>`).
fn draft_key(project_id: &str, path: &str) -> String {
    format!("p:{project_id}\0{path}")
}

/// Parse the stored record (v1 `readDrafts`): entries
/// without a string text and numeric `at` drop, never
/// trusted. Returns the drafts and whether an entry
/// older than the max age was pruned.
fn parse_kept_drafts(
    value: &serde_json::Value,
    now_ms: u64,
) -> (std::collections::BTreeMap<String, KeptDraft>, bool) {
    let mut drafts = std::collections::BTreeMap::new();
    let mut pruned = false;
    if let Some(record) = value.as_object() {
        for (key, draft) in record {
            let (Some(text), Some(at)) = (
                draft.get("text").and_then(serde_json::Value::as_str),
                draft.get("at").and_then(serde_json::Value::as_u64),
            ) else {
                continue;
            };
            if at < now_ms.saturating_sub(DRAFT_MAX_AGE_MS) {
                pruned = true;
                continue;
            }
            drafts.insert(
                key.clone(),
                KeptDraft {
                    text: text.to_owned(),
                    base_version: draft
                        .get("baseVersion")
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_owned),
                    at,
                },
            );
        }
    }
    (drafts, pruned)
}

/// The record to store (v1 `writeDrafts`): newest first,
/// capped at `DRAFT_KEEP` copies and `DRAFT_TOTAL_UNITS`
/// of text; the newest copy always survives the size
/// cap, as in v1.
fn capped_kept_drafts(
    drafts: &std::collections::BTreeMap<String, KeptDraft>,
) -> std::collections::BTreeMap<String, KeptDraft> {
    let mut entries: Vec<(&String, &KeptDraft)> = drafts.iter().collect();
    entries.sort_by(|a, b| b.1.at.cmp(&a.1.at).then_with(|| a.0.cmp(b.0)));
    let mut kept = std::collections::BTreeMap::new();
    let mut units = 0usize;
    for (key, draft) in entries {
        if kept.len() >= DRAFT_KEEP {
            break;
        }
        units += draft.text.encode_utf16().count();
        if units > DRAFT_TOTAL_UNITS && !kept.is_empty() {
            break;
        }
        kept.insert(key.clone(), draft.clone());
    }
    kept
}

fn kept_drafts_json(drafts: &std::collections::BTreeMap<String, KeptDraft>) -> serde_json::Value {
    let mut record = serde_json::Map::new();
    for (key, draft) in drafts {
        record.insert(
            key.clone(),
            serde_json::json!({
                "text": draft.text,
                "baseVersion": draft.base_version,
                "at": draft.at,
            }),
        );
    }
    serde_json::Value::Object(record)
}

fn now_epoch_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| {
            u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
        })
}

/// Whether the properties table edits or only reads
/// (read-only files paint the same table as plain text).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FmAccess {
    Editable,
    ReadOnly,
}

/// Which properties-table field a draft edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FmField {
    Key,
    Value,
    Item,
}

/// One in-progress properties edit, anchored to its
/// entry's raw text (v1 `FmDraft` + the field's edit).
#[derive(Debug, Clone)]
struct FmDraft {
    entry_raw: String,
    field: FmField,
    item: Option<usize>,
    edit: TextEdit,
}

impl FmDraft {
    fn id(&self) -> String {
        format!(
            "{}\0{:?}\0{}",
            self.entry_raw,
            self.field,
            self.item.map_or_else(String::new, |i| i.to_string())
        )
    }
}

/// Markdown files open in preview (v1 `previewKind`).
fn is_markdown(path: &str) -> bool {
    preview_kind(path) == Some(PreviewKind::Markdown)
}

/// Archive extensions held from outside opens (v1
/// `previewFiles.ts` ARCHIVE_FILE, 3a8730e): opening one
/// can unpack untrusted entries.
const ARCHIVE_EXTS: [&str; 15] = [
    "zip", "tar", "tgz", "gz", "bz2", "xz", "zst", "7z", "rar", "jar", "war", "ear", "epub", "dmg",
    "iso",
];
/// Office extensions held the same way (v1 OFFICE_FILE):
/// opening one can run macros.
const OFFICE_EXTS: [&str; 18] = [
    "doc", "docx", "docm", "dotm", "odt", "xls", "xlsx", "xlsm", "xlsb", "xltm", "ods", "ppt",
    "pptx", "pptm", "potm", "ppsx", "ppsm", "odp",
];

fn has_ext(path: &str, exts: &[&str]) -> bool {
    path.rsplit('.')
        .next()
        .filter(|_| path.contains('.'))
        .is_some_and(|ext| exts.iter().any(|e| ext.eq_ignore_ascii_case(e)))
}

/// Archives and office documents never open in an outside
/// app on their own (v1 `opensOutsideOnOpen`); that step
/// stays a deliberate click ("Open outside Koko" on the
/// binary note).
fn opens_outside_on_open(path: &str) -> bool {
    !has_ext(path, &ARCHIVE_EXTS) && !has_ext(path, &OFFICE_EXTS)
}

/// Video extensions v1 opens outside even when the read
/// is not flagged binary (FileViewer auto-open effect).
const VIDEO_EXTS: [&str; 5] = ["mp4", "mov", "mkv", "webm", "avi"];

/// Whether a landed read opens in the default app on its
/// own (v1 FileViewer effect at 4dcaca7): a thread is
/// open, the file is not a PDF (those preview in Koko),
/// it is not a held archive/office document, and the
/// read is binary or the path names a video.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn auto_open_outside(path: &str, binary: bool, thread_open: bool) -> bool {
    thread_open
        && !is_pdf_path(path)
        && opens_outside_on_open(path)
        && (binary || has_ext(path, &VIDEO_EXTS))
}

/// ZIP containers Koko can list without unpacking (v1
/// `isZipContainer`, 4dcaca7); other archives keep the
/// plain note. Matches the daemon's listing gate.
const ZIP_CONTAINER_EXTS: [&str; 4] = ["zip", "jar", "war", "ear"];

fn is_zip_container(path: &str) -> bool {
    has_ext(path, &ZIP_CONTAINER_EXTS)
}

/// v1 `fileSizeLabel`: B under 1KiB, then KB..PB with
/// one decimal under 100, whole at/above.
fn file_size_label(size: u64) -> String {
    if size < 1024 {
        return format!("{size} B");
    }
    let units = ["KB", "MB", "GB", "TB", "PB"];
    let mut divisor = 1024u128;
    let mut unit = units[0];
    for next in &units[1..] {
        // Promote at 1023.5 of a unit (v1), so just under
        // 1 MB reads 1 MB, never 1024 KB.
        if u128::from(size) * 2 < divisor * 2047 {
            break;
        }
        divisor *= 1024;
        unit = next;
    }
    // Whole at/above 100, rounded half up from the raw
    // value like v1 Math.round(value); going through
    // tenths double-rounds 1023.49.. up to 1024.
    if u128::from(size) >= divisor * 100 {
        return format!("{} {unit}", (u128::from(size) + divisor / 2) / divisor);
    }
    // Tenths, rounded half up like v1 Math.round. u128 so a
    // declared ZIP64 entry size cannot overflow the scale.
    let tenths = (u128::from(size) * 10 + divisor / 2) / divisor;
    if tenths.is_multiple_of(10) {
        format!("{} {unit}", tenths / 10)
    } else {
        format!("{}.{} {unit}", tenths / 10, tenths % 10)
    }
}

/// Changes repository filter options (v1
/// `diffRepoOptions`, 4dcaca7): repositories with
/// changes, plus the chosen one when it goes clean, so
/// the control stays with a way back to All. Hidden
/// with no filter chosen and one changed repository.
fn diff_repo_options<'a>(
    changed: impl Iterator<Item = &'a str>,
    selected: Option<&str>,
) -> Option<Vec<String>> {
    let mut options: Vec<String> = Vec::new();
    for repo in changed {
        if !repo.is_empty() && !options.iter().any(|held| held == repo) {
            options.push(repo.to_owned());
        }
    }
    if let Some(selected) = selected
        && !options.iter().any(|held| held == selected)
    {
        options.push(selected.to_owned());
    }
    if options.len() > 1 || selected.is_some() {
        Some(options)
    } else {
        None
    }
}

/// Empty-list words when the chosen repository has no
/// changes but others do (v1 `diffRepoEmptyLabel`).
fn diff_repo_empty_label(selected: Option<&str>, total: usize) -> Option<String> {
    let selected = selected.filter(|_| total > 0)?;
    let name = selected.rsplit('/').next().unwrap_or(selected);
    Some(format!(
        "No changes in {name}. Other repositories have changes."
    ))
}

/// Spoken result for the Changes file filters (v1
/// `diffFilesSpoken`, 4dcaca7): the repository segmented
/// control announces its own selection, so browsing All
/// stays silent; narrowing to one repository, filtering
/// by path, or both speaks how many of the loaded changed
/// files remain on screen. `total` is every loaded file,
/// not the repository scope.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn diff_files_spoken(
    ready: bool,
    shown: usize,
    total: usize,
    repository: Option<&str>,
    path_filtering: bool,
) -> String {
    if !ready || (repository.is_none() && !path_filtering) {
        return String::new();
    }
    match repository {
        Some(repository) => format!(
            "{shown} of {total} files shown in {}.",
            repository.rsplit('/').next().unwrap_or(repository)
        ),
        None => format!("{shown} of {total} files shown."),
    }
}

/// Spoken find-in-diff count (v1 DiffPane `diff-find-count`
/// aria-label, 4dcaca7): patches load one file at a time,
/// so the spoken count waits for the last one instead of
/// announcing partial totals; the visible label shows the
/// running count either way.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn find_spoken(searching: bool, loading: bool, count_text: &str) -> String {
    if !searching {
        String::new()
    } else if loading {
        "Searching.".to_owned()
    } else {
        count_text.to_owned()
    }
}

/// Spoken base-picker search result (v1 DiffBaseMenu
/// `branchSpoken`, 4dcaca7): browsing stays silent, a
/// query speaks its match count and, when the page
/// hides some matches, which slice is on screen. The
/// empty line is the same words the no-match row
/// paints, without a sentence period.
fn base_spoken(query: &str, matches: usize, start: usize) -> String {
    branch_spoken(BranchSearch {
        query,
        matches,
        start,
        shown: BASE_PAGE_SIZE.min(matches.saturating_sub(start)),
        empty_text: &format!("No branches match \u{201c}{}\u{201d}", query.trim()),
    })
}

/// Zero-size polite status announcer (v1 role status,
/// aria-live polite), as the Explorer/Notes announcers.
fn spoken_announcer(key: &str, spoken: String) -> El {
    el().key(key.to_owned())
        .role("status")
        .live_region(LiveRegion::Polite)
        .label(spoken)
        .size(0.0, 0.0)
}

/// What a screen reader hears from Explorer file name
/// search (v1 `fileSearchSpoken`, 4dcaca7): the settled
/// query names which search the rows belong to, so the
/// debounce and round trip speak one searching line
/// instead of the previous count under the new query.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn file_search_spoken(
    query: &str,
    settled_query: &str,
    count: Option<usize>,
    failed: bool,
) -> String {
    let query = query.trim();
    if query.is_empty() || failed {
        return String::new();
    }
    let Some(count) = count.filter(|_| settled_query == query) else {
        return "Searching files.".to_owned();
    };
    if count == 0 {
        format!("No files match \u{201c}{query}\u{201d}.")
    } else if count >= 80 {
        format!("Showing {count} files matching \u{201c}{query}\u{201d}. More may be available.")
    } else if count == 1 {
        format!("1 file matches \u{201c}{query}\u{201d}.")
    } else {
        format!("{count} files match \u{201c}{query}\u{201d}.")
    }
}

/// What the pane says for a binary file Koko cannot
/// preview yet (v1 `binaryFileNote`): archives and office
/// documents name kind + size and that nothing ran; other
/// binary files keep the pre-hold copy.
fn binary_file_note(path: &str, size: u64) -> (String, String) {
    let label = file_size_label(size);
    if opens_outside_on_open(path) {
        return (
            "Binary file".to_owned(),
            "Open this file in your editor to view it.".to_owned(),
        );
    }
    if has_ext(path, &ARCHIVE_EXTS) {
        // A ZIP container reaches this note only when the
        // daemon could not list it; other archives have no
        // listing at all (v1 `binaryFileNote`, 4dcaca7).
        let body = if is_zip_container(path) {
            format!(
                "{label}. Koko could not list this archive, and nothing in this file has been unpacked."
            )
        } else {
            format!(
                "{label}. Koko does not preview archives yet, and nothing in this file has been unpacked."
            )
        };
        ("Archive file".to_owned(), body)
    } else {
        // Held and not an archive: an office document.
        (
            "Office document".to_owned(),
            format!(
                "{label}. Koko does not preview office documents yet, and no macros or scripts in this file have run."
            ),
        )
    }
}

/// Thousands-separated count (v1 `toLocaleString()`).
fn grouped_count(count: u64) -> String {
    let digits = count.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Archive listing header (v1 `ArchiveListingView` summary,
/// 4dcaca7): the capped count leads when truncated.
fn archive_summary(listing: &ArchiveListing, size: u64) -> String {
    let shown = grouped_count(listing.entries.len() as u64);
    let total = grouped_count(listing.total_entries);
    if listing.truncated {
        format!(
            "Showing first {shown} of {total} entries \u{b7} {} \u{b7} nothing has been unpacked",
            file_size_label(size)
        )
    } else {
        format!(
            "{total} {} \u{b7} {} \u{b7} nothing has been unpacked",
            if listing.total_entries == 1 {
                "entry"
            } else {
                "entries"
            },
            file_size_label(size)
        )
    }
}

/// Entry row trailing meta (v1): directories show only the
/// locked mark; files show size, plus locked when encrypted.
fn archive_entry_meta(entry: &crate::dock_rpc::ArchiveEntry) -> String {
    if entry.directory {
        if entry.encrypted {
            "locked".to_owned()
        } else {
            String::new()
        }
    } else if entry.encrypted {
        format!("{} \u{b7} locked", file_size_label(entry.size))
    } else {
        file_size_label(entry.size)
    }
}

/// A long archive entry name cut from the middle to
/// `budget` characters, so the final segment and its
/// extension stay readable (v1 `middleTruncateName`).
fn middle_truncate_name(name: &str, budget: usize) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= budget || budget < 8 {
        return name.to_owned();
    }
    // Keep the whole final segment when it fits beside a
    // readable head; otherwise the tail takes the larger
    // share so the ending and extension survive.
    let trimmed = name.strip_suffix('/').unwrap_or(name);
    let final_segment = trimmed.chars().count()
        - trimmed
            .rfind('/')
            .map_or(0, |at| trimmed[..=at].chars().count())
        + usize::from(name.ends_with('/'));
    let tail_budget = if final_segment > 0 && final_segment <= budget - 9 {
        final_segment
    } else {
        ((budget - 1) * 3 / 5).max(4)
    };
    let head_budget = (budget - 1 - tail_budget).max(1);
    let head: String = chars[..head_budget].iter().collect();
    let tail: String = chars[chars.len() - tail_budget..].iter().collect();
    format!("{head}\u{2026}{tail}")
}

/// Break chances after each slash and hyphen, so a wrapped
/// archive-entry tooltip breaks there before mid-word
/// (v1 `breakablePath`, previewFiles.ts).
fn breakable_path(name: &str) -> String {
    name.replace('/', "/\u{200b}").replace('-', "-\u{200b}")
}

/// Open note editor (v1 `NoteEditor`/`NoteSession` subset):
/// title + markdown body fields, 500ms debounced autosave
/// (`notes.update` with the loaded revision as base).
/// `compact` is the dock thread-note editor (v1 swaps the
/// saved thread note's preview for this, in place); a full
/// editor replaces the notes list until Back.
#[derive(Debug)]
pub struct NoteEditor {
    id: String,
    scope: String,
    pub title: TextEdit,
    pub body: TextEdit,
    saved_title: String,
    saved_body: String,
    revision: u64,
    loading: bool,
    saving: bool,
    error: Option<String>,
    compact: bool,
    seen: (String, String),
    edit_at: f64,
}

impl NoteEditor {
    fn loading(id: &str, title: &str, compact: On) -> Self {
        Self {
            id: id.to_owned(),
            scope: String::new(),
            title: TextEdit::new(title),
            body: TextEdit::default(),
            saved_title: title.to_owned(),
            saved_body: String::new(),
            revision: 0,
            loading: true,
            saving: false,
            error: None,
            compact: compact == On::Yes,
            seen: (title.to_owned(), String::new()),
            edit_at: 0.0,
        }
    }

    fn loaded(detail: &NoteDetail, compact: On) -> Self {
        Self {
            id: detail.id.clone(),
            scope: detail.scope.clone(),
            title: TextEdit::new(&detail.title),
            body: TextEdit::new(&detail.body),
            saved_title: detail.title.clone(),
            saved_body: detail.body.clone(),
            revision: detail.revision,
            loading: false,
            saving: false,
            error: None,
            compact: compact == On::Yes,
            seen: (detail.title.clone(), detail.body.clone()),
            edit_at: 0.0,
        }
    }

    fn dirty(&self) -> bool {
        !self.loading && (self.title.text != self.saved_title || self.body.text != self.saved_body)
    }
}

/// Quick-capture draft (v1 `QuickNote` overlay): title +
/// body + home scope, saved with `notes.create` on
/// Save/Esc/Cmd+Enter; Discard drops it. The draft lives
/// only while the overlay is open (v1 also persists it
/// across restarts — owed, docs/notes-r29.md).
#[derive(Debug)]
pub struct QuickNote {
    pub title: TextEdit,
    pub body: TextEdit,
    project_id: Option<String>,
    project_name: String,
    busy: bool,
    error: Option<String>,
}

/// A diff line comment being written (v1 `CommentDraft` +
/// editor text): where it anchors, before its text exists.
/// The range fields are the keyboard path to a range.
struct CommentDraftState {
    path: String,
    side: Side,
    /// Source key the anchor revalidates against.
    source: String,
    start: TextEdit,
    end: TextEdit,
    text: TextEdit,
}

impl Default for CommentDraftState {
    fn default() -> Self {
        Self {
            path: String::new(),
            side: Side::New,
            source: String::new(),
            start: TextEdit::default(),
            end: TextEdit::default(),
            text: TextEdit::default(),
        }
    }
}

/// Editor find bar state (v1 FileEditor find, options,
/// replacement). Boxed like the comment editor: Dock
/// rides inside State on the stack.
struct FileFind {
    /// Bar showing (v1 `find` non-null). Closing keeps
    /// the struct: v1 `options`/`replacement` are
    /// separate component state and survive a close on
    /// the same file; only the query resets.
    open: bool,
    query: TextEdit,
    replacement: TextEdit,
    options: crate::file_find::FindOptions,
    /// Selected match index; `None` before the first
    /// select / with no matches (v1 `index: -1`).
    index: Option<usize>,
    count: usize,
    error: Option<String>,
    /// Query last selected for; typing re-selects from
    /// the caret on the next tick (v1 field onChange).
    seen_query: String,
    /// Kit FieldShell focus paint per field (v1
    /// TextField `focused` state).
    query_focused: bool,
    replacement_focused: bool,
}

/// Go to line field state (v1 FileEditor `goto`).
struct FileGoto {
    value: TextEdit,
    /// Value last seen by the tick: editing clears a
    /// range error (v1 goto `onChange` drops `error`).
    seen_value: String,
    error: Option<String>,
    current: usize,
    total: usize,
    /// Kit FieldShell focus paint (v1 TextField
    /// `focused`); blur dismisses the bar instead.
    focused: bool,
}

/// Branch base picker state (v1 `branchBase`/`bases` +
/// menu-local search/page). Boxed: Dock rides inside
/// State on the stack and the extra TextEdit tipped a
/// frame test over it (same as the comment editor).
#[derive(Default)]
struct BasePicker {
    /// Picked base; `None` = daemon's automatic base.
    /// Survives source switches, like v1 state above the
    /// strip.
    branch_base: Option<String>,
    /// Candidates once loaded; empty until the Branch
    /// source first asks, and after a failed ask.
    bases: Vec<BranchRow>,
    /// Candidates asked for this project (v1 effect guard:
    /// once while empty; a project switch re-asks).
    bases_asked: bool,
    /// Menu open; search/page reset on every open/close.
    base_menu: bool,
    base_query: TextEdit,
    base_page: usize,
}

/// One file card's patch in the diff tab (v1 FileDiff
/// patch/truncated/error state).
enum DiffPatchState {
    Loading,
    Ready { patch: String, truncated: Truncated },
    Failed(String),
}

/// Open-all diff tab state (v1 DiffPane mode `all`).
/// Boxed: Dock rides inside State on the stack.
#[derive(Default)]
struct DiffView {
    /// `diff:<path>` single-file focus; `None` = `diff:`
    /// every file.
    focus: Option<String>,
    /// Explicit per-file open choices (v1 `openFiles`).
    open_overrides: Vec<(String, bool)>,
    /// Loaded patches by path for the current key.
    patches: Vec<(String, DiffPatchState)>,
    /// (thread, source) the patches belong to; a move
    /// clears them (v1 FileDiff effect on source/path).
    key: Option<(String, DiffSource)>,
    /// Files whose body the reader expanded past the
    /// 600-row cap (v1 WordUnifiedDiff show-all).
    show_all: Vec<String>,
    /// Rich-Markdown/binary blob previews by card (v1
    /// `MarkdownDiff`/`BinaryDiff` load state), keyed by
    /// the range they were read at.
    blobs: Vec<BlobEntry>,
    /// Markdown cards switched to Source (v1 per-file
    /// `markdownView`; Preview is the default).
    markdown_source: Vec<String>,
}

/// One card's blob preview at one commit range.
struct BlobEntry {
    path: String,
    from: String,
    to: String,
    card: BlobCard,
}

/// Blob preview state for one card.
enum BlobCard {
    /// Rich Markdown document (v1 `MarkdownDiff`).
    Markdown(BlobLoad),
    /// Binary sides (v1 `BinaryDiff` meta view; the
    /// image side-by-side/overlay compare is owed, so
    /// raster files paint meta too). `None` = loading.
    Binary {
        before: Option<BlobSide>,
        after: Option<BlobSide>,
        show_hex: bool,
    },
}

/// Rich-Markdown load state.
enum BlobLoad {
    Loading,
    Ready(String),
    Unavailable,
}

/// Open PR/issue detail snapshot (the pressed row):
/// paints at once; a pull request then reads
/// `github.pr.detail` for state/checks/body and
/// `github.pr.page` for its timeline; an issue then
/// reads `github.issue.detail` for its body, comments
/// and titled closing pulls (v1 `useIssue`).
#[derive(Clone, PartialEq, Eq)]
struct LinkDetail {
    issue: bool,
    number: u64,
    title: String,
    url: String,
    repo: Option<String>,
    author: String,
    head: String,
    base: String,
    reason: String,
    additions: Option<u64>,
    deletions: Option<u64>,
    labels: Vec<PrLabel>,
    /// Issue assignee logins from the row snapshot;
    /// empty for pull requests and seeded rows.
    assignees: Vec<String>,
    /// Issue milestone title from the row snapshot;
    /// empty when none.
    milestone: String,
    linked: Vec<u64>,
    /// Issue OPEN | CLOSED from the row snapshot;
    /// empty for pull requests and seeded rows.
    state: String,
    /// Issue close reason (NOT_PLANNED paints its
    /// own pill word, v1 `stateWord`).
    state_reason: String,
}

/// Title rename being typed (v1 `Title`): the draft,
/// the refusal that keeps the field open, and the last
/// text the tick saw (typing clears the refusal).
struct PrTitleEdit {
    /// Draft title.
    edit: TextEdit,
    /// Why the last save was refused, when it was.
    field_error: Option<String>,
    /// Draft at the last tick.
    seen: String,
}

/// Published-reports state for the open pull request
/// (v1 `Reports` at `4dcaca7`): the list is read once
/// per head commit, a report only when opened, nothing
/// polls. `artifacts: None` = list not landed yet (no
/// section paints, loading or failed alike — v1 shows
/// no section for a failed list, not an error card).
#[derive(Clone, PartialEq, Eq)]
struct PrReports {
    /// Head commit this state belongs to.
    head_sha: String,
    /// Listed artifacts; `None` until the list lands.
    artifacts: Option<Vec<ReportArtifact>>,
    /// Expanded artifact id.
    open_id: Option<u64>,
    /// Read report files by artifact id.
    files: HashMap<u64, Vec<ReportFile>>,
    /// Expanded report file path (one at a time, v1).
    open_path: Option<String>,
    /// Artifact being read; other rows block meanwhile.
    busy_id: Option<u64>,
    /// Read failure for one artifact: (id, daemon words).
    error: Option<(u64, String)>,
}

/// Explorer text-search state (v1 `ContentState`):
/// matches stream in capped batches until done, the
/// cap, or Stop; the count and Stop stay visible
/// while batches land.
#[derive(Default)]
struct ContentSearch {
    matches: Vec<crate::dock_rpc::ContentMatch>,
    done: bool,
    capped: bool,
    skipped_binary: u64,
    skipped_large: u64,
}

/// Match cap for text search (v1 `CONTENT_MATCH_CAP`).
const CONTENT_MATCH_CAP: usize = 1000;
/// Settled file-search results follow the checkout on
/// this cadence (v1 `DISK_POLL_MS` 2s x
/// `DISK_POLL_SEARCH_TICKS` 5: search rebuilds the
/// daemon's file index, unlike a listing).
const SEARCH_REFRESH_SECS: f64 = 10.0;

pub struct Dock {
    pub open: bool,
    /// Agent browser store (v1 agentBrowser/store.ts);
    /// the panel paints from it, the poll drains it.
    pub browser: crate::agent_browser::Store,
    tabs: Vec<Tab>,
    pub active: Option<Tab>,
    add_open: bool,
    /// Renamed strip labels by chip key (v1
    /// `DockState.labels`); the + menu keeps panel names.
    /// Persisted per thread with the strip (below).
    tab_labels: HashMap<String, String>,
    /// `device-prefs.json` once the strip loaded live;
    /// `None` seeded/tests, so nothing persists.
    dock_state_path: Option<std::path::PathBuf>,
    /// Thread key the strip was restored for (v1
    /// `koko.dock.thread.<id>`); `None` until live load.
    dock_state_key: Option<String>,
    /// Last serialized strip for `dock_state_key`: the
    /// tick saves only when the strip actually moved
    /// (v1 `setDock` identity guard).
    dock_state_saved: Option<String>,
    /// Restored v1 tabs Rune has no pane for yet
    /// (agents/swarm/side/…), kept at their strip index
    /// so a save never destroys v1's state.
    dock_foreign_tabs: Vec<(usize, String)>,
    /// Labels of those foreign tabs, by v1 tab id.
    dock_foreign_labels: HashMap<String, String>,
    /// Stored dock width, preserved verbatim (Rune
    /// paints the fixed default; resize is owed).
    dock_width: f64,
    /// Open tab context menu / rename dialog, if any.
    tab_menu: Option<Box<TabMenuState>>,
    /// Rename dialog field, seeded from the chip label
    /// when Rename tab picks; always present so
    /// the input's edit closure needs no fallback.
    tab_rename: TextEdit,
    source: Source,
    /// Seeded history selection index (parity scenes).
    commit: usize,
    expanded: Vec<String>,
    tree_selected: String,
    /// Keyboard focus row in the Explorer tree (v1
    /// Explorer `focus`): arrows/Home/End/Page move it,
    /// Right/Left expand/collapse or step to the parent,
    /// Enter/Space activates, typing typeaheads.
    tree_focus: usize,
    /// The focus fill paints once the keyboard has moved
    /// it; before that the initial row stays unpainted,
    /// as the seeded refs show it.
    tree_keyboard: bool,
    /// Typeahead buffer and when it last grew (v1
    /// `typeAhead`, 700ms window).
    tree_typeahead: String,
    tree_typeahead_at: Option<std::time::Instant>,
    file_search: TextEdit,
    /// Changes-tab path filter (v1 f6b138f `pathFilter`):
    /// narrows the visible list only, never stage/discard/
    /// commit/copy-patch (those act on the full tree).
    changes_filter: TextEdit,
    /// Changes repository filter (v1 `repoFilter`):
    /// narrows the visible list to one member repo of a
    /// group thread; `None` is All.
    repo_filter: Option<String>,
    /// Queued diff line comments by thread (v1 #105 queue,
    /// client-local, persisted in `diff-comments.json`).
    comment_queue: diff_comments::Queue,
    /// Saved queue read from disk (live only, once).
    comments_loaded: bool,
    /// Where the queue persists; set by the live load, so a
    /// dock that never loaded (tests, seeded) never writes.
    comments_path: Option<std::path::PathBuf>,
    /// Comment editor open under one changed file. Boxed:
    /// Dock rides inside State on the stack and the editor's
    /// three TextEdits tipped a frame test over it.
    comment_draft: Option<Box<CommentDraftState>>,
    /// Card being edited: (comment id, text).
    comment_editing: Option<Box<(String, TextEdit)>>,
    /// Loaded comment patches by path for the current
    /// (thread, source): the editor quotes from these and a
    /// refreshed patch revalidates the file's queue.
    comment_patches: Vec<(String, String)>,
    comment_patch_key: Option<(String, DiffSource)>,
    /// File whose patch load will open the editor (v1
    /// Comment button / line click start).
    comment_pending_start: Option<String>,
    /// Paths already rechecked against the cumulative thread
    /// patch since the last changes refresh (v1 bar recheck:
    /// turn/commit comments go stale when a later turn
    /// changed their quoted added lines).
    comment_rechecked: Vec<String>,
    /// Comment id counter (with a time stamp, v1 randomUUID).
    comment_seq: u64,
    /// Find in diff query (v1 `findQuery`, DiffPane mode
    /// `all`; here the Changes pane is the diff view, so the
    /// field sits under Filter files, live only — the seeded
    /// list scene paints no find row, as v1 list mode).
    find_query: TextEdit,
    /// Loaded find patches by path (v1 `findPatches`): they
    /// outlive a path-filter change; only visible files
    /// count (e98b792).
    find_patches: Vec<(String, String)>,
    /// Files whose patch load failed (v1 `findFailed`): a
    /// failed file simply has no matches.
    find_failed: Vec<String>,
    /// Some loaded patch was truncated (v1 `findTruncated`).
    find_truncated: Truncated,
    /// (thread, source) the loaded patches belong to; stale
    /// settles for another source drop.
    find_key: Option<(String, DiffSource)>,
    /// Patch load in flight (v1 loads one file at a time).
    find_in_flight: Option<String>,
    history_search: TextEdit,
    links_search: TextEdit,
    /// Key of the focused kit SearchField painted by
    /// `search` (diff find/filter, history, explorer,
    /// links, branch base), empty when none: one flag
    /// for the shared helper, v1 FieldShell focus paint
    /// follows it (r73).
    search_focused: String,
    links_kind: usize,
    links_state: usize,
    artifact_path: TextEdit,
    note: TextEdit,
    /// Parity scene: paint the seeded consts, never fetch.
    pub seeded: bool,
    /// Project name painted in panes (seeded: Alpha Service).
    project_name: String,
    // Live context + daemon state (unused when seeded).
    thread_id: String,
    project_id: String,
    /// Project folder on this computer (v1 project.path):
    /// Copy file resolves relative rows against it.
    project_path: String,
    /// Editor file-actions menu open (v1 FileViewer menu).
    file_menu: bool,
    /// Reopen-as submenu expanded in the file menu
    /// (v1 `MenuSub` encoding); resets with the menu.
    encoding_menu: bool,
    connected: bool,
    pending: Vec<DockFetch>,
    turns: Vec<TurnRow>,
    turn_id: Option<String>,
    base_picker: Box<BasePicker>,
    /// Diff display menu open (v1 sliders `Menu`).
    diff_display_open: bool,
    /// Device diff display settings (v1 `diff.settings`).
    diff_settings: DiffSettings,
    /// Device prefs file, set by the live load; `None`
    /// in seeded scenes/tests, where picks stay in memory.
    diff_settings_path: Option<std::path::PathBuf>,
    /// This thread's remembered layout (v1
    /// `Thread.diff_layout`): `None` follows the device
    /// default. The thread record does not carry it into
    /// the dock yet, so a fresh thread paints Default
    /// until picked here (named deviation).
    diff_layout_choice: Option<String>,
    /// Copy patch in flight (v1 `copying`).
    diff_copying: bool,
    /// Open-all diff tab state (v1 DiffPane mode `all`).
    diff_view: Box<DiffView>,
    commit_hash: Option<String>,
    changes: Load<ChangesData>,
    changes_key: Option<(String, DiffSource)>,
    history: Load<Vec<CommitRow>>,
    history_has_more: bool,
    history_all: bool,
    history_key: Option<(String, String, bool)>,
    listings: HashMap<String, Load<Vec<EntryRow>>>,
    search: Load<Vec<String>>,
    search_key: Option<String>,
    /// Frame-clock baseline for the timed file-search
    /// refresh; `None` while no settled results show.
    search_refresh_at: Option<f64>,
    /// A timed refresh is queued/in flight (v1 poll
    /// `busy`): refreshes never overlap.
    search_refreshing: bool,
    /// Daemon advertises `files.search_content.v1`
    /// (v1 `canText`): without it the Explorer keeps
    /// the plain file search and paints no mode row.
    /// Set from the poll; seeded scenes never set it.
    pub can_text_search: bool,
    /// Explorer search mode (v1 `mode`): text searches
    /// file contents on the daemon, files names.
    search_text: bool,
    /// Text-search Match case / Whole word toggles.
    search_case: bool,
    search_word: bool,
    /// Streamed text-search results; `None` outside a
    /// text search with a query (v1 `content`).
    content: Option<ContentSearch>,
    /// The run failed (v1 `contentFailed`): the status
    /// line speaks the failure, matches stand.
    content_failed: Option<String>,
    /// Text-search generation (v1 `contentRun`): a new
    /// query, toggle, mode, or Stop supersedes it.
    content_run: u64,
    /// (query, case, word) the current run answers;
    /// the tick starts a run when the wanted key moves.
    content_key: Option<(String, bool, bool)>,
    /// Line a content-match open lands on once the
    /// file's buffer exists (v1 `openTab` line).
    pending_file_line: Option<(String, u64)>,
    file_path: String,
    /// Open file tabs in strip order (v1 `file:` document
    /// tabs): one chip each, `file_path` is the shown one.
    /// `Tab::File` in `tabs` marks their strip position.
    file_tabs: Vec<String>,
    /// The preview file tab (v1 `DockState.preview`):
    /// italic label, replaced in place by the next preview
    /// open while clean; a kept open promotes it.
    preview_file: Option<String>,
    file: Load<FileData>,
    /// Edit buffer for `file_path` once an editable read
    /// lands (v1 `openBuffer`).
    buffer: Option<FileBuffer>,
    /// Dirty buffers of files switched away from, by path:
    /// unsaved edits are never dropped by navigation.
    stash: HashMap<String, FileBuffer>,
    /// Kept copies of unsaved edits (v1 `koko.fileDrafts`),
    /// by buffer key; restored on the next open after a
    /// crash or kill. Loaded live only.
    kept_drafts: std::collections::BTreeMap<String, KeptDraft>,
    /// Where the kept copies persist (`file-drafts.json`
    /// beside the other app-root prefs); `None` seeded/
    /// tests, so nothing persists or restores.
    kept_drafts_path: Option<std::path::PathBuf>,
    /// Serialized desired copies for the current project
    /// and when they last moved: the 300ms write debounce
    /// (v1 `scheduleDraft`).
    kept_drafts_seen: String,
    kept_drafts_at: f64,
    /// Find/replace bar over the editable buffer (v1
    /// FileEditor find); `None` closed. A file switch
    /// closes it (the v1 editor remounts per file).
    file_find: Option<Box<FileFind>>,
    /// Replace row open; stays as left across files for
    /// the session (v1 `replaceWasOpen`).
    file_replace_open: bool,
    /// Go to line field over the editor (v1 `goto`).
    file_goto: Option<Box<FileGoto>>,
    /// A conflicted save is re-reading the disk to raise
    /// the conflict bar (v1 `writeBuffer` catch).
    conflict_read: bool,
    /// Editor autosave pref (v1 `editor.autosave`, default
    /// off): mirrored from settings by the main poll.
    pub autosave: bool,
    /// Autosave idle delay (v1 `editor.autosaveDelayMs`,
    /// normalized); mirrored from settings by main poll.
    pub autosave_delay_ms: u32,
    /// Wrap long lines in file tabs (v1 `koko.files.wrap`,
    /// default on, `dock/filePrefs.ts`); mirrored from
    /// settings by the main poll, toggled from the
    /// file-actions menu.
    pub wrap_lines: bool,
    /// The open file vanished from disk (2s poll read
    /// failed not-found): gone bar over the kept buffer.
    file_gone: bool,
    /// A landed binary/video read waiting for the main
    /// loop to open it in the default app (v1 FileViewer
    /// auto-open effect); drained by `take_outside_open`.
    outside_open_pending: Option<String>,
    /// (thread, path) the auto-open already fired for, so
    /// the 2s disk poll never reopens the outside app;
    /// cleared when the shown file changes or a read
    /// lands that no longer auto-opens (v1's effect
    /// re-fires when `file.binary` flips back).
    outside_opened_for: Option<(String, String)>,
    /// Close pressed on a dirty buffer: the close-dirty
    /// bar asks Save / Discard / Keep editing (v1).
    confirm_close: bool,
    /// Save from the close-dirty bar: close once the save
    /// lands clean; a failed save stays open.
    close_after_save: bool,
    links: Load<LinksData>,
    links_key: Option<(String, LinksKind, String)>,
    links_sort: LinkedSort,
    links_sort_open: bool,
    /// Open PR/issue detail (row press); `None` = list.
    /// The snapshot paints instantly, the PR detail read
    /// fills checks/state in behind it.
    links_detail: Option<LinkDetail>,
    /// `github.pr.detail` read for the open pull request.
    pr_detail: Load<PrDetail>,
    /// `github.issue.detail` read for the open issue.
    issue_detail: Load<IssueDetail>,
    /// `github.pr.page` timeline for the open pull request.
    pr_timeline: Load<PrTimeline>,
    /// Timeline filter chip (v1 `TimelineFilter`);
    /// restored per PR from `pulls.views` (v1
    /// viewState.ts), All when never saved.
    pr_timeline_filter: TimelineFilter,
    /// Inline comments shown under reviews (v1
    /// Timeline `inline`, default on, restored with
    /// the filter).
    pr_timeline_inline: bool,
    /// Timeline pages to rebuild on open (v1
    /// `restorePages` from `timelinePages`, 1..300);
    /// pages past it load only by Load more.
    pr_timeline_pages_wanted: u64,
    /// Remembered timelines (v1 `useTimeline`
    /// `remembered`): key, held pages, expiry; oldest
    /// first, capped at 8, 30s each. Survives detail
    /// close and context switch, like v1's module map.
    pr_timeline_remembered: Vec<(String, PrTimeline, std::time::Instant)>,
    /// Saved per-PR views (v1 `pulls.views`, LRU 80);
    /// boxed, Dock rides inside State on the stack.
    pr_views: Box<serde_json::Map<String, serde_json::Value>>,
    /// `device-prefs.json` once views loaded live;
    /// `None` seeded/tests, so nothing persists.
    pr_views_path: Option<std::path::PathBuf>,
    /// Open detail's view key (v1 dock `viewKey`);
    /// `None` for issues and no detail.
    pr_view_key: Option<String>,
    /// Timeline bodies expanded past the 16-line clamp
    /// (v1 `Body` local state, starts clamped; event ids,
    /// reset per detail).
    pr_timeline_expanded: Vec<String>,
    /// Folded passed/skipped checks expanded (v1
    /// `ChecksSection` local state, starts folded).
    pr_checks_expanded: bool,
    /// Head commit copied this detail (v1 `useFlash`;
    /// no timer substrate here, resets per detail).
    pr_head_copied: bool,
    /// Published check reports for the open pull
    /// request's head (v1 `Reports`); boxed, Dock rides
    /// inside State on the stack.
    pr_reports: Option<Box<PrReports>>,
    /// Timeline comment box text (v1 CommentBox); the
    /// draft is kept per pull request below.
    pr_comment: TextEdit,
    /// Last comment-box text the tick synced into the
    /// draft store (typing saves, v1 `saveDraft`).
    pr_comment_seen: String,
    /// Kept comment drafts (v1 `pulls.comment-drafts`):
    /// key -> text, oldest first, capped at 40, persisted
    /// beside `pulls.views` in device prefs.
    pr_comment_drafts: Vec<(String, String)>,
    /// Comment post failure shown above the box (v1
    /// ProblemRow / toast leg); words return to the box.
    pr_comment_error: Option<String>,
    /// Optimistic comment id counter (v1 `pendingIds`).
    pr_comment_seq: u64,
    /// Title rename in progress (v1 `Title` editing
    /// state); boxed, Dock rides inside State.
    pr_title_edit: Option<Box<PrTitleEdit>>,
    /// Rename refusal shown under the title (v1
    /// `renameError`); beginning a new edit dismisses
    /// the copy it names below.
    pr_rename_error: Option<String>,
    /// Refusal dismissed by the last edit begin (v1
    /// `dismissedError`).
    pr_rename_dismissed: Option<String>,
    /// A rename call is in flight (v1 submitting guard:
    /// a second rename is refused).
    pr_rename_busy: bool,
    artifacts: Load<Vec<ArtifactRow>>,
    artifacts_next: Option<i64>,
    artifacts_busy: bool,
    pub artifacts_notice: Option<String>,
    artifacts_error: Option<String>,
    publish_busy: bool,
    /// Source path the open file tab was previewed from
    /// via an artifact Preview verb. Rune has no webview
    /// substrate, so that preview is the inert HTML text
    /// preview; the footer names the fallback and offers
    /// the browser instead of faking v1's webview ticket.
    artifact_preview: Option<String>,
    /// Selected thread is running or awaiting approval
    /// (v1 `thread.status`): an artifact publish check
    /// queues behind the turn instead of sending into it.
    /// Mirrored from the thread list by the main poll,
    /// like `autosave`.
    pub thread_busy: bool,
    notes: Load<Vec<NoteRow>>,
    /// `notes.list` `history_since` (Undated snippets).
    notes_history_since: Option<String>,
    note_editor: Option<NoteEditor>,
    /// Open note tabs behind the pinned gallery
    /// (v1 `notes/tabs.ts`); the full editor follows
    /// the active tab, gallery shows the list.
    note_tabs: NotesTabs,
    /// `device-prefs.json` once tabs loaded live;
    /// `None` seeded/tests, so nothing persists.
    note_tabs_path: Option<std::path::PathBuf>,
    quick_note: Option<QuickNote>,
    note_notice: Option<String>,
    note_saved: Option<String>,
    note_saving: bool,
    note_error: Option<String>,
    busy: Option<GitAction>,
    /// Multi-file selection in Changes (v1 #1623): visible
    /// order, one source section at a time. Clears on source
    /// or thread change; a refresh prunes vanished paths.
    selected_paths: Vec<String>,
    selection_anchor: Option<String>,
    confirming_batch_discard: bool,
    /// One file's discard confirmation is open (v1).
    confirming_discard: Option<String>,
    /// A per-file/batch write is running (v1 write hold,
    /// local leg: other surfaces' holds are not shared yet).
    file_busy: Option<FileVerb>,
    /// PR just opened from a thread, for auto-follow:
    /// (project_id, number, title, url).
    created_pr: Option<(String, u64, String, String)>,
    /// Previewable file shows Preview (vs Source/Raw).
    file_preview: bool,
    /// Table preview sort: (column, direction).
    table_sort: Option<(usize, SortDir)>,
    /// Table preview page (100 rows a page).
    table_page: usize,
    /// Table cell selection (display-row indices).
    table_sel: Option<CellSelection>,
    /// Table copy failure line (v1 retry problem).
    table_copy_error: Option<String>,
    /// Artifact URL to open externally (v1 `openUrl`),
    /// drained by the frame tick like the account sheet's.
    pub open_url_pending: Option<String>,
    /// File the Properties fold state belongs to (v1 keys
    /// the panel by file).
    fm_file: String,
    /// Properties panel open (folded past two, #1609).
    fm_open: bool,
    /// Fold starting state decided for `fm_file`.
    fm_open_set: bool,
    /// In-progress properties drafts (kept while folded).
    fm_drafts: Vec<FmDraft>,
    /// Inline properties errors by draft id / row.
    fm_errors: HashMap<String, String>,
    /// Add-property row fields + error.
    fm_new_key: TextEdit,
    fm_new_value: TextEdit,
    fm_new_error: Option<String>,
    /// Add-item row: (entry raw, draft).
    fm_adding: Option<(String, TextEdit)>,
    /// File the outline fold/active state belongs to.
    md_file: String,
    /// Outline depth pref (v1 `koko.files.outline`, 1-6).
    md_depth: u8,
    /// Outline rail hidden pref (strip shows instead).
    md_hidden: bool,
    /// Outline prefs read from disk (live only).
    md_prefs_loaded: bool,
    /// Collapsed outline heading indices, per file.
    md_collapsed: Vec<usize>,
    /// Heading the reader last jumped to (rail current).
    md_active: Option<usize>,
    /// Stale-toggle refusal line (v1 `md-task-error`).
    md_task_error: Option<String>,
    notice: Option<String>,
    action_error: Option<String>,
    // Debounce bookkeeping for tick() (frame-clock seconds).
    seen_history_query: String,
    history_query_at: f64,
    seen_file_query: String,
    file_query_at: f64,
    /// Wanted text-search key last seen by the tick and
    /// when it last moved (v1 300ms content debounce).
    seen_content_key: Option<(String, bool, bool)>,
    content_at: f64,
    seen_note: String,
    note_at: f64,
    /// Last 2s disk-poll read (frame-clock seconds).
    file_poll_at: f64,
    /// Autosave debounce: buffer text/path last seen, when
    /// it last changed, and whether an edit armed the save
    /// (opening/restoring a draft never arms it).
    autosave_seen: String,
    autosave_path: String,
    autosave_at: f64,
    autosave_armed: bool,
}

impl Default for Dock {
    fn default() -> Self {
        Self {
            open: false,
            browser: crate::agent_browser::Store::default(),
            tabs: Vec::new(),
            active: None,
            add_open: false,
            tab_labels: HashMap::new(),
            dock_state_path: None,
            dock_state_key: None,
            dock_state_saved: None,
            dock_foreign_tabs: Vec::new(),
            dock_foreign_labels: HashMap::new(),
            dock_width: f64::from(WIDTH),
            tab_menu: None,
            tab_rename: TextEdit::default(),
            source: Source::Thread,
            commit: 0,
            expanded: Vec::new(),
            tree_selected: String::new(),
            tree_focus: 0,
            tree_keyboard: false,
            tree_typeahead: String::new(),
            tree_typeahead_at: None,
            file_search: TextEdit::default(),
            changes_filter: TextEdit::default(),
            repo_filter: None,
            comment_queue: diff_comments::Queue::default(),
            comments_loaded: false,
            comments_path: None,
            comment_draft: None,
            comment_editing: None,
            comment_patches: Vec::new(),
            comment_patch_key: None,
            comment_pending_start: None,
            comment_rechecked: Vec::new(),
            comment_seq: 0,
            find_query: TextEdit::default(),
            find_patches: Vec::new(),
            find_failed: Vec::new(),
            find_truncated: Truncated::No,
            find_key: None,
            find_in_flight: None,
            history_search: TextEdit::default(),
            links_search: TextEdit::default(),
            search_focused: String::new(),
            links_kind: 0,
            links_state: 0,
            artifact_path: TextEdit::default(),
            note: TextEdit::default(),
            seeded: false,
            project_name: String::new(),
            thread_id: String::new(),
            project_id: String::new(),
            project_path: String::new(),
            file_menu: false,
            encoding_menu: false,
            connected: false,
            pending: Vec::new(),
            turns: Vec::new(),
            turn_id: None,
            base_picker: Box::default(),
            diff_display_open: false,
            diff_settings: DiffSettings::default(),
            diff_settings_path: None,
            diff_layout_choice: None,
            diff_copying: false,
            diff_view: Box::default(),
            commit_hash: None,
            changes: Load::Idle,
            changes_key: None,
            history: Load::Idle,
            history_has_more: false,
            history_all: false,
            history_key: None,
            listings: HashMap::new(),
            search: Load::Idle,
            search_key: None,
            search_refresh_at: None,
            search_refreshing: false,
            can_text_search: false,
            search_text: false,
            search_case: false,
            search_word: false,
            content: None,
            content_failed: None,
            content_run: 0,
            content_key: None,
            pending_file_line: None,
            file_path: String::new(),
            file_tabs: Vec::new(),
            preview_file: None,
            file: Load::Idle,
            buffer: None,
            stash: HashMap::new(),
            kept_drafts: std::collections::BTreeMap::new(),
            kept_drafts_path: None,
            kept_drafts_seen: String::new(),
            kept_drafts_at: 0.0,
            file_find: None,
            file_replace_open: false,
            file_goto: None,
            conflict_read: false,
            autosave: false,
            autosave_delay_ms: AUTOSAVE_DEFAULT_MS,
            wrap_lines: true,
            file_gone: false,
            outside_open_pending: None,
            outside_opened_for: None,
            confirm_close: false,
            close_after_save: false,
            links: Load::Idle,
            links_key: None,
            links_sort: LinkedSort::Updated,
            links_sort_open: false,
            links_detail: None,
            pr_detail: Load::Idle,
            issue_detail: Load::Idle,
            pr_timeline: Load::Idle,
            pr_timeline_filter: TimelineFilter::All,
            pr_timeline_inline: true,
            pr_timeline_pages_wanted: 1,
            pr_timeline_remembered: Vec::new(),
            pr_views: Box::default(),
            pr_views_path: None,
            pr_view_key: None,
            pr_timeline_expanded: Vec::new(),
            pr_checks_expanded: false,
            pr_head_copied: false,
            pr_reports: None,
            pr_comment: TextEdit::default(),
            pr_comment_seen: String::new(),
            pr_comment_drafts: Vec::new(),
            pr_comment_error: None,
            pr_comment_seq: 0,
            pr_title_edit: None,
            pr_rename_error: None,
            pr_rename_dismissed: None,
            pr_rename_busy: false,
            artifacts: Load::Idle,
            artifacts_next: None,
            artifacts_busy: false,
            artifacts_notice: None,
            artifacts_error: None,
            publish_busy: false,
            artifact_preview: None,
            thread_busy: false,
            notes: Load::Idle,
            notes_history_since: None,
            note_editor: None,
            note_tabs: NotesTabs::default(),
            note_tabs_path: None,
            quick_note: None,
            note_notice: None,
            note_saved: None,
            note_saving: false,
            note_error: None,
            busy: None,
            selected_paths: Vec::new(),
            selection_anchor: None,
            confirming_batch_discard: false,
            confirming_discard: None,
            file_busy: None,
            created_pr: None,
            file_preview: false,
            table_sort: None,
            table_page: 0,
            table_sel: None,
            table_copy_error: None,
            open_url_pending: None,
            fm_file: String::new(),
            fm_open: true,
            fm_open_set: false,
            fm_drafts: Vec::new(),
            fm_errors: HashMap::new(),
            fm_new_key: TextEdit::default(),
            fm_new_value: TextEdit::default(),
            fm_new_error: None,
            fm_adding: None,
            md_file: String::new(),
            md_depth: 6,
            md_hidden: false,
            md_prefs_loaded: false,
            md_collapsed: Vec::new(),
            md_active: None,
            md_task_error: None,
            notice: None,
            action_error: None,
            seen_history_query: String::new(),
            history_query_at: 0.0,
            seen_file_query: String::new(),
            file_query_at: 0.0,
            seen_content_key: None,
            content_at: 0.0,
            seen_note: String::new(),
            note_at: 0.0,
            file_poll_at: f64::NEG_INFINITY,
            autosave_seen: String::new(),
            autosave_path: String::new(),
            autosave_at: 0.0,
            autosave_armed: false,
        }
    }
}

impl Dock {
    /// Open editor file path, for Copy surface (v1 link or
    /// path); empty when no file tab is open.
    pub fn surface_path(&self) -> &str {
        &self.file_path
    }

    /// Git summary the thread-details card paints
    /// (branch, ahead/behind hint, repository, pull
    /// request, dirty count): the same seeded/live fold
    /// as the Changes environment section, only while
    /// the dock holds that thread's read — never another
    /// thread's, never invented.
    pub fn env_summary(&self, thread_id: &str) -> Option<EnvView> {
        if self.seeded {
            Some(seeded_env())
        } else if self.thread_id == thread_id {
            self.changes
                .data()
                .and_then(|data| data.git.as_ref().ok())
                .and_then(live_env)
        } else {
            None
        }
    }

    /// Titlebar toggle (v1 `toggleDock`): opening with no tabs
    /// lands on the NoPanels empty state.
    pub fn toggle(&mut self) {
        self.open = !self.open;
        self.add_open = false;
        if self.open
            && let Some(tab) = self.active
        {
            self.fetch_pane(tab, Refresh::Cached);
        }
    }

    /// Open the PRs & issues pane (a followed-PR
    /// notification click lands here; v1 `openFollowed`
    /// goes to its pulls page and focuses the pull — this
    /// shell's pulls surface is the dock Links tab).
    pub fn open_links(&mut self) {
        self.choose(Tab::Links);
    }

    /// Open/select the Notes tab (v1 `goPage('notes')`
    /// destination; this shell's notes surface is the dock
    /// pane until a Notes page lands).
    pub fn open_notes_tab(&mut self) {
        self.choose(Tab::Notes);
        self.sync_note_editor();
    }

    /// Notes tabs are the surface in view (v1
    /// `notesTabsInView`, dock form): Notes pane open
    /// and active, no quick capture over it. The root
    /// key router adds settings/palette guards.
    pub fn notes_in_view(&self) -> bool {
        // Seeded scenes paint the strip too (gallery
        // pinned, no note tabs): v1's title bar swaps
        // the thread pill for NotesBar whenever the
        // notes surface is in view, seeded or live.
        self.open && self.active == Some(Tab::Notes) && self.quick_note.is_none()
    }

    /// Open note tab ids + active (title-bar strip).
    pub fn note_tabs(&self) -> &NotesTabs {
        &self.note_tabs
    }

    /// One strip row: id, label, global scope (hollow
    /// ring), save-error dot. Labels read the live
    /// rows/editor so a rename renames its tab (v1
    /// EditorBar); unknown ids wait for the list.
    pub fn note_tab_rows(&self) -> Vec<(String, String, bool, bool)> {
        self.note_tabs
            .tabs()
            .iter()
            .filter_map(|id| {
                let row = self.notes_rows().iter().find(|note| &note.id == id);
                let editor = self
                    .note_editor
                    .as_ref()
                    .filter(|editor| &editor.id == id && !editor.compact);
                if row.is_none() && editor.is_none() && self.notes.data().is_some() {
                    return None;
                }
                let title = editor
                    .map(|editor| editor.title.text.trim().to_owned())
                    .filter(|title| !title.is_empty())
                    .or_else(|| row.map(|note| note.title.trim().to_owned()))
                    .filter(|title| !title.is_empty())
                    .unwrap_or_else(|| "Note".to_owned());
                let global = row.map_or_else(
                    || editor.is_some_and(|editor| editor.scope == "global"),
                    |note| note.scope == "global",
                );
                let error = editor.is_some_and(|editor| editor.error.is_some());
                Some((id.clone(), title, global, error))
            })
            .collect()
    }

    /// Persist the tab strip (v1 `commitTabs` writes
    /// `koko.notes.tabs` on every change).
    fn save_note_tabs(&self) {
        let Some(path) = &self.note_tabs_path else {
            return;
        };
        let mut doc = std::fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
            .filter(serde_json::Value::is_object)
            .unwrap_or_else(|| serde_json::json!({}));
        if let Some(obj) = doc.as_object_mut() {
            obj.insert("koko.notes.tabs".to_owned(), self.note_tabs.to_stored());
        }
        if let Some(root) = path.parent()
            && std::fs::create_dir_all(root).is_ok()
        {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, doc.to_string()).is_ok() {
                drop(std::fs::rename(&tmp, path));
            }
        }
    }

    /// Read the persisted strip once, live only (v1
    /// store init, incl. legacy last-open migration).
    pub fn load_note_tabs(&mut self) {
        if self.note_tabs_path.is_some() {
            return;
        }
        let path = crate::bundle::app_root().join("device-prefs.json");
        self.load_note_tabs_from(path);
    }

    fn load_note_tabs_from(&mut self, path: std::path::PathBuf) {
        if let Ok(raw) = std::fs::read_to_string(&path)
            && let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw)
        {
            self.note_tabs = NotesTabs::read(
                value.get("koko.notes.tabs"),
                value.get("koko.notes.lastOpenId").and_then(|v| v.as_str()),
            );
        }
        self.note_tabs_path = Some(path);
    }

    /// Persist key for this thread's strip (v1
    /// `koko.dock.thread.<key>`, `home` with no thread;
    /// Rune has no machine sync key yet).
    fn dock_thread_key(&self) -> String {
        if self.thread_id.is_empty() {
            "koko.dock.thread.home".to_owned()
        } else {
            format!("koko.dock.thread.{}", self.thread_id)
        }
    }

    /// The strip as v1 `DockState` JSON: panel ids,
    /// the File slot expanded to `file:project:<path>`
    /// document tabs, foreign v1 tabs back at their
    /// index, labels pruned to open tabs (v1 `setDock`
    /// prunes on every tab change).
    fn stored_dock_state(&mut self) -> serde_json::Value {
        let diff_id = match &self.diff_view.focus {
            Some(path) => format!("diff:{path}"),
            None => "diff:".to_owned(),
        };
        let mut tabs: Vec<String> = Vec::new();
        for tab in &self.tabs {
            match tab {
                Tab::File => tabs.extend(
                    self.file_tabs
                        .iter()
                        .map(|path| format!("file:project:{path}")),
                ),
                Tab::Diff => tabs.push(diff_id.clone()),
                panel => tabs.push(panel.key().to_owned()),
            }
        }
        for (index, id) in &self.dock_foreign_tabs {
            tabs.insert((*index).min(tabs.len()), id.clone());
        }
        let mut labels = serde_json::Map::new();
        for tab in &self.tabs {
            let stored = match tab {
                Tab::File => continue,
                Tab::Diff => diff_id.clone(),
                panel => panel.key().to_owned(),
            };
            if let Some(label) = self.tab_labels.get(tab.key()) {
                labels.insert(stored, serde_json::json!(label));
            }
        }
        for path in &self.file_tabs {
            if let Some(label) = self.tab_labels.get(&format!("file-{path}")) {
                labels.insert(format!("file:project:{path}"), serde_json::json!(label));
            }
        }
        for (id, label) in &self.dock_foreign_labels {
            if tabs.contains(id) {
                labels.insert(id.clone(), serde_json::json!(label));
            }
        }
        // Labels of closed tabs go with them (v1).
        let live: Vec<String> = self
            .tabs
            .iter()
            .filter(|tab| **tab != Tab::File)
            .map(|tab| tab.key().to_owned())
            .chain(self.file_tabs.iter().map(|path| format!("file-{path}")))
            .collect();
        self.tab_labels.retain(|key, _| live.contains(key));
        let active = match self.active {
            Some(Tab::File) if self.file_tabs.contains(&self.file_path) => {
                Some(format!("file:project:{}", self.file_path))
            }
            Some(Tab::Diff) => Some(diff_id),
            Some(panel) if panel != Tab::File => Some(panel.key().to_owned()),
            _ => tabs.first().cloned(),
        };
        let mut state = serde_json::json!({
            "open": self.open,
            "tabs": tabs,
            "tab": active,
            "width": self.dock_width,
            "instant": false,
        });
        if let Some(obj) = state.as_object_mut() {
            if !labels.is_empty() {
                obj.insert("labels".to_owned(), serde_json::Value::Object(labels));
            }
            if let Some(preview) = &self.preview_file
                && self.file_tabs.contains(preview)
            {
                obj.insert(
                    "preview".to_owned(),
                    serde_json::json!(format!("file:project:{preview}")),
                );
            }
        }
        state
    }

    /// Save the strip when it moved since the last
    /// save/restore (v1 `save` on every `setDock`; the
    /// tick is the drain, so every mutation route —
    /// menu, rename, close, direct picks — persists).
    fn save_dock_state(&mut self) {
        if self.seeded || self.dock_state_path.is_none() {
            return;
        }
        if self.dock_state_key.as_deref() != Some(&self.dock_thread_key()) {
            return;
        }
        let state = self.stored_dock_state();
        let serialized = state.to_string();
        if self.dock_state_saved.as_deref() == Some(&serialized) {
            return;
        }
        self.dock_state_saved = Some(serialized);
        let Some(path) = self.dock_state_path.clone() else {
            return;
        };
        let mut doc = std::fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
            .filter(serde_json::Value::is_object)
            .unwrap_or_else(|| serde_json::json!({}));
        if let Some(obj) = doc.as_object_mut() {
            obj.insert(self.dock_thread_key(), state);
        }
        if let Some(root) = path.parent()
            && std::fs::create_dir_all(root).is_ok()
        {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, doc.to_string()).is_ok() {
                drop(std::fs::rename(&tmp, &path));
            }
        }
    }

    /// Restore one thread's strip (v1 `restoreChoice`):
    /// unknown/unsafe ids drop, duplicates collapse,
    /// labels keep only for open tabs and re-cap,
    /// preview keeps only on a file tab, active falls
    /// back to the first tab. Tabs Rune cannot paint
    /// yet ride along as foreign so saving keeps them.
    fn restore_dock_state(&mut self, item: Option<&serde_json::Value>) {
        let item = item.filter(|value| value.is_object());
        self.open = item
            .and_then(|value| value.get("open"))
            .and_then(serde_json::Value::as_bool)
            == Some(true);
        self.dock_width = item
            .and_then(|value| value.get("width"))
            .and_then(serde_json::Value::as_f64)
            .filter(|width| width.is_finite() && *width > 0.0)
            .unwrap_or_else(|| f64::from(WIDTH));
        self.tabs.clear();
        self.file_tabs.clear();
        self.tab_labels.clear();
        self.dock_foreign_tabs.clear();
        self.dock_foreign_labels.clear();
        self.preview_file = None;
        self.diff_view.focus = None;
        let mut kept: Vec<String> = Vec::new();
        let stored_tabs = item
            .and_then(|value| value.get("tabs"))
            .and_then(serde_json::Value::as_array)
            .cloned()
            .unwrap_or_default();
        for (index, raw) in stored_tabs.iter().enumerate() {
            let Some(id) = raw.as_str() else { continue };
            if kept.iter().any(|held| held == id) {
                continue;
            }
            let panel = match id {
                "changes" => Some(Tab::Changes),
                "explorer" => Some(Tab::Explorer),
                "links" => Some(Tab::Links),
                "artifacts" => Some(Tab::Artifacts),
                "notes" => Some(Tab::Notes),
                "agent-browser" => Some(Tab::AgentBrowser),
                _ => None,
            };
            if let Some(panel) = panel {
                if !self.tabs.contains(&panel) {
                    self.tabs.push(panel);
                }
            } else if id == "diff:" || id.strip_prefix("diff:").is_some_and(valid_document_path) {
                if !self.tabs.contains(&Tab::Diff) {
                    self.tabs.push(Tab::Diff);
                    self.diff_view.focus = id
                        .strip_prefix("diff:")
                        .filter(|path| !path.is_empty())
                        .map(str::to_owned);
                }
            } else if let Some(path) = id.strip_prefix("file:project:")
                && valid_document_path(path)
            {
                if !self.tabs.contains(&Tab::File) {
                    self.tabs.push(Tab::File);
                }
                self.file_tabs.push(path.to_owned());
            } else if foreign_dock_tab(id, &self.thread_id) {
                self.dock_foreign_tabs.push((index, id.to_owned()));
            } else {
                continue;
            }
            kept.push(id.to_owned());
        }
        if let Some(labels) = item
            .and_then(|value| value.get("labels"))
            .and_then(serde_json::Value::as_object)
        {
            for (id, raw) in labels {
                let Some(label) = raw.as_str().map(dock_tab_label).filter(|l| !l.is_empty()) else {
                    continue;
                };
                if !kept.contains(id) {
                    continue;
                }
                if self.dock_foreign_tabs.iter().any(|(_, held)| held == id) {
                    self.dock_foreign_labels.insert(id.clone(), label);
                } else if let Some(path) = id.strip_prefix("file:project:") {
                    self.tab_labels.insert(format!("file-{path}"), label);
                } else if id.starts_with("diff:") {
                    self.tab_labels.insert("diff".to_owned(), label);
                } else {
                    self.tab_labels.insert(id.clone(), label);
                }
            }
        }
        if let Some(path) = item
            .and_then(|value| value.get("preview"))
            .and_then(serde_json::Value::as_str)
            .and_then(|id| id.strip_prefix("file:project:"))
            .filter(|path| self.file_tabs.iter().any(|held| held == path))
        {
            self.preview_file = Some(path.to_owned());
        }
        let active_id = item
            .and_then(|value| value.get("tab"))
            .and_then(serde_json::Value::as_str)
            .filter(|id| kept.iter().any(|held| held == id));
        self.active = match active_id {
            Some("changes") => Some(Tab::Changes),
            Some("explorer") => Some(Tab::Explorer),
            Some("links") => Some(Tab::Links),
            Some("artifacts") => Some(Tab::Artifacts),
            Some("notes") => Some(Tab::Notes),
            Some("agent-browser") => Some(Tab::AgentBrowser),
            Some(id) if id.starts_with("diff:") => Some(Tab::Diff),
            Some(id) if id.starts_with("file:project:") => Some(Tab::File),
            _ => self.tabs.first().copied(),
        };
        self.file_path = active_id
            .and_then(|id| id.strip_prefix("file:project:"))
            .map(str::to_owned)
            .or_else(|| self.file_tabs.first().cloned())
            .unwrap_or_default();
        self.dock_state_key = Some(self.dock_thread_key());
        // The normalized strip is the saved baseline:
        // restoring alone never rewrites the file.
        self.dock_state_saved = Some(self.stored_dock_state().to_string());
    }

    /// Read this thread's strip from the prefs file
    /// and arm saving to it (live only; tests point
    /// this at a temp file).
    fn restore_dock_state_from(&mut self, path: std::path::PathBuf) {
        let item = std::fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
            .and_then(|doc| doc.get(self.dock_thread_key()).cloned());
        self.restore_dock_state(item.as_ref());
        self.dock_state_path = Some(path);
    }

    /// Live strip load on first context / context
    /// switch (`force`: `reset_live` cleared the file
    /// tabs, so even a project-only switch re-reads
    /// the strip instead of persisting the clear).
    /// True when a strip was (re)restored.
    fn ensure_dock_state(&mut self, force: On) -> bool {
        #[cfg(test)]
        {
            let _ = force;
            false
        }
        #[cfg(not(test))]
        {
            if force == On::No && self.dock_state_key.as_deref() == Some(&self.dock_thread_key()) {
                return false;
            }
            let path = crate::bundle::app_root().join("device-prefs.json");
            self.restore_dock_state_from(path);
            true
        }
    }

    /// Point the full editor at the active tab: a note
    /// tab loads its editor, the gallery returns to
    /// the list (compact thread editor reloads on the
    /// next list settle, as after Back).
    fn sync_note_editor(&mut self) {
        match self.note_tabs.active().map(str::to_owned) {
            Some(id) => {
                if self
                    .note_editor
                    .as_ref()
                    .is_some_and(|editor| editor.id == id && !editor.compact)
                {
                    return;
                }
                self.flush_editor();
                let title = self
                    .notes_rows()
                    .iter()
                    .find(|note| note.id == id)
                    .map_or("", |note| note.title.as_str())
                    .to_owned();
                self.note_editor = Some(NoteEditor::loading(&id, &title, On::No));
                self.queue(DockFetch::NoteGet { id });
            }
            None => {
                if self
                    .note_editor
                    .as_ref()
                    .is_some_and(|editor| !editor.compact)
                {
                    self.flush_editor();
                    self.note_editor = None;
                    self.queue_notes(Refresh::Force);
                }
            }
        }
    }

    /// Commit a tab-strip change: persist + editor
    /// follows. True when anything changed.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    fn commit_note_tabs(&mut self, changed: bool) -> bool {
        if changed {
            self.save_note_tabs();
            self.sync_note_editor();
        }
        changed
    }

    /// Select the pinned gallery / an open note tab
    /// (title-bar strip press).
    pub fn select_note_tab(&mut self, id: Option<&str>) -> bool {
        let changed = self.note_tabs.select(id);
        self.commit_note_tabs(changed)
    }

    /// Close one note tab (strip x); remembered for
    /// reopen.
    pub fn close_note_tab(&mut self, id: &str) -> bool {
        let changed = self.note_tabs.close(id);
        self.commit_note_tabs(changed)
    }

    /// mod+W on the notes surface.
    pub fn close_active_note_tab(&mut self) -> bool {
        let changed = self.note_tabs.close_active();
        self.commit_note_tabs(changed)
    }

    /// Ctrl+Tab / Ctrl+Shift+Tab on the notes surface.
    pub fn cycle_note_tabs(&mut self, delta: i32) -> bool {
        let changed = self.note_tabs.cycle(delta);
        self.commit_note_tabs(changed)
    }

    /// mod+1..9 on the notes surface.
    pub fn number_note_tab(&mut self, n: u32) -> bool {
        let changed = self.note_tabs.number(n);
        self.commit_note_tabs(changed)
    }

    /// mod+Shift+T on the notes surface: reopen the
    /// last closed tab whose note still exists.
    pub fn reopen_note_tab(&mut self) -> bool {
        let valid: std::collections::HashSet<String> = self
            .notes_rows()
            .iter()
            .filter(|note| !note.deleted)
            .map(|note| note.id.clone())
            .collect();
        let changed = self.note_tabs.reopen(&valid);
        self.commit_note_tabs(changed)
    }

    /// Tab context menu: close every note tab except
    /// `keep` (gallery keep closes all).
    pub fn close_other_note_tabs(&mut self, keep: Option<&str>) -> bool {
        let changed = self.note_tabs.close_others(keep);
        self.commit_note_tabs(changed)
    }

    /// Tab context menu: close the note tabs right
    /// of `id`.
    pub fn close_right_note_tabs(&mut self, id: &str) -> bool {
        let changed = self.note_tabs.close_right(id);
        self.commit_note_tabs(changed)
    }

    /// Tab context menu: close every note tab.
    pub fn close_all_note_tabs(&mut self) -> bool {
        let changed = self.note_tabs.close_all();
        self.commit_note_tabs(changed)
    }

    /// Show the chat's browser in the dock (v1
    /// `openAgentBrowser`).
    pub fn open_agent_browser(&mut self) {
        self.choose(Tab::AgentBrowser);
    }

    /// Panels offered now: the ported set, plus Agent
    /// browser while this chat's machine enables it (v1
    /// `dockPanels`).
    fn panels(&self) -> Vec<Tab> {
        // v1 PANELS order: agent-browser sits between
        // links and artifacts, not at the end.
        let mut panels = Vec::new();
        for panel in PANELS {
            panels.push(panel);
            if panel == Tab::Links && self.browser.enabled(&self.thread_id) {
                panels.push(Tab::AgentBrowser);
            }
        }
        panels
    }

    /// Loaded notes rows for the palette group (v1 palette
    /// reads the same store the dock paints).
    pub fn notes_rows(&self) -> &[NoteRow] {
        self.notes.data().map_or(&[], Vec::as_slice)
    }

    /// Load the notes list once for palette rows even when
    /// the Notes tab was never opened (v1 notes feed is
    /// app-level).
    pub fn ensure_notes(&mut self) {
        if !self.seeded {
            self.queue_notes(Refresh::Cached);
        }
    }

    /// Open one note in the editor (v1 `openNote`): select
    /// the Notes tab and read the full note.
    pub fn open_note(&mut self, id: &str, _title: &str) {
        if self.seeded || id.is_empty() {
            return;
        }
        // v1 `openNote`: a tab beside the pinned
        // gallery, reselecting when already open.
        self.note_tabs.open(id);
        self.save_note_tabs();
        self.choose(Tab::Notes);
        self.sync_note_editor();
    }

    /// Palette/dock New note (v1 `newNote`): create an
    /// empty note in the context project (or global) and
    /// open its editor on settle.
    pub fn new_note(&mut self) {
        if self.seeded {
            return;
        }
        self.note_error = None;
        self.choose(Tab::Notes);
        self.queue(DockFetch::NoteCreate {
            project_id: (!self.project_id.is_empty()).then(|| self.project_id.clone()),
            title: String::new(),
            body: String::new(),
            open: true,
        });
    }

    /// Open quick capture (v1 `openQuickNote`): home is the
    /// context project, else global; a draft already open
    /// is kept (v1 draft persists while typing).
    pub fn open_quick(&mut self) {
        if self.seeded || self.quick_note.is_some() {
            return;
        }
        let project = (!self.project_id.is_empty()).then(|| self.project_id.clone());
        self.quick_note = Some(QuickNote {
            title: TextEdit::default(),
            body: TextEdit::default(),
            project_name: if project.is_some() {
                self.project_name.clone()
            } else {
                "Global".to_owned()
            },
            project_id: project,
            busy: false,
            error: None,
        });
    }

    /// Quick-capture state for the overlay paint.
    pub fn quick_note(&self) -> Option<&QuickNote> {
        self.quick_note.as_ref()
    }

    /// Mutable quick draft fields for the overlay inputs
    /// (painted only while open; insert keeps the field
    /// accessor total without a panic path).
    pub fn quick_title(&mut self) -> &mut TextEdit {
        &mut self
            .quick_note
            .get_or_insert_with(|| QuickNote {
                title: TextEdit::default(),
                body: TextEdit::default(),
                project_id: None,
                project_name: "Global".to_owned(),
                busy: false,
                error: None,
            })
            .title
    }

    /// Mutable quick body field for the overlay input.
    pub fn quick_body(&mut self) -> &mut TextEdit {
        &mut self
            .quick_note
            .get_or_insert_with(|| QuickNote {
                title: TextEdit::default(),
                body: TextEdit::default(),
                project_id: None,
                project_name: "Global".to_owned(),
                busy: false,
                error: None,
            })
            .body
    }

    /// Mutable editor title field for the pane input.
    pub fn editor_title(&mut self) -> &mut TextEdit {
        &mut self
            .note_editor
            .get_or_insert_with(|| NoteEditor::loading("", "", On::No))
            .title
    }

    /// Mutable editor body field for the pane input.
    pub fn editor_body(&mut self) -> &mut TextEdit {
        &mut self
            .note_editor
            .get_or_insert_with(|| NoteEditor::loading("", "", On::No))
            .body
    }

    /// Quick home scope label + busy/error for paint.
    pub fn quick_scope(&self) -> Option<(&str, bool, Option<&str>)> {
        self.quick_note
            .as_ref()
            .map(|q| (q.project_name.as_str(), q.busy, q.error.as_deref()))
    }

    /// Set the quick home scope (v1 scope menu pick).
    pub fn quick_set_scope(&mut self, project_id: Option<String>, name: String) {
        if let Some(quick) = &mut self.quick_note {
            quick.project_id = project_id;
            quick.project_name = name;
        }
    }

    /// Current quick home project id (scope menu check).
    pub fn quick_project(&self) -> Option<&str> {
        self.quick_note
            .as_ref()
            .and_then(|q| q.project_id.as_deref())
    }

    /// Save quick capture (v1 `finish`): empty draft just
    /// closes; otherwise `notes.create` with the typed
    /// title or one derived from the body. Settle closes
    /// the overlay with a "Note saved" notice; a refusal
    /// keeps the draft and names itself.
    pub fn quick_save(&mut self) {
        let Some(quick) = &mut self.quick_note else {
            return;
        };
        if quick.busy {
            return;
        }
        if quick.title.text.trim().is_empty() && quick.body.text.trim().is_empty() {
            self.quick_note = None;
            return;
        }
        quick.busy = true;
        quick.error = None;
        let title = if quick.title.text.trim().is_empty() {
            title_from_text(&quick.body.text)
        } else {
            quick.title.text.trim().to_owned()
        };
        let fetch = DockFetch::NoteCreate {
            project_id: quick.project_id.clone(),
            title,
            body: quick.body.text.clone(),
            open: false,
        };
        self.queue(fetch);
    }

    /// Discard quick capture (v1 Discard button).
    pub fn quick_discard(&mut self) {
        if self.quick_note.as_ref().is_some_and(|q| !q.busy) {
            self.quick_note = None;
        }
    }

    /// Test seam: seed the loaded notes list (palette rows).
    #[cfg(test)]
    pub(crate) fn set_notes_for_test(&mut self, rows: Vec<NoteRow>) {
        self.notes = Load::Ready(rows);
    }

    /// Drain a notes toast-equivalent notice (quick saved).
    pub fn take_note_notice(&mut self) -> Option<String> {
        self.note_notice.take()
    }

    /// Queue an immediate autosave when the editor is dirty
    /// (v1 session flush on close/switch).
    fn flush_editor(&mut self) {
        let Some(editor) = &mut self.note_editor else {
            return;
        };
        if !editor.dirty() || editor.saving {
            return;
        }
        editor.saving = true;
        editor.error = None;
        let title = (editor.scope != "thread").then(|| editor.title.text.clone());
        let fetch = DockFetch::NoteUpdate {
            id: editor.id.clone(),
            expected_revision: editor.revision,
            title,
            body: editor.body.text.clone(),
        };
        self.queue(fetch);
    }

    /// Back from the full editor to the notes list,
    /// flushing unsaved edits first.
    pub fn close_editor(&mut self) {
        // Back selects the pinned gallery; the note
        // tab stays open in the strip (v1).
        if !self.select_note_tab(None) {
            self.flush_editor();
            self.note_editor = None;
            self.queue_notes(Refresh::Force);
        }
    }

    fn choose(&mut self, tab: Tab) {
        if !self.tabs.contains(&tab) {
            self.tabs.push(tab);
        }
        self.active = Some(tab);
        self.open = true;
        self.add_open = false;
        if tab == Tab::File && self.buffer.is_none() && !self.seeded {
            // Reopening the file tab restores its unsaved
            // edits (stashed on close/switch); a clean close
            // dropped the buffer, so rebuild it from the
            // read still painted instead of loading forever.
            let stashed = self.stash.remove(&self.file_path);
            let read = self.file.data().filter(|data| data.editable()).cloned();
            if let Some(buffer) = stashed {
                self.buffer = Some(buffer);
            } else if let Some(data) = read {
                let buffer = self.buffer_from_read(&data);
                self.buffer = Some(buffer);
            }
        }
        self.fetch_pane(tab, Refresh::Cached);
    }

    /// Parks the open buffer under its path when it holds
    /// unsaved edits; a clean buffer is dropped (the next
    /// open re-reads, v1 `releaseBuffer`).
    fn stash_buffer(&mut self) {
        if let Some(buffer) = self.buffer.take()
            && buffer.dirty()
        {
            self.stash.insert(self.file_path.clone(), buffer);
        }
    }

    /// Saved kept copies from `file-drafts.json` beside
    /// the other app-root prefs (v1 `koko.fileDrafts` in
    /// the saved UI state), read once live; copies older
    /// than 30 days prune on this first read (v1).
    pub fn load_kept_drafts(&mut self) {
        if self.kept_drafts_path.is_some() {
            return;
        }
        let path = crate::bundle::app_root().join("file-drafts.json");
        self.load_kept_drafts_from(path);
    }

    fn load_kept_drafts_from(&mut self, path: std::path::PathBuf) {
        self.kept_drafts_path = Some(path.clone());
        if let Ok(raw) = std::fs::read_to_string(&path)
            && let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw)
        {
            let (drafts, pruned) = parse_kept_drafts(&value, now_epoch_ms());
            self.kept_drafts = drafts;
            if pruned {
                self.write_kept_drafts();
            }
        }
    }

    /// Persist the kept copies (v1 `writeDrafts`, capped);
    /// an empty record drops the file. Atomic via a tmp
    /// sibling, as the strip save.
    fn write_kept_drafts(&mut self) {
        let Some(path) = self.kept_drafts_path.clone() else {
            return;
        };
        self.kept_drafts = capped_kept_drafts(&self.kept_drafts);
        if self.kept_drafts.is_empty() {
            drop(std::fs::remove_file(&path));
            return;
        }
        if let Some(root) = path.parent()
            && std::fs::create_dir_all(root).is_ok()
        {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, kept_drafts_json(&self.kept_drafts).to_string()).is_ok() {
                drop(std::fs::rename(&tmp, &path));
            }
        }
    }

    /// The kept copy one dirty buffer wants stored (v1
    /// `keepDraft`): clean buffers and text over the
    /// editor cap keep nothing. A conflicted buffer keeps
    /// the version its edits were based on, so reopening
    /// after a crash raises the same conflict; a restored
    /// conflict already carries the disk version, so its
    /// stored base is the one to keep.
    fn wanted_draft(&self, path: &str, buffer: &FileBuffer) -> Option<(String, KeptDraft)> {
        if !buffer.dirty()
            || u64::try_from(buffer.edit.text.encode_utf16().count()).unwrap_or(u64::MAX)
                > crate::dock_rpc::EDITABLE_BYTES
        {
            return None;
        }
        let key = draft_key(&self.project_id, path);
        let base_version = match &buffer.conflict {
            Some(conflict) if conflict.version == buffer.version => self
                .kept_drafts
                .get(&key)
                .and_then(|draft| draft.base_version.clone())
                .or_else(|| buffer.version.clone()),
            _ => buffer.version.clone(),
        };
        Some((
            key,
            KeptDraft {
                text: buffer.edit.text.clone(),
                base_version,
                at: 0,
            },
        ))
    }

    /// Fold the current project's dirty buffers (open +
    /// stashed) into the kept copies (v1 `scheduleDraft`
    /// + `keepDraft`): other projects' copies stand.
    ///
    /// Writes debounce 300ms behind typing; a change
    /// that only drops copies (saved, discarded, typed
    /// back to base) writes at once, so a crash right
    /// after cannot bring the edits back (v1
    /// `clearDraft` flush). `force` writes now (context
    /// switch, discard).
    fn sync_kept_drafts(&mut self, now: f64, force: On) {
        if self.seeded || self.kept_drafts_path.is_none() || self.project_id.is_empty() {
            return;
        }
        let prefix = format!("p:{}\0", self.project_id);
        let mut wanted: std::collections::BTreeMap<String, KeptDraft> =
            std::collections::BTreeMap::new();
        if let Some(buffer) = &self.buffer
            && let Some((key, draft)) = self.wanted_draft(&self.file_path, buffer)
        {
            wanted.insert(key, draft);
        }
        for (path, buffer) in &self.stash {
            if let Some((key, draft)) = self.wanted_draft(path, buffer) {
                wanted.insert(key, draft);
            }
        }
        let seen = kept_drafts_json(&wanted).to_string();
        if seen != self.kept_drafts_seen {
            self.kept_drafts_seen = seen;
            self.kept_drafts_at = now;
        }
        let stored = self
            .kept_drafts
            .keys()
            .filter(|key| key.starts_with(&prefix))
            .count();
        let unchanged = stored == wanted.len()
            && wanted.iter().all(|(key, draft)| {
                self.kept_drafts.get(key).is_some_and(|held| {
                    held.text == draft.text && held.base_version == draft.base_version
                })
            });
        if unchanged {
            return;
        }
        let only_drops = wanted.iter().all(|(key, draft)| {
            self.kept_drafts.get(key).is_some_and(|held| {
                held.text == draft.text && held.base_version == draft.base_version
            })
        });
        if force != On::Yes && !only_drops && now - self.kept_drafts_at < DRAFT_WRITE_SECS {
            return;
        }
        let at = now_epoch_ms();
        self.kept_drafts.retain(|key, _| !key.starts_with(&prefix));
        for (key, mut draft) in wanted {
            draft.at = at;
            self.kept_drafts.insert(key, draft);
        }
        self.write_kept_drafts();
    }

    /// A fresh buffer for a landed read (v1 `openBuffer`):
    /// a kept copy of unsaved edits from an earlier
    /// session comes back here — identical text restores
    /// nothing (and clears the copy), a disk version the
    /// edits were based on restores them as unsaved, and
    /// a disk version that moved on raises the usual
    /// conflict, so neither version is overwritten before
    /// the reader picks Overwrite or Reload.
    fn buffer_from_read(&mut self, data: &FileData) -> FileBuffer {
        let mut buffer = FileBuffer::from_read(data);
        if self.seeded || self.kept_drafts_path.is_none() || self.project_id.is_empty() {
            return buffer;
        }
        let key = draft_key(&self.project_id, &self.file_path);
        let Some(draft) = self.kept_drafts.get(&key).cloned() else {
            return buffer;
        };
        if draft.text == data.content {
            self.kept_drafts.remove(&key);
            self.write_kept_drafts();
            return buffer;
        }
        buffer.edit = TextEdit::new(&draft.text);
        buffer.restored = true;
        if draft.base_version != data.version {
            buffer.conflict = Some(data.clone());
        }
        buffer
    }

    /// The buffer a save settle belongs to: the open one,
    /// or its stash entry when the tab closed (or another
    /// file opened) while the write was in flight. Closing
    /// the tab keeps `file_path`, so path alone cannot tell.
    fn buffer_for(&mut self, path: &str) -> Option<&mut FileBuffer> {
        if path == self.file_path && self.buffer.is_some() {
            self.buffer.as_mut()
        } else {
            self.stash.get_mut(path)
        }
    }

    /// Any unsaved editor edits (open or stashed).
    #[cfg(test)]
    fn file_dirty(&self) -> bool {
        self.buffer.as_ref().is_some_and(FileBuffer::dirty)
            || self.stash.values().any(FileBuffer::dirty)
    }

    /// Unsaved edits in one file tab (v1 `dirtyDockBuffer`):
    /// its chip's dirty dot and preview-replacement guard.
    fn file_dirty_path(&self, path: &str) -> bool {
        if path == self.file_path && self.buffer.as_ref().is_some_and(FileBuffer::dirty) {
            return true;
        }
        self.stash.get(path).is_some_and(FileBuffer::dirty)
    }

    /// A save in flight for one file tab (v1 tab activity
    /// `saving`): its close waits for the settle.
    fn file_saving_path(&self, path: &str) -> bool {
        if path == self.file_path && self.buffer.as_ref().is_some_and(|buffer| buffer.saving) {
            return true;
        }
        self.stash.get(path).is_some_and(|buffer| buffer.saving)
    }

    fn close(&mut self, tab: Tab) {
        if tab == Tab::File {
            // The File strip slot closes the shown file;
            // sibling file tabs stay (v1 closeTab per
            // document tab).
            let path = self.file_path.clone();
            self.close_file(&path);
            return;
        }
        self.close_tab(tab);
    }

    /// Close one file tab (v1 `closeTab` on a `file:` tab):
    /// a save in flight keeps the tab, a dirty buffer asks
    /// first (close-dirty bar over that file), otherwise
    /// the chip goes and the neighbour at its index shows.
    fn close_file(&mut self, path: &str) {
        let Some(index) = self.file_tabs.iter().position(|tab| tab == path) else {
            // No file tabs left (context switch): drop the
            // strip slot itself.
            self.close_tab(Tab::File);
            return;
        };
        if self.file_saving_path(path) {
            return;
        }
        if self.file_dirty_path(path) {
            if path != self.file_path {
                self.switch_file(path.to_owned());
            }
            self.confirm_close = true;
            self.active = Some(Tab::File);
            self.open = true;
            return;
        }
        self.remove_file_tab(index);
    }

    /// Remove the file tab at `index` for real: preview
    /// mark and stash go with it; showing it switches to
    /// the neighbour, or drops the File slot when last.
    fn remove_file_tab(&mut self, index: usize) {
        let path = self.file_tabs.remove(index);
        if self.preview_file.as_deref() == Some(path.as_str()) {
            self.preview_file = None;
        }
        self.stash.remove(&path);
        self.confirm_close = false;
        self.close_after_save = false;
        if path != self.file_path {
            return;
        }
        self.buffer = None;
        match self
            .file_tabs
            .get(index.min(self.file_tabs.len().saturating_sub(1)))
            .cloned()
        {
            Some(next) => self.switch_file(next),
            None => self.close_tab(Tab::File),
        }
    }

    /// Close-dirty bar, Discard: drop the edits (open and
    /// stashed) and close that file tab for real.
    fn discard_and_close(&mut self) {
        self.buffer = None;
        self.stash.remove(&self.file_path);
        self.confirm_close = false;
        self.close_after_save = false;
        match self.file_tabs.iter().position(|tab| *tab == self.file_path) {
            Some(index) => self.remove_file_tab(index),
            None => self.close_tab(Tab::File),
        }
        // Discarding is final: the kept copy goes now, so
        // a crash right after cannot bring the edits back
        // (v1 `discardBuffer`).
        self.sync_kept_drafts(0.0, On::Yes);
    }

    /// Open the find bar (v1 FileEditor `find`): a short
    /// single-line selection seeds the query, else the
    /// previous query stands. Editable buffer only —
    /// read-only files keep their preview and no find bar.
    fn open_file_find(&mut self) -> bool {
        if self.seeded || self.buffer.is_none() || self.file_preview {
            return false;
        }
        let picked = self.buffer.as_ref().and_then(|buffer| {
            let (start, end) = (
                buffer.edit.anchor.min(buffer.edit.focus),
                buffer.edit.anchor.max(buffer.edit.focus),
            );
            let text = buffer.edit.text.get(start..end)?;
            (end > start && text.chars().count() < 200 && !text.contains('\n'))
                .then(|| text.to_owned())
        });
        match &mut self.file_find {
            Some(find) => {
                // Reopening a closed bar starts a fresh
                // query (v1 `previous` is null after
                // close); options/replacement stand.
                // ⌘F while open keeps the query.
                if let Some(picked) = picked {
                    find.query = TextEdit::new(&picked);
                    find.seen_query = picked;
                } else if !find.open {
                    find.query = TextEdit::default();
                    find.seen_query.clear();
                }
                find.open = true;
                find.index = None;
                find.count = 0;
                find.error = None;
            }
            None => {
                let query = picked.unwrap_or_default();
                self.file_find = Some(Box::new(FileFind {
                    open: true,
                    seen_query: query.clone(),
                    query: TextEdit::new(&query),
                    replacement: TextEdit::default(),
                    options: crate::file_find::FindOptions::default(),
                    index: None,
                    count: 0,
                    error: None,
                    query_focused: false,
                    replacement_focused: false,
                }));
            }
        }
        true
    }

    /// Close the find bar (v1 `closeFind`): the query,
    /// count, and error go; match options and the
    /// replacement stay for the next open on this file
    /// (v1 keeps them as separate component state).
    /// Switching files drops the whole struct, as v1
    /// remounts the editor per buffer key.
    fn close_file_find(&mut self) {
        if let Some(find) = &mut self.file_find {
            find.open = false;
            find.query = TextEdit::default();
            find.seen_query.clear();
            find.index = None;
            find.count = 0;
            find.error = None;
            find.query_focused = false;
            find.replacement_focused = false;
        }
    }

    /// Select the next/previous match (v1 `select`):
    /// forward from the selection end, backward from its
    /// start, wrapping at both ends; `from` overrides the
    /// origin (typing, option toggles, replace).
    fn select_file_match(&mut self, step: crate::rest::Step, from: Option<usize>) -> bool {
        let backwards = step == crate::rest::Step::Prev;
        let (Some(find), Some(buffer)) = (&self.file_find, &self.buffer) else {
            return false;
        };
        let (matches, error) = crate::file_find::find_matches(
            &buffer.edit.text,
            &find.query.text,
            find.options,
            crate::file_find::MAX_MATCHES,
        );
        if matches.is_empty() {
            if let Some(find) = &mut self.file_find {
                find.index = None;
                find.count = 0;
                find.error = error.map(str::to_owned);
            }
            return false;
        }
        let origin = from.unwrap_or(if backwards {
            buffer.edit.anchor.min(buffer.edit.focus)
        } else {
            buffer.edit.anchor.max(buffer.edit.focus)
        });
        let index = if backwards {
            matches
                .iter()
                .rposition(|matched| matched.start < origin)
                .unwrap_or(matches.len() - 1)
        } else {
            matches
                .iter()
                .position(|matched| matched.start >= origin)
                .unwrap_or(0)
        };
        let matched = &matches[index];
        if let Some(buffer) = &mut self.buffer {
            buffer.edit.anchor = matched.start;
            buffer.edit.focus = matched.end;
        }
        if let Some(find) = &mut self.file_find {
            find.index = Some(index);
            find.count = matches.len();
            find.error = None;
        }
        true
    }

    /// Focus bookkeeping for the shared `search`
    /// fields: focus claims the key, blur releases it
    /// only if it still holds it, so a late blur from
    /// the previous field never unpaints the next.
    fn note_search_focus(&mut self, key: &str, focused: On) {
        if focused == On::Yes {
            self.search_focused = key.to_owned();
        } else if self.search_focused == key {
            self.search_focused.clear();
        }
    }

    /// The field's clear circle (v1 kit SearchField):
    /// `onChange('')` re-selects nothing, so the count,
    /// index, and any pattern error clear with the
    /// query; options and replacement stand.
    fn clear_file_find_query(&mut self) {
        if let Some(find) = &mut self.file_find {
            find.query = TextEdit::default();
            find.seen_query.clear();
            find.index = None;
            find.count = 0;
            find.error = None;
        }
    }

    /// ⌘G / ⇧⌘G while the find bar has a query (v1
    /// `findNext`); false lets the chord fall through.
    fn file_find_next(&mut self, step: crate::rest::Step) -> bool {
        self.file_find
            .as_ref()
            .is_some_and(|find| find.open && !find.query.text.is_empty())
            && self.select_file_match(step, None)
    }

    fn toggle_file_find_option(&mut self, key: &str) {
        let Some(find) = &mut self.file_find else {
            return;
        };
        match key {
            "case" => find.options.case_sensitive = !find.options.case_sensitive,
            "word" => find.options.whole_word = !find.options.whole_word,
            _ => find.options.regex = !find.options.regex,
        }
        let from = self
            .buffer
            .as_ref()
            .map_or(0, |buffer| buffer.edit.anchor.min(buffer.edit.focus));
        self.select_file_match(crate::rest::Step::Next, Some(from));
    }

    /// Replace the selected match, then select the next
    /// one after it (v1 `replaceOne`). The buffer edit is
    /// the undoable text itself; dirty derives as usual.
    fn replace_file_match(&mut self) {
        let (Some(find), Some(buffer)) = (&self.file_find, &self.buffer) else {
            return;
        };
        if find.query.text.is_empty() || find.error.is_some() {
            return;
        }
        let (matches, _) = crate::file_find::find_matches(
            &buffer.edit.text,
            &find.query.text,
            find.options,
            crate::file_find::MAX_MATCHES,
        );
        let Some(matched) = find
            .index
            .and_then(|index| matches.get(index))
            .or_else(|| matches.first())
        else {
            return;
        };
        let insert = crate::file_find::expand_replacement(
            &find.replacement.text,
            matched,
            &buffer.edit.text,
            find.options,
        );
        let (start, end) = (matched.start, matched.end);
        if let Some(buffer) = &mut self.buffer {
            buffer.edit.text.replace_range(start..end, &insert);
        }
        self.select_file_match(crate::rest::Step::Next, Some(start + insert.len()));
    }

    /// Replace every match in one buffer edit, then
    /// re-select from the top (v1 `replaceAll`).
    fn replace_all_file_matches(&mut self) {
        let (Some(find), Some(buffer)) = (&self.file_find, &self.buffer) else {
            return;
        };
        if find.query.text.is_empty() || find.error.is_some() {
            return;
        }
        let (text, count, _) = crate::file_find::replace_all_text(
            &buffer.edit.text,
            &find.query.text,
            &find.replacement.text,
            find.options,
        );
        if count == 0 {
            return;
        }
        if let Some(buffer) = &mut self.buffer {
            buffer.edit.text = text;
        }
        self.select_file_match(crate::rest::Step::Next, Some(0));
    }

    /// Open the go to line field (v1 `goToLine`, ⌘⇧L).
    fn open_file_goto(&mut self) -> bool {
        if self.seeded || self.buffer.is_none() || self.file_preview {
            return false;
        }
        let Some(buffer) = &self.buffer else {
            return false;
        };
        self.file_goto = Some(Box::new(FileGoto {
            value: TextEdit::default(),
            seen_value: String::new(),
            error: None,
            current: crate::file_find::line_of(
                &buffer.edit.text,
                buffer.edit.anchor.min(buffer.edit.focus),
            ),
            total: buffer.edit.text.matches('\n').count() + 1,
            focused: false,
        }));
        true
    }

    /// Submit go to line: a bad entry names the valid
    /// range and stays open; a good one moves the caret.
    fn submit_file_goto(&mut self) -> bool {
        let (Some(goto), Some(buffer)) = (&self.file_goto, &self.buffer) else {
            return false;
        };
        let total = buffer.edit.text.matches('\n').count() + 1;
        let current =
            crate::file_find::line_of(&buffer.edit.text, buffer.edit.anchor.min(buffer.edit.focus));
        match crate::file_find::parse_go_to_line(&goto.value.text, total, current) {
            Ok((line, column)) => {
                let at = crate::file_find::offset_of_line(&buffer.edit.text, line, column);
                if let Some(buffer) = &mut self.buffer {
                    buffer.edit.anchor = at;
                    buffer.edit.focus = at;
                }
                self.file_goto = None;
                true
            }
            Err(error) => {
                if let Some(goto) = &mut self.file_goto {
                    goto.error = Some(error);
                }
                false
            }
        }
    }

    /// Go to line blur (v1 goto `onBlur`): leaving the
    /// field dismisses the bar, entry and range error
    /// with it; already closed is a no-op (submit and
    /// Escape close before their focus hand-off blurs).
    fn blur_file_goto(&mut self) {
        self.file_goto = None;
    }

    /// Close-dirty bar, Save: save, then close if the save
    /// lands clean (typed-during-save or a failure stays).
    fn save_and_close(&mut self) {
        self.confirm_close = false;
        self.close_after_save = true;
        self.save_file(On::No);
        if !self.buffer.as_ref().is_some_and(|buffer| buffer.saving) {
            // Nothing to save (clean/conflict/convert bar):
            // the bar that owns the choice stays in charge.
            self.close_after_save = false;
        }
    }

    /// Close-pane shortcut: close the active dock
    /// tab, returning it for Reopen tab; a dirty
    /// editor asks first and returns `None` (the
    /// press is still consumed by the confirm bar).
    pub fn close_active_tab(&mut self) -> Option<Tab> {
        let tab = self.active?;
        if !self.open || !self.tabs.contains(&tab) {
            return None;
        }
        self.close(tab);
        (!self.tabs.contains(&tab)).then_some(tab)
    }

    /// Whether the dock holds an active tab a
    /// close-pane press would act on.
    pub fn has_active_tab(&self) -> bool {
        self.open && self.active.is_some_and(|tab| self.tabs.contains(&tab))
    }

    /// Tab-number shortcut over the strip chips
    /// (v1 `numberIn` docs half): digit 2-8 picks
    /// that chip, 9 the last; the File slot expands
    /// to its file tabs as painted. True when a chip
    /// actually opened. Digit 1 (the chat) is the
    /// caller's.
    /// Digit 1: collapse the dock to the chat.
    pub fn collapse_to_chat(&mut self) {
        self.open = false;
        self.add_open = false;
    }

    /// Strip chips in order: one per open tab, the
    /// File slot expanded to its file tabs as painted.
    fn chips(&self) -> Vec<(Tab, Option<String>)> {
        let mut chips: Vec<(Tab, Option<String>)> = Vec::new();
        for tab in &self.tabs {
            if *tab == Tab::File && !self.file_tabs.is_empty() {
                for path in &self.file_tabs {
                    chips.push((*tab, Some(path.clone())));
                }
            } else {
                chips.push((*tab, None));
            }
        }
        chips
    }

    fn pick_chip(&mut self, chip: &(Tab, Option<String>)) {
        self.choose(chip.0);
        if let Some(path) = &chip.1
            && *path != self.file_path
        {
            self.switch_file(path.clone());
        }
    }

    pub fn activate_number(&mut self, digit: usize) -> bool {
        let chips = self.chips();
        let picked = if digit == 9 {
            chips.last()
        } else {
            digit.checked_sub(2).and_then(|at| chips.get(at))
        };
        let Some(chip) = picked.cloned() else {
            return false;
        };
        self.pick_chip(&chip);
        true
    }

    /// Next/previous tab (v1 `cycleTabs`): the chat
    /// first, then the strip chips, wrapping both
    /// ways. True when the cycle actually moves (no
    /// open chips, no move).
    pub fn cycle_tab(&mut self, delta: i32) -> bool {
        let chips = self.chips();
        if chips.is_empty() {
            return false;
        }
        // Index 0 is the chat (dock collapsed); the
        // active chip sits at its strip place + 1.
        let at = if self.open {
            chips
                .iter()
                .position(|(tab, file)| {
                    Some(*tab) == self.active
                        && file.as_ref().is_none_or(|path| *path == self.file_path)
                })
                .map_or(0, |index| index + 1)
        } else {
            0
        };
        let order_len = chips.len() + 1;
        let next = (isize::try_from(at).unwrap_or(0) + isize::try_from(delta).unwrap_or(0))
            .rem_euclid(isize::try_from(order_len).unwrap_or(1)) as usize;
        match next.checked_sub(1) {
            Some(index) => self.pick_chip(&chips[index].clone()),
            None => self.collapse_to_chat(),
        }
        true
    }

    /// Reopen-tab shortcut: restore a closed dock
    /// tab as the active pane.
    pub fn reopen_tab(&mut self, tab: Tab) {
        if tab == Tab::File && self.file_tabs.is_empty() && !self.file_path.is_empty() {
            // The closed file tab returns as a kept tab
            // (its preview mark was not stored).
            self.file_tabs.push(self.file_path.clone());
        }
        self.choose(tab);
    }

    fn close_tab(&mut self, tab: Tab) {
        let Some(index) = self.tabs.iter().position(|t| *t == tab) else {
            return;
        };
        if tab == Tab::File {
            self.confirm_close = false;
            self.stash_buffer();
        }
        self.tabs.remove(index);
        if self.active == Some(tab) {
            self.active = self
                .tabs
                .get(index.min(self.tabs.len().saturating_sub(1)))
                .copied();
        }
    }

    /// Strip label for one chip: the renamed label when
    /// set (v1 `dock.labels`), else the panel/file name.
    fn chip_label(&self, target: &TabRef) -> String {
        if let Some(label) = self.tab_labels.get(&target.key()) {
            return label.clone();
        }
        match target {
            TabRef::Panel(tab) => tab.label(self),
            TabRef::File(path) => path
                .rsplit('/')
                .next()
                .filter(|name| !name.is_empty())
                .unwrap_or("File")
                .to_owned(),
        }
    }

    /// Secondary press on a chip opens its tab menu
    /// (v1 `onTabMenu`); the + menu gives way.
    fn open_tab_menu(&mut self, target: TabRef) {
        self.add_open = false;
        self.tab_menu = Some(Box::new(TabMenuState {
            target,
            renaming: false,
        }));
    }

    /// Rename tab… pick: the menu swaps for the rename
    /// dialog seeded with the current label (v1).
    fn begin_tab_rename(&mut self) {
        let Some(target) = self.tab_menu.as_ref().map(|menu| menu.target.clone()) else {
            return;
        };
        let name = self.chip_label(&target);
        self.tab_rename = TextEdit::new(&name);
        if let Some(menu) = &mut self.tab_menu {
            menu.renaming = true;
        }
    }

    /// Rename dialog Save / Enter (v1 `rename`): the
    /// capped label sticks, an empty one clears the
    /// override, and renaming the preview tab keeps it
    /// open (preview mark drops).
    fn commit_tab_rename(&mut self) {
        let Some(menu) = self.tab_menu.take() else {
            return;
        };
        if !menu.renaming {
            return;
        }
        let label = dock_tab_label(&self.tab_rename.text);
        if label.is_empty() {
            self.tab_labels.remove(&menu.target.key());
        } else {
            self.tab_labels.insert(menu.target.key(), label);
        }
        if let TabRef::File(path) = &menu.target
            && self.preview_file.as_deref() == Some(path.as_str())
        {
            self.preview_file = None;
        }
    }

    /// Keep open (v1 preview-tab menu row): the preview
    /// file tab stops being replaceable.
    fn keep_tab_open(&mut self) {
        self.preview_file = None;
        self.tab_menu = None;
    }

    /// Move left/right (v1 `moveTab`): panel tabs swap in
    /// the strip, file chips among themselves — Rune
    /// keeps file tabs in their own list at the File
    /// slot, where v1 has one unified tab list.
    fn move_tab(&mut self, target: &TabRef, step: isize) {
        match target {
            TabRef::Panel(tab) => {
                if let Some(index) = self.tabs.iter().position(|held| held == tab)
                    && let Some(next) = index
                        .checked_add_signed(step)
                        .filter(|next| *next < self.tabs.len())
                {
                    self.tabs.swap(index, next);
                }
            }
            TabRef::File(path) => {
                if let Some(index) = self.file_tabs.iter().position(|held| held == path)
                    && let Some(next) = index
                        .checked_add_signed(step)
                        .filter(|next| *next < self.file_tabs.len())
                {
                    self.file_tabs.swap(index, next);
                }
            }
        }
        self.tab_menu = None;
    }

    /// Any dirty file buffer among the open tabs: bulk
    /// close rows read "saved" and skip those tabs
    /// (v1 `dirtyDockBuffer` guard in `bulk`).
    fn any_dirty_tab(&self) -> bool {
        self.file_tabs.iter().any(|path| self.file_dirty_path(path))
    }

    /// Bulk close (v1 Close others / to the right / all):
    /// every in-scope tab closes except dirty file tabs,
    /// which stay with their edits. The scope's chip is
    /// kept for others/right; `All` closes everything. Scope
    /// follows strip order: panel tabs after the chip,
    /// file chips after it, and the File slot's chips
    /// when the slot itself is in scope.
    fn bulk_close_tabs(&mut self, scope: BulkClose<'_>) {
        let keep = match scope {
            BulkClose::All => None,
            BulkClose::Others(keep) | BulkClose::Right(keep) => Some(keep),
        };
        let file_slot = self.tabs.iter().position(|tab| *tab == Tab::File);
        let (panel_from, file_from) = match scope {
            BulkClose::All | BulkClose::Others(_) => (0, 0),
            BulkClose::Right(TabRef::Panel(tab)) => {
                let index = self.tabs.iter().position(|held| held == tab);
                let files = match (index, file_slot) {
                    (Some(index), Some(slot)) if slot > index => 0,
                    _ => usize::MAX,
                };
                (index.map_or(usize::MAX, |index| index + 1), files)
            }
            BulkClose::Right(TabRef::File(path)) => {
                let index = self.file_tabs.iter().position(|held| held == path);
                (
                    file_slot.map_or(usize::MAX, |slot| slot + 1),
                    index.map_or(usize::MAX, |index| index + 1),
                )
            }
        };
        let panels: Vec<Tab> = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(index, tab)| {
                *index >= panel_from && **tab != Tab::File && keep != Some(&TabRef::Panel(**tab))
            })
            .map(|(_, tab)| *tab)
            .collect();
        let files: Vec<String> = self
            .file_tabs
            .iter()
            .enumerate()
            .filter(|(index, path)| {
                *index >= file_from && keep != Some(&TabRef::File((*path).clone()))
            })
            .map(|(_, path)| path.clone())
            .collect();
        for path in files {
            if !self.file_dirty_path(&path)
                && !self.file_saving_path(&path)
                && let Some(index) = self.file_tabs.iter().position(|held| held == &path)
            {
                self.remove_file_tab(index);
            }
        }
        for tab in panels {
            self.close_tab(tab);
        }
        if let Some(keep) = keep {
            // The menu's chip stays the shown pane.
            self.active = Some(match keep {
                TabRef::Panel(tab) => *tab,
                TabRef::File(_) => Tab::File,
            });
            self.open = true;
        }
        self.tab_menu = None;
    }

    /// Seeded scene state matching the v1 reference captures:
    /// one tab (editor: Explorer + file preview), tree expanded
    /// for files/editor, Commit source for history.
    pub fn seeded(scene: &str) -> Self {
        let mut dock = Self {
            open: true,
            seeded: true,
            project_name: "Alpha Service".into(),
            file_path: "src/payments/webhook.rs".into(),
            file_tabs: vec!["src/payments/webhook.rs".into()],
            preview_file: Some("src/payments/webhook.rs".into()),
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
                dock.expanded = vec!["src".into(), "src/payments".into()];
                dock.tree_selected = "src/payments".into();
            }
            "editor" => {
                dock.choose(Tab::Explorer);
                dock.expanded = vec!["src".into(), "src/payments".into()];
                dock.tree_selected = "src/payments/webhook.rs".into();
                dock.choose(Tab::File);
            }
            "pulls" => dock.choose(Tab::Links),
            "previews" => dock.choose(Tab::Artifacts),
            "notes" => dock.choose(Tab::Notes),
            "agent-browser" => {
                dock.thread_id = "seed-browser".into();
                dock.browser.seed("seed-browser");
                dock.choose(Tab::AgentBrowser);
            }
            _ => {}
        }
        dock
    }

    fn turn_index(&self) -> Option<usize> {
        let turn_id = self.turn_id.as_deref()?;
        self.turns.iter().position(|turn| turn.turn_id == turn_id)
    }

    /// Fetches the main poll drains into daemon commands.
    pub fn take_pending(&mut self) -> Vec<DockFetch> {
        std::mem::take(&mut self.pending)
    }

    fn queue(&mut self, fetch: DockFetch) {
        if !self.seeded && !self.pending.contains(&fetch) {
            self.pending.push(fetch);
        }
    }

    /// Points the dock at the selected thread/project (called
    /// every poll). A context switch drops the old thread's
    /// data and refetches open tabs; a reconnect refetches in
    /// place. Returns whether anything changed.
    pub fn set_context(
        &mut self,
        thread_id: &str,
        project_id: &str,
        project_name: &str,
        project_path: &str,
        connected: Link,
    ) -> bool {
        let connected = connected == Link::Online;
        if self.seeded {
            return false;
        }
        self.load_comments();
        self.load_diff_settings();
        #[cfg(not(test))]
        self.load_note_tabs();
        #[cfg(not(test))]
        self.load_kept_drafts();
        let mut changed = false;
        let switched = thread_id != self.thread_id || project_id != self.project_id;
        if switched {
            // Kept copies flush before the old project's
            // buffers drop, so unsaved edits survive the
            // switch (and a crash right after it).
            self.sync_kept_drafts(0.0, On::Yes);
            self.reset_live();
            self.thread_id = thread_id.to_owned();
            self.project_id = project_id.to_owned();
            changed = true;
        }
        // Per-thread strip (v1): restore before fetching
        // so the restored panes are the ones that load.
        if self.ensure_dock_state(On::from(switched)) {
            changed = true;
        }
        if switched {
            for tab in self.tabs.clone() {
                self.fetch_pane(tab, Refresh::Force);
            }
        }
        if project_name != self.project_name {
            self.project_name = project_name.to_owned();
            changed = true;
        }
        if project_path != self.project_path {
            self.project_path = project_path.to_owned();
            changed = true;
        }
        if connected && !self.connected {
            // Back from a drop: answers may be stale (or the
            // panes settled connection-lost), read them again.
            for tab in self.tabs.clone() {
                self.fetch_pane(tab, Refresh::Force);
            }
            changed = true;
        }
        self.connected = connected;
        changed
    }

    fn reset_live(&mut self) {
        self.pending.clear();
        self.turns.clear();
        self.turn_id = None;
        *self.base_picker = BasePicker::default();
        self.diff_display_open = false;
        self.diff_layout_choice = None;
        self.diff_copying = false;
        self.repo_filter = None;
        *self.diff_view = DiffView::default();
        self.close(Tab::Diff);
        self.commit_hash = None;
        self.changes = Load::Idle;
        self.changes_key = None;
        self.history = Load::Idle;
        self.history_has_more = false;
        self.history_key = None;
        self.listings.clear();
        self.expanded.clear();
        self.tree_selected.clear();
        self.tree_focus = 0;
        self.tree_keyboard = false;
        self.tree_typeahead.clear();
        self.tree_typeahead_at = None;
        self.search = Load::Idle;
        self.search_key = None;
        self.search_refresh_at = None;
        self.search_refreshing = false;
        self.content = None;
        self.content_failed = None;
        self.content_run += 1;
        self.content_key = None;
        self.seen_content_key = None;
        self.pending_file_line = None;
        self.file_path.clear();
        self.outside_open_pending = None;
        self.outside_opened_for = None;
        self.file_tabs.clear();
        self.preview_file = None;
        self.file_menu = false;
        self.encoding_menu = false;
        self.tab_menu = None;
        self.file = Load::Idle;
        self.buffer = None;
        self.stash.clear();
        self.file_find = None;
        self.file_goto = None;
        self.conflict_read = false;
        self.file_gone = false;
        self.confirm_close = false;
        self.close_after_save = false;
        self.autosave_armed = false;
        self.autosave_path.clear();
        self.close(Tab::File);
        self.links = Load::Idle;
        self.links_key = None;
        self.links_detail = None;
        self.pr_detail = Load::Idle;
        self.issue_detail = Load::Idle;
        self.pr_timeline = Load::Idle;
        self.pr_timeline_filter = TimelineFilter::All;
        self.pr_timeline_inline = true;
        self.pr_timeline_pages_wanted = 1;
        self.pr_view_key = None;
        self.pr_timeline_expanded.clear();
        self.pr_checks_expanded = false;
        self.pr_head_copied = false;
        self.pr_reports = None;
        self.artifacts = Load::Idle;
        self.artifacts_next = None;
        self.artifacts_busy = false;
        self.artifacts_notice = None;
        self.artifacts_error = None;
        self.publish_busy = false;
        self.artifact_preview = None;
        self.thread_busy = false;
        self.notes = Load::Idle;
        // A compact editor is the old thread's note; a full
        // editor / quick draft survives the thread switch
        // (v1 notes store is app-level, not per-thread).
        if self.note_editor.as_ref().is_some_and(|e| e.compact) {
            self.note_editor = None;
        }
        self.note = TextEdit::default();
        self.note_saved = None;
        self.note_saving = false;
        self.note_error = None;
        self.seen_note.clear();
        self.busy = None;
        // The queue itself is app-level by thread and stands;
        // the old thread's editor/patches/recheck marks go.
        self.comment_draft = None;
        self.comment_editing = None;
        self.comment_patches.clear();
        self.comment_patch_key = None;
        self.comment_pending_start = None;
        self.comment_rechecked.clear();
        self.clear_find();
        self.clear_selection();
        self.confirming_discard = None;
        self.file_busy = None;
        self.created_pr = None;
        self.file_preview = false;
        self.fm_file.clear();
        self.fm_open_set = false;
        self.fm_drafts.clear();
        self.fm_errors.clear();
        self.fm_new_key = TextEdit::default();
        self.fm_new_value = TextEdit::default();
        self.fm_new_error = None;
        self.fm_adding = None;
        self.md_file.clear();
        self.md_collapsed.clear();
        self.md_active = None;
        self.md_task_error = None;
        self.notice = None;
        self.action_error = None;
    }

    /// Drain a just-opened PR for auto-follow.
    pub fn take_created_pr(&mut self) -> Option<(String, u64, String, String)> {
        self.created_pr.take()
    }

    /// Drain a binary/video file to open in the default
    /// app (v1 FileViewer auto-open effect).
    pub fn take_outside_open(&mut self) -> Option<String> {
        self.outside_open_pending.take()
    }

    /// Current editor source text (buffer when editable,
    /// else the painted read).
    fn file_source(&self) -> Option<String> {
        if let Some(buffer) = &self.buffer {
            return Some(buffer.edit.text.clone());
        }
        self.file.data().map(|data| data.content.clone())
    }

    /// Properties draft sync (v1 `reconcileDrafts`): drafts
    /// survive while their entry's raw text is unchanged,
    /// drop when the entry itself changed; missing fields
    /// seed from current values. Also decides the fold's
    /// starting state once per file (#1609).
    fn sync_fm(&mut self) {
        if self.seeded || !self.file_preview || !is_markdown(&self.file_path) {
            return;
        }
        let Some(source) = self.file_source() else {
            return;
        };
        let Some(doc) = front_matter::split(&source) else {
            self.fm_drafts.clear();
            return;
        };
        if self.fm_file != self.file_path {
            self.fm_file.clone_from(&self.file_path);
            self.fm_open_set = false;
            self.fm_drafts.clear();
            self.fm_errors.clear();
            self.fm_new_key = TextEdit::default();
            self.fm_new_value = TextEdit::default();
            self.fm_new_error = None;
            self.fm_adding = None;
        }
        if !self.fm_open_set {
            self.fm_open = front_matter::starts_open(doc.entries.len());
            self.fm_open_set = true;
        }
        let raws: Vec<&str> = doc.entries.iter().map(|e| e.raw.as_str()).collect();
        self.fm_drafts
            .retain(|draft| raws.contains(&draft.entry_raw.as_str()));
        for entry in &doc.entries {
            let mut want: Vec<(FmField, Option<usize>, String)> =
                vec![(FmField::Key, None, entry.key.clone())];
            match &entry.kind {
                FmKind::Scalar(scalar) => {
                    want.push((FmField::Value, None, scalar.value.clone()));
                }
                FmKind::List { items, .. } => {
                    for (i, item) in items.iter().enumerate() {
                        want.push((FmField::Item, Some(i), item.scalar.value.clone()));
                    }
                }
                FmKind::Readonly(_) => {}
            }
            for (field, item, current) in want {
                if !self
                    .fm_drafts
                    .iter()
                    .any(|d| d.entry_raw == entry.raw && d.field == field && d.item == item)
                {
                    self.fm_drafts.push(FmDraft {
                        entry_raw: entry.raw.clone(),
                        field,
                        item,
                        edit: TextEdit::new(&current),
                    });
                }
            }
        }
    }

    /// Apply a properties edit to the buffer (dirty until
    /// Save, like typing in Source). Errors paint inline.
    fn fm_apply(&mut self, edit: &front_matter::Edit, error_key: &str) {
        let Some(source) = self.file_source() else {
            return;
        };
        let Some(doc) = front_matter::split(&source) else {
            self.fm_errors.insert(
                error_key.to_owned(),
                "The front matter changed; reopen the preview to edit it.".to_owned(),
            );
            return;
        };
        match front_matter::apply_edit(&doc, edit) {
            Ok(next) => {
                if let Some(buffer) = &mut self.buffer {
                    buffer.edit.text = next;
                }
                self.fm_errors.remove(error_key);
                self.fm_drafts.clear();
                self.sync_fm();
            }
            Err(reason) => {
                self.fm_errors.insert(error_key.to_owned(), reason);
            }
        }
    }

    /// Commit one draft field (Enter/blur, v1): unchanged
    /// text just clears; a changed entry drops the draft
    /// instead of clobbering.
    fn fm_commit(&mut self, entry_index: usize, field: FmField, item: Option<usize>) {
        let Some(source) = self.file_source() else {
            return;
        };
        let Some(doc) = front_matter::split(&source) else {
            return;
        };
        let Some(entry) = doc.entries.get(entry_index) else {
            return;
        };
        let Some(draft) = self
            .fm_drafts
            .iter()
            .find(|d| d.entry_raw == entry.raw && d.field == field && d.item == item)
            .cloned()
        else {
            return;
        };
        let current = match (field, &entry.kind) {
            (FmField::Key, _) => entry.key.clone(),
            (FmField::Value, FmKind::Scalar(scalar)) => scalar.value.clone(),
            (FmField::Item, FmKind::List { items, .. }) => item
                .and_then(|i| items.get(i))
                .map_or_else(String::new, |it| it.scalar.value.clone()),
            _ => return,
        };
        if draft.edit.text == current {
            self.fm_errors.remove(&draft.id());
            return;
        }
        let edit = match field {
            FmField::Key => front_matter::Edit::RenameKey {
                entry: entry_index,
                key: draft.edit.text.clone(),
            },
            FmField::Value => front_matter::Edit::SetScalar {
                entry: entry_index,
                value: draft.edit.text.clone(),
            },
            FmField::Item => front_matter::Edit::SetListItem {
                entry: entry_index,
                item: item.unwrap_or(usize::MAX),
                value: draft.edit.text.clone(),
            },
        };
        let id = draft.id();
        self.fm_apply(&edit, &id);
    }

    /// Outline prefs + per-file state (v1 `filePrefs.ts`
    /// outline half): depth/hidden persist device-locally,
    /// collapsed/active/task-error reset per file. Seeded
    /// scenes never read or write the real prefs.
    fn sync_md_outline(&mut self) {
        if self.seeded {
            return;
        }
        if !self.md_prefs_loaded {
            self.md_prefs_loaded = true;
            let path = crate::bundle::app_root().join("md-outline.json");
            if let Ok(text) = std::fs::read_to_string(path)
                && let Ok(value) = serde_json::from_str::<serde_json::Value>(&text)
            {
                if let Some(depth) = value.get("depth").and_then(serde_json::Value::as_u64) {
                    self.md_depth = u8::try_from(depth.clamp(1, 6)).unwrap_or(6);
                }
                self.md_hidden = value
                    .get("hidden")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false);
            }
        }
        if self.md_file != self.file_path {
            self.md_file.clone_from(&self.file_path);
            self.md_collapsed.clear();
            self.md_active = None;
            self.md_task_error = None;
        }
    }

    /// Persist outline depth/hidden (v1 `setOutlinePrefs`).
    /// A failed write keeps the in-memory prefs; the next
    /// change retries.
    fn save_md_prefs(&self) {
        if !self.md_prefs_loaded {
            return;
        }
        let root = crate::bundle::app_root();
        drop(std::fs::create_dir_all(&root));
        drop(std::fs::write(
            root.join("md-outline.json"),
            serde_json::json!({ "depth": self.md_depth, "hidden": self.md_hidden }).to_string(),
        ));
    }

    /// Fold/unfold one outline subtree.
    fn toggle_md_collapsed(&mut self, index: usize) {
        if let Some(at) = self.md_collapsed.iter().position(|i| *i == index) {
            self.md_collapsed.remove(at);
        } else {
            self.md_collapsed.push(index);
        }
    }

    /// Task checkbox toggle (v1 `toggleTaskItem`): rewrites
    /// one marker in the buffer, dirty until Save like a
    /// properties edit. A stale ordinal/state refuses with
    /// v1's line instead of toggling whatever sits there.
    fn toggle_md_task(&mut self, ordinal: usize, expected: Expected) {
        let Some(source) = self.file_source() else {
            return;
        };
        let body_offset =
            front_matter::split(&source).map_or(0, |doc| source.len() - doc.body.len());
        match markdown_preview::toggle_task(&source, body_offset, ordinal, expected) {
            Some(next) => {
                if let Some(buffer) = &mut self.buffer {
                    buffer.edit.text = next;
                }
                self.md_task_error = None;
            }
            None => {
                self.md_task_error = Some(
                    "That task changed since the preview drew it, so nothing was toggled. \
                     Reopen the preview to see the current file."
                        .to_owned(),
                );
            }
        }
    }

    /// Queues the fetch a pane needs when it opens (or
    /// `force`: refresh/reconnect/context switch).
    fn fetch_pane(&mut self, tab: Tab, refresh: Refresh) {
        if self.seeded {
            return;
        }
        match tab {
            Tab::Diff => {
                self.queue_changes(refresh);
                self.queue_diff_patches();
            }
            Tab::Changes => {
                self.queue_changes(refresh);
                if self.source == Source::Branch {
                    self.queue_branches();
                }
                if self.source == Source::Commit {
                    self.queue_history(0, refresh);
                }
            }
            Tab::Explorer => {
                self.queue_tree("", refresh);
                for dir in self.expanded.clone() {
                    self.queue_tree(&dir, refresh);
                }
            }
            Tab::File => {
                if !self.file_path.is_empty() {
                    self.queue_file(refresh);
                }
            }
            Tab::Links => self.queue_links(refresh),
            Tab::Artifacts => self.queue_artifacts(refresh),
            Tab::Notes => self.queue_notes(refresh),
            // The browser feed is followed by the main
            // poll (corner + panel share it), not here.
            Tab::AgentBrowser => {}
        }
    }

    fn queue_changes(&mut self, refresh: Refresh) {
        let force = refresh.force();
        if force {
            // A refresh/source change reloads the diff; loaded
            // find patches describe the old one (v1 clears on
            // generation and on every source pick).
            self.clear_find();
            // Comment patches describe the old diff too; the
            // editor (if open) reloads its file's patch, which
            // also revalidates that file's queue (v1 FileDiff
            // effect on a refreshed patch).
            self.comment_patches.clear();
            self.comment_patch_key = None;
            // Diff-tab cards remount on a refreshed diff
            // (v1 FileDiff key carries the generation):
            // loaded patches describe the old one.
            self.diff_view.patches.clear();
            self.diff_view.show_all.clear();
            if let Some(draft) = &self.comment_draft {
                let path = draft.path.clone();
                self.queue_comment_patch(&path);
            }
        }
        if self.thread_id.is_empty() {
            return;
        }
        let Some(source) = self.source.diff_source(self) else {
            // Turn/Commit with nothing picked yet: learn the
            // checkpoints (Turn) or history (Commit) first;
            // apply() then picks and queues the real diff.
            if self.source == Source::Commit {
                self.queue_history(0, refresh);
            } else if self.changes_key.as_ref().map(|(_, s)| s) != Some(&DiffSource::Thread)
                || force
            {
                self.changes.begin();
                self.changes_key = Some((self.thread_id.clone(), DiffSource::Thread));
                self.queue(DockFetch::Changes {
                    thread_id: self.thread_id.clone(),
                    source: DiffSource::Thread,
                    explicit: refresh.explicit(),
                });
            }
            return;
        };
        let key = (self.thread_id.clone(), source.clone());
        if !force && self.changes_key.as_ref() == Some(&key) && self.changes.error().is_none() {
            return;
        }
        if !force && self.changes.loading() && self.changes_key.as_ref() == Some(&key) {
            return;
        }
        self.changes.begin();
        self.changes_key = Some(key);
        self.queue(DockFetch::Changes {
            thread_id: self.thread_id.clone(),
            source,
            explicit: refresh.explicit(),
        });
    }

    fn queue_history(&mut self, offset: u64, refresh: Refresh) {
        let force = refresh == Refresh::Force;
        if self.thread_id.is_empty() {
            return;
        }
        let query = self.history_search.text.trim().to_owned();
        let key = (self.thread_id.clone(), query.clone(), self.history_all);
        if offset == 0 {
            if !force && self.history_key.as_ref() == Some(&key) && self.history.error().is_none() {
                return;
            }
            if !force && self.history.loading() && self.history_key.as_ref() == Some(&key) {
                return;
            }
            self.history.begin();
            self.history_key = Some(key);
        } else if self.history.loading() {
            return;
        } else {
            self.history.begin();
        }
        self.queue(DockFetch::History {
            thread_id: self.thread_id.clone(),
            query,
            all_branches: self.history_all,
            offset,
        });
    }

    fn queue_tree(&mut self, path: &str, refresh: Refresh) {
        let force = refresh.force();
        if self.project_id.is_empty() {
            return;
        }
        let load = self.listings.entry(path.to_owned()).or_default();
        if (!force && load.loading()) || (!force && load.data().is_some() && load.error().is_none())
        {
            return;
        }
        load.begin();
        self.queue(DockFetch::Tree {
            project_id: self.project_id.clone(),
            path: path.to_owned(),
            explicit: refresh.explicit(),
        });
    }

    fn queue_search(&mut self, query: &str) {
        if self.project_id.is_empty() || query.is_empty() {
            return;
        }
        if self.search.loading() && self.search_key.as_deref() == Some(query) {
            return;
        }
        self.search.begin();
        self.search_key = Some(query.to_owned());
        self.queue(DockFetch::Search {
            project_id: self.project_id.clone(),
            query: query.to_owned(),
            explicit: true,
        });
    }

    /// The settled file search whose results the timed
    /// refresh keeps following the checkout (v1 disk
    /// poll: query typed, results on screen, files
    /// mode — text mode clears `results`, so it never
    /// refreshes). `None` while a typed search is in
    /// flight or a refresh already is.
    fn search_refresh_query(&self) -> Option<String> {
        let query = self.file_search.text.trim();
        (self.open
            && self.active == Some(Tab::Explorer)
            && !self.text_mode()
            && !query.is_empty()
            && self.search_key.as_deref() == Some(query)
            && self.search.data().is_some()
            && !self.search.loading()
            && !self.search_refreshing)
            .then(|| query.to_owned())
    }

    /// Text mode is live only while the daemon offers
    /// it (v1 `textMode = canText && mode === 'text'`).
    fn text_mode(&self) -> bool {
        self.can_text_search && self.search_text
    }

    /// The text search the current field + toggles ask
    /// for; `None` outside text mode or on a blank
    /// query (v1 effect guard).
    fn content_wanted(&self) -> Option<(String, bool, bool)> {
        let query = self.file_search.text.trim();
        (self.text_mode() && !query.is_empty())
            .then(|| (query.to_owned(), self.search_case, self.search_word))
    }

    /// Files/Text segmented pick (v1 `setMode`): the
    /// other mode's results clear at once and any
    /// streaming run is superseded; the tick starts
    /// whichever search the new mode wants.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    fn set_search_text(&mut self, text: bool) {
        if self.search_text == text {
            return;
        }
        self.search_text = text;
        self.content_run += 1;
        self.content = None;
        self.content_failed = None;
        self.content_key = None;
        self.seen_content_key = None;
        if text {
            self.search = Load::Idle;
            self.search_key = None;
        }
    }

    /// Stop (v1 `onStop`): the run is superseded so
    /// late batches drop; matches on screen stand.
    fn stop_content_search(&mut self) {
        self.content_run += 1;
        if let Some(content) = &mut self.content {
            content.done = true;
        }
    }

    /// Queue one text-search batch for the current run.
    fn queue_content(&mut self, cursor: Option<String>) {
        let Some((query, case_sensitive, whole_word)) = self.content_key.clone() else {
            return;
        };
        if self.project_id.is_empty() {
            return;
        }
        self.queue(DockFetch::ContentSearch {
            project_id: self.project_id.clone(),
            thread_id: self.thread_id.clone(),
            query,
            case_sensitive,
            whole_word,
            cursor,
            run: self.content_run,
        });
    }

    /// Open a content match at its line (v1 `onOpen`:
    /// a kept file tab, not a preview). The caret
    /// lands when the buffer exists — at once for the
    /// open/stashed file, else on the read's adopt.
    fn open_content_match(&mut self, path: String, line: u64) {
        self.tree_selected.clone_from(&path);
        self.pending_file_line = Some((path.clone(), line));
        self.open_file(path);
        self.land_pending_line();
    }

    fn land_pending_line(&mut self) {
        let Some((path, line)) = self.pending_file_line.clone() else {
            return;
        };
        if path != self.file_path {
            return;
        }
        let Some(buffer) = &mut self.buffer else {
            return;
        };
        let at = crate::file_find::offset_of_line(
            &buffer.edit.text,
            usize::try_from(line).unwrap_or(1),
            1,
        );
        buffer.edit.anchor = at;
        buffer.edit.focus = at;
        self.pending_file_line = None;
    }

    fn queue_file(&mut self, refresh: Refresh) {
        let force = refresh == Refresh::Force;
        if self.project_id.is_empty() || self.file_path.is_empty() {
            return;
        }
        if (!force && self.file.loading())
            || (!force && self.file.data().is_some() && self.file.error().is_none())
        {
            return;
        }
        self.file.begin();
        self.queue(DockFetch::File {
            project_id: self.project_id.clone(),
            path: self.file_path.clone(),
            encoding: None,
        });
    }

    /// Reopen as (v1 `reopenAs`, #167): re-read decoded
    /// as the chosen encoding. Only a clean buffer, so
    /// edits are never reinterpreted; the landed read
    /// folds through `adopt_read` like any fresh read.
    fn reopen_as(&mut self, encoding: &str) {
        if self.seeded
            || self.project_id.is_empty()
            || self.file_path.is_empty()
            || self.buffer.as_ref().is_some_and(FileBuffer::dirty)
        {
            return;
        }
        self.file.begin();
        self.queue(DockFetch::File {
            project_id: self.project_id.clone(),
            path: self.file_path.clone(),
            encoding: Some(encoding.to_owned()),
        });
    }

    /// PDF Reload (v1 FileViewer menu): re-read the open
    /// PDF from disk. v1 refetches its preview; the port
    /// has no PDF preview, so the forced read itself is
    /// what reloads (size, binary note, gone state). The
    /// row only paints for PDFs, and seeded scenes never
    /// fetch.
    fn reload_pdf(&mut self) {
        if self.seeded || !is_pdf_path(&self.file_path) {
            return;
        }
        self.queue_file(Refresh::Force);
    }

    fn links_kind_state(&self) -> (LinksKind, &'static str) {
        let kind = if self.links_kind == 1 {
            LinksKind::Issues
        } else {
            LinksKind::Pulls
        };
        let state = ["open", "closed", "all"][self.links_state.min(2)];
        (kind, state)
    }

    fn queue_links(&mut self, refresh: Refresh) {
        let force = refresh == Refresh::Force;
        if self.project_id.is_empty() {
            return;
        }
        let (kind, state) = self.links_kind_state();
        let key = (self.project_id.clone(), kind, state.to_owned());
        if !force && self.links_key.as_ref() == Some(&key) && self.links.error().is_none() {
            return;
        }
        if !force && self.links.loading() && self.links_key.as_ref() == Some(&key) {
            return;
        }
        self.links.begin();
        self.links_key = Some(key);
        self.queue(DockFetch::Links {
            project_id: self.project_id.clone(),
            kind,
            state: state.to_owned(),
            offset: 0,
        });
    }

    /// v1 "Show more issues": next page at the loaded
    /// count, appended on settle. No-op without a
    /// `has_more` page or while a page is in flight.
    fn queue_links_more(&mut self) {
        let Some(data) = self.links.data() else {
            return;
        };
        if self.links_kind != 1 || !data.has_more || self.links.loading() {
            return;
        }
        let offset = data.issues.len() as u64;
        let (_, state) = self.links_kind_state();
        self.links.begin();
        self.queue(DockFetch::Links {
            project_id: self.project_id.clone(),
            kind: LinksKind::Issues,
            state: state.to_owned(),
            offset,
        });
    }

    /// Row press: open the detail view. A live pull
    /// request reads `github.pr.detail` + its timeline,
    /// a live issue `github.issue.detail`; seeded rows
    /// paint the snapshot only.
    fn open_link_detail(&mut self, detail: LinkDetail) {
        self.links_sort_open = false;
        let fetch = !detail.issue && !self.seeded && !self.project_id.is_empty();
        let fetch_issue = detail.issue && !self.seeded && !self.project_id.is_empty();
        // Per-PR view (v1 readView): the saved filter /
        // inline toggle come back with the detail.
        #[cfg(not(test))]
        if !self.seeded {
            self.load_pr_views();
        }
        self.restore_pr_view(&detail);
        self.links_detail = Some(detail);
        self.pr_detail = Load::Idle;
        self.issue_detail = Load::Idle;
        self.pr_timeline = Load::Idle;
        self.pr_timeline_expanded.clear();
        self.pr_checks_expanded = false;
        self.pr_head_copied = false;
        self.pr_reports = None;
        self.pr_comment_error = None;
        self.pr_title_edit = None;
        self.pr_rename_error = None;
        self.pr_rename_dismissed = None;
        // Comment draft kept per pull request (v1
        // CommentBox `readDraft` on open).
        let draft = self
            .links_detail
            .as_ref()
            .filter(|detail| !detail.issue)
            .map(|detail| {
                let key = self.pr_comment_key(detail.repo.as_deref(), detail.number);
                self.pr_comment_drafts
                    .iter()
                    .find(|(held, _)| held == &key)
                    .map_or_else(String::new, |(_, text)| text.clone())
            })
            .unwrap_or_default();
        self.pr_comment_seen.clone_from(&draft);
        self.pr_comment = TextEdit::new(&draft);
        if fetch {
            self.queue_pr_detail();
            // v1 `useTimeline`: an unexpired remembered
            // timeline paints at once, no page-1 read;
            // a hit short of the wanted extent still
            // rebuilds the rest (restoring effect).
            let key = self.links_detail.as_ref().map_or_else(String::new, |d| {
                self.pr_timeline_key(d.repo.as_deref(), d.number)
            });
            match self.remembered_pr_timeline(&key) {
                Some(timeline) => {
                    let page = timeline.page;
                    self.pr_timeline = Load::Ready(timeline);
                    self.pr_timeline_extent(page);
                }
                None => self.queue_pr_timeline(1, None),
            }
        }
        if fetch_issue {
            self.queue_issue_detail();
        }
    }

    fn queue_issue_detail(&mut self) {
        let Some(detail) = &self.links_detail else {
            return;
        };
        if !detail.issue || self.project_id.is_empty() {
            return;
        }
        let fetch = DockFetch::IssueDetail {
            project_id: self.project_id.clone(),
            number: detail.number,
            repo: detail.repo.clone(),
        };
        self.issue_detail.begin();
        self.queue(fetch);
    }

    fn queue_pr_detail(&mut self) {
        let Some(detail) = &self.links_detail else {
            return;
        };
        if detail.issue || self.project_id.is_empty() {
            return;
        }
        let fetch = DockFetch::PullDetail {
            project_id: self.project_id.clone(),
            number: detail.number,
            repo: detail.repo.clone(),
        };
        self.pr_detail.begin();
        self.queue(fetch);
    }

    fn queue_pr_timeline(&mut self, page: u64, cursor: Option<String>) {
        let Some(detail) = &self.links_detail else {
            return;
        };
        if detail.issue || self.project_id.is_empty() {
            return;
        }
        let fetch = DockFetch::PullTimeline {
            project_id: self.project_id.clone(),
            number: detail.number,
            repo: detail.repo.clone(),
            page,
            cursor,
        };
        self.pr_timeline.begin();
        self.queue(fetch);
    }

    /// Remembered-timeline key (v1 `useTimeline` key):
    /// project, repo when named, number. Rune has no
    /// revision/head-sha/connection at open (the detail
    /// read lands behind the timeline), so those v1 key
    /// parts are absent; a head move inside the 30s
    /// window reads the remembered pages, as a v1
    /// reopen inside its window does absent a revision
    /// bump.
    fn pr_timeline_key(&self, repo: Option<&str>, number: u64) -> String {
        match repo {
            Some(repo) => format!("{}/{repo}:{number}", self.project_id),
            None => format!("{}:{number}", self.project_id),
        }
    }

    /// Hold a settled timeline for 30s (v1 `remember`):
    /// only a non-empty, error-free extent counts, the
    /// newest write is last, past 8 the oldest drops.
    /// A cache-hit reopen extends neither expiry nor
    /// order (v1's same-object guard).
    fn remember_pr_timeline(&mut self, key: String, timeline: &PrTimeline) {
        if timeline.events.is_empty() {
            return;
        }
        self.pr_timeline_remembered
            .retain(|(held, ..)| held != &key);
        self.pr_timeline_remembered.push((
            key,
            timeline.clone(),
            std::time::Instant::now() + std::time::Duration::from_secs(30),
        ));
        while self.pr_timeline_remembered.len() > 8 {
            self.pr_timeline_remembered.remove(0);
        }
    }

    /// The remembered timeline for `key`, while unexpired
    /// (v1 `known.until > Date.now()`).
    fn remembered_pr_timeline(&self, key: &str) -> Option<PrTimeline> {
        self.pr_timeline_remembered
            .iter()
            .find(|(held, _, until)| held == key && *until > std::time::Instant::now())
            .map(|(_, timeline, _)| timeline.clone())
    }

    /// A timeline extent landed (fetch settle or cache
    /// hit): persist a deeper extent (v1 Timeline save
    /// effect, never shrinks) and keep rebuilding while
    /// short of the wanted extent (v1 restoring; the
    /// error arm queues nothing, `has_more`/cap stop it
    /// inside `queue_pr_timeline_more`).
    fn pr_timeline_extent(&mut self, page: u64) {
        let saved = self
            .pr_view_key
            .as_ref()
            .and_then(|key| self.pr_views.get(key))
            .map(|view| pr_view_normalized(Some(view)))
            .and_then(|view| view.get("timelinePages").and_then(|v| v.as_u64()))
            .unwrap_or(1);
        if page > saved {
            self.save_pr_view_field("timelinePages", page.into());
        }
        if page < self.pr_timeline_pages_wanted {
            self.queue_pr_timeline_more();
        }
    }

    /// v1 timeline Load more: next cursor page, appended
    /// on settle. No-op without `has_more`, while a page
    /// is in flight, or at the held-events cap.
    fn queue_pr_timeline_more(&mut self) {
        let Some(held) = self.pr_timeline.data() else {
            return;
        };
        if !held.has_more || self.pr_timeline.loading() || held.events.len() >= TIMELINE_LIMIT {
            return;
        }
        let (page, cursor) = (held.page + 1, held.next_cursor.clone());
        self.queue_pr_timeline(page, cursor);
    }

    /// Comment-draft key (v1 `draftKey` with the PR
    /// prefix): project, repo, number. Rune has no
    /// machine scoping at this surface, so the v1
    /// `pullProjectKey` machine part is absent.
    fn pr_comment_key(&self, repo: Option<&str>, number: u64) -> String {
        format!(
            "pr:{}/{}:{number}",
            self.project_id,
            repo.unwrap_or_default()
        )
    }

    /// Keep the box text as this pull request's draft
    /// (v1 `saveDraft`): empty drops, newest last, the
    /// 40 most recent kept, each capped at 65,536 chars.
    fn sync_pr_comment_draft(&mut self) {
        self.pr_comment_seen.clone_from(&self.pr_comment.text);
        let Some(detail) = &self.links_detail else {
            return;
        };
        if detail.issue {
            return;
        }
        let key = self.pr_comment_key(detail.repo.as_deref(), detail.number);
        self.pr_comment_drafts.retain(|(held, _)| held != &key);
        if !self.pr_comment.text.trim().is_empty() {
            let text: String = self.pr_comment.text.chars().take(65_536).collect();
            self.pr_comment_drafts.push((key, text));
            while self.pr_comment_drafts.len() > 40 {
                self.pr_comment_drafts.remove(0);
            }
        }
        self.save_pr_views();
    }

    /// Post the comment box (v1 CommentBox `send`): the
    /// trimmed words show in the timeline at once as a
    /// `pending:` row, the box clears, and the call goes
    /// out as `github.pr.action` comment against the
    /// loaded head. A failure drops the row and returns
    /// the words (settle arm).
    fn send_pr_comment(&mut self) {
        let body = self.pr_comment.text.trim().to_owned();
        let Some(detail) = &self.links_detail else {
            return;
        };
        if body.is_empty() || detail.issue || self.seeded || self.project_id.is_empty() {
            return;
        }
        let Some(head_sha) = self
            .pr_detail
            .data()
            .map(|fetched| fetched.head_sha.clone())
            .filter(|head| !head.is_empty())
        else {
            return;
        };
        let (number, repo) = (detail.number, detail.repo.clone());
        self.pr_comment_seq += 1;
        let pending_id = format!("pending:{}", self.pr_comment_seq);
        self.pr_comment = TextEdit::default();
        self.pr_comment_error = None;
        self.sync_pr_comment_draft();
        if let Some(timeline) = match &mut self.pr_timeline {
            Load::Ready(timeline) => Some(timeline),
            Load::Loading(data) | Load::Failed(_, data) => data.as_mut(),
            Load::Idle => None,
        } {
            timeline.events.push(TimelineEvent {
                id: pending_id.clone(),
                kind: "comment".to_owned(),
                author: "You".to_owned(),
                created_at: String::new(),
                body: body.clone(),
                state: String::new(),
                sha: String::new(),
                before_sha: String::new(),
                target: String::new(),
                inline_count: None,
                inline_comments: Vec::new(),
            });
        }
        self.queue(DockFetch::PullComment {
            project_id: self.project_id.clone(),
            number,
            repo,
            head_sha,
            body,
            pending_id,
        });
    }

    /// Pencil press (v1 `Title.begin`): the draft starts
    /// from the fetched title and the standing refusal
    /// is dismissed. Only when the daemon said this
    /// account may rename.
    fn begin_pr_title_rename(&mut self) {
        let Some(title) = self
            .pr_detail
            .data()
            .filter(|fetched| fetched.can_rename)
            .map(|fetched| fetched.title.clone())
        else {
            return;
        };
        if self.seeded || self.links_detail.as_ref().is_none_or(|detail| detail.issue) {
            return;
        }
        self.pr_rename_dismissed.clone_from(&self.pr_rename_error);
        self.pr_title_edit = Some(Box::new(PrTitleEdit {
            seen: title.clone(),
            edit: TextEdit::new(&title),
            field_error: None,
        }));
    }

    /// Escape (v1 `cancel`): the field closes, nothing
    /// is sent.
    fn cancel_pr_title_rename(&mut self) {
        self.pr_title_edit = None;
    }

    /// Show `title` as the open pull request's title:
    /// the fetched detail and the row snapshot move
    /// together (v1 optimistic detail + onChanged).
    fn set_pr_title(&mut self, title: &str) {
        if let Some(fetched) = match &mut self.pr_detail {
            Load::Ready(fetched) => Some(fetched),
            Load::Loading(data) | Load::Failed(_, data) => data.as_mut(),
            Load::Idle => None,
        } {
            title.clone_into(&mut fetched.title);
        }
        if let Some(detail) = &mut self.links_detail {
            title.clone_into(&mut detail.title);
        }
    }

    /// Enter or blur (v1 `save`): a refused title keeps
    /// the field open with the reason; an unchanged one
    /// closes with no request; a changed one shows at
    /// once and posts the rename, unless one is already
    /// in flight (v1 submitting guard).
    fn save_pr_title_rename(&mut self) {
        let Some(edit) = &self.pr_title_edit else {
            return;
        };
        let Some((current, url)) = self
            .pr_detail
            .data()
            .map(|fetched| (fetched.title.clone(), fetched.url.clone()))
        else {
            self.pr_title_edit = None;
            return;
        };
        let draft = edit.edit.text.clone();
        match check_title(&draft, title_limit(&url), pr_request_name(&url)) {
            Err(error) => {
                if let Some(edit) = &mut self.pr_title_edit {
                    edit.field_error = Some(error);
                }
            }
            Ok(title) => {
                self.pr_title_edit = None;
                if title == current || self.pr_rename_busy {
                    return;
                }
                let Some(detail) = &self.links_detail else {
                    return;
                };
                let (number, repo) = (detail.number, detail.repo.clone());
                self.pr_rename_busy = true;
                self.pr_rename_error = None;
                self.set_pr_title(&title);
                self.queue(DockFetch::PullRename {
                    project_id: self.project_id.clone(),
                    number,
                    repo,
                    title,
                    previous: current,
                });
            }
        }
    }

    /// The detail read landed a head: read its published
    /// reports once (v1 `Reports` effect on
    /// project/repo/headSha). A head already listed or
    /// listing is never re-read; a moved head resets the
    /// section whole.
    fn queue_pr_reports(&mut self, head_sha: &str) {
        if head_sha.is_empty() || self.seeded || self.project_id.is_empty() {
            return;
        }
        if self
            .pr_reports
            .as_ref()
            .is_some_and(|reports| reports.head_sha == head_sha)
        {
            return;
        }
        let Some(detail) = &self.links_detail else {
            return;
        };
        if detail.issue {
            return;
        }
        let repo = detail.repo.clone();
        self.pr_reports = Some(Box::new(PrReports {
            head_sha: head_sha.to_owned(),
            artifacts: None,
            open_id: None,
            files: HashMap::new(),
            open_path: None,
            busy_id: None,
            error: None,
        }));
        self.queue(DockFetch::PullReports {
            project_id: self.project_id.clone(),
            repo,
            head_sha: head_sha.to_owned(),
            artifact_id: 0,
        });
    }

    /// Read one artifact's report files (v1 `load`): one
    /// read at a time, the error clears first.
    fn load_pr_report(&mut self, artifact_id: u64) {
        let Some(reports) = &mut self.pr_reports else {
            return;
        };
        if reports.busy_id.is_some() {
            return;
        }
        reports.error = None;
        reports.busy_id = Some(artifact_id);
        let head_sha = reports.head_sha.clone();
        let repo = self
            .links_detail
            .as_ref()
            .and_then(|detail| detail.repo.clone());
        self.queue(DockFetch::PullReports {
            project_id: self.project_id.clone(),
            repo,
            head_sha,
            artifact_id,
        });
    }

    /// Artifact row press (v1 `toggle`): collapse the
    /// open one; an expired row or a busy read blocks;
    /// opening reads the files unless already held.
    fn toggle_pr_report(&mut self, artifact_id: u64) {
        let Some(reports) = &mut self.pr_reports else {
            return;
        };
        if reports.open_id == Some(artifact_id) {
            reports.open_id = None;
            reports.open_path = None;
            return;
        }
        let expired = reports
            .artifacts
            .as_ref()
            .and_then(|artifacts| artifacts.iter().find(|row| row.id == artifact_id))
            .is_none_or(|row| row.expired);
        if expired || reports.busy_id.is_some() {
            return;
        }
        reports.open_id = Some(artifact_id);
        reports.open_path = None;
        if !reports.files.contains_key(&artifact_id) {
            self.load_pr_report(artifact_id);
        }
    }

    /// Report file row press: one file open at a time.
    fn toggle_pr_report_file(&mut self, path: &str) {
        if let Some(reports) = &mut self.pr_reports {
            reports.open_path = if reports.open_path.as_deref() == Some(path) {
                None
            } else {
                Some(path.to_owned())
            };
        }
    }

    fn close_link_detail(&mut self) {
        self.sync_pr_comment_draft();
        self.pr_comment = TextEdit::default();
        self.pr_comment_seen.clear();
        self.pr_comment_error = None;
        self.links_detail = None;
        self.pr_detail = Load::Idle;
        self.issue_detail = Load::Idle;
        self.pr_timeline = Load::Idle;
        self.pr_timeline_filter = TimelineFilter::All;
        self.pr_timeline_inline = true;
        self.pr_timeline_pages_wanted = 1;
        self.pr_view_key = None;
        self.pr_timeline_expanded.clear();
        self.pr_checks_expanded = false;
        self.pr_head_copied = false;
        self.pr_reports = None;
        self.pr_title_edit = None;
        self.pr_rename_error = None;
        self.pr_rename_dismissed = None;
    }

    /// Read `pulls.views` once, live only (v1 persist
    /// store init; seeded scenes keep the defaults).
    #[cfg(not(test))]
    fn load_pr_views(&mut self) {
        if self.pr_views_path.is_some() {
            return;
        }
        let path = crate::bundle::app_root().join("device-prefs.json");
        self.load_pr_views_from(path);
    }

    fn load_pr_views_from(&mut self, path: std::path::PathBuf) {
        if let Ok(raw) = std::fs::read_to_string(&path)
            && let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw)
            && let Some(views) = value.get("pulls.views").and_then(|v| v.as_object())
        {
            *self.pr_views = views.clone();
        }
        if let Ok(raw) = std::fs::read_to_string(&path)
            && let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw)
            && let Some(drafts) = value
                .get("pulls.comment-drafts")
                .and_then(|v| v.as_object())
        {
            self.pr_comment_drafts = drafts
                .iter()
                .filter_map(|(key, text)| text.as_str().map(|text| (key.clone(), text.to_owned())))
                .collect();
        }
        self.pr_views_path = Some(path);
    }

    /// Persist `pulls.views`, preserving sibling prefs
    /// (v1 save; temp + rename like the note tabs). A
    /// dock that never loaded live writes nothing.
    fn save_pr_views(&self) {
        let Some(path) = &self.pr_views_path else {
            return;
        };
        let mut doc = std::fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
            .filter(serde_json::Value::is_object)
            .unwrap_or_else(|| serde_json::json!({}));
        if let Some(obj) = doc.as_object_mut() {
            obj.insert(
                "pulls.views".to_owned(),
                serde_json::Value::Object((*self.pr_views).clone()),
            );
            obj.insert(
                "pulls.comment-drafts".to_owned(),
                serde_json::Value::Object(
                    self.pr_comment_drafts
                        .iter()
                        .map(|(key, text)| (key.clone(), serde_json::Value::String(text.clone())))
                        .collect(),
                ),
            );
        }
        if let Some(root) = path.parent()
            && std::fs::create_dir_all(root).is_ok()
        {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, doc.to_string()).is_ok() {
                drop(std::fs::rename(&tmp, path));
            }
        }
    }

    /// Restore the open detail's saved view (v1 dock
    /// `viewKey` + `readView`): filter, inline toggle
    /// and timeline page extent; an unknown filter
    /// reads All, as in v1 Timeline. Issues save no
    /// view.
    fn restore_pr_view(&mut self, detail: &LinkDetail) {
        self.pr_timeline_filter = TimelineFilter::All;
        self.pr_timeline_inline = true;
        self.pr_timeline_pages_wanted = 1;
        self.pr_view_key = (!detail.issue).then(|| {
            let thread = if self.thread_id.is_empty() {
                "home"
            } else {
                &self.thread_id
            };
            format!(
                "koko.dock.links.{thread}.{}.{}:{}",
                self.project_id,
                detail.repo.as_deref().unwrap_or_default(),
                detail.number
            )
        });
        let Some(view) = self
            .pr_view_key
            .as_ref()
            .and_then(|key| self.pr_views.get(key))
        else {
            return;
        };
        let view = pr_view_normalized(Some(view));
        if let Some(filter) = view.get("filter").and_then(|v| v.as_str()) {
            self.pr_timeline_filter = TimelineFilter::ALL
                .into_iter()
                .find(|(_, value, _)| *value == filter)
                .map_or(TimelineFilter::All, |(filter, _, _)| filter);
        }
        if let Some(inline) = view.get("inline").and_then(|v| v.as_bool()) {
            self.pr_timeline_inline = inline;
        }
        if let Some(pages) = view.get("timelinePages").and_then(|v| v.as_u64()) {
            self.pr_timeline_pages_wanted = pages.clamp(1, 300);
        }
    }

    /// Save one field of the open detail's view (v1
    /// `saveView`): the whole normalized view writes
    /// back, newest last, oldest past 80 dropped.
    fn save_pr_view_field(&mut self, field: &str, value: serde_json::Value) {
        let Some(key) = self.pr_view_key.clone() else {
            return;
        };
        let mut view = pr_view_normalized(self.pr_views.get(&key));
        view.insert(field.to_owned(), value);
        self.pr_views.shift_remove(&key);
        self.pr_views.insert(key, serde_json::Value::Object(view));
        while self.pr_views.len() > 80 {
            let Some(oldest) = self.pr_views.keys().next().cloned() else {
                break;
            };
            self.pr_views.shift_remove(&oldest);
        }
        self.save_pr_views();
    }

    /// Filter chip pick (v1 Timeline onChange).
    fn set_pr_timeline_filter(&mut self, filter: TimelineFilter) {
        self.pr_timeline_filter = filter;
        self.save_pr_view_field("filter", filter.value().into());
    }

    /// Inline-comments toggle pick (v1 PickerChip).
    fn toggle_pr_timeline_inline(&mut self) {
        self.pr_timeline_inline = !self.pr_timeline_inline;
        self.save_pr_view_field("inline", self.pr_timeline_inline.into());
    }

    /// Show more / Show less on a clamped timeline body
    /// (v1 `Body` clamped state).
    fn toggle_pr_timeline_body(&mut self, id: &str) {
        if let Some(at) = self.pr_timeline_expanded.iter().position(|held| held == id) {
            self.pr_timeline_expanded.remove(at);
        } else {
            self.pr_timeline_expanded.push(id.to_owned());
        }
    }

    fn queue_artifacts(&mut self, refresh: Refresh) {
        let force = refresh == Refresh::Force;
        if self.thread_id.is_empty() || self.artifacts_busy {
            return;
        }
        if !force && self.artifacts.data().is_some() && self.artifacts.error().is_none() {
            return;
        }
        if !force && self.artifacts.loading() {
            return;
        }
        self.artifacts.begin();
        self.artifacts_error = None;
        self.queue(DockFetch::Artifacts {
            thread_id: self.thread_id.clone(),
            before_seq: None,
        });
    }

    fn queue_notes(&mut self, refresh: Refresh) {
        let force = refresh == Refresh::Force;
        if !force && self.notes.data().is_some() && self.notes.error().is_none() {
            return;
        }
        if !force && self.notes.loading() {
            return;
        }
        self.notes.begin();
        self.queue(DockFetch::Notes);
    }

    /// A turn settled / workspace reverted under this thread
    /// (v1 Diff + Artifacts refresh; Explorer re-lists).
    pub fn refresh_workspace(&mut self, thread_id: &str) {
        if self.seeded || thread_id != self.thread_id {
            return;
        }
        for tab in self.tabs.clone() {
            match tab {
                Tab::Changes | Tab::Diff | Tab::Artifacts | Tab::Explorer | Tab::File => {
                    self.fetch_pane(tab, Refresh::Force);
                }
                Tab::Links | Tab::Notes | Tab::AgentBrowser => {}
            }
        }
    }

    /// `notes.changed`: re-read when the pane has loaded once.
    pub fn refresh_notes(&mut self) {
        if !self.seeded && (self.tabs.contains(&Tab::Notes) || self.notes.data().is_some()) {
            self.queue_notes(Refresh::Force);
        }
    }

    /// Debounced live inputs (v1 timers): history search
    /// 250ms, explorer search 200ms, thread-note autosave
    /// 500ms. `now` is the frame clock in seconds.
    pub fn tick(&mut self, now: f64) -> bool {
        if self.seeded {
            return false;
        }
        self.save_dock_state();
        self.sync_kept_drafts(now, On::No);
        self.sync_fm();
        self.sync_md_outline();
        // Find field typing re-selects from the caret
        // (v1 onChange); the field edit itself only
        // writes the query text.
        let find_typed = self
            .file_find
            .as_ref()
            .is_some_and(|find| find.open && find.query.text != find.seen_query);
        if find_typed {
            if let Some(find) = &mut self.file_find {
                find.seen_query.clone_from(&find.query.text);
            }
            let from = self
                .buffer
                .as_ref()
                .map_or(0, |buffer| buffer.edit.anchor.min(buffer.edit.focus));
            self.select_file_match(crate::rest::Step::Next, Some(from));
        }
        // Editing the go to line entry drops its range
        // error; the hint reads `Line {current} of
        // {total}` again (v1 goto `onChange`).
        if let Some(goto) = &mut self.file_goto
            && goto.value.text != goto.seen_value
        {
            goto.seen_value.clone_from(&goto.value.text);
            goto.error = None;
        }
        let before = self.pending.len();
        if self.history_search.text != self.seen_history_query {
            self.seen_history_query = self.history_search.text.clone();
            self.history_query_at = now;
        } else if self.source == Source::Commit
            && now - self.history_query_at >= 0.25
            && self.history_key.as_ref().map(|(_, q, _)| q.as_str())
                != Some(self.seen_history_query.trim())
        {
            self.queue_history(0, Refresh::Force);
        }
        if self.file_search.text != self.seen_file_query {
            self.seen_file_query = self.file_search.text.clone();
            self.file_query_at = now;
        } else if !self.text_mode() && now - self.file_query_at >= 0.2 {
            let query = self.seen_file_query.trim().to_owned();
            if query.is_empty() {
                self.search_key = None;
            } else if self.search_key.as_deref() != Some(query.as_str()) {
                self.queue_search(&query);
            }
        }
        // Timed file-search refresh (v1 disk poll):
        // settled results re-ask every 10s so a branch
        // hop, reset, or pull re-lists matches without
        // retyping. The fetch is not explicit, so the
        // daemon side skips it inside the root folder's
        // miss window (#479) and painted rows stand
        // until an answer actually differs.
        match self.search_refresh_query() {
            Some(query) => match self.search_refresh_at {
                None => self.search_refresh_at = Some(now),
                Some(at) if now - at >= SEARCH_REFRESH_SECS => {
                    self.search_refresh_at = Some(now);
                    self.search_refreshing = true;
                    self.queue(DockFetch::Search {
                        project_id: self.project_id.clone(),
                        query,
                        explicit: false,
                    });
                }
                Some(_) => {}
            },
            None => self.search_refresh_at = None,
        }
        // Text search (v1 content effect): a moved
        // wanted key supersedes the run and clears to
        // the searching state at once; batches start
        // after the 300ms debounce.
        let wanted = self.content_wanted();
        if wanted != self.seen_content_key {
            self.seen_content_key.clone_from(&wanted);
            self.content_at = now;
            self.content_run += 1;
            self.content_key = None;
            self.content_failed = None;
            self.content = wanted.as_ref().map(|_| ContentSearch::default());
        } else if wanted.is_some() && self.content_key != wanted && now - self.content_at >= 0.3 {
            self.content_key = wanted;
            self.queue_content(None);
        }
        if self.note.text != self.seen_note {
            self.seen_note = self.note.text.clone();
            self.note_at = now;
        } else if now - self.note_at >= 0.5
            && !self.note.text.trim().is_empty()
            && self.note_saved.is_none()
            && !self.note_saving
            && !self.thread_id.is_empty()
        {
            self.note_saving = true;
            self.note_error = None;
            self.queue(DockFetch::NoteSave {
                thread_id: self.thread_id.clone(),
                body: self.note.text.clone(),
            });
        }
        if self.pr_comment.text != self.pr_comment_seen {
            self.sync_pr_comment_draft();
        }
        // Typing in the title field clears its refusal
        // (v1 `onChange`).
        if let Some(edit) = &mut self.pr_title_edit
            && edit.edit.text != edit.seen
        {
            edit.seen.clone_from(&edit.edit.text);
            edit.field_error = None;
        }
        self.tick_editor(now);
        // Note editor autosave (v1 session: 500ms debounce,
        // serialized — a save in flight holds the next).
        let editor_due = match &mut self.note_editor {
            Some(editor) if editor.dirty() && !editor.saving => {
                let current = (editor.title.text.clone(), editor.body.text.clone());
                if current != editor.seen {
                    editor.seen = current;
                    editor.edit_at = now;
                    false
                } else {
                    now - editor.edit_at >= 0.5
                }
            }
            _ => false,
        };
        if editor_due {
            self.flush_editor();
        }
        self.queue_find();
        self.pending.len() != before
    }

    /// Editor timers (v1): re-read the open file every 2s
    /// so a clean buffer follows the disk and a dirty one
    /// raises the conflict/gone bar (`adopt_read` folds
    /// the answer), and autosave after the idle delay
    /// when the device pref is on. Autosave never writes
    /// over a conflict, a convert choice, or a deleted
    /// file (settings copy: a file that changed on disk
    /// is never overwritten); the bars own those choices.
    fn tick_editor(&mut self, now: f64) {
        if !self.open || self.active != Some(Tab::File) || self.buffer.is_none() {
            return;
        }
        let saving = self.buffer.as_ref().is_some_and(|buffer| buffer.saving);
        if now - self.file_poll_at >= 2.0 && !saving && !self.file.loading() {
            self.file_poll_at = now;
            self.queue_file(Refresh::Force);
        }
        if self.autosave_path != self.file_path {
            // Opening/restoring a draft is not an edit.
            self.autosave_path.clone_from(&self.file_path);
            self.autosave_seen = self
                .buffer
                .as_ref()
                .map_or_else(String::new, |buffer| buffer.edit.text.clone());
            self.autosave_armed = false;
            return;
        }
        // Compare in place; clone only on an actual edit
        // (this ticks every poll while the editor is open).
        let edited = self.buffer.as_ref().is_some_and(|buffer| {
            buffer.edit.text.len() != self.autosave_seen.len()
                || buffer.edit.text != self.autosave_seen
        });
        if edited {
            self.autosave_seen = self
                .buffer
                .as_ref()
                .map_or_else(String::new, |buffer| buffer.edit.text.clone());
            self.autosave_at = now;
            self.autosave_armed = true;
        } else if self.autosave
            && self.autosave_armed
            && now - self.autosave_at >= f64::from(self.autosave_delay_ms) / 1000.0
            && !self.file_gone
            && self
                .buffer
                .as_ref()
                .is_some_and(|buffer| buffer.dirty() && !buffer.saving && buffer.conflict.is_none())
        {
            self.autosave_armed = false;
            self.save_file(On::No);
        }
    }

    /// A debounce (search/note autosave) is still pending:
    /// poll must keep ticking until it fires.
    pub fn needs_tick(&self) -> bool {
        !self.seeded
            && self.open
            && ((self.source == Source::Commit
                && self.history_key.as_ref().map(|(_, q, _)| q.as_str())
                    != Some(self.history_search.text.trim()))
                || (!self.text_mode()
                    && !self.file_search.text.trim().is_empty()
                    && self.search_key.as_deref() != Some(self.file_search.text.trim()))
                || self.search_refresh_query().is_some()
                || (self.content_wanted().is_some() && self.content_key != self.content_wanted())
                || (self.searching()
                    && self.find_in_flight.is_none()
                    && self.find_wanted_path().is_some())
                || (!self.note.text.trim().is_empty()
                    && self.note_saved.is_none()
                    && !self.note_saving
                    && !self.thread_id.is_empty())
                || (self.active == Some(Tab::File) && self.buffer.is_some())
                || self
                    .note_editor
                    .as_ref()
                    .is_some_and(|e| e.dirty() && !e.saving))
    }

    /// Folds one settled dock fetch into pane state. Stale
    /// answers (context/source/query moved on) are dropped.
    pub fn apply(&mut self, fetch: &DockFetch, result: Result<DockData, String>) {
        if self.seeded {
            return;
        }
        // A timed search refresh settled, stale or not:
        // the next one may queue (v1 poll `busy` clears
        // in `finally`).
        if matches!(
            fetch,
            DockFetch::Search {
                explicit: false,
                ..
            }
        ) {
            self.search_refreshing = false;
        }
        match (fetch, result) {
            (
                DockFetch::Changes {
                    thread_id, source, ..
                },
                Ok(DockData::Changes(data)),
            ) if self.changes_key.as_ref() == Some(&(thread_id.clone(), source.clone())) => {
                self.turns = data.turns.clone();
                self.changes = Load::Ready(*data);
                // Selection drops paths a refresh removed
                // (v1 prune on visible order change).
                let order = self.visible_change_paths();
                self.selected_paths = prune_file_selection(&self.selected_paths, &order);
                let mut rediffing = false;
                if self.source == Source::Turn && self.turn_id.is_none() {
                    // First checkpoint read: land on the newest
                    // turn and diff it (v1 picker default).
                    self.turn_id = self.turns.last().map(|turn| turn.turn_id.clone());
                    if self.turn_id.is_some() {
                        self.queue_changes(Refresh::Force);
                        rediffing = true;
                    }
                }
                if !rediffing {
                    self.queue_find();
                    self.queue_diff_patches();
                }
                // A refreshed diff may carry a later turn that
                // changed a turn/commit comment's lines: the
                // bar recheck runs again (v1 turn_completed).
                self.comment_rechecked.clear();
                self.queue_comment_rechecks();
            }
            (
                DockFetch::Changes {
                    thread_id, source, ..
                },
                Err(reason),
            ) if self.changes_key.as_ref() == Some(&(thread_id.clone(), source.clone())) => {
                self.changes.fail(reason);
            }
            (DockFetch::Branches { project_id }, Ok(DockData::Branches(bases)))
                if *project_id == self.project_id =>
            {
                self.base_picker.bases = bases;
            }
            // A failed candidate load is silent (v1 catch):
            // the automatic base still works without them.
            (DockFetch::Branches { .. }, Err(_)) => {}
            (DockFetch::DiffLayout { .. }, Ok(DockData::DiffLayout)) => {}
            (
                DockFetch::DiffLayout {
                    thread_id, prev, ..
                },
                Err(reason),
            ) if *thread_id == self.thread_id => {
                // v1 toastProblem 'remember the diff layout':
                // the checked row rolls back, never faked.
                self.diff_layout_choice = prev.clone();
                self.notice = Some(format!("Couldn't remember the diff layout. {reason}"));
            }
            (
                DockFetch::CopyPatch { thread_id, .. },
                Ok(DockData::CopyPatch {
                    patch,
                    truncated,
                    binary,
                    files,
                }),
            ) if *thread_id == self.thread_id => {
                self.diff_copying = false;
                self.notice = Some(
                    match patch_copy_verdict(files, &patch, truncated, &binary) {
                        Ok(text) => match crate::copy_file::write_clipboard_text(&text) {
                            Ok(()) => "Patch copied".to_owned(),
                            Err(reason) => {
                                format!("Couldn't copy the patch. {reason}")
                            }
                        },
                        Err(reason) => reason,
                    },
                );
            }
            (DockFetch::CopyPatch { thread_id, .. }, Err(reason))
                if *thread_id == self.thread_id =>
            {
                self.diff_copying = false;
                self.notice = Some(format!("Couldn't copy the patch. {reason}"));
            }
            (
                DockFetch::FindPatch {
                    thread_id,
                    source,
                    path,
                },
                Ok(DockData::FindPatch { patch, truncated }),
            ) if self.find_key.as_ref() == Some(&(thread_id.clone(), source.clone())) => {
                if self.find_in_flight.as_deref() == Some(path.as_str()) {
                    self.find_in_flight = None;
                }
                if !self.find_patches.iter().any(|(p, _)| p == path) {
                    self.find_patches.push((path.clone(), patch));
                }
                if truncated == Truncated::Yes {
                    self.find_truncated = Truncated::Yes;
                }
                self.queue_find();
            }
            (
                DockFetch::FindPatch {
                    thread_id,
                    source,
                    path,
                },
                Err(_),
            ) if self.find_key.as_ref() == Some(&(thread_id.clone(), source.clone())) => {
                // A file that fails to load simply has no
                // matches (v1); the next file still loads.
                if self.find_in_flight.as_deref() == Some(path.as_str()) {
                    self.find_in_flight = None;
                }
                if !self.find_failed.contains(path) {
                    self.find_failed.push(path.clone());
                }
                self.queue_find();
            }
            (
                DockFetch::CommentPatch {
                    thread_id,
                    source,
                    path,
                },
                Ok(DockData::CommentPatch { patch, truncated }),
            ) if *thread_id == self.thread_id => {
                self.apply_comment_patch(source, path, &patch, truncated);
            }
            (
                DockFetch::CommentPatch {
                    thread_id, path, ..
                },
                Err(reason),
            ) if *thread_id == self.thread_id => {
                // A failed recheck leaves the queue as it is
                // (v1 bar catch); a failed editor start names
                // itself instead of opening on nothing.
                if self.comment_pending_start.as_deref() == Some(path.as_str()) {
                    self.comment_pending_start = None;
                    self.notice = Some(format!(
                        "Couldn't load that diff to comment on it. {reason}"
                    ));
                }
            }
            (
                DockFetch::DiffPatch {
                    thread_id,
                    source,
                    path,
                },
                Ok(DockData::DiffPatch { patch, truncated }),
            ) if self.diff_view.key.as_ref() == Some(&(thread_id.clone(), source.clone())) => {
                // The loaded patch also anchors/revalidates
                // the file's comment queue (v1 FileDiff).
                self.apply_comment_patch(source, path, &patch, truncated);
                if let Some((_, state)) = self
                    .diff_view
                    .patches
                    .iter_mut()
                    .find(|(kept, _)| kept == path)
                {
                    *state = DiffPatchState::Ready { patch, truncated };
                }
            }
            (
                DockFetch::DiffPatch {
                    thread_id,
                    source,
                    path,
                },
                Err(reason),
            ) if self.diff_view.key.as_ref() == Some(&(thread_id.clone(), source.clone())) => {
                if let Some((_, state)) = self
                    .diff_view
                    .patches
                    .iter_mut()
                    .find(|(kept, _)| kept == path)
                {
                    *state = DiffPatchState::Failed(reason);
                }
            }
            (
                DockFetch::DiffBlob {
                    thread_id, path, ..
                },
                Ok(DockData::DiffBlob { want, outcome }),
            ) if *thread_id == self.thread_id => {
                for entry in &mut self.diff_view.blobs {
                    if entry.path != *path {
                        continue;
                    }
                    match (&mut entry.card, want, &outcome) {
                        (
                            BlobCard::Markdown(load),
                            BlobWant::Markdown,
                            BlobOutcome::Markdown(source),
                        ) => {
                            *load = match source {
                                Some(source) => BlobLoad::Ready(source.clone()),
                                None => BlobLoad::Unavailable,
                            };
                        }
                        (
                            BlobCard::Binary { before, .. },
                            BlobWant::BinaryBefore,
                            BlobOutcome::Binary(side),
                        ) => *before = Some(side.clone()),
                        (
                            BlobCard::Binary { after, .. },
                            BlobWant::BinaryAfter,
                            BlobOutcome::Binary(side),
                        ) => *after = Some(side.clone()),
                        _ => {}
                    }
                }
            }
            (
                DockFetch::History {
                    thread_id,
                    query,
                    all_branches,
                    offset,
                },
                Ok(DockData::History { commits, has_more }),
            ) if self.history_key.as_ref()
                == Some(&(thread_id.clone(), query.clone(), *all_branches)) =>
            {
                self.history_has_more = has_more;
                let merged = if *offset == 0 {
                    commits
                } else {
                    let mut rows = self.history.data().cloned().unwrap_or_default();
                    for commit in commits {
                        if !rows.iter().any(|row| row.hash == commit.hash) {
                            rows.push(commit);
                        }
                    }
                    rows
                };
                // First open lands on the newest commit; a
                // selected commit rewritten away lands there
                // too (v1 CommitHistory).
                if query.is_empty()
                    && let Some(first) = merged.first()
                    && (self.commit_hash.is_none()
                        || !merged
                            .iter()
                            .any(|row| Some(&row.hash) == self.commit_hash.as_ref()))
                {
                    self.commit_hash = Some(first.hash.clone());
                    if self.source == Source::Commit {
                        self.history = Load::Ready(merged);
                        self.queue_changes(Refresh::Force);
                        return;
                    }
                }
                self.history = Load::Ready(merged);
            }
            (
                DockFetch::History {
                    thread_id,
                    query,
                    all_branches,
                    ..
                },
                Err(reason),
            ) if self.history_key.as_ref()
                == Some(&(thread_id.clone(), query.clone(), *all_branches)) =>
            {
                self.history.fail(reason);
            }
            (
                DockFetch::Tree {
                    project_id, path, ..
                },
                Ok(DockData::Tree(entries)),
            ) if *project_id == self.project_id => {
                self.listings.insert(path.clone(), Load::Ready(entries));
            }
            (
                DockFetch::Tree {
                    project_id, path, ..
                },
                Err(reason),
            ) if *project_id == self.project_id => {
                self.listings.entry(path.clone()).or_default().fail(reason);
            }
            (
                DockFetch::Search {
                    project_id,
                    query,
                    explicit,
                },
                Ok(DockData::Search(paths)),
            ) if *project_id == self.project_id
                && self.search_key.as_deref() == Some(query.as_str()) =>
            {
                if *explicit {
                    self.search = Load::Ready(paths);
                } else {
                    self.search_refreshing = false;
                    // Timed refresh (v1 `samePaths`): same
                    // paths keep the painted state as-is,
                    // error line included; different paths
                    // swap in under any standing error.
                    if self.search.data() != Some(&paths) {
                        self.search = match std::mem::replace(&mut self.search, Load::Idle) {
                            Load::Failed(reason, _) => Load::Failed(reason, Some(paths)),
                            _ => Load::Ready(paths),
                        };
                    }
                }
            }
            // A timed refresh skipped inside the root miss
            // window (#479): painted results stand.
            (DockFetch::Search { .. }, Ok(DockData::SearchSkipped)) => {
                self.search_refreshing = false;
            }
            (
                DockFetch::Search {
                    project_id,
                    query,
                    explicit,
                },
                Err(reason),
            ) if *project_id == self.project_id
                && self.search_key.as_deref() == Some(query.as_str()) =>
            {
                if *explicit {
                    self.search.fail(reason);
                } else {
                    // Timed refresh failed (v1 catch): the
                    // painted results stand, no error line.
                    self.search_refreshing = false;
                }
            }
            (
                DockFetch::ContentSearch { run, .. },
                Ok(DockData::ContentSearch {
                    run: settled,
                    matches,
                    next_cursor,
                    skipped_binary,
                    skipped_large,
                }),
            ) if *run == self.content_run && settled == self.content_run => {
                // Streamed batches (v1): append, count the
                // skips, chain while a cursor stands and
                // the cap is unreached.
                let mut next = None;
                if let Some(content) = &mut self.content {
                    content.matches.extend(matches);
                    content.skipped_binary += skipped_binary;
                    content.skipped_large += skipped_large;
                    content.capped =
                        content.matches.len() >= CONTENT_MATCH_CAP && next_cursor.is_some();
                    content.matches.truncate(CONTENT_MATCH_CAP);
                    content.done = next_cursor.is_none() || content.capped;
                    if !content.done {
                        next = next_cursor;
                    }
                }
                if next.is_some() {
                    self.queue_content(next);
                }
            }
            (DockFetch::ContentSearch { run, .. }, Err(reason)) if *run == self.content_run => {
                // v1: the run settles done + failed; the
                // matches already streamed stand.
                if let Some(content) = &mut self.content {
                    content.done = true;
                }
                self.content_failed = Some(reason);
            }
            (
                DockFetch::File {
                    project_id, path, ..
                },
                Ok(DockData::File(data)),
            ) if *project_id == self.project_id && *path == self.file_path => {
                self.conflict_read = false;
                self.file_gone = false;
                if data.editable() {
                    self.adopt_read(&data);
                    self.land_pending_line();
                }
                // Binary/video files open in the default
                // app on their own (v1 FileViewer effect);
                // held archives/office documents and PDFs
                // never do. Once per shown file: the disk
                // poll re-reads must not reopen it, but a
                // read that stops auto-opening re-arms it.
                let key = (self.thread_id.clone(), path.clone());
                if !self.seeded && auto_open_outside(path, data.binary, !self.thread_id.is_empty())
                {
                    if self.outside_opened_for.as_ref() != Some(&key) {
                        self.outside_opened_for = Some(key);
                        self.outside_open_pending = Some(path.clone());
                    }
                } else if self.outside_opened_for.as_ref() == Some(&key) {
                    self.outside_opened_for = None;
                }
                self.file = Load::Ready(data);
            }
            (
                DockFetch::File {
                    project_id, path, ..
                },
                Err(reason),
            ) if *project_id == self.project_id && *path == self.file_path => {
                if self.conflict_read {
                    // The conflict re-read failed too: v1's
                    // copy, edits kept, error line retries
                    // the save; the painted file stays.
                    self.conflict_read = false;
                    if let Some(buffer) = &mut self.buffer {
                        buffer.error = Some(
                            "The file changed on disk. Reload it to see the new version.".into(),
                        );
                    }
                    if let Some(data) = self.file.data().cloned() {
                        self.file = Load::Ready(data);
                    }
                } else if self.buffer.is_some() {
                    // A poll (or refresh) read failed under a
                    // kept buffer: the edits stay painted.
                    // Not-found raises the gone bar; anything
                    // else is transient and the next poll
                    // retries, so no error line replaces the
                    // editor.
                    if file_gone_reason(&reason) {
                        // Gone supersedes a conflict (v1
                        // `noteGone`): one notice decides.
                        self.file_gone = true;
                        if let Some(buffer) = &mut self.buffer {
                            buffer.conflict = None;
                        }
                    }
                    if let Some(data) = self.file.data().cloned() {
                        self.file = Load::Ready(data);
                    }
                } else {
                    self.file.fail(reason);
                }
            }
            (
                DockFetch::FileSave {
                    project_id,
                    path,
                    content,
                    convert_to_utf8,
                    ..
                },
                Ok(DockData::FileSaved { version, size }),
            ) if *project_id == self.project_id => {
                let current = *path == self.file_path;
                if let Some(buffer) = self.buffer_for(path) {
                    buffer.saving = false;
                    buffer.base.clone_from(content);
                    buffer.version = Some(version.clone());
                    buffer.convert = None;
                    buffer.error = None;
                    // Still dirty (typed during the save)
                    // keeps the restored mark; clean drops
                    // it (v1 writeBuffer settle).
                    if !buffer.dirty() {
                        buffer.restored = false;
                    }
                    if *convert_to_utf8 {
                        buffer.encoding = None;
                    }
                }
                if self.stash.get(path).is_some_and(|buffer| !buffer.dirty()) {
                    self.stash.remove(path);
                }
                if current && let Some(data) = self.file.data().cloned() {
                    self.file = Load::Ready(FileData {
                        content: content.clone(),
                        size,
                        version: Some(version),
                        encoding: if *convert_to_utf8 {
                            None
                        } else {
                            data.encoding.clone()
                        },
                        ..data
                    });
                }
                if current {
                    self.file_gone = false;
                    if self.close_after_save {
                        self.close_after_save = false;
                        if self.buffer.as_ref().is_some_and(|buffer| !buffer.dirty()) {
                            let path = self.file_path.clone();
                            self.close_file(&path);
                        }
                    }
                }
            }
            (
                DockFetch::FileSave {
                    project_id,
                    path,
                    content,
                    ..
                },
                Err(reason),
            ) if *project_id == self.project_id => {
                let current = *path == self.file_path;
                if current {
                    // A failed save-and-close stays open.
                    self.close_after_save = false;
                }
                if current && self.buffer.is_some() && save_conflicted(&reason) {
                    // Never overwritten silently: re-read the
                    // disk and raise the conflict bar.
                    if let Some(buffer) = &mut self.buffer {
                        buffer.saving = false;
                    }
                    self.conflict_read = true;
                    self.queue_file(Refresh::Force);
                } else {
                    // Tab closed mid-save: the stash entry
                    // takes the error; reopening shows the
                    // error line and its retry re-conflicts.
                    if let Some(buffer) = self.buffer_for(path) {
                        buffer.saving = false;
                        if let Some(encoding) = save_convert_encoding(&reason) {
                            buffer.convert = Some((encoding, content.clone()));
                            buffer.error = None;
                        } else {
                            buffer.error = Some(reason);
                        }
                    }
                }
            }
            (
                DockFetch::Links {
                    project_id,
                    kind,
                    state,
                    offset,
                },
                Ok(DockData::Links(data)),
            ) if self.links_key.as_ref() == Some(&(project_id.clone(), *kind, state.clone())) => {
                // A later issues page appends (deduped);
                // the first page replaces.
                let data = if *offset > 0 {
                    match self.links.data().cloned() {
                        Some(loaded) => append_issues_page(loaded, data),
                        None => data,
                    }
                } else {
                    data
                };
                self.links = Load::Ready(data);
            }
            (
                DockFetch::Links {
                    project_id,
                    kind,
                    state,
                    ..
                },
                Err(reason),
            ) if self.links_key.as_ref() == Some(&(project_id.clone(), *kind, state.clone())) => {
                self.links.fail(reason);
            }
            (
                DockFetch::PullDetail {
                    project_id, number, ..
                },
                Ok(DockData::PullDetail(detail)),
            ) if *project_id == self.project_id
                && self
                    .links_detail
                    .as_ref()
                    .is_some_and(|open| !open.issue && open.number == *number) =>
            {
                let head_sha = detail.head_sha.clone();
                self.pr_detail = Load::Ready(*detail);
                self.queue_pr_reports(&head_sha);
            }
            (
                DockFetch::PullDetail {
                    project_id, number, ..
                },
                Err(reason),
            ) if *project_id == self.project_id
                && self
                    .links_detail
                    .as_ref()
                    .is_some_and(|open| !open.issue && open.number == *number) =>
            {
                self.pr_detail.fail(reason);
            }
            (
                DockFetch::IssueDetail {
                    project_id, number, ..
                },
                Ok(DockData::IssueDetail(detail)),
            ) if *project_id == self.project_id
                && self
                    .links_detail
                    .as_ref()
                    .is_some_and(|open| open.issue && open.number == *number) =>
            {
                self.issue_detail = Load::Ready(*detail);
            }
            (
                DockFetch::IssueDetail {
                    project_id, number, ..
                },
                Err(reason),
            ) if *project_id == self.project_id
                && self
                    .links_detail
                    .as_ref()
                    .is_some_and(|open| open.issue && open.number == *number) =>
            {
                self.issue_detail.fail(reason);
            }
            (
                DockFetch::PullTimeline {
                    project_id,
                    number,
                    repo,
                    page,
                    ..
                },
                Ok(DockData::PullTimeline(timeline)),
            ) if *project_id == self.project_id
                && self
                    .links_detail
                    .as_ref()
                    .is_some_and(|open| !open.issue && open.number == *number) =>
            {
                // Later pages append (deduped by id); the
                // first page replaces (v1 `mergeTimeline`).
                let timeline = if *page > 1 {
                    match self.pr_timeline.data().cloned() {
                        Some(held) => append_timeline_page(held, timeline),
                        None => timeline,
                    }
                } else {
                    timeline
                };
                let page = timeline.page;
                let key = self.pr_timeline_key(repo.as_deref(), *number);
                self.remember_pr_timeline(key, &timeline);
                self.pr_timeline = Load::Ready(timeline);
                self.pr_timeline_extent(page);
            }
            (
                DockFetch::PullTimeline {
                    project_id, number, ..
                },
                Err(reason),
            ) if *project_id == self.project_id
                && self
                    .links_detail
                    .as_ref()
                    .is_some_and(|open| !open.issue && open.number == *number) =>
            {
                self.pr_timeline.fail(reason);
            }
            (DockFetch::PullComment { .. }, Ok(DockData::PullComment)) => {
                // v1 PR arm resolves with the pending
                // comment itself: the optimistic row stands.
            }
            (
                DockFetch::PullComment {
                    project_id,
                    number,
                    body,
                    pending_id,
                    ..
                },
                Err(reason),
            ) => {
                // v1 `onFailed`: the pending row drops and
                // the words go back in the box unless
                // something new was typed meanwhile. The
                // failure shows above the box; Rune has no
                // ghProblem kind here, so the box stays
                // usable instead of v1's blocking disable.
                if let Some(timeline) = match &mut self.pr_timeline {
                    Load::Ready(timeline) => Some(timeline),
                    Load::Loading(data) | Load::Failed(_, data) => data.as_mut(),
                    Load::Idle => None,
                } {
                    timeline.events.retain(|event| event.id != *pending_id);
                }
                let open = *project_id == self.project_id
                    && self
                        .links_detail
                        .as_ref()
                        .is_some_and(|open| !open.issue && open.number == *number);
                if open {
                    if self.pr_comment.text.trim().is_empty() {
                        self.pr_comment = TextEdit::new(body);
                        self.sync_pr_comment_draft();
                    }
                    self.pr_comment_error = Some(reason);
                }
            }
            (
                DockFetch::PullRename {
                    project_id, number, ..
                },
                Ok(DockData::PullRename),
            ) => {
                // v1 `rename` accept: refetch the detail
                // (another client may have renamed
                // meanwhile); the optimistic title stands
                // until it lands.
                self.pr_rename_busy = false;
                if *project_id == self.project_id
                    && self
                        .links_detail
                        .as_ref()
                        .is_some_and(|open| !open.issue && open.number == *number)
                {
                    self.queue_pr_detail();
                }
            }
            (
                DockFetch::PullRename {
                    project_id,
                    number,
                    previous,
                    ..
                },
                Err(reason),
            ) => {
                // v1 `rename` refusal: roll back to the
                // old title and show the reason under it.
                // A detail switched away since is left
                // alone (its own title/error stand).
                self.pr_rename_busy = false;
                if *project_id == self.project_id
                    && self
                        .links_detail
                        .as_ref()
                        .is_some_and(|open| !open.issue && open.number == *number)
                {
                    self.set_pr_title(previous);
                    self.pr_rename_error = Some(reason);
                }
            }
            (
                DockFetch::PullReports {
                    project_id,
                    head_sha,
                    artifact_id,
                    ..
                },
                Ok(DockData::PullReports(answer)),
            ) if *project_id == self.project_id
                && self
                    .pr_reports
                    .as_ref()
                    .is_some_and(|reports| reports.head_sha == *head_sha) =>
            {
                if let Some(reports) = &mut self.pr_reports {
                    if *artifact_id == 0 {
                        reports.artifacts = Some(answer.artifacts);
                    } else {
                        reports.files.insert(*artifact_id, answer.files);
                        reports.busy_id = None;
                    }
                }
            }
            (
                DockFetch::PullReports {
                    project_id,
                    head_sha,
                    artifact_id,
                    ..
                },
                Err(reason),
            ) if *project_id == self.project_id
                && self
                    .pr_reports
                    .as_ref()
                    .is_some_and(|reports| reports.head_sha == *head_sha) =>
            {
                if let Some(reports) = &mut self.pr_reports {
                    if *artifact_id == 0 {
                        // Reports are optional beside the
                        // checks: a failed list shows no
                        // section, not an error card (v1).
                        reports.artifacts = Some(Vec::new());
                    } else {
                        reports.error = Some((*artifact_id, reason));
                        reports.busy_id = None;
                    }
                }
            }
            (
                DockFetch::Artifacts {
                    thread_id,
                    before_seq,
                },
                Ok(DockData::Artifacts {
                    items,
                    next_before_seq,
                }),
            ) if *thread_id == self.thread_id => {
                self.artifacts_busy = false;
                self.artifacts_error = None;
                self.artifacts_next = next_before_seq;
                let merged = if before_seq.is_none() {
                    items
                } else {
                    let mut rows = self.artifacts.data().cloned().unwrap_or_default();
                    for item in items {
                        if !rows.iter().any(|row| row.seq == item.seq) {
                            rows.push(item);
                        }
                    }
                    rows
                };
                self.artifacts = Load::Ready(merged);
            }
            (DockFetch::Artifacts { thread_id, .. }, Err(reason))
                if *thread_id == self.thread_id =>
            {
                self.artifacts_busy = false;
                if self.artifacts.data().is_none() {
                    self.artifacts.fail(reason);
                } else {
                    self.artifacts_error = Some(reason);
                }
            }
            (
                DockFetch::Notes,
                Ok(DockData::Notes {
                    rows,
                    history_since,
                }),
            ) => {
                self.notes_history_since = history_since;
                // Reconcile the strip with the live list
                // (v1 `reconcileNoteTabs`): deleted/gone
                // tabs drop, active hands over.
                let valid: std::collections::HashSet<String> =
                    rows.iter().map(|note| note.id.clone()).collect();
                if self.note_tabs.prune(&valid) {
                    self.save_note_tabs();
                }
                if let Some(own) = rows
                    .iter()
                    .find(|note| note.thread_id.as_deref() == Some(self.thread_id.as_str()))
                {
                    self.note_saved = Some(own.id.clone());
                    // Saved thread note swaps its preview for
                    // the compact editor (v1 ThreadNote): load
                    // the body once, unless an editor (full or
                    // this thread's) is already open.
                    if !own.deleted && self.note_editor.is_none() && self.tabs.contains(&Tab::Notes)
                    {
                        self.note_editor = Some(NoteEditor::loading(&own.id, &own.title, On::Yes));
                        self.queue(DockFetch::NoteGet { id: own.id.clone() });
                    }
                }
                self.notes = Load::Ready(rows);
                if self.active == Some(Tab::Notes) {
                    self.sync_note_editor();
                }
            }
            (DockFetch::Notes, Err(reason)) => self.notes.fail(reason),
            (DockFetch::NoteSave { thread_id, .. }, Ok(DockData::Note(detail)))
                if *thread_id == self.thread_id =>
            {
                self.note_saving = false;
                self.note_saved = Some(detail.id.clone());
                // The just-saved thread note becomes the
                // compact editor (v1), body already in hand.
                self.note_editor = Some(NoteEditor::loaded(&detail, On::Yes));
                self.queue_notes(Refresh::Force);
            }
            (DockFetch::NoteSave { thread_id, .. }, Err(reason))
                if *thread_id == self.thread_id =>
            {
                self.note_saving = false;
                self.note_error = Some(reason);
            }
            (DockFetch::NoteCreate { open, .. }, Ok(DockData::Note(detail))) => {
                if *open {
                    // v1 newNote: open the fresh note as
                    // a tab, editor already in hand.
                    self.note_tabs.open(&detail.id);
                    self.save_note_tabs();
                    self.note_editor = Some(NoteEditor::loaded(&detail, On::No));
                } else {
                    self.quick_note = None;
                    self.note_notice = Some("Note saved".to_owned());
                }
                self.queue_notes(Refresh::Force);
            }
            (DockFetch::NoteCreate { open, .. }, Err(reason)) => {
                if *open {
                    self.note_error = Some(reason);
                } else if let Some(quick) = &mut self.quick_note {
                    quick.busy = false;
                    quick.error = Some(reason);
                }
            }
            (DockFetch::NoteGet { id }, Ok(DockData::Note(detail))) => {
                if let Some(editor) = &mut self.note_editor
                    && editor.id == *id
                    && editor.loading
                {
                    let compact = On::from(editor.compact);
                    *editor = NoteEditor::loaded(&detail, compact);
                }
            }
            (DockFetch::NoteGet { id }, Err(reason)) => {
                if let Some(editor) = &mut self.note_editor
                    && editor.id == *id
                {
                    editor.loading = false;
                    editor.error = Some(reason);
                }
            }
            (DockFetch::NoteUpdate { id, .. }, Ok(DockData::Note(detail))) => {
                if let Some(editor) = &mut self.note_editor
                    && editor.id == *id
                {
                    editor.saving = false;
                    editor.revision = detail.revision;
                    editor.scope = detail.scope.clone();
                    // Only the saved snapshot moves; text typed
                    // during the save stays dirty for the next
                    // debounce (v1 session).
                    editor.saved_title = detail.title.clone();
                    editor.saved_body = detail.body;
                    editor.error = None;
                }
                self.queue_notes(Refresh::Force);
            }
            (DockFetch::NoteUpdate { id, .. }, Err(reason)) => {
                if let Some(editor) = &mut self.note_editor
                    && editor.id == *id
                {
                    editor.saving = false;
                    editor.error = Some(reason);
                    // Retry on the next debounce tick, not a
                    // hot loop: re-arm the seen snapshot.
                    editor.seen = (editor.saved_title.clone(), editor.saved_body.clone());
                }
            }
            (DockFetch::Git { thread_id, .. }, Ok(DockData::Notice(text)))
                if *thread_id == self.thread_id =>
            {
                self.busy = None;
                self.notice = Some(text);
                self.action_error = None;
                self.queue_changes(Refresh::Force);
                if self.source == Source::Commit {
                    self.queue_history(0, Refresh::Force);
                }
            }
            (
                DockFetch::Git { thread_id, .. },
                Ok(DockData::PrCreated {
                    number,
                    title,
                    url,
                    state,
                }),
            ) if *thread_id == self.thread_id => {
                self.busy = None;
                self.notice = Some(format!("Pull request opened \u{b7} #{number} {title}"));
                self.action_error = None;
                // Auto-follow unless it already closed
                // (v1 autoFollowPull state guard).
                if number > 0
                    && state
                        .as_deref()
                        .is_none_or(|state| state.eq_ignore_ascii_case("OPEN"))
                {
                    self.created_pr = Some((self.project_id.clone(), number, title, url));
                }
                self.queue_changes(Refresh::Force);
                if self.source == Source::Commit {
                    self.queue_history(0, Refresh::Force);
                }
            }
            (DockFetch::Git { thread_id, .. }, Err(reason)) if *thread_id == self.thread_id => {
                self.busy = None;
                self.action_error = Some(reason);
            }
            (DockFetch::GitFiles { thread_id, .. }, Ok(DockData::Notice(text)))
                if *thread_id == self.thread_id =>
            {
                self.file_busy = None;
                self.confirming_discard = None;
                self.clear_selection();
                self.notice = Some(text);
                self.action_error = None;
                self.queue_changes(Refresh::Force);
            }
            (DockFetch::GitFiles { thread_id, .. }, Err(reason))
                if *thread_id == self.thread_id =>
            {
                self.file_busy = None;
                self.action_error = Some(reason);
            }
            (
                DockFetch::GitHunk {
                    thread_id,
                    path,
                    line_pick,
                    ..
                },
                Ok(DockData::Notice(text)),
            ) if *thread_id == self.thread_id => {
                self.file_busy = None;
                if *line_pick
                    && self
                        .comment_draft
                        .as_ref()
                        .is_some_and(|draft| &draft.path == path)
                {
                    self.comment_draft = None;
                }
                self.notice = Some(text);
                self.action_error = None;
                self.queue_changes(Refresh::Force);
            }
            (DockFetch::GitHunk { thread_id, .. }, Err(reason)) if *thread_id == self.thread_id => {
                self.file_busy = None;
                self.action_error = Some(reason);
            }
            (DockFetch::Publish { thread_id, .. }, Ok(DockData::Notice(text)))
                if *thread_id == self.thread_id =>
            {
                self.publish_busy = false;
                self.artifacts_notice = Some(text);
                self.artifacts_error = None;
            }
            (DockFetch::Publish { thread_id, .. }, Err(reason)) if *thread_id == self.thread_id => {
                self.publish_busy = false;
                self.artifacts_error = Some(reason);
            }
            _ => {}
        }
    }

    // --- pane actions (press handlers) -------------------------

    fn clear_selection(&mut self) {
        self.selected_paths.clear();
        self.selection_anchor = None;
        self.confirming_batch_discard = false;
    }

    /// Drops loaded find patches (v1 source pick / refresh).
    /// The query stays, so the count reloads against the new
    /// diff instead of vanishing.
    fn clear_find(&mut self) {
        self.find_patches.clear();
        self.find_failed.clear();
        self.find_truncated = Truncated::No;
        self.find_key = None;
        self.find_in_flight = None;
    }

    /// Find in diff is live (v1 `searching`): a non-blank
    /// query on the live pane. Seeded scenes never search.
    fn searching(&self) -> bool {
        !self.seeded && !self.find_query.text.trim().is_empty()
    }

    /// Visible changed files in paint order (path filter
    /// applied, as v1 `files`): find counts and loads read
    /// these only, never the full tree.
    /// Changed files before the path filter, narrowed to
    /// the chosen repository (v1 `sourceFiles`): the
    /// denominator the filter title counts against.
    fn source_files(&self) -> Vec<&ChangeRow> {
        match self
            .changes
            .data()
            .and_then(|data| data.files.as_ref().ok())
        {
            Some(all) => all
                .iter()
                .filter(|file| {
                    self.repo_filter
                        .as_deref()
                        .is_none_or(|repo| file.repo.as_deref().unwrap_or("") == repo)
                })
                .collect(),
            None => Vec::new(),
        }
    }

    fn visible_files(&self) -> Vec<&ChangeRow> {
        filter_files(&self.source_files(), &self.changes_filter.text, |f| {
            (f.path.as_str(), f.old_path.as_deref())
        })
        .into_iter()
        .copied()
        .collect()
    }

    /// Repository filter options for the loaded changes
    /// (v1 `diffRepoOptions` over `allFiles`).
    fn repo_options(&self) -> Option<Vec<String>> {
        let all = self.changes.data()?.files.as_ref().ok()?;
        diff_repo_options(
            all.iter().map(|file| file.repo.as_deref().unwrap_or("")),
            self.repo_filter.as_deref(),
        )
    }

    /// Spoken Changes filter result for the loaded files
    /// (v1 `diffFilesSpoken` over `files`/`allFiles`, ready
    /// = loaded with no load error). Live only; seeded
    /// scenes stay silent.
    fn diff_files_spoken(&self) -> String {
        let all = self
            .changes
            .data()
            .and_then(|data| data.files.as_ref().ok());
        diff_files_spoken(
            !self.seeded && all.is_some() && self.changes.error().is_none(),
            self.visible_files().len(),
            all.map_or(0, Vec::len),
            self.repo_filter.as_deref(),
            !self.changes_filter.text.trim().is_empty(),
        )
    }

    /// Find patches still loading (v1 `findLoading`): a
    /// searching query whose first `FIND_FILE_CAP` visible
    /// text files are not all loaded or failed yet.
    fn find_loading(&self) -> bool {
        self.searching() && self.find_wanted_path().is_some()
    }

    /// Next patch to load (v1 find effect): the first of the
    /// first `FIND_FILE_CAP` visible text files with no
    /// loaded or failed patch yet.
    fn find_wanted_path(&self) -> Option<String> {
        self.visible_files()
            .into_iter()
            .filter(|file| !file.binary)
            .take(FIND_FILE_CAP)
            .find(|file| {
                !self.find_patches.iter().any(|(p, _)| p == &file.path)
                    && !self.find_failed.contains(&file.path)
            })
            .map(|file| file.path.clone())
    }

    /// Queues the next find patch load, one file at a time
    /// (v1 sequential `threads.diff` per file). Returns
    /// whether a load queued.
    fn queue_find(&mut self) -> bool {
        if !self.searching() || self.find_in_flight.is_some() || self.thread_id.is_empty() {
            return false;
        }
        let Some(source) = self.source.diff_source(self) else {
            return false;
        };
        let Some(path) = self.find_wanted_path() else {
            return false;
        };
        self.find_key = Some((self.thread_id.clone(), source.clone()));
        self.find_in_flight = Some(path.clone());
        self.queue(DockFetch::FindPatch {
            thread_id: self.thread_id.clone(),
            source,
            path,
        });
        true
    }

    /// Open the diff tab (v1 `openDockFile(thread,
    /// 'diff:')` from Open all, `'diff:<path>'` from a
    /// change row): every file, or the one focused file.
    fn open_diff(&mut self, focus: Option<String>) {
        self.diff_view.focus = focus;
        self.choose(Tab::Diff);
    }

    /// Files the diff tab paints (v1 DiffPane mode `all`:
    /// the path filter still narrows, a focused tab holds
    /// only its file).
    fn diff_tab_files(&self) -> Vec<&ChangeRow> {
        let files = self.visible_files();
        match &self.diff_view.focus {
            Some(focus) => files
                .into_iter()
                .filter(|file| &file.path == focus)
                .collect(),
            None => files,
        }
    }

    /// Whether one diff-tab file card is open (v1
    /// `fileOpen`): a find match unfolds its file, else
    /// the explicit/default rule.
    fn diff_card_open(&self, file: &ChangeRow) -> bool {
        if self.searching()
            && self
                .find_matches()
                .0
                .iter()
                .any(|(path, found)| path == &file.path && found.count > 0)
        {
            return true;
        }
        diff_file_open(
            &self.diff_view.open_overrides,
            &file.path,
            crate::settings::On::from(file.generated),
            crate::settings::On::from(self.diff_settings.default_open),
        )
    }

    /// Load patches for the open diff-tab cards that lack
    /// one (v1 FileDiff effect: open, not binary, not
    /// already loaded). A thread/source move clears the
    /// cache first, as v1 resets on source/path.
    fn queue_diff_patches(&mut self) {
        if self.seeded || self.thread_id.is_empty() || !self.tabs.contains(&Tab::Diff) {
            return;
        }
        let Some(source) = self.source.diff_source(self) else {
            return;
        };
        let key = (self.thread_id.clone(), source.clone());
        if self.diff_view.key.as_ref() != Some(&key) {
            self.diff_view.key = Some(key);
            self.diff_view.patches.clear();
            self.diff_view.show_all.clear();
            self.diff_view.blobs.clear();
            self.diff_view.markdown_source.clear();
        }
        let wanted: Vec<String> = self
            .diff_tab_files()
            .into_iter()
            .filter(|file| !file.binary && self.diff_card_open(file))
            .map(|file| file.path.clone())
            .filter(|path| !self.diff_view.patches.iter().any(|(kept, _)| kept == path))
            .collect();
        for path in wanted {
            self.diff_view
                .patches
                .push((path.clone(), DiffPatchState::Loading));
            self.queue(DockFetch::DiffPatch {
                thread_id: self.thread_id.clone(),
                source: source.clone(),
                path,
            });
        }
        self.queue_diff_blobs();
    }

    /// Load blob previews for open cards that lack one
    /// at the current range (v1 `MarkdownDiff` /
    /// `BinaryDiff` effects): a Markdown card in Preview
    /// reads its document at the after revision (the
    /// last version when deleted), a binary card reads
    /// both sides' meta (the added/deleted side is
    /// missing without a fetch). No range: Markdown
    /// settles unavailable, binary keeps v1's plain
    /// "Binary file changed" line.
    fn queue_diff_blobs(&mut self) {
        let range = self.changes.data().and_then(|data| data.range.clone());
        let files: Vec<ChangeRow> = self
            .diff_tab_files()
            .into_iter()
            .filter(|file| self.diff_card_open(file))
            .cloned()
            .collect();
        for file in files {
            let rich = !file.binary
                && self.diff_settings.rich_markdown
                && preview_kind(&file.path) == Some(PreviewKind::Markdown)
                && !self.diff_view.markdown_source.contains(&file.path);
            if !file.binary && !rich {
                continue;
            }
            let Some((from, to)) = diff_range_for(range.as_ref(), file.repo.as_deref()) else {
                if rich
                    && !self
                        .diff_view
                        .blobs
                        .iter()
                        .any(|entry| entry.path == file.path)
                {
                    self.diff_view.blobs.push(BlobEntry {
                        path: file.path,
                        from: String::new(),
                        to: String::new(),
                        card: BlobCard::Markdown(BlobLoad::Unavailable),
                    });
                }
                continue;
            };
            if self
                .diff_view
                .blobs
                .iter()
                .any(|entry| entry.path == file.path && entry.from == from && entry.to == to)
            {
                continue;
            }
            self.diff_view.blobs.retain(|entry| entry.path != file.path);
            if rich {
                let deleted = file.status == "deleted";
                self.diff_view.blobs.push(BlobEntry {
                    path: file.path.clone(),
                    from: from.clone(),
                    to: to.clone(),
                    card: BlobCard::Markdown(BlobLoad::Loading),
                });
                self.queue(DockFetch::DiffBlob {
                    thread_id: self.thread_id.clone(),
                    path: file.path.clone(),
                    want: BlobWant::Markdown,
                    rev: if deleted { from } else { to },
                    blob_path: if deleted {
                        file.old_path.clone().unwrap_or_else(|| file.path.clone())
                    } else {
                        file.path.clone()
                    },
                    repo: file.repo,
                });
            } else {
                let before = (file.status == "added").then_some(BlobSide::Missing);
                let after = (file.status == "deleted").then_some(BlobSide::Missing);
                self.diff_view.blobs.push(BlobEntry {
                    path: file.path.clone(),
                    from: from.clone(),
                    to: to.clone(),
                    card: BlobCard::Binary {
                        before: before.clone(),
                        after: after.clone(),
                        show_hex: false,
                    },
                });
                if before.is_none() {
                    self.queue(DockFetch::DiffBlob {
                        thread_id: self.thread_id.clone(),
                        path: file.path.clone(),
                        want: BlobWant::BinaryBefore,
                        rev: from,
                        blob_path: file.old_path.clone().unwrap_or_else(|| file.path.clone()),
                        repo: file.repo.clone(),
                    });
                }
                if after.is_none() {
                    self.queue(DockFetch::DiffBlob {
                        thread_id: self.thread_id.clone(),
                        path: file.path.clone(),
                        want: BlobWant::BinaryAfter,
                        rev: to,
                        blob_path: file.path.clone(),
                        repo: file.repo,
                    });
                }
            }
        }
    }

    /// Switch one Markdown card Preview/Source (v1
    /// `markdownView` segmented), loading the document
    /// when Preview first shows.
    fn set_markdown_source(&mut self, path: &str, source: On) {
        if source == On::Yes {
            if !self
                .diff_view
                .markdown_source
                .iter()
                .any(|kept| kept == path)
            {
                self.diff_view.markdown_source.push(path.to_owned());
            }
        } else {
            self.diff_view.markdown_source.retain(|kept| kept != path);
            self.queue_diff_patches();
        }
    }

    /// Toggle one binary card's header hex (v1
    /// `showHex` Inspect/Hide header).
    fn toggle_binary_hex(&mut self, path: &str) {
        for entry in &mut self.diff_view.blobs {
            if entry.path == path
                && let BlobCard::Binary { show_hex, .. } = &mut entry.card
            {
                *show_hex = !*show_hex;
            }
        }
    }

    /// Toggle one diff-tab file card (v1 `toggleFile`),
    /// loading its patch when it opens.
    fn toggle_diff_card(&mut self, path: &str) {
        let generated = self
            .diff_tab_files()
            .into_iter()
            .find(|file| file.path == path)
            .is_some_and(|file| file.generated);
        toggle_diff_file_open(
            &mut self.diff_view.open_overrides,
            path,
            crate::settings::On::from(generated),
            crate::settings::On::from(self.diff_settings.default_open),
        );
        self.queue_diff_patches();
    }

    /// Expand/Collapse every diff-tab file (v1
    /// `setAllDiffFilesOpen` over the visible list).
    fn set_all_diff_cards(&mut self, open: On) {
        let paths: Vec<String> = self
            .diff_tab_files()
            .into_iter()
            .map(|file| file.path.clone())
            .collect();
        set_all_diff_files_open(
            &mut self.diff_view.open_overrides,
            &paths,
            crate::settings::On::from(open == On::Yes),
        );
        self.queue_diff_patches();
    }

    /// A diff-tab line click starts a comment draft; a
    /// second click on the same side extends its range
    /// (v1 FileDiff `pickLine`).
    fn pick_diff_line(&mut self, path: &str, side: Side, line: u64) {
        if line < 1 {
            return;
        }
        let Some(source) = self.source.diff_source(self) else {
            return;
        };
        match &mut self.comment_draft {
            Some(draft) if draft.path == path && draft.side == side => {
                draft.end = TextEdit::new(line.to_string());
            }
            _ => {
                self.comment_draft = Some(Box::new(CommentDraftState {
                    path: path.to_owned(),
                    side,
                    source: source.comment_key(),
                    start: TextEdit::new(line.to_string()),
                    end: TextEdit::new(line.to_string()),
                    text: TextEdit::default(),
                }));
            }
        }
    }

    /// Retry one failed diff-tab patch (v1 ProblemRow
    /// retry reloads that file only).
    fn retry_diff_patch(&mut self, path: &str) {
        self.diff_view.patches.retain(|(kept, _)| kept != path);
        self.queue_diff_patches();
    }

    /// Matches over the visible files only (v1
    /// `findInVisiblePatches`, e98b792) plus the visible
    /// text-file count the cap note bases on.
    fn find_matches(&self) -> (Vec<(String, FindMatch)>, usize) {
        let files = self.visible_files();
        let visible_text = files.iter().filter(|file| !file.binary).count();
        if !self.searching() {
            return (Vec::new(), visible_text);
        }
        let paths: Vec<String> = files.iter().map(|file| file.path.clone()).collect();
        (
            find_in_visible_patches(&self.find_patches, &paths, &self.find_query.text),
            visible_text,
        )
    }

    /// Visible changed-file paths in paint order (live list).
    fn visible_change_paths(&self) -> Vec<String> {
        self.changes
            .data()
            .and_then(|data| data.files.as_ref().ok())
            .map(|files| files.iter().map(|file| file.path.clone()).collect())
            .unwrap_or_default()
    }

    /// Staging applies only where the source describes the
    /// index truthfully (v1: uncommitted/staged, no group).
    fn staging(&self) -> bool {
        !self.seeded && matches!(self.source, Source::Uncommitted | Source::Staged)
    }

    fn click_change(&mut self, path: &str, click: SelectionClick) {
        let order = self.visible_change_paths();
        let (selected, anchor) = next_file_selection(
            &order,
            &self.selected_paths,
            self.selection_anchor.as_deref(),
            path,
            click,
        );
        self.selected_paths = selected;
        self.selection_anchor = Some(anchor);
        self.confirming_batch_discard = false;
    }

    /// Arrow travel over the change list; Shift extends the
    /// range from the anchor (v1 `moveSelectionFocus`).
    /// Returns the path to focus, when focus moves.
    fn move_change_focus(&mut self, path: &str, direction: i32, extend: On) -> Option<String> {
        let order = self.visible_change_paths();
        let index = order.iter().position(|p| p == path)?;
        let target = order
            .get(
                index
                    .saturating_add_signed(direction as isize)
                    .min(order.len() - 1),
            )?
            .clone();
        if target == path {
            return None;
        }
        if extend == On::Yes {
            let anchor = self
                .selection_anchor
                .clone()
                .unwrap_or_else(|| path.to_owned());
            let (selected, anchor) = next_file_selection(
                &order,
                &self.selected_paths,
                Some(&anchor),
                &target,
                SelectionClick::Range,
            );
            self.selected_paths = selected;
            self.selection_anchor = Some(anchor);
            self.confirming_batch_discard = false;
        }
        Some(target)
    }

    /// Why per-file writes pause (v1 `fileBlocked` legs the
    /// dock can see: machine away, git operation for discard;
    /// thread-state legs owed, dock carries no thread status).
    fn file_blocked(&self, verb: FileVerb) -> Option<String> {
        if !self.connected {
            return Some("This machine is away. Git actions pause until it reconnects.".to_owned());
        }
        let git = self.changes.data().and_then(|data| data.git.as_ref().ok());
        staging_blocker(git, verb)
    }

    /// Stage/unstage/discard every path in one daemon call
    /// and refresh once (v1 `actOnFiles`).
    fn act_on_files(&mut self, verb: FileVerb, paths: Vec<String>) {
        if paths.is_empty() || self.seeded || self.thread_id.is_empty() {
            return;
        }
        if self.file_busy.is_some() || self.busy.is_some() {
            // v1 write hold names itself instead of failing
            // silently.
            let running = self.file_busy.map_or("Commit", |verb| verb.label());
            self.notice = Some(format!("{running} is running in this repository."));
            return;
        }
        if let Some(blocked) = self.file_blocked(verb) {
            self.notice = Some(blocked);
            return;
        }
        self.file_busy = Some(verb);
        self.notice = None;
        self.action_error = None;
        self.queue(DockFetch::GitFiles {
            thread_id: self.thread_id.clone(),
            verb,
            paths,
        });
    }

    /// Stage/unstage one hunk fragment (v1 `actOnHunk`):
    /// the uncommitted source stages, the staged source
    /// unstages; the daemon validates the fragment and
    /// applies it to the index only. Busy/blocked is a
    /// silent no-op, as v1 (the control paints disabled).
    fn act_on_hunk(
        &mut self,
        verb: FileVerb,
        path: String,
        patch: String,
        what: String,
        pick: HunkPick,
    ) -> bool {
        if self.seeded || self.thread_id.is_empty() {
            return false;
        }
        if self.file_busy.is_some() || self.busy.is_some() || self.file_blocked(verb).is_some() {
            return false;
        }
        self.file_busy = Some(verb);
        self.action_error = None;
        self.queue(DockFetch::GitHunk {
            thread_id: self.thread_id.clone(),
            verb,
            path,
            patch,
            what,
            line_pick: pick == HunkPick::Lines,
        });
        true
    }

    /// Which way hunks move in this source (v1
    /// `hunkKind`): stage from uncommitted, unstage from
    /// staged; `None` where staging does not apply.
    fn hunk_verb(&self) -> Option<FileVerb> {
        if !self.staging() {
            return None;
        }
        Some(if self.source == Source::Staged {
            FileVerb::Unstage
        } else {
            FileVerb::Stage
        })
    }

    // --- Diff line comments (v1 #105) --------------------

    /// Saved queue from `diff-comments.json` beside the other
    /// app-root prefs (v1 `koko.diff.comments` in the saved
    /// UI state), read once live. Off-shape entries drop in
    /// the parser, never trusted.
    fn load_comments(&mut self) {
        if self.comments_loaded {
            return;
        }
        self.comments_loaded = true;
        let path = crate::bundle::app_root().join("diff-comments.json");
        self.comments_path = Some(path.clone());
        if let Ok(raw) = std::fs::read_to_string(path)
            && let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw)
        {
            self.comment_queue = diff_comments::Queue::from_stored(&value);
        }
    }

    /// Persist the queue after a change (v1 save on every
    /// queue mutation; an empty queue drops the file).
    fn save_comments(&self) {
        let Some(path) = &self.comments_path else {
            return;
        };
        match self.comment_queue.to_stored() {
            Some(value) => {
                if let Some(root) = path.parent()
                    && std::fs::create_dir_all(root).is_ok()
                {
                    drop(std::fs::write(path, value.to_string()));
                }
            }
            None => drop(std::fs::remove_file(path)),
        }
    }

    /// This thread's queued comments (bar + cards read).
    fn queued_comments(&self) -> &[DiffComment] {
        self.comment_queue.comments_for(&self.thread_id)
    }

    /// Queue one file's patch load for comments under the
    /// current source.
    fn queue_comment_patch(&mut self, path: &str) {
        if self.thread_id.is_empty() {
            return;
        }
        let Some(source) = self.source.diff_source(self) else {
            return;
        };
        self.queue(DockFetch::CommentPatch {
            thread_id: self.thread_id.clone(),
            source,
            path: path.to_owned(),
        });
    }

    /// Recheck loads for turn/commit comments whose quoted
    /// added lines a later turn may have changed (v1 bar
    /// effect): one cumulative thread patch per path, once
    /// per changes refresh. A truncated patch proves nothing
    /// and is skipped on apply, as v1.
    fn queue_comment_rechecks(&mut self) {
        if self.thread_id.is_empty() {
            return;
        }
        let mut paths: Vec<String> = Vec::new();
        for comment in self.queued_comments() {
            let historical =
                comment.source.starts_with("turn:") || comment.source.starts_with("commit:");
            if historical
                && !comment.stale
                && comment.side == Side::New
                && !comment.quoted.is_empty()
                && comment.quoted.iter().all(|line| line.kind == LineKind::Add)
                && !self.comment_rechecked.contains(&comment.path)
                && !paths.contains(&comment.path)
            {
                paths.push(comment.path.clone());
            }
        }
        for path in paths {
            self.queue(DockFetch::CommentPatch {
                thread_id: self.thread_id.clone(),
                source: DiffSource::Thread,
                path,
            });
        }
    }

    /// One settled comment patch: cache it for the editor,
    /// revalidate the file's same-source queue, recheck
    /// historical comments against the thread patch, and open
    /// a pending editor start on the first changed line (v1
    /// Comment button). A truncated patch anchors nothing
    /// new and revalidates nothing (v1 skips it).
    fn apply_comment_patch(
        &mut self,
        source: &DiffSource,
        path: &str,
        patch: &str,
        truncated: Truncated,
    ) {
        let whole = truncated == Truncated::No;
        if whole && *source == DiffSource::Thread {
            if self
                .comment_queue
                .recheck_against_thread(&self.thread_id, path, patch)
            {
                self.save_comments();
            }
            if !self.comment_rechecked.iter().any(|kept| kept == path) {
                self.comment_rechecked.push(path.to_owned());
            }
        }
        if self.source.diff_source(self).as_ref() != Some(source) {
            return;
        }
        self.comment_patch_key = Some((self.thread_id.clone(), source.clone()));
        self.comment_patches.retain(|(kept, _)| kept != path);
        self.comment_patches
            .push((path.to_owned(), patch.to_owned()));
        if whole
            && self
                .comment_queue
                .revalidate(&self.thread_id, path, &source.comment_key(), patch)
        {
            self.save_comments();
        }
        if self.comment_pending_start.as_deref() == Some(path) {
            self.comment_pending_start = None;
            self.open_comment_editor(path, patch, source);
        }
    }

    /// Editor on the first changed line (v1 keyboard start);
    /// a patch with no quotable line opens nothing.
    fn open_comment_editor(&mut self, path: &str, patch: &str, source: &DiffSource) {
        let Some((side, line)) = diff_comments::first_changed_line(patch, path) else {
            self.notice = Some("No diff lines in that file to comment on.".to_owned());
            return;
        };
        self.comment_draft = Some(Box::new(CommentDraftState {
            path: path.to_owned(),
            side,
            source: source.comment_key(),
            start: TextEdit::new(line.to_string()),
            end: TextEdit::new(line.to_string()),
            text: TextEdit::default(),
        }));
    }

    /// Comment button under a changed file: quote from the
    /// loaded patch, or load it first and open on settle.
    fn start_comment(&mut self, path: &str) {
        if self.seeded || self.thread_id.is_empty() {
            return;
        }
        let Some(source) = self.source.diff_source(self) else {
            return;
        };
        if let Some((_, patch)) = self
            .comment_patches
            .iter()
            .find(|(kept, _)| kept == path)
            .cloned()
        {
            self.open_comment_editor(path, &patch, &source);
            return;
        }
        self.comment_pending_start = Some(path.to_owned());
        self.queue_comment_patch(path);
    }

    /// The editor's parsed range + quote against the loaded
    /// patch (one line past the cap tells a full quote from
    /// a truncated one, v1 editor).
    fn draft_quote(&self) -> Option<(u32, u32, Vec<diff_comments::QuotedLine>, bool)> {
        let draft = self.comment_draft.as_ref()?;
        let start: u32 = draft.start.text.trim().parse().ok()?;
        let end: u32 = draft.end.text.trim().parse().ok()?;
        if start < 1 || end < 1 {
            return None;
        }
        let patch = self
            .comment_patches
            .iter()
            .find(|(kept, _)| kept == &draft.path)
            .map(|(_, patch)| patch.as_str())?;
        let quoted_all = diff_comments::quote_range(
            patch,
            &draft.path,
            draft.side,
            start,
            end,
            diff_comments::MAX_QUOTED_LINES + 1,
        );
        let truncated = quoted_all.len() > diff_comments::MAX_QUOTED_LINES;
        let mut quoted = quoted_all;
        quoted.truncate(diff_comments::MAX_QUOTED_LINES);
        Some((start, end, quoted, truncated))
    }

    /// Queue the editor's comment; queueing never sends (v1).
    fn submit_comment(&mut self) {
        let Some((start, end, quoted, truncated)) = self.draft_quote() else {
            return;
        };
        let Some(draft) = &self.comment_draft else {
            return;
        };
        let text = draft.text.text.trim().to_owned();
        if text.is_empty() || quoted.is_empty() {
            return;
        }
        let (lo, hi) = if start <= end {
            (start, end)
        } else {
            (end, start)
        };
        let label = diff_comments::diff_comment_label(&draft.path, draft.side, lo, hi);
        self.comment_seq += 1;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let comment = DiffComment {
            id: format!("c{stamp}-{}", self.comment_seq),
            path: draft.path.clone(),
            side: draft.side,
            start_line: lo,
            end_line: hi,
            quoted,
            truncated: truncated.then_some(true),
            text,
            stale: false,
            source: draft.source.clone(),
        };
        if !self.comment_queue.queue(&self.thread_id, comment) {
            self.notice =
                Some("The comment queue is full. Send or remove some comments first.".into());
            return;
        }
        self.save_comments();
        self.comment_draft = None;
        self.notice = Some(format!("Comment queued on {label}"));
        self.queue_comment_rechecks();
    }

    /// Send to composer (v1 bar): the serialized queue for
    /// the draft, queue cleared. The caller seeds the
    /// composer draft; the message itself never sends here.
    fn take_comments_text(&mut self) -> Option<(String, usize)> {
        let comments = self.queued_comments().to_vec();
        if comments.is_empty() {
            return None;
        }
        let text = diff_comments::serialize_diff_comments(&comments);
        self.comment_queue.clear(&self.thread_id);
        self.save_comments();
        self.comment_editing = None;
        Some((text, comments.len()))
    }

    fn pick_source(&mut self, source: Source) {
        if source != self.source {
            self.clear_selection();
            self.confirming_discard = None;
        }
        self.source = source;
        if self.seeded {
            return;
        }
        self.notice = None;
        self.base_picker.base_menu = false;
        self.queue_changes(Refresh::Force);
        if source == Source::Branch {
            self.queue_branches();
        }
        if source == Source::Commit {
            self.queue_history(0, Refresh::Cached);
        }
    }

    fn cycle_turn(&mut self) {
        if self.turns.is_empty() {
            return;
        }
        let next = self
            .turn_index()
            .map_or(0, |index| (index + 1) % self.turns.len());
        self.turn_id = Some(self.turns[next].turn_id.clone());
        self.queue_changes(Refresh::Force);
    }

    /// Base candidates once per project (v1 effect: Branch
    /// source showing and none loaded yet). A failure is
    /// silent in apply(): automatic base still works.
    fn queue_branches(&mut self) {
        if self.seeded || self.project_id.is_empty() || self.base_picker.bases_asked {
            return;
        }
        self.base_picker.bases_asked = true;
        self.queue(DockFetch::Branches {
            project_id: self.project_id.clone(),
        });
    }

    /// Pick a base (v1 `pickBase`): find patches describe
    /// the old diff, so they clear with the re-diff.
    fn pick_base(&mut self, base: Option<String>) {
        self.base_picker.base_menu = false;
        self.base_picker.base_query = TextEdit::default();
        self.base_picker.base_page = 0;
        if base == self.base_picker.branch_base {
            return;
        }
        self.base_picker.branch_base = base;
        self.queue_changes(Refresh::Force);
    }

    /// Read `diff.settings` from the device prefs once,
    /// live only (v1 platform/prefs readPref at store
    /// init; seeded scenes keep the defaults).
    fn load_diff_settings(&mut self) {
        if self.diff_settings_path.is_some() {
            return;
        }
        let path = crate::bundle::app_root().join("device-prefs.json");
        if let Ok(raw) = std::fs::read_to_string(&path)
            && let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw)
        {
            self.diff_settings = DiffSettings::normalize(value.get("diff.settings"));
        }
        self.diff_settings_path = Some(path);
    }

    /// Persist `diff.settings`, preserving sibling prefs
    /// (v1 writePref; temp + rename like settings'
    /// device-pref writer). A dock that never loaded
    /// live writes nothing.
    fn save_diff_settings(&self) {
        let Some(path) = &self.diff_settings_path else {
            return;
        };
        let mut doc = std::fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
            .filter(serde_json::Value::is_object)
            .unwrap_or_else(|| serde_json::json!({}));
        if let Some(obj) = doc.as_object_mut() {
            obj.insert("diff.settings".to_owned(), self.diff_settings.to_stored());
        }
        if let Some(root) = path.parent()
            && std::fs::create_dir_all(root).is_ok()
        {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, doc.to_string()).is_ok() {
                drop(std::fs::rename(&tmp, path));
            }
        }
    }

    /// One display-menu pick on the device settings (v1
    /// setDiffSettings): no-op when unchanged, else apply
    /// + persist immediately.
    fn set_diff_settings(&mut self, next: DiffSettings) {
        if next == self.diff_settings {
            return;
        }
        self.diff_settings = next;
        self.save_diff_settings();
        // Rich Markdown turned on: open cards load their
        // documents now (v1 effect on the setting).
        self.queue_diff_patches();
    }

    /// Onboarding default-layout pick (v1 StyleScene
    /// `setDiffSettings({ layout })`): loads the device
    /// object first so sibling choices survive, then
    /// applies + persists through the same store the
    /// display menu writes.
    pub(crate) fn set_diff_layout_default(&mut self, split: crate::settings::On) {
        if !self.seeded {
            self.load_diff_settings();
        }
        self.set_diff_settings(DiffSettings {
            layout_split: split == crate::settings::On::Yes,
            ..self.diff_settings
        });
    }

    /// Layout row pick (v1 chooseLayout): optimistic
    /// checked row, `threads.update` remembers it on the
    /// thread; a refused write rolls back in `apply`.
    fn choose_diff_layout(&mut self, layout: Option<String>) {
        self.diff_display_open = false;
        if layout == self.diff_layout_choice || self.thread_id.is_empty() {
            self.diff_layout_choice = layout;
            return;
        }
        let prev = self.diff_layout_choice.clone();
        self.diff_layout_choice = layout.clone();
        self.queue(DockFetch::DiffLayout {
            thread_id: self.thread_id.clone(),
            layout,
            prev,
        });
    }

    /// Copy patch row (v1 copyPatch): whole-source patch
    /// load; the verdict + clipboard write land in
    /// `apply`. Disabled with no files, like v1.
    fn copy_patch(&mut self) {
        self.diff_display_open = false;
        if self.diff_copying || self.thread_id.is_empty() {
            return;
        }
        let Some(source) = self.source.diff_source(self) else {
            return;
        };
        self.diff_copying = true;
        self.queue(DockFetch::CopyPatch {
            thread_id: self.thread_id.clone(),
            source,
        });
    }

    fn pick_commit(&mut self, hash: String) {
        self.commit_hash = Some(hash);
        self.queue_changes(Refresh::Force);
    }

    fn git_action(&mut self, action: GitAction) {
        if self.seeded || self.busy.is_some() || self.thread_id.is_empty() {
            return;
        }
        // v1 disables Commit with a clean tree.
        if action == GitAction::Commit
            && self
                .changes
                .data()
                .and_then(|data| data.git.as_ref().ok())
                .is_some_and(|git| git.dirty_files == 0)
        {
            return;
        }
        self.busy = Some(action);
        self.notice = None;
        self.action_error = None;
        self.queue(DockFetch::Git {
            thread_id: self.thread_id.clone(),
            action,
        });
    }

    /// Show `path` in the editor, stashing the outgoing
    /// dirty buffer and restoring this file's draft (v1
    /// buffer keyed by file). Tab membership is the
    /// caller's: `open_file_mode` / `remove_file_tab`.
    fn switch_file(&mut self, path: String) {
        if path != self.file_path {
            self.stash_buffer();
            self.file_preview = preview_kind(&path).is_some();
            self.table_sort = None;
            self.table_page = 0;
            self.table_sel = None;
            self.table_copy_error = None;
            self.file_path = path;
            self.file_find = None;
            self.file_goto = None;
            self.file = Load::Idle;
            self.conflict_read = false;
            self.file_gone = false;
            self.outside_open_pending = None;
            self.outside_opened_for = None;
            self.encoding_menu = false;
            self.confirm_close = false;
            self.close_after_save = false;
            // A stashed draft shows at once; the re-read
            // adopt_read reconciles it with disk.
            self.buffer = self.stash.remove(&self.file_path);
        }
        self.choose(Tab::File);
    }

    /// Kept open (v1 `openDockFile` without preview):
    /// its own tab beside any preview; reopening the
    /// preview file promotes it out of preview.
    fn open_file(&mut self, path: String) {
        self.open_file_mode(path, On::No);
    }

    /// Preview open (Explorer single click): replaces the
    /// clean preview tab in place, else takes a new tab
    /// as the preview (v1 `openDockFile` preview leg; a
    /// dirty preview is never replaced).
    fn open_file_preview(&mut self, path: String) {
        self.open_file_mode(path, On::Yes);
    }

    fn open_file_mode(&mut self, path: String, preview: On) {
        let preview = preview == On::Yes;
        if self.file_tabs.contains(&path) {
            if !preview && self.preview_file.as_deref() == Some(path.as_str()) {
                self.preview_file = None;
            }
        } else if preview
            && let Some(slot) = self
                .preview_file
                .clone()
                .filter(|old| !self.file_dirty_path(old))
                .and_then(|old| self.file_tabs.iter().position(|tab| *tab == old))
        {
            self.file_tabs[slot].clone_from(&path);
            self.preview_file = Some(path.clone());
        } else {
            self.file_tabs.push(path.clone());
            if preview {
                self.preview_file = Some(path.clone());
            }
        }
        self.switch_file(path);
    }

    /// Folds a fresh `files.read` into the buffer (v1
    /// `adoptRead`): a clean buffer follows the disk, a
    /// dirty one keeps its edits and records a conflict,
    /// unless the disk still holds its base text.
    fn adopt_read(&mut self, data: &FileData) {
        if self.buffer.is_none() {
            let buffer = self.buffer_from_read(data);
            self.buffer = Some(buffer);
            return;
        }
        let Some(buffer) = &mut self.buffer else {
            return;
        };
        // A read landing mid-save describes the disk before
        // (or racing) our write; the save settle owns
        // base/version, the next refresh re-reads.
        if buffer.saving {
            return;
        }
        if data.content == buffer.base {
            buffer.version.clone_from(&data.version);
            buffer.encoding.clone_from(&data.encoding);
            buffer.conflict = None;
        } else if !buffer.dirty() || data.content == buffer.edit.text {
            buffer.base.clone_from(&data.content);
            buffer.show_disk_text(&data.content);
            buffer.version.clone_from(&data.version);
            buffer.encoding.clone_from(&data.encoding);
            buffer.conflict = None;
            buffer.convert = None;
            buffer.confirm_reload = false;
            buffer.restored = false;
        } else if buffer.conflict.as_ref().and_then(|c| c.version.as_ref()) != data.version.as_ref()
        {
            buffer.conflict = Some(data.clone());
        }
    }

    /// Save the open buffer (v1 `saveBuffer`): no-op when
    /// clean, saving, conflicted, gone from disk (edits
    /// are kept, never saved over the checkout move), or
    /// when the convert bar is already asking about
    /// exactly this text.
    fn save_file(&mut self, convert: On) {
        let convert = convert == On::Yes;
        if self.seeded || self.project_id.is_empty() || self.file_path.is_empty() {
            return;
        }
        if self.file.data().is_some_and(|data| !data.editable()) {
            return;
        }
        let Some(buffer) = &mut self.buffer else {
            return;
        };
        if !buffer.dirty() || buffer.saving || buffer.conflict.is_some() || self.file_gone {
            return;
        }
        if !convert
            && buffer
                .convert
                .as_ref()
                .is_some_and(|(_, text)| *text == buffer.edit.text)
        {
            return;
        }
        buffer.saving = true;
        buffer.error = None;
        buffer.confirm_reload = false;
        let fetch = DockFetch::FileSave {
            project_id: self.project_id.clone(),
            path: self.file_path.clone(),
            content: buffer.edit.text.clone(),
            expected_version: buffer.version.clone(),
            encoding: buffer.encoding.clone(),
            convert_to_utf8: convert,
        };
        self.queue(fetch);
    }

    /// Conflict bar Overwrite (v1 `overwriteBuffer`): keep
    /// the edits against the newer disk version and save
    /// them over it now.
    fn overwrite_file(&mut self) {
        let Some(buffer) = &mut self.buffer else {
            return;
        };
        let Some(conflict) = buffer.conflict.take() else {
            return;
        };
        buffer.base = conflict.content;
        buffer.version = conflict.version;
        buffer.encoding = conflict.encoding;
        buffer.error = None;
        buffer.confirm_reload = false;
        self.save_file(On::No);
        // The kept copy follows the edits onto the newer
        // disk version at once (v1 `keepMine`).
        self.sync_kept_drafts(0.0, On::Yes);
    }

    /// Conflict bar Reload, second click (v1
    /// `reloadBuffer`): take the disk's text, discarding
    /// the unsaved edits the first click warned about.
    fn reload_file(&mut self) {
        let Some(buffer) = &mut self.buffer else {
            return;
        };
        let Some(conflict) = buffer.conflict.take() else {
            return;
        };
        buffer.base.clone_from(&conflict.content);
        buffer.show_disk_text(&conflict.content);
        buffer.version = conflict.version;
        buffer.encoding = conflict.encoding;
        buffer.convert = None;
        buffer.error = None;
        buffer.confirm_reload = false;
        buffer.restored = false;
        if let Some(data) = self.file.data().cloned() {
            self.file = Load::Ready(FileData {
                content: conflict.content,
                size: conflict.size,
                version: buffer.version.clone(),
                encoding: buffer.encoding.clone(),
                ..data
            });
        }
        // Reload discards for good: the kept copy goes
        // now (v1 `reloadBuffer` clearDraft flush).
        self.sync_kept_drafts(0.0, On::Yes);
    }

    /// Gone bar Reload, second click (v1 Explorer):
    /// discard the kept edits and re-read the path, so
    /// a file still missing lands as the open error and
    /// one that came back opens fresh. The tab stays.
    fn discard_gone_file(&mut self) {
        if !self.file_gone {
            return;
        }
        self.buffer = None;
        self.stash.remove(&self.file_path);
        self.file_gone = false;
        self.queue_file(Refresh::Force);
        // Discarding is final: the kept copy goes now
        // (v1 `discardBuffer`).
        self.sync_kept_drafts(0.0, On::Yes);
    }

    fn tree_press(&mut self, path: String, is_dir: On, index: usize) {
        // A click moves keyboard focus to the row too
        // (v1 `activateRow` setFocus).
        self.tree_focus = index;
        self.activate_tree(&path, is_dir, On::No);
    }

    /// Activate one tree row (v1 Explorer `activate`):
    /// a directory toggles and loads, a file opens —
    /// preview on click, kept on Enter/Space
    /// (`keep=true`); double-click pin and Open in new
    /// tab need click-count / row menu substrate, owed.
    fn activate_tree(&mut self, path: &str, is_dir: On, keep: On) {
        if is_dir == On::Yes {
            self.tree_selected = path.to_owned();
            if let Some(index) = self.expanded.iter().position(|dir| dir == path) {
                self.expanded.remove(index);
            } else {
                self.expanded.push(path.to_owned());
                self.queue_tree(path, Refresh::Cached);
            }
        } else if self.seeded {
            self.tree_selected = path.to_owned();
            if path == "src/payments/webhook.rs" {
                self.choose(Tab::File);
            }
        } else if keep == On::Yes {
            self.tree_selected = path.to_owned();
            self.open_file(path.to_owned());
        } else {
            self.open_file_preview(path.to_owned());
        }
    }

    /// The Explorer rows on screen, in paint order (v1
    /// Explorer `rows`): search hits as flat file rows,
    /// else listings unfolded under expanded dirs with
    /// Loading / Couldn't read / Empty state rows.
    fn tree_entries(&self) -> Vec<TreeEntry> {
        let query = self.file_search.text.trim().to_owned();
        if self.seeded {
            let query = query.to_lowercase();
            return TREE
                .iter()
                .filter(|(path, _, depth, _)| {
                    if query.is_empty() {
                        tree_visible(self, path, *depth)
                    } else {
                        path.to_lowercase().contains(&query)
                    }
                })
                .map(|(path, name, depth, is_dir)| TreeEntry {
                    path: (*path).to_owned(),
                    name: if query.is_empty() { *name } else { *path }.to_owned(),
                    depth: *depth,
                    kind: if *is_dir {
                        TreeKind::Dir
                    } else {
                        TreeKind::File
                    },
                })
                .collect();
        }
        if self.project_id.is_empty() {
            return Vec::new();
        }
        if !query.is_empty() && !self.text_mode() {
            return match self.search.data() {
                Some(paths) if !paths.is_empty() => paths
                    .iter()
                    .map(|path| TreeEntry {
                        path: path.clone(),
                        name: path.clone(),
                        depth: 0,
                        kind: TreeKind::File,
                    })
                    .collect(),
                Some(_) => vec![TreeEntry {
                    path: String::new(),
                    name: "No matching files".to_owned(),
                    depth: 0,
                    kind: TreeKind::State { retry: false },
                }],
                None => Vec::new(),
            };
        }
        let mut out = Vec::new();
        self.collect_tree_entries("", 0, &mut out);
        out
    }

    fn collect_tree_entries(&self, dir: &str, depth: usize, out: &mut Vec<TreeEntry>) {
        let state = |name: &str, retry: bool| TreeEntry {
            path: dir.to_owned(),
            name: name.to_owned(),
            depth,
            kind: TreeKind::State { retry },
        };
        let Some(load) = self.listings.get(dir) else {
            out.push(state("Loading\u{2026}", false));
            return;
        };
        if load.error().is_some() && load.data().is_none() {
            out.push(state("Couldn\u{2019}t read this folder \u{b7} Retry", true));
            return;
        }
        let Some(entries) = load.data() else {
            out.push(state("Loading\u{2026}", false));
            return;
        };
        if entries.is_empty() {
            out.push(state("Empty folder", false));
            return;
        }
        for entry in entries {
            out.push(TreeEntry {
                path: entry.path.clone(),
                name: entry.name.clone(),
                depth,
                kind: if entry.is_dir {
                    TreeKind::Dir
                } else {
                    TreeKind::File
                },
            });
            if entry.is_dir && self.expanded.contains(&entry.path) {
                self.collect_tree_entries(&entry.path, depth + 1, out);
            }
        }
    }

    /// One Explorer tree key (v1 Explorer tree
    /// `onKeyDown`, 4dcaca7): Down/Up step, Page moves
    /// a page (v1 measures the pane; the handler has no
    /// bounds here, so v1's 280px fallback page of 9
    /// rows), Home/End jump, Right expands a closed
    /// directory else steps in, Left collapses an open
    /// one else goes to the parent, Enter/Space
    /// activates kept, and a typed character typeaheads
    /// within 700ms (repeating one character cycles).
    /// Cmd/Ctrl/Alt keys are not the tree's. Returns
    /// the focus row to reveal, or `None` unhandled.
    fn tree_key(&mut self, key: &Key, mods: Mods) -> Option<usize> {
        if mods.cmd || mods.ctrl || mods.alt {
            return None;
        }
        let entries = self.tree_entries();
        let row = entries.get(self.tree_focus.min(entries.len().checked_sub(1)?))?;
        let index = self.tree_focus.min(entries.len() - 1);
        let last = entries.len() - 1;
        let mut next = index;
        match key {
            Key::Down => next = (index + 1).min(last),
            Key::Up => next = index.saturating_sub(1),
            Key::PageDown => next = (index + 9).min(last),
            Key::PageUp => next = index.saturating_sub(9),
            Key::Home => next = 0,
            Key::End => next = last,
            Key::Right => {
                if row.kind == TreeKind::Dir && !self.expanded.contains(&row.path) {
                    let path = row.path.clone();
                    self.activate_tree(&path, On::Yes, On::Yes);
                } else if row.kind == TreeKind::Dir {
                    next = (index + 1).min(last);
                }
            }
            Key::Left => {
                if row.kind == TreeKind::Dir && self.expanded.contains(&row.path) {
                    let path = row.path.clone();
                    self.activate_tree(&path, On::Yes, On::Yes);
                } else if let Some(parent) = entries[..index]
                    .iter()
                    .rposition(|entry| entry.depth < row.depth)
                {
                    next = parent;
                }
            }
            Key::Enter => self.activate_tree_entry(row),
            Key::Text(text) if text == " " => self.activate_tree_entry(row),
            Key::Text(text) if text.chars().count() == 1 => {
                let now = std::time::Instant::now();
                let fresh = self
                    .tree_typeahead_at
                    .is_some_and(|at| now.duration_since(at).as_millis() < 700);
                if !fresh {
                    self.tree_typeahead.clear();
                }
                self.tree_typeahead.push_str(&text.to_lowercase());
                self.tree_typeahead_at = Some(now);
                let value = self.tree_typeahead.clone();
                let repeated = value.chars().all(|c| value.starts_with(c));
                let prefix: &str = if repeated {
                    &value[..value.chars().next().map_or(0, char::len_utf8)]
                } else {
                    &value
                };
                for step in 1..=entries.len() {
                    let at = (index + step) % entries.len();
                    if entries[at].name.to_lowercase().starts_with(prefix) {
                        next = at;
                        break;
                    }
                }
            }
            _ => return None,
        }
        self.tree_focus = next;
        self.tree_keyboard = true;
        Some(next)
    }

    /// Enter/Space on a row (v1 `activate(row, true)`):
    /// an error state row retries its folder, loading
    /// and empty rows do nothing.
    fn activate_tree_entry(&mut self, row: &TreeEntry) {
        match row.kind {
            TreeKind::Dir => self.activate_tree(&row.path.clone(), On::Yes, On::Yes),
            TreeKind::File => self.activate_tree(&row.path.clone(), On::No, On::Yes),
            TreeKind::State { retry: true } => {
                let dir = row.path.clone();
                self.queue_tree(&dir, Refresh::Force);
            }
            TreeKind::State { retry: false } => {}
        }
    }

    fn links_pick(&mut self, kind: Option<usize>, state: Option<usize>) {
        self.links_sort_open = false;
        self.close_link_detail();
        if let Some(kind) = kind {
            self.links_kind = kind;
        }
        if let Some(state) = state {
            self.links_state = state;
        }
        self.queue_links(Refresh::Force);
    }

    fn artifacts_older(&mut self) {
        let Some(before) = self.artifacts_next else {
            return;
        };
        if self.artifacts_busy || self.thread_id.is_empty() {
            return;
        }
        self.artifacts_busy = true;
        self.queue(DockFetch::Artifacts {
            thread_id: self.thread_id.clone(),
            before_seq: Some(before),
        });
    }

    /// Artifact Preview (card verb / Preview file): v1
    /// opens a webview ticket; Rune has no webview, so
    /// this opens the inert HTML preview and records the
    /// origin so its footer can say so and offer the
    /// browser fallback (v1 `artifactFallback.ts` leg).
    fn artifact_preview_open(&mut self, path: String) {
        if self.seeded || path.trim().is_empty() {
            return;
        }
        let path = path.trim().to_owned();
        self.artifact_preview = Some(path.clone());
        self.open_file(path);
    }

    /// Browser fallback for the artifact preview footer:
    /// queue the source file's `file://` URL for the
    /// external opener. No resolvable absolute path (no
    /// local project root) queues nothing.
    fn artifact_open_in_browser(&mut self) {
        let Some(path) = self.artifact_preview.clone() else {
            return;
        };
        if path != self.file_path {
            return;
        }
        self.open_url_pending = artifact_browser_url(&self.project_path, &path);
    }

    fn artifact_publish(&mut self, path: String, url: Option<String>) {
        if self.seeded || self.publish_busy || self.thread_id.is_empty() || path.trim().is_empty() {
            return;
        }
        self.publish_busy = true;
        self.artifacts_notice = None;
        self.artifacts_error = None;
        self.queue(DockFetch::Publish {
            thread_id: self.thread_id.clone(),
            path: path.trim().to_owned(),
            url,
            running: self.thread_busy,
        });
    }

    fn note_new(&mut self) {
        // v1 dock + opens quick capture homed on this
        // project (dock/Notes.tsx `quick`), not an
        // immediately-created empty note.
        self.open_quick();
    }

    fn retry(&mut self, retry: Retry) {
        match retry {
            Retry::Changes => self.queue_changes(Refresh::Explicit),
            Retry::History => self.queue_history(0, Refresh::Force),
            Retry::Tree => {
                self.queue_tree("", Refresh::Explicit);
                for dir in self.expanded.clone() {
                    self.queue_tree(&dir, Refresh::Explicit);
                }
            }
            Retry::Search => {
                let query = self.file_search.text.trim().to_owned();
                self.queue_search(&query);
            }
            Retry::File => self.queue_file(Refresh::Force),
            Retry::FileSave => self.save_file(On::No),
            Retry::Links => self.queue_links(Refresh::Force),
            Retry::LinksMore => self.queue_links_more(),
            Retry::PullDetail => self.queue_pr_detail(),
            Retry::IssueDetail => self.queue_issue_detail(),
            Retry::PullTimeline => {
                if self.pr_timeline.data().is_some() {
                    self.queue_pr_timeline_more();
                } else {
                    self.queue_pr_timeline(1, None);
                }
            }
            Retry::Artifacts => self.queue_artifacts(Refresh::Force),
            Retry::Notes => self.queue_notes(Refresh::Force),
            Retry::ContentSearch => {
                // ErrorLine retry: a fresh run for the
                // same wanted key, at once.
                self.content_run += 1;
                self.content = Some(ContentSearch::default());
                self.content_failed = None;
                self.content_key = self.content_wanted();
                self.queue_content(None);
            }
        }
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
    // 7d6028d refs read 3w on all four rows (r45
    // fixed the two Recent rows; Pinned + Webhook
    // still read 2w, r46).
    when: "3w",
    checklist: None,
}];

const RECENT_NOTES: [Note; 3] = [
    Note {
        title: "Webhook retry budget",
        preview: "Five attempts over two minutes; a lost CAS is a 200, not a retry.",
        when: "3w",
        checklist: Some((2, 3)),
    },
    Note {
        title: "Backfill timings",
        preview: "11 minutes for 2.1M rows at 500 per batch with the 50 ms pause.",
        when: "3w",
        checklist: None,
    },
    Note {
        title: "Conflict counter watch",
        preview: "orders_cas_conflict_total should stay near zero after rollout.",
        when: "3w",
        checklist: None,
    },
];

// --- shared kit pieces (v1 kit geometry) ----------------------

fn accent(t: Tokens) -> Color {
    t.accent()
}

fn accent_fg(t: Tokens) -> Color {
    t.accent_fg()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tone {
    Accent,
    Neutral,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Disabled,
    /// v1 kit Button `variant="ghost" disabled`: the
    /// disabled label ink on no fill at all, where a
    /// disabled filled variant keeps `disabled.bg`.
    GhostDisabled,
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

/// Kit sm button fill. Secondary is a theme-split wash:
/// dark wash 0.05 painted #272726 on the artifact card
/// where the 52d4680 previews ref paints #2c2c2b
/// (alpha 0.075 over the #1b1b1a card); light wash
/// 0.05 already lands on the ref #deddd7. Disabled is
/// wash 0.036 in both themes: dark #1d1d1d exact,
/// light wash 0.05 painted #e6e5df vs ref #e8e8e2.
fn button_fill(kind: ButtonKind, t: Tokens) -> Color {
    match kind {
        ButtonKind::Primary => accent(t),
        ButtonKind::Ghost | ButtonKind::GhostDisabled => Color::TRANSPARENT,
        ButtonKind::Disabled => t.wash(0.036),
        ButtonKind::Secondary => t.wash(if t.dark { 0.075 } else { 0.05 }),
    }
}

/// v1 field fill: light wash, dark #232323 (kit track
/// tone). The artifacts path input hand-rolled wash
/// 0.04 in both themes and painted #1e1e1e dark where
/// the 52d4680 previews ref paints #232323.
fn field_fill(t: Tokens) -> Color {
    if t.dark {
        hue(0x0023_2323)
    } else {
        t.wash(0.04)
    }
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
    let primary = kind == ButtonKind::Primary;
    let disabled = matches!(kind, ButtonKind::Disabled | ButtonKind::GhostDisabled);
    let mut text_el = label(
        text,
        12.0,
        500.0,
        if primary {
            Color::WHITE
        } else if disabled {
            // Dark disabled core ~97 in previews-dark
            // ref; dim 0.35 painted ~106.
            t.dim(if t.dark { 0.31 } else { 0.35 })
        } else if ghost {
            t.dim(0.68)
        } else {
            t.text
        },
    );
    if ghost {
        // v1 kit Button ghost label lights to `text`
        // on hover only (its `fg` reads `hover`, never
        // `focused`), so the group is pointer-only, as
        // the terminal find bar already paints it.
        text_el = text_el.group_color(t.text);
    }
    let mut btn = row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(24.0)
        .items_center()
        .px(8.0)
        .radius(8.0)
        .fill(button_fill(kind, t));
    if !disabled {
        // v1 disabled Button carries no hover/active
        // paint at all; it never reacts.
        btn = btn.hover(t.wash(0.08)).press_fill(t.wash(0.10));
    }
    if ghost {
        btn = btn.hover_group_pointer();
    }
    btn.on_press(on_press).child(text_el)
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
    on_pick: impl Fn(&mut State, usize) + Clone + 'static,
) -> El {
    let neutral = tone == Tone::Neutral;
    let mut track = row()
        .key(key.to_owned())
        .h(24.0)
        .items_center()
        .padding(2.0)
        // Radius 9: ref track corners fuller than 11
        // painted (y430 x746 vs ours x748, 04b022b
        // history); pill area short by ~46px likewise.
        .radius(9.0)
        // v1 kit track: light wash, dark #232323.
        .fill(if t.dark {
            hue(0x0023_2323)
        } else {
            t.wash(0.05)
        });
    for (i, option) in options.iter().enumerate() {
        let active = i == selected;
        let thumb = if neutral {
            if t.dark {
                hue(0x0036_3636)
            } else {
                Color::WHITE
            }
        } else if t.dark {
            // Dark lime tint over the track: ref thumb
            // #444a38 on #232323 (49fe014 history Current
            // pill); alpha 0.20 composites to #474d3a in
            // this renderer, 0.185 lands on the ref fill.
            accent(t).alpha(0.185)
        } else {
            accent(t).alpha(0.12)
        };
        // Neutral thumb casts a soft shadow into the
        // track padding: ref ring #e1e1db / #dbdad5
        // light, #212121 / #1e1e1e dark above/below
        // the white thumb (04b022b pulls); accent
        // thumbs paint no ring (changes/history),
        // ours painted none. Conditional call: a
        // zero-offset shadow still paints its blur.
        let mut segment = row()
            .key(format!("{key}-{i}"))
            .role("button")
            .label((*option).to_owned())
            .a11y_selected(active)
            .h(20.0)
            .items_center()
            .px(pad_x)
            .radius(7.0)
            .fill(if active { thumb } else { Color::TRANSPARENT });
        if active && neutral {
            segment = segment.shadow(1.0, 2.0, Color::BLACK.alpha(0.08));
        }
        let pick = on_pick.clone();
        track = track.child(
            segment
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| pick(s, i))
                .child(label(
                    option,
                    12.0,
                    500.0,
                    if active {
                        if neutral { t.text } else { accent_fg(t) }
                    } else {
                        // Inactive segment ink core ~160
                        // dark / ~110 light in the 6b5042c
                        // history refs; dim 0.54/0.52
                        // painted ~148 / ~124 (r38).
                        t.dim(0.58)
                    },
                )),
        );
    }
    track
}

/// Kit SearchField (v1 `kit/SearchField.tsx` over
/// FieldShell): h28 (md) / h24 (sm), 14 glyph, shell
/// focus/hover paint through `field_shell`, and the
/// 16px clear circle once there is a value. Serves
/// diff find/filter, history, explorer, links, and
/// the branch-base search.
#[expect(
    clippy::too_many_arguments,
    reason = "field paint inputs; a params struct would only rename them"
)]
fn search(
    key: &str,
    edit: &TextEdit,
    label: &str,
    placeholder: &str,
    height: f32,
    focused: On,
    t: Tokens,
    on_edit: impl Fn(&mut State) -> &mut TextEdit + Clone + 'static,
) -> El {
    let small = height < 28.0;
    let shell = crate::field_shell(t, field_fill(t), focused == On::Yes, false);
    let focus_key = key.to_owned();
    let clear_edit = on_edit.clone();
    let clear_key = format!("{key}-input");
    let mut field = row()
        .key(key.to_owned())
        .grow(1.0)
        .shrink()
        .h(height)
        .items_center()
        .gap(6.0)
        // Md pl10: ref files icon/placeholder ink
        // x753/772, pl8 sat both 2px left (04b022b
        // files); sm fields sit exact at pl8
        // (history search is pixel-exact).
        .pl(if small { 8.0 } else { 10.0 })
        // FieldShell paddingRight follows size too:
        // sm 8, md 10 (the clear circle's right inset).
        .pr(if small { 8.0 } else { 10.0 })
        // Radius 7 sm: ref field corners fuller than 9
        // painted (04b022b changes bottom row
        // x744-1254 vs ours x745-1253). Md keeps 9:
        // 8 measured -0.0006 files-dark on clean CI
        // snaps, 7 worse.
        .radius(if small { 7.0 } else { 9.0 })
        .fill(shell.fill)
        .border(shell.edge_width, shell.edge)
        .hover_border(shell.hover_edge)
        .child(icon(&SEARCH, 14.0).color(t.dim(if t.dark { 0.28 } else { 0.34 })))
        .child(
            text_input(edit, font(if small { 12.0 } else { 13.0 }, 400.0))
                .key(format!("{key}-input"))
                .label(label.to_owned())
                .color(t.text)
                .placeholder(
                    placeholder.to_owned(),
                    t.dim(if t.dark { 0.39 } else { 0.41 }),
                )
                .on_edit(on_edit)
                .on_focus_change(move |s: &mut State, focused, _: &mut rune::Tx| {
                    s.dock.note_search_focus(&focus_key, On::from(focused));
                })
                .grow(1.0)
                .shrink(),
        );
    if !edit.text.is_empty() {
        // Kit SearchField clear circle: onChange('')
        // through the caller's own edit path (branch
        // base resets its page), focus stays put.
        field = field.child(
            el().key(format!("{key}-clear"))
                .role("button")
                .label("Clear search")
                .size(16.0, 16.0)
                .radius(8.0)
                .center()
                .fill(t.wash(0.12))
                .hover(t.wash(0.2))
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    *clear_edit(s) = TextEdit::default();
                    tx.focus(&clear_key, false);
                })
                .child(icon(&X, 9.0).color(if t.dark {
                    hue(0x0018_1818)
                } else {
                    Color::WHITE
                })),
        );
    }
    field
}

fn divider(t: Tokens) -> El {
    // mb5: source strip top lands on the changes ref row
    // (divider y421, strip y430).
    el().h(1.0).mx(6.0).mt(4.0).mb(5.0).fill(t.border_light())
}

/// Skeleton lines while a pane reads (v1 `LoadingLines`:
/// 12px bars, same width rhythm).
fn loading_lines(key: &str, t: Tokens) -> El {
    let mut lines = col().key(key.to_owned()).padding(12.0).gap(10.0);
    for width in [62.0_f32, 88.0, 74.0, 93.0, 48.0, 81.0] {
        lines = lines.child(
            row()
                .child(el().h(12.0).radius(6.0).fill(t.wash(0.06)).grow(width))
                .child(el().grow(100.0 - width)),
        );
    }
    lines
}

/// Pane failure line (v1 `ErrorLine`/`ProblemLine` shape):
/// what could not be done, the daemon's words, Try again.
fn error_line(key: &str, action: &str, message: &str, retry: Retry, t: Tokens) -> El {
    col()
        .key(key.to_owned())
        .padding(8.0)
        .gap(6.0)
        .child(label(
            &format!("Couldn\u{2019}t {action}."),
            13.0,
            500.0,
            t.text,
        ))
        .child(label(message, 12.0, 400.0, t.dim(0.62)).wrap())
        .child(row().child(button(
            &format!("{key}-retry"),
            "Try again",
            t,
            ButtonKind::Ghost,
            move |s: &mut State| s.dock.retry(retry),
        )))
}

/// Centred empty state (v1 `DockEmpty`).
fn dock_empty(key: &str, glyph: &'static Icon, title: &str, body: &str, t: Tokens) -> El {
    dock_empty_action(key, glyph, title, body, None, t)
}

/// v1 `DockEmpty` with its optional action: one control
/// centred directly under the body, an extra 8px below
/// it (gap 8 + action marginTop 8).
fn dock_empty_action(
    key: &str,
    glyph: &'static Icon,
    title: &str,
    body: &str,
    action: Option<El>,
    t: Tokens,
) -> El {
    // v1 `DockEmpty` body is optional: an empty body paints
    // no label (and no gap under the title).
    let mut empty = col()
        .key(key.to_owned())
        .grow(1.0)
        .w_full()
        .items_center()
        .center()
        .gap(8.0)
        .px(32.0)
        .child(icon(glyph, 20.0).color(t.dim(0.5)))
        .child(label(title, 13.0, 500.0, t.text));
    if !body.is_empty() {
        empty = empty.child(label(body, 12.0, 400.0, t.dim(0.65)).wrap().center());
    }
    if let Some(action) = action {
        empty = empty.child(action.mt(8.0));
    }
    empty
}

// --- tab strip -------------------------------------------------

/// One strip chip: a panel tab, or one file tab when
/// `file` names its path (v1 document tabs).
fn tab_el(tab: Tab, file: Option<&str>, dock: &Dock, t: Tokens) -> El {
    let active = dock.active == Some(tab) && file.is_none_or(|path| path == dock.file_path);
    let chip_key = file.map_or_else(|| tab.key().to_owned(), |path| format!("file-{path}"));
    let target = file.map_or(TabRef::Panel(tab), |path| TabRef::File(path.to_owned()));
    let name = dock.chip_label(&target);
    let press_file = file.map(str::to_owned);
    let mut content = row()
        .key(format!("dock-tab-{chip_key}"))
        .role("button")
        .label(name.clone())
        .a11y_selected(active)
        .h(28.0)
        .items_center()
        .gap(6.0)
        .pl(8.0)
        .pr(4.0)
        .radius(8.0)
        .hover(t.wash(0.05))
        .on_press(move |s: &mut State| match &press_file {
            Some(path) => s.dock.switch_file(path.clone()),
            None => s.dock.choose(tab),
        })
        .on_secondary_press_local(
            move |s: &mut State, _e: rune::PointerEvent, _tx: &mut rune::Tx| {
                s.dock.open_tab_menu(target.clone());
            },
        )
        .child(el().size(14.0, 14.0).center().child(
            // Kit Tabs icon ink: active text, else
            // textSecondary (v1 kit/Tabs.tsx). Inactive
            // dim 0.58: ref core #9d9d99 dark / #6e6e6c
            // light in the 8b581ff editor refs; the old
            // 0.32/0.38 painted #5f5f5f / #9a9a96 (r19).
            // Light text alpha 0.985: solid stems a step
            // over the LCD-spread ref cores.
            icon(tab.icon(), 14.0).color(if active {
                t.text.alpha(if t.dark { 1.0 } else { 0.985 })
            } else {
                t.dim(0.58)
            }),
        ))
        .child({
            // v1 preview file tab label is italic until the
            // buffer is dirty (49fe014 editor ref tab ink
            // slants; Explorer/Changes stay upright).
            let preview = file.is_some_and(|path| {
                dock.preview_file.as_deref() == Some(path) && !dock.file_dirty_path(path)
            });
            let spans = if preview {
                vec![Span::new(0, name.len()).italic()]
            } else {
                Vec::new()
            };
            // The italic preview label measures narrower
            // in the ref (webhook.rs x880-943) than the
            // upright 13px advance paints it (to x947).
            let size = if preview { 12.5 } else { 13.0 };
            // Preview weight stays 500 (r45 vs 9f61367:
            // 450 snapped to the 500 face, 400 measured
            // +19/+16 label-box fails and shifted the
            // close x left; the italic 500 label's extra
            // ink vs the ref is LCD fringe, not weight).
            rich(name.clone(), spans)
                .font(font(size, 500.0))
                .color(if active {
                    t.text.alpha(if t.dark { 1.0 } else { 0.985 })
                } else {
                    t.dim(0.58)
                })
        });
    if tab == Tab::Changes {
        // Tab stats paint once a diff answered (v1 onStats);
        // seeded scenes carry the reference totals.
        let stats = if dock.seeded {
            Some((
                u64::from(CHANGES.iter().map(|c| c.additions).sum::<u32>()),
                u64::from(CHANGES.iter().map(|c| c.deletions).sum::<u32>()),
            ))
        } else {
            dock.changes
                .data()
                .and_then(|data| data.files.as_ref().ok())
                .map(|files| {
                    (
                        files.iter().map(|f| f.additions).sum::<u64>(),
                        files.iter().map(|f| f.deletions).sum::<u64>(),
                    )
                })
        };
        if let Some((adds, dels)) = stats {
            let (adds_ink, dels_ink) = stat_ink(t);
            content = content
                .child(label(&format!("+{adds}"), 10.0, 400.0, adds_ink))
                .child(label(&format!("\u{2212}{dels}"), 10.0, 400.0, dels_ink));
        }
    }
    let close_file = file.map(str::to_owned);
    content = content.child(
        el().key(format!("dock-tab-close-{chip_key}"))
            .role("button")
            .label(format!("Close {name}"))
            .size(16.0, 16.0)
            .radius(5.0)
            .center()
            .hover(t.wash(0.10))
            .on_press(move |s: &mut State| match &close_file {
                Some(path) => s.dock.close_file(path),
                None => s.dock.close(tab),
            })
            .child(if file.is_some_and(|path| dock.file_dirty_path(path)) {
                // Kit Tabs: dirty dot 6px textSecondary
                // until hover swaps in the close x.
                el().size(6.0, 6.0).radius(3.0).fill(t.dim(0.62))
            } else if active {
                // Kit Tabs: active tab close x, 11px
                // textTertiary.
                el().size(11.0, 11.0)
                    .center()
                    // 12.5px glyph: ref close ink
                    // x955-961 y66-72 (33px), 11px
                    // painted y67-73 (15px).
                    .child(
                        icon(&X, 12.5)
                            .color(t.dim(if t.dark { 0.45 } else { 0.42 }))
                            .mt(-1.0),
                    )
            } else {
                el().size(11.0, 11.0)
            }),
    );
    // Underline under the active tab (04b022b editor
    // ref line x858-963), only when the
    // strip holds more than one tab (single-tab refs
    // paint none). In layout, not absolute: the strip
    // is 47 tall, content 28 at pt 10, line at 43..45
    // via gap 5 (pt9.5 and pt9/gap6 both measured
    // worse dock-wide, r11b/r12).
    let chips = dock.tabs.len() + dock.file_tabs.len().saturating_sub(1);
    let lined = active && chips > 1;
    col()
        .key(format!("dock-tab-wrap-{chip_key}"))
        .h(47.0)
        .pt(10.0)
        .gap(5.0)
        .child(content)
        .child(
            el().key(format!("dock-tab-line-{chip_key}"))
                .h(2.0)
                // ml9/mr6: ref line x858-963, ml10/mr7
                // painted x859-962 (04b022b editor).
                .ml(9.0)
                .mr(6.0)
                .fill(if lined { accent(t) } else { Color::TRANSPARENT }),
        )
}

/// Diff-stat ink measured off the 49fe014 refs (muted
/// green / rose, not the success/danger tokens): tab,
/// change, history and pull rows all paint these hues.
fn stat_ink(t: Tokens) -> (Color, Color) {
    if t.dark {
        (hue(0x002A_B465), hue(0x00EE_2E22))
    } else {
        (hue(0x0016_AA6A), hue(0x00BC_2643))
    }
}

fn tab_strip(dock: &Dock, t: Tokens) -> El {
    let mut strip = row()
        .key("dock-tabs")
        .w_full()
        .h(47.0)
        .items_center()
        .gap(4.0)
        .pl(6.0)
        .pr(7.0)
        .fill(t.content)
        .corners([0.0, 12.0, 0.0, 0.0])
        .border_sides([0.0, 0.0, 1.0, 0.0], t.dim(0.035));
    for tab in &dock.tabs {
        if *tab == Tab::File && !dock.file_tabs.is_empty() {
            for path in &dock.file_tabs {
                strip = strip.child(tab_el(*tab, Some(path), dock, t));
            }
        } else {
            strip = strip.child(tab_el(*tab, None, dock, t));
        }
    }
    // v1 strip: tabs left, add + collapse at the right
    // edge (ink x1214-1257, y62-75 in the refs; core
    // ~160 light / ~119 dark, hence the dim split).
    strip = strip
        .child(el().grow(1.0))
        .child(
            icon_btn(
                "dock-add",
                &PLUS,
                t,
                // Plus ink: Δ8 box simulation over the
                // 6b5042c dock refs (r41) puts the optimum
                // a step over the r40 dim 0.56/0.47 —
                // ink scale 1.05 dark / 1.06 light cuts
                // plus-box fails 18 -> 6 dark, 17 -> 4
                // light per frame.
                t.dim(if t.dark { 0.59 } else { 0.50 }),
                |s| {
                    s.dock.add_open = !s.dock.add_open;
                },
            )
            .mt(-1.0),
        )
        .child(
            icon_btn(
                "dock-collapse",
                &PANEL_R,
                t,
                // Light ink scale 1.04 in the same r41
                // box simulation zeroes panel-box fails
                // (6 -> 0); dark is already optimal.
                t.dim(if t.dark { 0.64 } else { 0.52 }),
                |s| {
                    s.dock.open = false;
                    s.dock.add_open = false;
                },
            )
            .mt(-1.0),
        );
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
    for panel in dock.panels() {
        let open = dock.tabs.contains(&panel);
        menu = menu.child(
            row()
                .key(format!("dock-add-{}", panel.key()))
                .role("button")
                .label(panel.label(dock))
                .h(28.0)
                .items_center()
                .gap(8.0)
                .pl(8.0)
                .pr(8.0)
                .radius(6.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| s.dock.choose(panel))
                .child(icon(panel.icon(), 16.0).color(t.dim(0.62)))
                .child(label(&panel.label(dock), 13.0, 400.0, t.text).grow(1.0))
                .child(if open {
                    label("Open", 12.0, 400.0, t.dim(0.34))
                } else {
                    el().size(0.0, 0.0)
                }),
        );
    }
    menu.absolute(352.0, 50.0)
}

/// Tab-menu row state: disabled rows paint dim and
/// take no press (v1 `MenuItem` disabled).
#[derive(Clone, Copy, PartialEq, Eq)]
enum TabMenuRowState {
    Enabled,
    Disabled,
}

impl From<bool> for TabMenuRowState {
    fn from(disabled: bool) -> Self {
        if disabled {
            Self::Disabled
        } else {
            Self::Enabled
        }
    }
}

/// One tab-menu row (v1 `MenuItem`): h28, disabled rows
/// paint dim and take no press.
fn tab_menu_row(
    key: &str,
    text: &str,
    state: TabMenuRowState,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let disabled = state == TabMenuRowState::Disabled;
    let mut row = row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .px(8.0)
        .radius(6.0)
        .child(label(
            text,
            13.0,
            400.0,
            if disabled { t.dim(0.34) } else { t.text },
        ));
    if !disabled {
        row = row.hover(t.wash(0.05)).on_press(on_press);
    }
    row
}

fn tab_menu_separator(t: Tokens) -> El {
    el().h(1.0).mx(4.0).my(4.0).fill(t.wash(0.08))
}

/// Tab context menu (v1 `DockTabMenu`): Keep open on the
/// preview tab, Rename tab…, Move left/right, then the
/// close family with "saved" wording while any buffer
/// is dirty. Anchored under the strip — Rune dock paint
/// has no window-origin seam for v1's pointer anchor.
/// The rename pick swaps the menu for the dialog below.
fn tab_menu(dock: &Dock, t: Tokens) -> Option<El> {
    let menu = dock.tab_menu.as_ref()?;
    if menu.renaming {
        return Some(rename_tab_dialog(dock, t));
    }
    let target = menu.target.clone();
    let (index, count) = match &target {
        TabRef::Panel(tab) => (
            dock.tabs.iter().position(|held| held == tab)?,
            dock.tabs.len(),
        ),
        TabRef::File(path) => (
            dock.file_tabs.iter().position(|held| held == path)?,
            dock.file_tabs.len(),
        ),
    };
    let saved = dock.any_dirty_tab();
    let mut menu = col()
        .key("dock-tab-menu")
        .w(220.0)
        .padding(6.0)
        .gap(2.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    if let TabRef::File(path) = &target
        && dock.preview_file.as_deref() == Some(path.as_str())
    {
        menu = menu.child(tab_menu_row(
            "dock-tab-menu-keep",
            "Keep open",
            TabMenuRowState::Enabled,
            t,
            |s: &mut State| s.dock.keep_tab_open(),
        ));
    }
    menu = menu
        .child(tab_menu_row(
            "dock-tab-menu-rename",
            "Rename tab\u{2026}",
            TabMenuRowState::Enabled,
            t,
            |s: &mut State| s.dock.begin_tab_rename(),
        ))
        .child(tab_menu_separator(t));
    let left = target.clone();
    menu = menu.child(tab_menu_row(
        "dock-tab-menu-left",
        "Move left",
        (index == 0).into(),
        t,
        move |s: &mut State| s.dock.move_tab(&left, -1),
    ));
    let right = target.clone();
    menu = menu
        .child(tab_menu_row(
            "dock-tab-menu-right",
            "Move right",
            (index + 1 >= count).into(),
            t,
            move |s: &mut State| s.dock.move_tab(&right, 1),
        ))
        .child(tab_menu_separator(t));
    let close = target.clone();
    menu = menu.child(tab_menu_row(
        "dock-tab-menu-close",
        "Close tab",
        TabMenuRowState::Enabled,
        t,
        move |s: &mut State| {
            s.dock.tab_menu = None;
            match &close {
                TabRef::Panel(tab) => s.dock.close(*tab),
                TabRef::File(path) => s.dock.close_file(path),
            }
        },
    ));
    let others = target.clone();
    menu = menu.child(tab_menu_row(
        "dock-tab-menu-others",
        if saved {
            "Close other saved tabs"
        } else {
            "Close others"
        },
        (count == 1 && dock.tabs.len() <= 1).into(),
        t,
        move |s: &mut State| s.dock.bulk_close_tabs(BulkClose::Others(&others)),
    ));
    let after = target.clone();
    // Anything at all to the right in strip order: for a
    // file chip, later file chips or panels past the File
    // slot; for a panel, later strip entries.
    let has_right = match &target {
        TabRef::Panel(_) => index + 1 < count,
        TabRef::File(_) => {
            index + 1 < count
                || dock
                    .tabs
                    .iter()
                    .position(|tab| *tab == Tab::File)
                    .is_some_and(|slot| slot + 1 < dock.tabs.len())
        }
    };
    menu = menu
        .child(tab_menu_row(
            "dock-tab-menu-after",
            if saved {
                "Close saved tabs to the right"
            } else {
                "Close tabs to the right"
            },
            (!has_right).into(),
            t,
            move |s: &mut State| s.dock.bulk_close_tabs(BulkClose::Right(&after)),
        ))
        .child(tab_menu_row(
            "dock-tab-menu-all",
            if saved {
                "Close all saved tabs"
            } else {
                "Close all"
            },
            TabMenuRowState::Enabled,
            t,
            |s: &mut State| s.dock.bulk_close_tabs(BulkClose::All),
        ));
    Some(menu.absolute(8.0, 50.0))
}

/// Rename tab dialog (v1 `dock-rename` AlertDialog,
/// width 360): Tab name field, Enter or Save commits,
/// Cancel dismisses without touching the label.
fn rename_tab_dialog(dock: &Dock, t: Tokens) -> El {
    let edit = &dock.tab_rename;
    col()
        .key("dock-rename")
        .w(360.0)
        .padding(16.0)
        .gap(12.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
        .child(label("Rename tab", 14.0, 600.0, t.text))
        .child(label("Tab name", 12.0, 500.0, t.dim(0.62)))
        .child(
            row()
                .h(28.0)
                .items_center()
                .px(8.0)
                .radius(7.0)
                .fill(field_fill(t))
                .child(
                    text_input(edit, font(13.0, 400.0))
                        .key("dock-tab-name")
                        .label("Tab name")
                        .color(t.text)
                        .on_edit(|s: &mut State| &mut s.dock.tab_rename)
                        .on_submit(|s: &mut State, _tx: &mut rune::Tx| {
                            s.dock.commit_tab_rename();
                        })
                        .grow(1.0)
                        .shrink(),
                ),
        )
        .child(
            row()
                .gap(8.0)
                .child(el().grow(1.0))
                .child(button(
                    "dock-rename-cancel",
                    "Cancel",
                    t,
                    ButtonKind::Secondary,
                    |s: &mut State| s.dock.tab_menu = None,
                ))
                .child(button(
                    "dock-rename-save",
                    "Save",
                    t,
                    ButtonKind::Primary,
                    |s: &mut State| s.dock.commit_tab_rename(),
                )),
        )
        .absolute(89.0, 180.0)
}

/// NoPanels empty state (kit Empty + panel quick actions).
fn empty_pane(dock: &Dock, t: Tokens) -> El {
    let mut chips = row()
        .key("dock-empty-chips")
        .w_full()
        .center()
        .gap(6.0)
        .px(24.0);
    for panel in dock.panels() {
        chips = chips.child(
            row()
                .key(format!("dock-empty-{}", panel.key()))
                .role("button")
                .label(panel.label(dock))
                .h(28.0)
                .items_center()
                .gap(6.0)
                .px(10.0)
                .radius(14.0)
                .fill(t.wash(0.045))
                .hover(t.wash(0.075))
                .on_press(move |s: &mut State| s.dock.choose(panel))
                .child(icon(panel.icon(), 16.0).color(t.dim(0.62)))
                .child(label(&panel.label(dock), 13.0, 400.0, t.dim(0.9))),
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
        .child(icon(&PANEL_R, 20.0).color(t.dim(0.61)))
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

// Light primary ink at alpha 0.98 in env/change/commit
// rows: hinted solid stems sit a step over v1's
// LCD-spread cores on light (measured r19, history
// +0.05 / changes +0.02); dark keeps solid text
// (alpha there measured sharply worse).

fn env_row(
    key: &str,
    glyph: &'static Icon,
    text: &str,
    trailing: Option<&str>,
    t: Tokens,
    action: Option<GitAction>,
) -> El {
    let mut row_ = row()
        .key(key.to_owned())
        .h(29.0)
        .items_center()
        .gap(8.0)
        .pl(8.0)
        .pr(10.0)
        .radius(8.0)
        .hover(t.wash(0.08))
        .child(
            el().size(16.0, 16.0)
                .mt(-0.5)
                .center()
                .child(icon(glyph, 16.0).color(t.text.alpha(if t.dark { 1.0 } else { 0.98 }))),
        )
        .child(
            label(
                text,
                14.0,
                400.0,
                t.text.alpha(if t.dark { 1.0 } else { 0.98 }),
            )
            .h(21.0)
            .pt(1.5)
            .grow(1.0)
            .shrink()
            .truncate(),
        );
    if let Some(trailing) = trailing.filter(|text| !text.is_empty()) {
        row_ = row_.child(label(
            trailing,
            14.0,
            400.0,
            t.dim(if t.dark { 0.56 } else { 0.575 }),
        ));
    }
    if let Some(action) = action {
        row_ = row_
            .role("button")
            .label(text.to_owned())
            .on_press(move |s: &mut State| s.dock.git_action(action));
    }
    row_
}

fn section_label(text: &str, size: f32, t: Tokens) -> El {
    // v1: Environment 14/21 pt2 pb2; Repository / Pull
    // request 13/19.5 pt4 pb4 (Diff.tsx). Explicit height
    // carries the line box Rune's label would otherwise
    // shrink, which drifted every row below by 1-2px.
    // Section ink is faint: core #bcbcb7 on light.
    // Ink sits 2px below the label box top in the refs
    // (Environment y106-115, Repository y291-301).
    let (height, top) = if size > 13.5 {
        (25.0, 4.0)
    } else {
        (27.5, 6.0)
    };
    label(text, size, 400.0, t.dim(if t.dark { 0.21 } else { 0.23 }))
        .h(height)
        .pl(8.0)
        .pt(top)
}

/// Environment section rows below the project row, folded
/// from `git.status` (live) or the reference seed.
pub struct EnvView {
    pub branch: String,
    pub branch_trailing: String,
    pub dirty: Option<u64>,
    /// v1 Commit subline when only part of the tree is
    /// staged: "1 staged only, unstaged stays".
    commit_sub: Option<String>,
    push_trailing: Option<String>,
    pub repo: Option<String>,
    pub pull_request: Option<String>,
}

/// v1 Environment Commit subline: shown only when a commit
/// would take the staged subset and leave unstaged work.
fn commit_subline(staged: Option<u64>, unstaged: Option<u64>) -> Option<String> {
    match (staged, unstaged) {
        (Some(staged), Some(unstaged)) if staged > 0 && unstaged > 0 => {
            Some(format!("{staged} staged only, unstaged stays"))
        }
        _ => None,
    }
}

fn seeded_env() -> EnvView {
    EnvView {
        branch: "main".into(),
        branch_trailing: "\u{2191}1".into(),
        dirty: Some(3),
        commit_sub: commit_subline(Some(1), Some(2)),
        push_trailing: Some("\u{2191}1".into()),
        repo: Some("efrizalde/alpha-service".into()),
        pull_request: None,
    }
}

fn live_env(git: &GitRow) -> Option<EnvView> {
    if !git.is_git {
        return None;
    }
    let mut trailing = String::new();
    if git.ahead > 0 {
        trailing.push_str(&format!("\u{2191}{}", git.ahead));
    }
    if git.behind > 0 {
        if !trailing.is_empty() {
            trailing.push(' ');
        }
        trailing.push_str(&format!("\u{2193}{}", git.behind));
    }
    Some(EnvView {
        branch: git.branch.clone().unwrap_or_else(|| "detached".into()),
        branch_trailing: trailing,
        dirty: (git.dirty_files > 0).then_some(git.dirty_files),
        commit_sub: commit_subline(git.staged_files, git.unstaged_files),
        push_trailing: git.remote.as_ref().map(|_| {
            if git.ahead > 0 {
                format!("\u{2191}{}", git.ahead)
            } else {
                String::new()
            }
        }),
        repo: git.remote_url.as_deref().map(repo_label),
        pull_request: git
            .pull_request
            .as_ref()
            .map(|(number, title, _)| format!("#{number} {title}")),
    })
}

fn env_section(dock: &Dock, env: Option<EnvView>, t: Tokens) -> El {
    let project = if dock.project_name.is_empty() {
        "Local"
    } else {
        &dock.project_name
    };
    let mut section = col()
        .key("dock-environment")
        .w_full()
        .gap(2.0)
        .padding(6.0)
        .child(section_label("Environment", 14.0, t))
        .child(env_row(
            "env-project",
            &MONITOR,
            project,
            Some("Local"),
            t,
            None,
        ));
    if let Some(env) = env {
        let live = !dock.seeded;
        let busy_label = |action: GitAction, idle: &str, busy: &str| {
            if dock.busy == Some(action) {
                busy.to_owned()
            } else {
                idle.to_owned()
            }
        };
        section = section
            .child(env_row(
                "env-branch",
                &BRANCH,
                &env.branch,
                Some(&env.branch_trailing),
                t,
                None,
            ))
            .child(env_row(
                "dock-commit",
                &COMMIT,
                &busy_label(GitAction::Commit, "Commit", "Committing\u{2026}"),
                env.dirty.map(|dirty| dirty.to_string()).as_deref(),
                t,
                live.then_some(GitAction::Commit),
            ));
        if let Some(sub) = &env.commit_sub {
            section = section.child(
                label(sub, 12.0, 400.0, t.dim(if t.dark { 0.31 } else { 0.38 }))
                    .h(21.0)
                    // pt2: ref detail ink y221, pt3 sat y222.
                    .pt(2.0)
                    .pl(32.0)
                    .mt(-2.0),
            );
        }
        if let Some(push_trailing) = &env.push_trailing {
            section = section.child(env_row(
                "dock-push",
                &ARROW_UP,
                &busy_label(GitAction::Push, "Push", "Pushing\u{2026}"),
                Some(push_trailing),
                t,
                live.then_some(GitAction::Push),
            ));
        }
        if let Some(repo) = &env.repo {
            section = section
                .child(el().h(1.0).my(4.0).fill(t.border_light()))
                .child(section_label("Repository", 13.0, t))
                .child(env_row("env-repo", &BOOK, repo, None, t, None));
        }
        section = section
            .child(el().h(1.0).mt(3.0).mb(4.0).fill(t.border_light()))
            .child(section_label("Pull request", 13.0, t));
        section = match &env.pull_request {
            Some(pr) => section.child(env_row("dock-pr", &PR, pr, None, t, None)),
            None => section.child(env_row(
                "dock-create-pr",
                &PR,
                &busy_label(
                    GitAction::CreatePr,
                    "Create pull request",
                    "Creating\u{2026}",
                ),
                None,
                t,
                live.then_some(GitAction::CreatePr),
            )),
        };
    }
    section
}

/// One changed file in the dock (v1 `ChangeRow`): plain
/// click opens it and keeps a one-file selection as the
/// range anchor; where staging applies, Cmd/Ctrl-click
/// toggles, Shift-click takes the range, Ctrl+Space toggles,
/// Shift+Space/Shift+arrows take the range, plain arrows
/// travel. Selected rows paint the accent tint, no border.
fn change_row(
    path: &str,
    additions: u64,
    deletions: u64,
    generated: On,
    selected: On,
    staging: On,
    t: Tokens,
) -> El {
    let generated = generated == On::Yes;
    let selected = selected == On::Yes;
    let staging = staging == On::Yes;
    let (name, folder) = match path.rsplit_once('/') {
        Some((folder, name)) => (name, folder),
        None => (path, ""),
    };
    let owned = path.to_owned();
    let mut row_ = row()
        .key(format!("dock-change-{path}"))
        .role("button")
        .label(path.to_owned())
        .a11y_selected(staging && selected)
        .h(30.0)
        .items_center()
        .gap(8.0)
        .mx(6.0)
        .px(8.0)
        .radius(6.0)
        .fill(if selected {
            t.accent().alpha(if t.dark { 0.16 } else { 0.11 })
        } else {
            Color::TRANSPARENT
        })
        .hover(if selected {
            Color::TRANSPARENT
        } else {
            t.wash(0.08)
        })
        .on_press(move |s: &mut State| {
            if s.dock.seeded {
                s.dock.choose(Tab::File);
            } else {
                if s.dock.staging() {
                    s.dock.click_change(&owned, SelectionClick::Plain);
                }
                // v1 ChangeRow: one click opens the file's
                // diff as the preview tab, not the editor.
                s.dock.open_diff(Some(owned.clone()));
            }
        });
    if staging {
        let (range_path, toggle_path, ctrl_path, key_path) = (
            path.to_owned(),
            path.to_owned(),
            path.to_owned(),
            path.to_owned(),
        );
        row_ = row_
            .focusable(true)
            .on_press_with(Mods::SHIFT, move |s: &mut State| {
                s.dock.click_change(&range_path, SelectionClick::Range);
            })
            .on_press_with(Mods::CMD, move |s: &mut State| {
                s.dock.click_change(&toggle_path, SelectionClick::Toggle);
            })
            .on_press_with(Mods::CTRL, move |s: &mut State| {
                s.dock.click_change(&ctrl_path, SelectionClick::Toggle);
            })
            .on_key_preview(move |s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx| {
                let space = ev.key == Key::Text(" ".into()) || ev.is_command(' ');
                match &ev.key {
                    Key::Down | Key::Up => {
                        let direction = if ev.key == Key::Down { 1 } else { -1 };
                        if let Some(target) =
                            s.dock
                                .move_change_focus(&key_path, direction, ev.mods.shift.into())
                        {
                            tx.focus(format!("dock-change-{target}"), true);
                        }
                        true
                    }
                    _ if space && (ev.mods.ctrl || ev.mods.cmd) => {
                        s.dock.click_change(&key_path, SelectionClick::Toggle);
                        true
                    }
                    _ if (space || ev.key == Key::Enter) && ev.mods.shift => {
                        s.dock.click_change(&key_path, SelectionClick::Range);
                        true
                    }
                    _ => false,
                }
            });
    }
    let mut row_ = row_
        .child({
            // Registry mark + colour (00aa03d), 14px.
            let (glyph, color) = crate::file_icons::paint_for_path(path, t);
            icon(glyph, 14.0).color(color)
        })
        .child(
            label(
                name,
                13.0,
                400.0,
                t.text.alpha(if t.dark { 1.0 } else { 0.98 }),
            )
            .shrink()
            .truncate(),
        );
    if !folder.is_empty() {
        row_ = row_.child(
            // ml1: folder ink sits 1px left of the ref
            // at gap 8 alone (src/payments x846-921 vs
            // ref x847-922 in the 9f61367 changes refs).
            label(folder, 12.0, 400.0, t.dim(if t.dark { 0.32 } else { 0.34 }))
                .ml(1.0)
                .shrink()
                .truncate(),
        );
    }
    if generated {
        row_ = row_.child(
            row()
                .items_center()
                .ml(1.0)
                .px(6.0)
                .radius(10.0)
                // Ref chip fill #e9e8e2 light / #171717
                // dark (8b581ff changes); wash 0.05 painted
                // #e6e5df / #212121, the dark pill a step
                // too visible against the card.
                .fill(if t.dark {
                    hue(0x0017_1717)
                } else {
                    hue(0x00E9_E8E2)
                })
                .child(
                    label(
                        "generated",
                        10.0,
                        400.0,
                        t.dim(if t.dark { 0.60 } else { 0.62 }),
                    )
                    .h(16.0),
                ),
        );
    }
    row_ = row_.child(el().grow(1.0));
    if additions > 0 {
        row_ = row_.child(label(&format!("+{additions}"), 11.0, 400.0, stat_ink(t).0));
    }
    if deletions > 0 {
        row_ = row_.child(label(
            &format!("\u{2212}{deletions}"),
            11.0,
            400.0,
            stat_ink(t).1,
        ));
    }
    row_
}

/// Kit sm ghost/danger/destructive button for file writes
/// (v1 `Button size="sm"`): h24, padX 8, 12px, radius 8.
/// Disabled paints dim and presses nothing.
#[derive(Clone, Copy, PartialEq, Eq)]
enum VerbKind {
    Ghost,
    Danger,
    Destructive,
    Disabled,
}

fn verb_button(
    key: String,
    text: &str,
    t: Tokens,
    kind: VerbKind,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    verb_button_labelled(key, text, text.to_owned(), t, kind, on_press)
}

/// `verb_button` with a spoken label wider than its
/// text (v1 hunk control: "Stage hunk" paints,
/// "Stage hunk 1 in path" speaks).
fn verb_button_labelled(
    key: String,
    text: &str,
    a11y: String,
    t: Tokens,
    kind: VerbKind,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let mut row_ = row()
        .key(key)
        .role("button")
        .label(a11y)
        .h(24.0)
        .items_center()
        .px(8.0)
        .radius(8.0)
        .fill(if kind == VerbKind::Destructive {
            t.red
        } else {
            Color::TRANSPARENT
        })
        .hover(t.wash(0.08))
        .child(label(
            text,
            12.0,
            500.0,
            match kind {
                VerbKind::Ghost => t.dim(0.68),
                VerbKind::Danger => t.red,
                VerbKind::Destructive => Color::WHITE,
                VerbKind::Disabled => t.dim(0.35),
            },
        ));
    if kind != VerbKind::Disabled {
        row_ = row_.on_press(on_press);
    }
    row_
}

/// Stage / Unstage / Discard for one file, discard
/// confirmation naming what is lost (v1 `FileGitActionRow`:
/// padL 10 padR 6 padY 4, state label 11 tertiary, gap 4;
/// confirming pad 10/6, gap 6, warning 12).
fn file_action_row(dock: &Dock, status: &GitFileStatus, in_card: On, t: Tokens) -> El {
    // Changes list rows sit in a 6px gutter; the diff
    // card already carries its own padding (v1 mounts
    // the same row in both, margin only in the list).
    let margin = if in_card == On::Yes { 0.0 } else { 6.0 };
    let path = status.path.clone();
    let busy = dock.file_busy.is_some() || dock.busy.is_some();
    let blocked = dock.file_blocked(FileVerb::Stage);
    let discard_blocked = dock.file_blocked(FileVerb::Discard);
    if dock.confirming_discard.as_deref() == Some(path.as_str()) {
        let mut col_ = col()
            .key(format!("discard-confirm-{path}"))
            .gap(6.0)
            .mx(margin)
            .pl(10.0)
            .pr(10.0)
            .py(6.0)
            .child(label(&discard_warning(status), 12.0, 400.0, t.text).wrap());
        if let Some(reason) = blocked.as_ref().or(discard_blocked.as_ref()) {
            col_ = col_.child(label(reason, 11.0, 400.0, t.dim(0.62)).wrap());
        }
        let discard_path = path.clone();
        return col_.child(
            row()
                .justify_end()
                .gap(4.0)
                .child(verb_button(
                    format!("discard-cancel-{path}"),
                    "Cancel",
                    t,
                    if busy {
                        VerbKind::Disabled
                    } else {
                        VerbKind::Ghost
                    },
                    |s: &mut State| s.dock.confirming_discard = None,
                ))
                .child(verb_button(
                    format!("discard-yes-{path}"),
                    if status.untracked {
                        "Delete"
                    } else {
                        "Discard"
                    },
                    t,
                    if busy || discard_blocked.is_some() {
                        VerbKind::Disabled
                    } else {
                        VerbKind::Destructive
                    },
                    move |s: &mut State| {
                        s.dock
                            .act_on_files(FileVerb::Discard, vec![discard_path.clone()]);
                    },
                )),
        );
    }
    let state = blocked
        .as_deref()
        .or(discard_blocked.as_deref())
        .map(str::to_owned)
        .unwrap_or_else(|| {
            if status.conflicted {
                "Conflicted"
            } else if status.untracked {
                "Untracked"
            } else if status.staged && status.unstaged {
                "Staged + unstaged"
            } else if status.staged {
                "Staged"
            } else {
                "Unstaged"
            }
            .to_owned()
        });
    let mut row_ = row()
        .key(format!("file-actions-{path}"))
        .items_center()
        .gap(4.0)
        .mx(margin)
        .pl(10.0)
        .pr(6.0)
        .py(4.0)
        .child(
            label(&state, 11.0, 400.0, t.dim(0.34))
                .grow(1.0)
                .shrink()
                .truncate(),
        );
    if status.unstaged || status.untracked {
        let stage_path = path.clone();
        row_ = row_.child(verb_button(
            format!("stage-{path}"),
            "Stage",
            t,
            if busy || blocked.is_some() {
                VerbKind::Disabled
            } else {
                VerbKind::Ghost
            },
            move |s: &mut State| {
                s.dock
                    .act_on_files(FileVerb::Stage, vec![stage_path.clone()])
            },
        ));
    }
    if status.staged {
        let unstage_path = path.clone();
        row_ = row_.child(verb_button(
            format!("unstage-{path}"),
            "Unstage",
            t,
            if busy || blocked.is_some() {
                VerbKind::Disabled
            } else {
                VerbKind::Ghost
            },
            move |s: &mut State| {
                s.dock
                    .act_on_files(FileVerb::Unstage, vec![unstage_path.clone()]);
            },
        ));
    }
    row_.child(verb_button(
        format!("discard-{path}"),
        "Discard",
        t,
        if busy || discard_blocked.is_some() {
            VerbKind::Disabled
        } else {
            VerbKind::Danger
        },
        move |s: &mut State| s.dock.confirming_discard = Some(path.clone()),
    ))
}

/// The multi-selection bar (v1 `changes-selection-bar`):
/// count + subset-named verbs + Clear, wrapping in a narrow
/// dock; discard confirmation names the count and any
/// untracked files that will be deleted. Margin 6/4, pad
/// 8/6/6, radius 6, secondary fill, gap 4.
fn selection_bar(
    dock: &Dock,
    statuses: &[Option<&GitFileStatus>],
    selected: usize,
    t: Tokens,
) -> El {
    let busy = dock.file_busy.is_some() || dock.busy.is_some();
    let file_blocked = dock.file_blocked(FileVerb::Stage);
    let discard_blocked = dock.file_blocked(FileVerb::Discard);
    let git = dock.changes.data().and_then(|data| data.git.as_ref().ok());
    // Blocker line scopes to the verbs it blocks and drops
    // when the Commit row already names the same cause.
    let shown_above = git
        .filter(|git| git.is_git)
        .and_then(|_| git_write_blocker(git));
    let bar_blocker = selection_blocker_line(
        file_blocked.as_deref(),
        if file_blocked.is_some() {
            None
        } else {
            discard_blocked.as_deref()
        },
        shown_above.as_deref(),
    );
    let mut bar = col()
        .key("changes-selection-bar")
        .gap(4.0)
        .mx(6.0)
        .mb(4.0)
        .pl(8.0)
        .pr(6.0)
        .py(6.0)
        .radius(6.0)
        .fill(t.wash(0.05));
    let discard_statuses: Vec<GitFileStatus> = statuses
        .iter()
        .filter_map(|s| s.map(Clone::clone))
        .collect();
    let discard_paths = selected_batch_paths(statuses, FileVerb::Discard);
    if dock.confirming_batch_discard {
        bar = bar.child(
            label(
                &discard_batch_warning(&discard_statuses),
                12.0,
                400.0,
                t.text,
            )
            .wrap(),
        );
        if let Some(reason) = &bar_blocker {
            bar = bar.child(label(reason, 11.0, 400.0, t.dim(0.62)).wrap());
        }
        let verb = if discard_statuses.iter().all(|s| s.untracked) {
            "Delete"
        } else {
            "Discard"
        };
        let label_text = batch_verb_label(verb, discard_paths.len(), selected);
        return bar.child(
            row()
                .justify_end()
                .gap(4.0)
                .child(verb_button(
                    "changes-discard-selected-cancel".into(),
                    "Cancel",
                    t,
                    if busy {
                        VerbKind::Disabled
                    } else {
                        VerbKind::Ghost
                    },
                    |s: &mut State| s.dock.confirming_batch_discard = false,
                ))
                .child(verb_button(
                    "changes-discard-selected-yes".into(),
                    &label_text,
                    t,
                    if busy || discard_blocked.is_some() {
                        VerbKind::Disabled
                    } else {
                        VerbKind::Destructive
                    },
                    move |s: &mut State| {
                        s.dock
                            .act_on_files(FileVerb::Discard, discard_paths.clone());
                    },
                )),
        );
    }
    let stage_paths = selected_batch_paths(statuses, FileVerb::Stage);
    let unstage_paths = selected_batch_paths(statuses, FileVerb::Unstage);
    let mut row_ = row()
        .items_center()
        .gap(4.0)
        .flex_wrap()
        .child(label(&format!("{selected} selected"), 12.0, 400.0, t.text).grow(1.0));
    if !stage_paths.is_empty() {
        let text = batch_verb_label("Stage", stage_paths.len(), selected);
        row_ = row_.child(verb_button(
            "changes-stage-selected".into(),
            &text,
            t,
            if busy || file_blocked.is_some() {
                VerbKind::Disabled
            } else {
                VerbKind::Ghost
            },
            move |s: &mut State| s.dock.act_on_files(FileVerb::Stage, stage_paths.clone()),
        ));
    }
    if !unstage_paths.is_empty() {
        let text = batch_verb_label("Unstage", unstage_paths.len(), selected);
        row_ = row_.child(verb_button(
            "changes-unstage-selected".into(),
            &text,
            t,
            if busy || file_blocked.is_some() {
                VerbKind::Disabled
            } else {
                VerbKind::Ghost
            },
            move |s: &mut State| {
                s.dock
                    .act_on_files(FileVerb::Unstage, unstage_paths.clone())
            },
        ));
    }
    let discard_text = batch_verb_label("Discard", discard_paths.len(), selected);
    row_ = row_
        .child(verb_button(
            "changes-discard-selected".into(),
            &discard_text,
            t,
            if busy || discard_blocked.is_some() {
                VerbKind::Disabled
            } else {
                VerbKind::Danger
            },
            |s: &mut State| s.dock.confirming_batch_discard = true,
        ))
        .child(verb_button(
            "changes-clear-selection".into(),
            "Clear",
            t,
            if busy {
                VerbKind::Disabled
            } else {
                VerbKind::Ghost
            },
            |s: &mut State| s.dock.clear_selection(),
        ));
    bar = bar.child(row_);
    if let Some(reason) = &bar_blocker {
        bar = bar.child(label(reason, 11.0, 400.0, t.dim(0.62)).wrap());
    }
    bar
}

fn files_header(
    title: &str,
    additions: u64,
    deletions: u64,
    first: Option<String>,
    commit: On,
    t: Tokens,
) -> El {
    let commit = commit == On::Yes;
    row()
        .h(38.0)
        .items_center()
        .gap(6.0)
        // pb2: header ink sat 1px under the refs
        // (changes y522 vs 521, history y794 vs 793).
        .pb(2.0)
        .pl(14.0)
        .pr(8.0)
        .child(icon(&PENCIL, 14.0).color(t.text.alpha(if t.dark { 1.0 } else { 0.98 })))
        .child(
            label(
                title,
                14.0,
                400.0,
                t.text.alpha(if t.dark { 1.0 } else { 0.98 }),
            )
            .grow(1.0),
        )
        // Under Commit history the stats/Open all ink
        // sits 1px high while the title is exact, and
        // exact in changes (04b022b history/changes):
        // centred-row margins move half their size, so
        // stats mt3 / Open mt2 nets the 1px there.
        .child(
            label(&format!("+{additions}"), 11.0, 400.0, stat_ink(t).0).mt(if commit {
                3.0
            } else {
                1.0
            }),
        )
        .child(
            label(&format!("\u{2212}{deletions}"), 11.0, 400.0, stat_ink(t).1).mt(if commit {
                3.0
            } else {
                1.0
            }),
        )
        .child(
            button(
                "dock-diff-open-all",
                "Open all",
                t,
                ButtonKind::Ghost,
                move |s: &mut State| {
                    if s.dock.seeded {
                        s.dock.choose(Tab::File);
                    } else if first.is_some() {
                        // v1 Open all: the `diff:` tab with
                        // every file's patch card.
                        s.dock.open_diff(None);
                    }
                },
            )
            .mt(if commit { 2.0 } else { 0.0 }),
        )
}

/// One commit-history row (seeded + live share geometry).
#[expect(
    clippy::too_many_arguments,
    reason = "row paint inputs; a params struct would only rename them"
)]
fn commit_row(
    hash: &str,
    subject: &str,
    meta: &str,
    refs: &[String],
    head: On,
    selected: On,
    first: On,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let (head, selected, first) = (head == On::Yes, selected == On::Yes, first == On::Yes);
    // v1 HEAD green: olive on light, lime on dark; the graph
    // node and its line share it.
    let head_c = if t.dark {
        hue(0x00E0_F9AA)
    } else {
        hue(0x0052_6D28)
    };
    let chip_fill = if t.dark {
        hue(0x001D_1D1C)
    } else {
        hue(0x00E1_E0DA)
    };
    // HEAD chip fill is a step lighter on dark in the
    // refs (33 vs 29 for ref chips).
    let head_fill = if t.dark { hue(0x0021_211F) } else { chip_fill };
    let subject = if subject.is_empty() {
        "(no message)"
    } else {
        subject
    };
    let mut title = row().items_center().gap(5.0).child(
        label(
            subject,
            13.0,
            if selected { 475.0 } else { 400.0 },
            t.text.alpha(if t.dark { 1.0 } else { 0.98 }),
        )
        .shrink()
        .truncate(),
    );
    if head {
        title = title.child(
            row()
                .h(16.0)
                .items_center()
                // pl7/pr6: ref chip rects/text sit 1px
                // right of px6 (HEAD ink x1088, rect
                // x1082-1119 in the 49fe014 refs).
                // mt-1 keeps the rect on the ref row;
                // label mt2: chip text ink sat y547-553
                // vs ref y548-554 in the 9f61367 refs.
                .mt(-1.0)
                .pl(7.0)
                .pr(6.0)
                .radius(8.0)
                .fill(head_fill)
                .child(label("HEAD", 10.0, 500.0, head_c).mt(2.0)),
        );
    }
    for reference in refs.iter().take(2) {
        title = title.child(
            row()
                .h(16.0)
                .items_center()
                // pl7/pr6 + mt-1/label mt2 as HEAD chip.
                .mt(-1.0)
                .pl(7.0)
                .pr(6.0)
                .radius(8.0)
                .fill(chip_fill)
                .child(
                    label(
                        reference,
                        10.0,
                        400.0,
                        t.dim(if t.dark { 0.53 } else { 0.50 }),
                    )
                    .mt(2.0),
                ),
        );
    }
    if refs.len() > 2 {
        title = title.child(label(
            &format!("+{}", refs.len() - 2),
            10.0,
            400.0,
            t.dim(0.45),
        ));
    }
    // Graph lane: line through, node centred on the row
    // (HEAD filled, no line above the first commit).
    // Dim split: ref lane/ring cores #b0afab light /
    // #525250 dark in the 8b581ff refs; dim 0.30 painted
    // #adaca8 / #5b5b5b, the dark core 9 over the ref.
    let node_color = if head {
        head_c
    } else {
        t.dim(if t.dark { 0.265 } else { 0.285 })
    };
    // The lane segment past the HEAD node is translucent
    // in the refs (core #71864e light / #bfd492 dark =
    // head_c at ~0.81/0.84 over the pane); the node fill
    // and interior line stay solid head_c (04b022b).
    let lane_color = if head {
        head_c.alpha(if t.dark { 0.84 } else { 0.81 })
    } else {
        node_color
    };
    let lane = col()
        .w(14.0)
        .h(44.0)
        .items_center()
        .child(el().w(1.4).h(18.0).fill(if first {
            Color::TRANSPARENT
        } else {
            lane_color
        }))
        .child(
            el().size(8.0, 8.0)
                .radius(4.0)
                .fill(if head { node_color } else { Color::TRANSPARENT })
                // Ring 1.9: ref node columns carry 6 ink
                // rows at the flanks, 1.6 carried 4.
                .border(1.9, node_color)
                // The lane line runs through the hollow
                // node in the refs (full-height ink at
                // x752-753); segments alone left the
                // interior blank.
                .child(el().w(1.4).h(8.0).fill(node_color).absolute(3.3, 0.0)),
        )
        .child(el().w(1.4).h(18.0).fill(lane_color));
    row()
        .key(format!("history-commit-{}", &hash[..hash.len().min(7)]))
        .role("button")
        .label(subject.to_owned())
        .a11y_selected(selected)
        .h(44.0)
        .items_center()
        .gap(6.0)
        .pl(4.0)
        .pr(8.0)
        .radius(8.0)
        // Selected row paints the code surface tone
        // (#e9e8e2 light / #1b1b1a dark in the refs).
        .fill(if selected {
            if t.dark {
                hue(0x001B_1B1A)
            } else {
                hue(0x00E9_E8E2)
            }
        } else {
            Color::TRANSPARENT
        })
        .hover(t.wash(0.08))
        .on_press(on_press)
        .child(lane)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .mt(1.0)
                .gap(6.0)
                .child(title)
                .child(
                    label(meta, 11.0, 400.0, t.dim(if t.dark { 0.33 } else { 0.38 })).truncate(),
                ),
        )
}

fn today_days() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_secs() / 86_400).unwrap_or(0)
        })
}

fn history_pane(dock: &Dock, t: Tokens) -> El {
    let header = row()
        .items_center()
        .gap(6.0)
        .child(search(
            "history-search",
            &dock.history_search,
            "Search history",
            "Message, author, or hash",
            24.0,
            On::from(dock.search_focused == "history-search"),
            t,
            |s: &mut State| &mut s.dock.history_search,
        ))
        .child(segmented(
            "history-scope",
            &["Current", "All"],
            usize::from(dock.history_all),
            // 7.5: ref track x1172-1262 with Current ink
            // x1182-1223 (8b581ff history); pad 8 sat the
            // track 2px left and 2px wide.
            7.5,
            Tone::Accent,
            t,
            |s: &mut State, i: usize| {
                if !s.dock.seeded {
                    s.dock.history_all = i == 1;
                    s.dock.queue_history(0, Refresh::Force);
                }
            },
        ));
    let mut pane = col()
        .key("commit-history")
        .px(8.0)
        // pt4: 4px under the filter field, as in the refs
        // (search y511, first commit row y539).
        .pt(4.0)
        .gap(3.0)
        .child(header);
    if dock.seeded {
        let mut list = col()
            .key("history-list")
            .mt(1.0)
            .w_full()
            .h(220.0)
            .scroll(ScrollSpec::default());
        for (i, commit) in COMMITS.iter().enumerate() {
            let refs: Vec<String> = commit.refs.iter().map(|r| (*r).to_owned()).collect();
            list = list.child(commit_row(
                commit.hash,
                commit.subject,
                &format!("Grope \u{b7} {} \u{b7} {}", commit.date, &commit.hash[..7]),
                &refs,
                commit.head.into(),
                (i == dock.commit).into(),
                (i == 0).into(),
                t,
                move |s: &mut State| s.dock.commit = i,
            ));
        }
        let selected = &COMMITS[dock.commit.min(COMMITS.len() - 1)];
        let detail = match selected.parent {
            Some(parent) => {
                let mut text = format!("Parent {parent}");
                for reference in selected.refs {
                    text.push_str(" \u{b7} ");
                    text.push_str(reference);
                }
                text
            }
            None => "Root commit".to_owned(),
        };
        return pane.child(list).child(
            label(
                &detail,
                11.0,
                400.0,
                t.dim(if t.dark { 0.31 } else { 0.38 }),
            )
            .key("history-detail")
            .mt(4.0)
            .px(8.0)
            .truncate(),
        );
    }
    // Live history: error / empty / list, v1 CommitHistory copy.
    if let Some(reason) = dock.history.error() {
        return pane.child(
            row()
                .key("history-error")
                .h(220.0)
                .center()
                .gap(6.0)
                .child(label(reason, 12.0, 400.0, t.dim(0.62)).wrap())
                .child(button(
                    "history-retry",
                    "Retry",
                    t,
                    ButtonKind::Ghost,
                    |s: &mut State| s.dock.retry(Retry::History),
                )),
        );
    }
    let commits = dock.history.data().map_or(&[][..], Vec::as_slice);
    if commits.is_empty() {
        let query = dock.history_search.text.trim();
        let text = if dock.history.loading() {
            "Loading history\u{2026}".to_owned()
        } else if !query.is_empty() {
            format!("No commits match \u{201c}{query}\u{201d}.")
        } else {
            "No commits yet.".to_owned()
        };
        return pane.child(row().key("history-empty").h(220.0).center().child(label(
            &text,
            12.0,
            400.0,
            t.dim(0.62),
        )));
    }
    let days = today_days();
    let mut list = col()
        .key("history-list")
        .mt(1.0)
        .w_full()
        .h(220.0)
        .scroll(ScrollSpec::default());
    for (i, commit) in commits.iter().enumerate() {
        let hash = commit.hash.clone();
        let meta = [
            commit.author.clone(),
            commit_date(&commit.date, days),
            commit.hash[..commit.hash.len().min(7)].to_owned(),
        ]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" \u{b7} ");
        list = list.child(commit_row(
            &commit.hash,
            &commit.subject,
            &meta,
            &commit.refs,
            commit.is_head.into(),
            (dock.commit_hash.as_deref() == Some(commit.hash.as_str())).into(),
            (i == 0).into(),
            t,
            move |s: &mut State| s.dock.pick_commit(hash.clone()),
        ));
    }
    if dock.history_has_more {
        list = list.child(row().key("history-more").h(28.0).center().child(button(
            "history-older",
            if dock.history.loading() {
                "Loading\u{2026}"
            } else {
                "Load older commits"
            },
            t,
            ButtonKind::Ghost,
            |s: &mut State| {
                let offset = s.dock.history.data().map_or(0, Vec::len);
                s.dock
                    .queue_history(u64::try_from(offset).unwrap_or(0), Refresh::Cached);
            },
        )));
    }
    pane = pane.child(list);
    if let Some(selected) = commits
        .iter()
        .find(|commit| dock.commit_hash.as_deref() == Some(commit.hash.as_str()))
    {
        let parents: Vec<String> = selected
            .parents
            .iter()
            .map(|parent| parent[..parent.len().min(7)].to_owned())
            .collect();
        let mut parts = vec![if parents.is_empty() {
            "Root commit".to_owned()
        } else if parents.len() == 1 {
            format!("Parent {}", parents[0])
        } else {
            format!("Parents {}", parents.join(" "))
        }];
        parts.extend(selected.refs.iter().cloned());
        let body = selected
            .message
            .trim()
            .strip_prefix(selected.subject.trim())
            .map(str::trim)
            .filter(|body| !body.is_empty())
            .and_then(|body| body.lines().next())
            .map(str::to_owned);
        let mut detail = col().key("history-detail").mt(4.0).px(8.0).gap(1.0);
        if let Some(body) = body {
            detail = detail.child(label(&body, 11.0, 400.0, t.dim(0.62)).truncate());
        }
        pane = pane.child(
            detail.child(
                label(
                    &parts.join(" \u{b7} "),
                    11.0,
                    400.0,
                    t.dim(if t.dark { 0.30 } else { 0.34 }),
                )
                .truncate(),
            ),
        );
    }
    pane
}

/// Search key for the changes filter (v1 `filterFiles`):
/// case-folded, Unicode-normalized so a composed name
/// matches a decomposed query and back. No normalization
/// crate in the tree, so common Latin combining marks
/// compose onto their base letter; other scripts compare
/// case-folded as written.
fn filter_key(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.trim().chars().flat_map(char::to_lowercase) {
        if ('\u{300}'..='\u{36f}').contains(&c)
            && let Some(base) = out.pop()
        {
            match compose_latin(base, c) {
                Some(composed) => out.push(composed),
                None => {
                    out.push(base);
                    out.push(c);
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

/// Precomposed Latin letter for base + combining mark, for
/// the marks file names actually carry (grave, acute,
/// circumflex, tilde, diaeresis, ring, cedilla, macron,
/// breve, ogonek, caron, double acute, dot above).
fn compose_latin(base: char, mark: char) -> Option<char> {
    let table: &str = match (base, mark) {
        ('a', '\u{300}') => "\u{e0}",
        ('a', '\u{301}') => "\u{e1}",
        ('a', '\u{302}') => "\u{e2}",
        ('a', '\u{303}') => "\u{e3}",
        ('a', '\u{304}') => "\u{101}",
        ('a', '\u{306}') => "\u{103}",
        ('a', '\u{308}') => "\u{e4}",
        ('a', '\u{30a}') => "\u{e5}",
        ('a', '\u{328}') => "\u{105}",
        ('a', '\u{30c}') => "\u{1ce}",
        ('c', '\u{301}') => "\u{107}",
        ('c', '\u{302}') => "\u{109}",
        ('c', '\u{307}') => "\u{10b}",
        ('c', '\u{30c}') => "\u{10d}",
        ('c', '\u{327}') => "\u{e7}",
        ('d', '\u{30c}') => "\u{10f}",
        ('e', '\u{300}') => "\u{e8}",
        ('e', '\u{301}') => "\u{e9}",
        ('e', '\u{302}') => "\u{ea}",
        ('e', '\u{304}') => "\u{113}",
        ('e', '\u{306}') => "\u{115}",
        ('e', '\u{307}') => "\u{117}",
        ('e', '\u{308}') => "\u{eb}",
        ('e', '\u{328}') => "\u{119}",
        ('e', '\u{30c}') => "\u{11b}",
        ('g', '\u{306}') => "\u{11f}",
        ('g', '\u{307}') => "\u{121}",
        ('g', '\u{327}') => "\u{123}",
        ('h', '\u{302}') => "\u{125}",
        ('i', '\u{300}') => "\u{ec}",
        ('i', '\u{301}') => "\u{ed}",
        ('i', '\u{302}') => "\u{ee}",
        ('i', '\u{303}') => "\u{129}",
        ('i', '\u{304}') => "\u{12b}",
        ('i', '\u{306}') => "\u{12d}",
        ('i', '\u{308}') => "\u{ef}",
        ('i', '\u{328}') => "\u{12f}",
        ('i', '\u{30c}') => "\u{1d0}",
        ('j', '\u{302}') => "\u{135}",
        ('k', '\u{327}') => "\u{137}",
        ('l', '\u{301}') => "\u{13a}",
        ('l', '\u{327}') => "\u{13c}",
        ('l', '\u{30c}') => "\u{13e}",
        ('n', '\u{301}') => "\u{144}",
        ('n', '\u{303}') => "\u{f1}",
        ('n', '\u{327}') => "\u{146}",
        ('n', '\u{30c}') => "\u{148}",
        ('o', '\u{300}') => "\u{f2}",
        ('o', '\u{301}') => "\u{f3}",
        ('o', '\u{302}') => "\u{f4}",
        ('o', '\u{303}') => "\u{f5}",
        ('o', '\u{304}') => "\u{14d}",
        ('o', '\u{306}') => "\u{14f}",
        ('o', '\u{308}') => "\u{f6}",
        ('o', '\u{30b}') => "\u{151}",
        ('o', '\u{328}') => "\u{1eb}",
        ('o', '\u{30c}') => "\u{1d2}",
        ('r', '\u{301}') => "\u{155}",
        ('r', '\u{327}') => "\u{157}",
        ('r', '\u{30c}') => "\u{159}",
        ('s', '\u{301}') => "\u{15b}",
        ('s', '\u{302}') => "\u{15d}",
        ('s', '\u{327}') => "\u{15f}",
        ('s', '\u{30c}') => "\u{161}",
        ('t', '\u{327}') => "\u{163}",
        ('t', '\u{30c}') => "\u{165}",
        ('u', '\u{300}') => "\u{f9}",
        ('u', '\u{301}') => "\u{fa}",
        ('u', '\u{302}') => "\u{fb}",
        ('u', '\u{303}') => "\u{169}",
        ('u', '\u{304}') => "\u{16b}",
        ('u', '\u{306}') => "\u{16d}",
        ('u', '\u{30a}') => "\u{16f}",
        ('u', '\u{308}') => "\u{fc}",
        ('u', '\u{30b}') => "\u{171}",
        ('u', '\u{328}') => "\u{173}",
        ('u', '\u{30c}') => "\u{1d4}",
        ('y', '\u{301}') => "\u{fd}",
        ('y', '\u{308}') => "\u{ff}",
        ('z', '\u{301}') => "\u{17a}",
        ('z', '\u{307}') => "\u{17c}",
        ('z', '\u{30c}') => "\u{17e}",
        _ => return None,
    };
    table.chars().next()
}

/// v1 `filterFiles`: path text anywhere, case-insensitive,
/// old (pre-rename) paths match too; a blank query keeps
/// every file, order untouched.
fn filter_files<'a, T>(
    files: &'a [T],
    query: &str,
    path: impl Fn(&T) -> (&str, Option<&str>),
) -> Vec<&'a T> {
    let q = filter_key(query);
    if q.is_empty() {
        return files.iter().collect();
    }
    files
        .iter()
        .filter(|file| {
            let (path, old) = path(file);
            filter_key(path).contains(&q) || old.is_some_and(|old| filter_key(old).contains(&q))
        })
        .collect()
}

/// Match summary under a matched file (v1 FileDiff block):
/// `N matches in this file` + the first five matching lines
/// signed and trimmed.
fn find_match_summary(path: &str, found: &FindMatch, t: Tokens) -> El {
    let mut block = col()
        .key(format!("diff-find-match-{path}"))
        .mx(6.0)
        .px(8.0)
        .pt(2.0)
        .pb(6.0)
        .gap(1.0)
        .child(label(
            &format!(
                "{} {} in this file",
                found.count,
                if found.count == 1 { "match" } else { "matches" }
            ),
            11.0,
            400.0,
            t.dim(0.45),
        ));
    for line in found.lines.iter().take(5) {
        block = block.child(
            label(
                &format!("{} {}", line.kind.sign(), line.text.trim()),
                11.0,
                400.0,
                t.dim(0.62),
            )
            .shrink()
            .truncate(),
        );
    }
    block
}

/// Quoted lines in the theme's diff colors (v1
/// `QuotedLines`): sign + mono text, add/del wash.
fn quoted_lines(quoted: &[diff_comments::QuotedLine], t: Tokens) -> El {
    let mut block = col().radius(6.0);
    for line in quoted {
        let (color, bg) = match line.kind {
            LineKind::Add => (t.green, t.green.alpha(0.08)),
            LineKind::Del => (t.red, t.red.alpha(0.08)),
            LineKind::Ctx => (t.dim(0.45), Color::TRANSPARENT),
        };
        block = block.child(
            row()
                .px(8.0)
                .fill(bg)
                .child(label(line.kind.sign(), 12.0, 400.0, color).w(12.0))
                .child(
                    label(&line.text, 12.0, 400.0, t.text)
                        .font(font(12.0, 400.0).mono())
                        .grow(1.0)
                        .shrink()
                        .truncate(),
                ),
        );
    }
    block
}

/// Comment card chrome (v1 `cardStyle`): bordered, radius 8.
fn comment_card_chrome(key: String, t: Tokens) -> El {
    col()
        .key(key)
        .gap(6.0)
        .padding(10.0)
        .radius(8.0)
        .border(1.0, t.wash(0.10))
        .fill(t.content)
}

/// One file's queued comments + editor / Comment button
/// (v1 `DiffCommentCards` + `DiffCommentEditor`).
fn comment_section(
    dock: &Dock,
    path: &str,
    start: On,
    line_verb: Option<FileVerb>,
    t: Tokens,
) -> El {
    let mut section = col()
        .key(format!("diff-comments-{path}"))
        .mx(6.0)
        .px(2.0)
        .pt(2.0)
        .pb(6.0)
        .gap(6.0);
    for comment in dock
        .queued_comments()
        .iter()
        .filter(|comment| comment.path == path)
    {
        section = section.child(comment_card(dock, comment, t));
    }
    if dock
        .comment_draft
        .as_ref()
        .is_some_and(|draft| draft.path == path)
    {
        section = section.child(comment_editor(dock, t));
    } else if start == On::Yes {
        let owned = path.to_owned();
        let starting = dock.comment_pending_start.as_deref() == Some(path);
        section = section.child(
            row()
                .items_center()
                .gap(6.0)
                .child(
                    label(
                        &if starting {
                            "Loading that diff\u{2026}".to_owned()
                        } else if let Some(verb) = line_verb {
                            format!(
                                "Click lines to comment, or to {} part of a hunk.",
                                verb.label().to_lowercase()
                            )
                        } else {
                            "Click a line to comment on it.".to_owned()
                        },
                        11.0,
                        400.0,
                        t.dim(0.45),
                    )
                    .grow(1.0)
                    .shrink()
                    .truncate(),
                )
                .child(button(
                    &format!("diff-comment-start-{path}"),
                    "Comment",
                    t,
                    if starting {
                        ButtonKind::Disabled
                    } else {
                        ButtonKind::Ghost
                    },
                    move |s: &mut State| s.dock.start_comment(&owned),
                )),
        );
    }
    section
}

/// One queued comment card: label, stale mark, quoted lines,
/// text, Edit/Remove (v1 `DiffCommentCard`).
fn comment_card(dock: &Dock, comment: &DiffComment, t: Tokens) -> El {
    let label_text = diff_comments::diff_comment_label(
        &comment.path,
        comment.side,
        comment.start_line,
        comment.end_line,
    );
    let edit_id = comment.id.clone();
    let remove_id = comment.id.clone();
    let edit_text = comment.text.clone();
    let mut card = comment_card_chrome(format!("diff-comment-{}", comment.id), t).child(
        row()
            .items_center()
            .gap(6.0)
            .child(
                label(&label_text, 12.0, 400.0, t.text)
                    .grow(1.0)
                    .shrink()
                    .truncate(),
            )
            .child(if comment.stale {
                label("Stale, code changed since", 11.0, 400.0, t.red)
            } else {
                el().size(0.0, 0.0)
            })
            .child(button(
                &format!("diff-comment-edit-{}", comment.id),
                "Edit",
                t,
                ButtonKind::Ghost,
                move |s: &mut State| {
                    s.dock.comment_editing = if s
                        .dock
                        .comment_editing
                        .as_ref()
                        .is_some_and(|editing| editing.0 == edit_id)
                    {
                        None
                    } else {
                        Some(Box::new((edit_id.clone(), TextEdit::new(&edit_text))))
                    };
                },
            ))
            .child(button(
                &format!("diff-comment-remove-{}", comment.id),
                "Remove",
                t,
                ButtonKind::Ghost,
                move |s: &mut State| {
                    s.dock.comment_queue.remove(&s.dock.thread_id, &remove_id);
                    s.dock.save_comments();
                    if s.dock
                        .comment_editing
                        .as_ref()
                        .is_some_and(|editing| editing.0 == remove_id)
                    {
                        s.dock.comment_editing = None;
                    }
                },
            )),
    );
    card = card.child(quoted_lines(&comment.quoted, t));
    if diff_comments::diff_comment_truncated(comment) {
        card = card.child(label(
            &format!(
                "Quote shows the first {} lines.",
                diff_comments::MAX_QUOTED_LINES
            ),
            11.0,
            400.0,
            t.dim(0.45),
        ));
    }
    if let Some(editing) = &dock.comment_editing
        && editing.0 == comment.id
    {
        let edit = &editing.1;
        let save_id = comment.id.clone();
        card = card
            .child(
                text_input(edit, font(12.0, 400.0).lh(17.0))
                    .key(format!("diff-comment-edit-text-{}", comment.id))
                    .label(format!("Comment on {label_text}"))
                    .color(t.text)
                    .on_edit(|s: &mut State| {
                        &mut s
                            .dock
                            .comment_editing
                            .get_or_insert_with(|| Box::new((String::new(), TextEdit::default())))
                            .1
                    })
                    .w_full(),
            )
            .child(
                row()
                    .justify_end()
                    .gap(6.0)
                    .child(button(
                        &format!("diff-comment-edit-cancel-{}", comment.id),
                        "Cancel",
                        t,
                        ButtonKind::Ghost,
                        |s: &mut State| s.dock.comment_editing = None,
                    ))
                    .child(button(
                        &format!("diff-comment-save-{}", comment.id),
                        "Save",
                        t,
                        if edit.text.trim().is_empty() {
                            ButtonKind::Disabled
                        } else {
                            ButtonKind::Primary
                        },
                        move |s: &mut State| {
                            let Some(editing) = s.dock.comment_editing.take() else {
                                return;
                            };
                            let text = editing.1.text.trim().to_owned();
                            if text.is_empty() {
                                return;
                            }
                            s.dock
                                .comment_queue
                                .update_text(&s.dock.thread_id, &save_id, &text);
                            s.dock.save_comments();
                        },
                    )),
            );
    } else {
        card = card.child(label(&comment.text, 12.0, 400.0, t.dim(0.68)).wrap());
    }
    card
}

/// The comment editor (v1 `DiffCommentEditor`): range fields
/// are the keyboard path to a range; Queue never sends.
fn comment_editor(dock: &Dock, t: Tokens) -> El {
    let Some(draft) = &dock.comment_draft else {
        return el().size(0.0, 0.0);
    };
    let quote = dock.draft_quote();
    let (start, end) = quote
        .as_ref()
        .map_or((0, 0), |(start, end, _, _)| (*start, *end));
    let label_text = diff_comments::diff_comment_label(&draft.path, draft.side, start, end);
    let line_field = |key: &str, edit: &TextEdit, field_label: &str, start_field: bool| {
        text_input(edit, font(12.0, 400.0))
            .key(key.to_owned())
            .label(field_label.to_owned())
            .color(t.text)
            .on_edit(move |s: &mut State| {
                let draft = s.dock.comment_draft.get_or_insert_with(Default::default);
                if start_field {
                    &mut draft.start
                } else {
                    &mut draft.end
                }
            })
            .w(64.0)
    };
    let mut card = comment_card_chrome("diff-comment-editor".into(), t).child(
        row()
            .items_center()
            .gap(6.0)
            .child(
                label(&format!("Comment on {label_text}"), 12.0, 400.0, t.text)
                    .grow(1.0)
                    .shrink()
                    .truncate(),
            )
            .child(label("Lines", 11.0, 400.0, t.dim(0.45)))
            .child(line_field(
                "diff-comment-start",
                &draft.start,
                "Start line",
                true,
            ))
            .child(label("to", 11.0, 400.0, t.dim(0.45)))
            .child(line_field(
                "diff-comment-end",
                &draft.end,
                "End line",
                false,
            )),
    );
    match &quote {
        Some((_, _, quoted, truncated)) if !quoted.is_empty() => {
            card = card.child(quoted_lines(quoted, t));
            if *truncated {
                card = card.child(label(
                    &format!(
                        "Quote shows the first {} lines.",
                        diff_comments::MAX_QUOTED_LINES
                    ),
                    11.0,
                    400.0,
                    t.dim(0.45),
                ));
            }
        }
        _ => {
            card = card.child(label(
                "No diff lines in that range. Pick lines the diff shows.",
                11.0,
                400.0,
                t.red,
            ));
        }
    }
    let can_queue = quote
        .as_ref()
        .is_some_and(|(_, _, quoted, _)| !quoted.is_empty())
        && !draft.text.text.trim().is_empty();
    card.child(
        text_input(&draft.text, font(12.0, 400.0).lh(17.0))
            .key("diff-comment-text".to_owned())
            .label(format!("Comment on {label_text}"))
            .color(t.text)
            .placeholder(
                "Your comment on these lines\u{2026}".to_owned(),
                t.dim(0.45),
            )
            .on_edit(|s: &mut State| {
                &mut s
                    .dock
                    .comment_draft
                    .get_or_insert_with(Default::default)
                    .text
            })
            .w_full(),
    )
    .child(
        row()
            .items_center()
            .gap(6.0)
            .child(el().grow(1.0))
            .child(button(
                "diff-comment-cancel",
                "Cancel",
                t,
                ButtonKind::Ghost,
                |s: &mut State| s.dock.comment_draft = None,
            ))
            .child(button(
                "diff-comment-queue",
                "Queue",
                t,
                if can_queue {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Disabled
                },
                |s: &mut State| s.dock.submit_comment(),
            )),
    )
}

/// The queue bar (v1 `DiffCommentBar`): how many comments
/// wait, how many went stale, and the one explicit handoff.
/// Sending inserts the blocks into the composer draft and
/// clears the queue; it never sends the message itself.
fn comment_bar(dock: &Dock, t: Tokens) -> El {
    let comments = dock.queued_comments();
    let stale = comments.iter().filter(|comment| comment.stale).count();
    let text = format!(
        "{} queued {}{}",
        comments.len(),
        if comments.len() == 1 {
            "comment"
        } else {
            "comments"
        },
        if stale > 0 {
            format!(" \u{00b7} {stale} stale")
        } else {
            String::new()
        }
    );
    row()
        .key("diff-comment-bar".to_owned())
        .items_center()
        .gap(6.0)
        .mx(8.0)
        .mt(6.0)
        .mb(6.0)
        .pl(10.0)
        .pr(6.0)
        .py(6.0)
        .radius(8.0)
        .border(1.0, t.wash(0.10))
        .child(
            label(&text, 12.0, 400.0, t.text)
                .grow(1.0)
                .shrink()
                .truncate(),
        )
        .child(button(
            "diff-comment-clear",
            "Clear",
            t,
            ButtonKind::Ghost,
            |s: &mut State| {
                s.dock.comment_queue.clear(&s.dock.thread_id);
                s.dock.save_comments();
                s.dock.comment_editing = None;
            },
        ))
        .child(button(
            "diff-comment-send",
            "Send to composer",
            t,
            ButtonKind::Primary,
            |s: &mut State| {
                let Some((text, count)) = s.dock.take_comments_text() else {
                    return;
                };
                let merged = crate::settings::merge_restore_text(&s.draft.text, &[text]);
                s.draft = TextEdit::new(&merged);
                s.dock.notice = Some(format!(
                    "{count} {} added to the draft",
                    if count == 1 { "comment" } else { "comments" }
                ));
            },
        ))
}

/// Branch base menu (v1 `DiffBaseMenu` at 3a8730e): a
/// short list stays plain; past one page it gains search
/// and paging so every branch stays reachable by name
/// or page, footer naming the range. Paints in flow under
/// the header (file-actions menu shape); seeded scenes
/// never open it. Current branch is never a candidate.
/// The diff display menu (v1 DiffPane sliders `Menu`,
/// minWidth 240): layout for this thread, palette, the
/// four checkbox settings, Copy patch. In-flow under the
/// header (house shape, like the base menu); picks apply
/// and persist the moment they change (v1
/// setDiffSettings). The settings act on the patch body,
/// which this pane does not render yet: they persist for
/// it (docs/behava-r42.md), not faked as visible change.
fn diff_display_menu(dock: &Dock, t: Tokens) -> El {
    let settings = dock.diff_settings;
    let label_row = |text: &str| label(text, 13.0, 400.0, t.dim(0.62)).px(8.0).py(4.0);
    let separator = || el().h(1.0).mx(6.0).my(4.0).fill(t.wash(0.09));
    type Press = Box<dyn Fn(&mut State)>;
    let item = |key: &str, text: String, checked: On, press: Option<Press>| {
        let mut row_ = row()
            .key(key.to_owned())
            .role("button")
            .label(text.clone())
            .a11y_selected(checked == On::Yes)
            .h(28.0)
            .items_center()
            .gap(6.0)
            .px(8.0)
            .radius(6.0)
            .child(el().size(14.0, 14.0).center().child(if checked == On::Yes {
                icon(&CHECK, 12.0).color(t.text)
            } else {
                el().size(12.0, 12.0)
            }))
            .child(
                label(&text, 13.0, 400.0, t.text)
                    .grow(1.0)
                    .shrink()
                    .truncate(),
            );
        if let Some(press) = press {
            row_ = row_
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| press(s));
        }
        row_
    };
    let files = if dock.seeded {
        changes_for(dock.source).len()
    } else {
        dock.changes
            .data()
            .and_then(|data| data.files.as_ref().ok())
            .map_or(0, Vec::len)
    };
    let mut menu = col()
        .key("diff-display-menu")
        .w(260.0)
        .padding(6.0)
        .gap(2.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
        .child(label_row("Layout for this thread"))
        .child(item(
            "layout-default",
            format!(
                "Default ({})",
                if settings.layout_split {
                    "Side by side"
                } else {
                    "Unified"
                }
            ),
            dock.diff_layout_choice.is_none().into(),
            Some(Box::new(|s: &mut State| s.dock.choose_diff_layout(None))),
        ))
        .child(item(
            "layout-unified",
            "Unified".into(),
            (dock.diff_layout_choice.as_deref() == Some("unified")).into(),
            Some(Box::new(|s: &mut State| {
                s.dock.choose_diff_layout(Some("unified".into()))
            })),
        ))
        .child(item(
            "layout-split",
            "Side by side".into(),
            (dock.diff_layout_choice.as_deref() == Some("split")).into(),
            Some(Box::new(|s: &mut State| {
                s.dock.choose_diff_layout(Some("split".into()))
            })),
        ))
        .child(separator())
        .child(label_row("Palette"))
        .child(item(
            "palette-default",
            "Default".into(),
            (!settings.palette_colorblind).into(),
            Some(Box::new(move |s: &mut State| {
                s.dock.set_diff_settings(DiffSettings {
                    palette_colorblind: false,
                    ..settings
                })
            })),
        ))
        .child(item(
            "palette-colorblind",
            "Colorblind-friendly".into(),
            settings.palette_colorblind.into(),
            Some(Box::new(move |s: &mut State| {
                s.dock.set_diff_settings(DiffSettings {
                    palette_colorblind: true,
                    ..settings
                })
            })),
        ))
        .child(separator());
    type CheckRow = (&'static str, &'static str, bool, fn(&mut DiffSettings));
    let checks: [CheckRow; 4] = [
        (
            "hide-whitespace",
            "Hide whitespace-only changes",
            settings.hide_whitespace,
            |d| d.hide_whitespace = !d.hide_whitespace,
        ),
        (
            "diff-word-diff",
            "Word-level changes",
            settings.word_diff,
            |d| d.word_diff = !d.word_diff,
        ),
        (
            "diff-rich-markdown",
            "Rich Markdown preview",
            settings.rich_markdown,
            |d| d.rich_markdown = !d.rich_markdown,
        ),
        (
            "default-open",
            "Files open by default",
            settings.default_open,
            |d| d.default_open = !d.default_open,
        ),
    ];
    for (key, text, checked, flip) in checks {
        menu = menu.child(item(
            key,
            text.into(),
            checked.into(),
            Some(Box::new(move |s: &mut State| {
                let mut next = s.dock.diff_settings;
                flip(&mut next);
                s.dock.set_diff_settings(next);
            })),
        ));
    }
    let menu = menu.child(separator()).child(item(
        "diff-copy-patch",
        if dock.diff_copying {
            "Copying…".into()
        } else {
            "Copy patch".into()
        },
        On::No,
        if dock.diff_copying || files == 0 {
            None
        } else {
            Some(Box::new(|s: &mut State| s.dock.copy_patch()))
        },
    ));
    row().justify_end().px(8.0).py(4.0).child(menu)
}

fn base_menu(dock: &Dock, t: Tokens) -> El {
    let candidates = base_matches(&dock.base_picker.bases, "");
    let long = candidates.len() > BASE_PAGE_SIZE;
    let query = if long {
        dock.base_picker.base_query.text.as_str()
    } else {
        ""
    };
    let matches = base_matches(&dock.base_picker.bases, query);
    let pages = matches.len().div_ceil(BASE_PAGE_SIZE).max(1);
    let page = dock.base_picker.base_page.min(pages - 1);
    let start = page * BASE_PAGE_SIZE;
    let automatic = dock.changes.data().and_then(|data| data.base.clone());
    let item = |key: String, text: String, checked: On, pick: Option<Option<String>>| {
        let mut row_ = row()
            .key(key)
            .role("button")
            .label(text.clone())
            .a11y_selected(checked == On::Yes)
            .h(28.0)
            .items_center()
            .gap(6.0)
            .px(8.0)
            .radius(6.0)
            .child(el().size(14.0, 14.0).center().child(if checked == On::Yes {
                icon(&CHECK, 12.0).color(t.text)
            } else {
                el().size(12.0, 12.0)
            }))
            .child(
                label(&text, 13.0, 400.0, t.text)
                    .grow(1.0)
                    .shrink()
                    .truncate(),
            );
        if let Some(pick) = pick {
            row_ = row_
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| s.dock.pick_base(pick.clone()));
        }
        row_
    };
    let auto_label = match &automatic {
        Some(name) if dock.base_picker.branch_base.is_none() => format!("Automatic \u{b7} {name}"),
        _ => "Automatic".into(),
    };
    let mut menu = col()
        .key("diff-base-list")
        .w(260.0)
        .padding(6.0)
        .gap(2.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
        .child(item(
            "diff-base-automatic".into(),
            auto_label,
            dock.base_picker.branch_base.is_none().into(),
            Some(None),
        ));
    if long {
        menu = menu.child(
            search(
                "diff-base-search",
                &dock.base_picker.base_query,
                "Search branches",
                "Search branches",
                24.0,
                On::from(dock.search_focused == "diff-base-search"),
                t,
                |s: &mut State| {
                    s.dock.base_picker.base_page = 0;
                    &mut s.dock.base_picker.base_query
                },
            )
            .px(4.0),
        );
    }
    // Polite announcer (v1 `diff-base-announcer`, absolute
    // so the menu geometry is unchanged): silent while
    // browsing, speaks the search result as it narrows.
    menu = menu.child(announcer(
        "diff-base-announcer",
        base_spoken(query, matches.len(), start),
    ));
    if matches.is_empty() && !query.trim().is_empty() {
        menu = menu.child(item(
            "diff-base-nomatch".into(),
            format!("No branches match \u{201c}{}\u{201d}", query.trim()),
            On::No,
            None,
        ));
    } else {
        let mut list = col().key("diff-base-page").gap(2.0);
        for branch in matches.iter().skip(start).take(BASE_PAGE_SIZE) {
            list = list.child(item(
                format!("diff-base-item-{}", branch.name),
                branch.name.clone(),
                (dock.base_picker.branch_base.as_deref() == Some(branch.name.as_str())).into(),
                Some(Some(branch.name.clone())),
            ));
        }
        menu = menu.child(list.scroll(ScrollSpec::default()).max_h(280.0));
    }
    if matches.len() > BASE_PAGE_SIZE {
        let prev = button(
            "diff-base-prev",
            "Previous",
            t,
            if start == 0 {
                ButtonKind::Disabled
            } else {
                ButtonKind::Ghost
            },
            |s: &mut State| {
                s.dock.base_picker.base_page = s.dock.base_picker.base_page.saturating_sub(1)
            },
        );
        let next = button(
            "diff-base-next",
            "Next",
            t,
            if start + BASE_PAGE_SIZE >= matches.len() {
                ButtonKind::Disabled
            } else {
                ButtonKind::Ghost
            },
            |s: &mut State| s.dock.base_picker.base_page += 1,
        );
        menu = menu.child(
            row()
                .items_center()
                .child(prev)
                .child(el().grow(1.0))
                .child(label(
                    &format!(
                        "{}\u{2013}{} of {}",
                        start + 1,
                        (start + BASE_PAGE_SIZE).min(matches.len()),
                        matches.len()
                    ),
                    12.0,
                    400.0,
                    t.dim(0.62),
                ))
                .child(el().grow(1.0))
                .child(next),
        );
    }
    row().justify_end().px(8.0).py(4.0).child(menu)
}

/// Repository filter row (v1 DiffPane header, group
/// threads): "Repository" + All/member segmented. Rune
/// has no group-thread flag in the dock, so the row
/// keys off the member repos the daemon reported —
/// `diff_repo_options` already hides it for a single
/// repository with no filter chosen. Live only; the
/// seeded scenes carry no member repos.
fn repo_filter_row(dock: &Dock, t: Tokens) -> Option<El> {
    if dock.seeded {
        return None;
    }
    let options = dock.repo_options()?;
    let labels: Vec<String> = std::iter::once("All".to_owned())
        .chain(
            options
                .iter()
                .map(|repo| repo.rsplit('/').next().unwrap_or(repo).to_owned()),
        )
        .collect();
    let label_refs: Vec<&str> = labels.iter().map(String::as_str).collect();
    let selected = dock
        .repo_filter
        .as_ref()
        .and_then(|repo| options.iter().position(|held| held == repo))
        .map_or(0, |index| index + 1);
    Some(
        row()
            .items_center()
            .gap(4.0)
            .child(label("Repository", 11.0, 400.0, t.dim(0.45)))
            .child(segmented(
                "diff-repo-filter",
                &label_refs,
                selected,
                7.3,
                Tone::Accent,
                t,
                move |s: &mut State, i: usize| {
                    s.dock.repo_filter = i.checked_sub(1).map(|index| options[index].clone());
                },
            )),
    )
}

fn changes_pane(dock: &Dock, t: Tokens) -> El {
    let sources = [
        Source::Thread,
        Source::Turn,
        Source::Uncommitted,
        Source::Staged,
        Source::Branch,
        Source::Commit,
    ];
    let selected = sources.iter().position(|s| *s == dock.source).unwrap_or(0);
    if !dock.seeded && dock.thread_id.is_empty() {
        return dock_empty(
            "dock-changes-empty",
            &DIFF,
            "No thread yet",
            "Open a thread to see its changes.",
            t,
        );
    }
    let env = if dock.seeded {
        Some(seeded_env())
    } else {
        dock.changes
            .data()
            .and_then(|data| data.git.as_ref().ok())
            .and_then(live_env)
    };
    let mut pane = col()
        .key("dock-changes")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        .child(env_section(dock, env, t))
        // Commit source paints no divider in the history
        // refs (strip y429, no line at y421); the spacer
        // keeps the strip on that row.
        .child(if dock.source == Source::Commit {
            el().h(9.0)
        } else {
            divider(t)
        });
    if !dock.seeded {
        // Error/notice lines sit between environment and the
        // source strip (v1 Diff order).
        if let Some(reason) = &dock.action_error {
            pane = pane.child(error_line(
                "dock-action-problem",
                "finish that",
                reason,
                Retry::Changes,
                t,
            ));
        }
        if let Some(reason) = dock.changes.error() {
            pane = pane.child(error_line(
                "dock-diff-problem",
                "load the changes",
                reason,
                Retry::Changes,
                t,
            ));
        } else if let Some(data) = dock.changes.data() {
            if let Err(reason) = &data.git {
                pane = pane.child(error_line(
                    "dock-git-problem",
                    "load the changes",
                    reason,
                    Retry::Changes,
                    t,
                ));
            }
            if let Err(reason) = &data.files
                && !reason.to_lowercase().contains("no checkpoints yet")
            {
                pane = pane.child(error_line(
                    "dock-diff-problem",
                    "load the changes",
                    reason,
                    Retry::Changes,
                    t,
                ));
            }
        }
        if let Some(notice) = &dock.notice {
            pane = pane.child(
                label(notice, 11.0, 400.0, t.dim(0.62))
                    .key("dock-notice")
                    .padding(12.0)
                    .wrap(),
            );
        }
    }
    let mut source_row = row()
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
            // 7.3: segment text drifts -3px by Commit at
            // pad 7 (ref Commit ink x1042-1085, ours
            // x1040-1082 in the 49fe014 refs).
            7.3,
            Tone::Accent,
            t,
            move |s: &mut State, i: usize| s.dock.pick_source(sources[i]),
        ))
        .child(el().grow(1.0))
        .child(icon_btn(
            "diff-display",
            &SLIDERS,
            t,
            t.dim(0.55),
            |s: &mut State| {
                s.dock.diff_display_open = !s.dock.diff_display_open;
                s.dock.base_picker.base_menu = false;
            },
        ));
    let _ = &mut source_row;
    let mut caption = row().items_center().gap(6.0).child(
        label(
            &dock.source.label(dock),
            11.0,
            400.0,
            t.dim(if t.dark { 0.31 } else { 0.38 }),
        )
        // h14: caption zone is 30px in the refs
        // (source strip bottom y452, filter top y483);
        // pt2 puts the ink on the ref row (y466).
        .h(14.0)
        .pt(2.0)
        .grow(1.0)
        .shrink()
        .truncate(),
    );
    if !dock.seeded && dock.source == Source::Branch {
        // v1 DiffBaseMenu trigger: `Base: {picked ??
        // automatic ?? 'automatic'}`.
        let automatic = dock.changes.data().and_then(|data| data.base.clone());
        let shown = dock
            .base_picker
            .branch_base
            .clone()
            .or(automatic)
            .unwrap_or_else(|| "automatic".into());
        caption = caption.child(button(
            "diff-base-menu",
            &format!("Base: {shown}"),
            t,
            ButtonKind::Ghost,
            |s: &mut State| {
                s.dock.base_picker.base_menu = !s.dock.base_picker.base_menu;
                s.dock.base_picker.base_page = 0;
                s.dock.base_picker.base_query = TextEdit::default();
                if s.dock.base_picker.base_menu {
                    s.dock.queue_branches();
                }
            },
        ));
    }
    if !dock.seeded && dock.source == Source::Turn && !dock.turns.is_empty() {
        caption = caption.child(button(
            "diff-turn-menu",
            "Choose turn",
            t,
            ButtonKind::Ghost,
            |s: &mut State| s.dock.cycle_turn(),
        ));
    }
    // Path filter (v1 f6b138f): field above the list, shown
    // vs total beside it only when nothing matches (the
    // header carries the count otherwise); the polite
    // announcer speaks the same result whenever the path
    // or repository filter narrows the list (v1
    // `diffFilesSpoken`). Shown is the repository scope
    // after the path filter (v1 `files`); total is every
    // loaded file (v1 `allFiles`). Stage/discard/commit/
    // copy act on the full tree, so nothing here feeds
    // those paths.
    let filtering = !dock.changes_filter.text.trim().is_empty();
    let (shown, total) = if dock.seeded {
        let all = changes_for(dock.source);
        (
            filter_files(all, &dock.changes_filter.text, |c| (c.path, None)).len(),
            all.len(),
        )
    } else {
        (
            dock.visible_files().len(),
            dock.changes
                .data()
                .and_then(|d| d.files.as_ref().ok())
                .map_or(0, Vec::len),
        )
    };
    // mr7: ref filter field ends x1256, 7px short of the
    // header padding edge (8b581ff changes/history);
    // full-width ours ended x1263.
    let mut filter_row = row().items_center().gap(6.0).child(
        search(
            "diff-files-filter",
            &dock.changes_filter,
            "Filter files",
            "Filter files",
            24.0,
            On::from(dock.search_focused == "diff-files-filter"),
            t,
            |s: &mut State| &mut s.dock.changes_filter,
        )
        .mr(7.0),
    );
    if filtering && shown == 0 && (total > 0 || !dock.seeded) {
        filter_row = filter_row.child(
            label(&format!("{shown} of {total}"), 11.0, 400.0, t.dim(0.45))
                .key("diff-files-filter-count"),
        );
    }
    if !dock.seeded {
        filter_row = filter_row.child(spoken_announcer(
            "diff-files-filter-announcer",
            dock.diff_files_spoken(),
        ));
    }
    // Find in diff (v1 DiffPane `all` mode row under Filter
    // files): field + live count beside it. Live only — the
    // seeded list scene is v1 list mode, which has no find
    // row, so seeded snaps stay unchanged by construction.
    let (find_matches, find_visible_text) = dock.find_matches();
    let mut header = col()
        .px(8.0)
        .pt(1.0)
        .gap(7.0)
        .child(source_row)
        .child(caption);
    if let Some(repo_row) = repo_filter_row(dock, t) {
        header = header.child(repo_row);
    }
    header = header.child(filter_row);
    if !dock.seeded {
        let mut find_row = row().items_center().gap(6.0).child(search(
            "diff-find",
            &dock.find_query,
            "Find in diff",
            "Find in diff",
            24.0,
            On::from(dock.search_focused == "diff-find"),
            t,
            |s: &mut State| &mut s.dock.find_query,
        ));
        let find_text = if dock.searching() {
            let total: usize = find_matches.iter().map(|(_, m)| m.count).sum();
            let text = find_count_text(total, find_visible_text, dock.find_truncated);
            find_row =
                find_row.child(label(&text, 11.0, 400.0, t.dim(0.45)).key("diff-find-count"));
            text
        } else {
            String::new()
        };
        find_row = find_row.child(spoken_announcer(
            "diff-find-announcer",
            find_spoken(dock.searching(), dock.find_loading(), &find_text),
        ));
        header = header.child(find_row);
    }
    pane = pane.child(header);
    if dock.diff_display_open {
        pane = pane.child(diff_display_menu(dock, t));
    }
    if !dock.seeded && dock.base_picker.base_menu && dock.source == Source::Branch {
        pane = pane.child(base_menu(dock, t));
    }
    if !dock.seeded && !dock.queued_comments().is_empty() {
        pane = pane.child(comment_bar(dock, t));
    }
    if dock.source == Source::Commit {
        pane = pane.child(history_pane(dock, t));
    }
    if dock.seeded {
        let all = changes_for(dock.source);
        let files = filter_files(all, &dock.changes_filter.text, |c| (c.path, None));
        if filtering && files.is_empty() && !all.is_empty() {
            return pane.child(
                col()
                    .key("dock-diff-empty")
                    .grow(1.0)
                    .center()
                    .px(20.0)
                    .child(
                        label("No files match this filter.", 12.0, 400.0, t.dim(0.62))
                            .wrap()
                            .center(),
                    ),
            );
        }
        let adds: u64 = files.iter().map(|c| u64::from(c.additions)).sum();
        let dels: u64 = files.iter().map(|c| u64::from(c.deletions)).sum();
        let mut list = col().key("dock-diff-list").w_full();
        for change in &files {
            list = list.child(change_row(
                change.path,
                u64::from(change.additions),
                u64::from(change.deletions),
                change.generated.into(),
                On::No,
                On::No,
                t,
            ));
        }
        let title = if filtering {
            format!("{} of {} files", files.len(), all.len())
        } else {
            format!(
                "{} {} changed",
                files.len(),
                if files.len() == 1 { "file" } else { "files" }
            )
        };
        // Shrinkable wrapper: with Commit history above,
        // header + list overflow the card bottom and clip
        // there (v1 refs: card ends y811, files header ink
        // y794-805); as fixed pane children they stretched
        // the whole card row to y818.
        return pane.child(
            col()
                .key("dock-diff-files")
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .mb(-7.0)
                // mt2/mb-1 under Commit history: footer ink
                // sat y793-804 vs ref y794-805 (04b022b
                // history); net-zero margin so the card
                // bottom does not stretch (mt2 alone did).
                // mt1 keeps the changes header on y521.
                .child(
                    files_header(
                        &title,
                        adds,
                        dels,
                        None,
                        (dock.source == Source::Commit).into(),
                        t,
                    )
                    .mt(if dock.source == Source::Commit {
                        2.0
                    } else {
                        1.0
                    })
                    .mb(if dock.source == Source::Commit {
                        -1.0
                    } else {
                        0.0
                    }),
                )
                .child(
                    list.scroll(ScrollSpec::default())
                        .grow(1.0)
                        .min_h(0.0)
                        .mt(-1.0),
                ),
        );
    }
    match dock
        .changes
        .data()
        .and_then(|data| data.files.as_ref().ok())
    {
        Some(all) if !all.is_empty() => {
            let source = dock.source_files();
            let files = dock.visible_files();
            if files.is_empty() {
                // v1: path filter over a non-empty repo
                // scope, else the chosen repo went clean.
                let text = if filtering && !source.is_empty() {
                    "No files match this filter.".to_owned()
                } else {
                    diff_repo_empty_label(dock.repo_filter.as_deref(), all.len())
                        .unwrap_or_else(|| "No files match this filter.".to_owned())
                };
                return pane.child(
                    col()
                        .key("dock-diff-empty")
                        .grow(1.0)
                        .center()
                        .px(20.0)
                        .child(label(&text, 12.0, 400.0, t.dim(0.62)).wrap().center()),
                );
            }
            let adds: u64 = files.iter().map(|f| f.additions).sum();
            let dels: u64 = files.iter().map(|f| f.deletions).sum();
            // Per-file staging (#109) + multi-select (#1623):
            // only uncommitted/staged describe the index.
            let staging = dock.staging();
            let git_files: &[GitFileStatus] = dock
                .changes
                .data()
                .and_then(|data| data.git.as_ref().ok())
                .map_or(&[], |git| &git.files);
            let status_of = |path: &str| git_files.iter().find(|file| file.path == path);
            let selected_files: Vec<&crate::dock_rpc::ChangeRow> = files
                .iter()
                .copied()
                .filter(|file| dock.selected_paths.contains(&file.path))
                .collect();
            let multi_selected = staging && selected_files.len() > 1;
            let title = if filtering {
                format!("{} of {} files", files.len(), source.len())
            } else {
                format!(
                    "{} {} changed",
                    files.len(),
                    if files.len() == 1 { "file" } else { "files" }
                )
            };
            // Same shrinkable wrapper as the seeded path:
            // header + list clip at the card bottom under
            // Commit history instead of stretching it.
            let mut files_col = col()
                .key("dock-diff-files")
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .mb(-7.0)
                .child(
                    files_header(
                        &title,
                        adds,
                        dels,
                        // Open all opens the diff tab when the
                        // tree holds any file (v1 `diff:`).
                        all.first().map(|f| f.path.clone()),
                        (dock.source == Source::Commit).into(),
                        t,
                    )
                    // Net-zero drop under Commit history,
                    // as the seeded path (04b022b refs:
                    // footer ink 1px low there).
                    .mt(if dock.source == Source::Commit {
                        1.0
                    } else {
                        0.0
                    })
                    .mb(if dock.source == Source::Commit {
                        -1.0
                    } else {
                        0.0
                    }),
                );
            if multi_selected {
                let statuses: Vec<Option<&GitFileStatus>> = selected_files
                    .iter()
                    .map(|file| status_of(&file.path))
                    .collect();
                files_col =
                    files_col.child(selection_bar(dock, &statuses, selected_files.len(), t));
            }
            let mut list = col().key("dock-diff-list").w_full();
            for change in &files {
                list = list.child(change_row(
                    &change.path,
                    change.additions,
                    change.deletions,
                    change.generated.into(),
                    (staging && dock.selected_paths.contains(&change.path)).into(),
                    staging.into(),
                    t,
                ));
                // Per-file actions hide while a batch is
                // selected; the bar owns the verbs then (v1).
                if staging
                    && !multi_selected
                    && let Some(status) = status_of(&change.path)
                {
                    list = list.child(file_action_row(dock, status, On::No, t));
                }
                // Matches unfold their file (v1): the summary
                // block under the row, first five lines.
                if let Some((_, found)) = find_matches.iter().find(|(path, _)| path == &change.path)
                    && found.count > 0
                {
                    list = list.child(find_match_summary(&change.path, found, t));
                }
                // Diff line comments (v1 #105): cards + editor
                // under their file. v1 mounts these in the
                // open file diff; this pane is the file list,
                // so they sit under the file row instead.
                // Binary files carry no comment surface (v1).
                if !change.binary {
                    list = list.child(comment_section(
                        dock,
                        &change.path,
                        On::Yes,
                        if staging && status_of(&change.path).is_some() && hunk_stageable(change) {
                            dock.hunk_verb()
                        } else {
                            None
                        },
                        t,
                    ));
                }
            }
            pane.child(
                files_col.child(
                    list.scroll(ScrollSpec::default())
                        .grow(1.0)
                        .min_h(0.0)
                        .mt(-1.0),
                ),
            )
        }
        Some(_) => {
            let text = if dock.source == Source::Thread {
                "No changes yet. Files the agent edits in this thread show up here with their diff."
                    .to_owned()
            } else {
                format!("No changes in this source. {}.", dock.source.label(dock))
            };
            pane.child(
                col()
                    .key("dock-diff-empty")
                    .grow(1.0)
                    .center()
                    .px(20.0)
                    .child(label(&text, 12.0, 400.0, t.dim(0.62)).wrap().center()),
            )
        }
        None => {
            if dock.changes.error().is_some()
                || dock.changes.data().is_some_and(|data| data.files.is_err())
            {
                pane.child(el().grow(1.0))
            } else {
                pane.child(loading_lines("dock-diff-loading", t).grow(1.0))
            }
        }
    }
}

/// Diff-tab patch body row cap before Show all (v1
/// UnifiedDiff `ROW_CAP`).
const DIFF_ROW_CAP: usize = 600;

/// Open-all diff tab (v1 DiffPane mode `all`): source
/// strip, filter/find, then every changed file as an
/// expandable patch card. A focused tab (`diff:<path>`)
/// holds only its file and paints no strip/filter/find
/// (v1 `!path` guards). Rich-Markdown and binary-meta
/// previews paint in the cards; image compare is owed.
fn diff_pane(dock: &Dock, reader: &crate::transcript::ReaderState<'_>, t: Tokens) -> El {
    if dock.thread_id.is_empty() {
        return dock_empty(
            "dock-diff-empty",
            &DIFF,
            "No thread yet",
            "Open a thread to see its changes.",
            t,
        );
    }
    let focused = dock.diff_view.focus.is_some();
    let mut pane = col().key("dock-diff-tab").grow(1.0).w_full().min_h(0.0);
    if let Some(reason) = dock.changes.error() {
        pane = pane.child(error_line(
            "dock-diff-tab-problem",
            "load the changes",
            reason,
            Retry::Changes,
            t,
        ));
    }
    if let Some(notice) = &dock.notice {
        pane = pane.child(
            label(notice, 11.0, 400.0, t.dim(0.62))
                .key("dock-diff-notice")
                .padding(12.0)
                .wrap(),
        );
    }
    if !focused {
        let sources = [
            Source::Thread,
            Source::Turn,
            Source::Uncommitted,
            Source::Staged,
            Source::Branch,
            Source::Commit,
        ];
        let selected = sources.iter().position(|s| *s == dock.source).unwrap_or(0);
        let (find_matches, find_visible_text) = dock.find_matches();
        let mut header = col()
            .px(8.0)
            .pt(4.0)
            .gap(7.0)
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
                        7.3,
                        Tone::Accent,
                        t,
                        move |s: &mut State, i: usize| s.dock.pick_source(sources[i]),
                    ))
                    .child(el().grow(1.0))
                    .child(icon_btn(
                        "diff-display",
                        &SLIDERS,
                        t,
                        t.dim(0.55),
                        |s: &mut State| {
                            s.dock.diff_display_open = !s.dock.diff_display_open;
                            s.dock.base_picker.base_menu = false;
                        },
                    )),
            )
            .child(
                label(&dock.source.label(dock), 11.0, 400.0, t.dim(0.45))
                    .h(14.0)
                    .pt(2.0)
                    .shrink()
                    .truncate(),
            );
        if let Some(repo_row) = repo_filter_row(dock, t) {
            header = header.child(repo_row);
        }
        // Same filter row as the Changes list (v1 DiffPane
        // header, both modes): shown-vs-total only when
        // nothing matches, polite announcer for the
        // narrowed result (v1 `diffFilesSpoken`).
        let mut filter_row = row().items_center().gap(6.0).child(search(
            "diff-files-filter",
            &dock.changes_filter,
            "Filter files",
            "Filter files",
            24.0,
            On::from(dock.search_focused == "diff-files-filter"),
            t,
            |s: &mut State| &mut s.dock.changes_filter,
        ));
        if !dock.changes_filter.text.trim().is_empty() && dock.visible_files().is_empty() {
            let total = dock
                .changes
                .data()
                .and_then(|data| data.files.as_ref().ok())
                .map_or(0, Vec::len);
            filter_row = filter_row.child(
                label(&format!("0 of {total}"), 11.0, 400.0, t.dim(0.45))
                    .key("diff-files-filter-count"),
            );
        }
        filter_row = filter_row.child(spoken_announcer(
            "diff-files-filter-announcer",
            dock.diff_files_spoken(),
        ));
        header = header.child(filter_row);
        let mut find_row = row().items_center().gap(6.0).child(search(
            "diff-find",
            &dock.find_query,
            "Find in diff",
            "Find in diff",
            24.0,
            On::from(dock.search_focused == "diff-find"),
            t,
            |s: &mut State| &mut s.dock.find_query,
        ));
        let find_text = if dock.searching() {
            let total: usize = find_matches.iter().map(|(_, m)| m.count).sum();
            let text = find_count_text(total, find_visible_text, dock.find_truncated);
            find_row =
                find_row.child(label(&text, 11.0, 400.0, t.dim(0.45)).key("diff-find-count"));
            text
        } else {
            String::new()
        };
        find_row = find_row.child(spoken_announcer(
            "diff-find-announcer",
            find_spoken(dock.searching(), dock.find_loading(), &find_text),
        ));
        header = header.child(find_row);
        pane = pane.child(header);
        if dock.diff_display_open {
            pane = pane.child(diff_display_menu(dock, t));
        }
    }
    if !dock.queued_comments().is_empty() {
        pane = pane.child(comment_bar(dock, t));
    }
    let files = dock.diff_tab_files();
    let loaded = dock.changes.data().is_some();
    if files.is_empty() {
        if !loaded && dock.changes.error().is_none() {
            return pane.child(loading_lines("dock-diff-tab-loading", t).grow(1.0));
        }
        let filtering = !dock.changes_filter.text.trim().is_empty();
        let all_len = dock
            .changes
            .data()
            .and_then(|data| data.files.as_ref().ok())
            .map_or(0, |all| all.len());
        let text = if focused {
            "That file has no diff in this thread anymore.".to_owned()
        } else if filtering && !dock.source_files().is_empty() {
            "No files match this filter.".to_owned()
        } else if let Some(label) = diff_repo_empty_label(dock.repo_filter.as_deref(), all_len) {
            label
        } else if dock.source == Source::Thread {
            "No changes yet. Files the agent edits in this thread show up here with their diff."
                .to_owned()
        } else {
            format!("No changes in this source. {}.", dock.source.label(dock))
        };
        return pane.child(
            col()
                .key("dock-diff-tab-empty")
                .grow(1.0)
                .center()
                .px(20.0)
                .child(label(&text, 12.0, 400.0, t.dim(0.62)).wrap().center()),
        );
    }
    let adds: u64 = files.iter().map(|f| f.additions).sum();
    let dels: u64 = files.iter().map(|f| f.deletions).sum();
    let filtering = !dock.changes_filter.text.trim().is_empty();
    // Denominator is the repo scope (v1 `sourceFiles`),
    // not every changed file in the group.
    let total_files = dock.source_files().len().max(files.len());
    let title = if filtering && !focused {
        format!("{} of {} files", files.len(), total_files)
    } else {
        format!(
            "{} {} changed",
            files.len(),
            if files.len() == 1 { "file" } else { "files" }
        )
    };
    let mut list = col().key("diff-tab-list").w_full().pt(2.0);
    for file in &files {
        list = list.child(diff_file_card(dock, file, reader, t));
    }
    pane.child(
        col()
            .key("dock-diff-tab-files")
            .grow(1.0)
            .shrink()
            .min_h(0.0)
            .child(
                row()
                    .h(38.0)
                    .items_center()
                    .gap(6.0)
                    .pl(14.0)
                    .pr(6.0)
                    .child(icon(&PENCIL, 14.0).color(t.text))
                    .child(label(&title, 14.0, 400.0, t.text).grow(1.0))
                    .child(label(&format!("+{adds}"), 11.0, 400.0, stat_ink(t).0))
                    .child(label(
                        &format!("\u{2212}{dels}"),
                        11.0,
                        400.0,
                        stat_ink(t).1,
                    ))
                    .child(button(
                        "diff-expand-all",
                        "Expand",
                        t,
                        ButtonKind::Ghost,
                        |s: &mut State| s.dock.set_all_diff_cards(On::Yes),
                    ))
                    .child(button(
                        "diff-collapse-all",
                        "Collapse",
                        t,
                        ButtonKind::Ghost,
                        |s: &mut State| s.dock.set_all_diff_cards(On::No),
                    )),
            )
            .child(list.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0)),
    )
}

/// One changed file's patch card (v1 FileDiff): bordered
/// card, header row toggles, the per-file
/// stage/unstage/discard row under it where staging
/// applies (even closed, v1), open body paints the
/// patch; a line click starts/extends a comment draft.
/// Hunk stage/unstage rides the hunk headers in
/// split/word layouts and labelled rows above the body
/// otherwise (v1 `HunkActionRows`).
fn diff_file_card(
    dock: &Dock,
    file: &ChangeRow,
    reader: &crate::transcript::ReaderState<'_>,
    t: Tokens,
) -> El {
    let open = dock.diff_card_open(file);
    let (name, folder) = match file.path.rsplit_once('/') {
        Some((folder, name)) => (name, folder),
        None => (file.path.as_str(), ""),
    };
    let (glyph, glyph_color) = crate::file_icons::paint_for_path(&file.path, t);
    let toggle_path = file.path.clone();
    let mut header = row()
        .key(format!("dock-file-diff-{}", file.path))
        .role("button")
        .label(file.path.clone())
        .a11y_selected(open)
        .h(32.0)
        .items_center()
        .gap(6.0)
        .px(8.0)
        .hover(t.wash(0.05))
        .on_press(move |s: &mut State| s.dock.toggle_diff_card(&toggle_path))
        .child(icon(if open { &CHEV_D } else { &CHEV_R }, 12.0).color(t.dim(0.55)))
        .child(icon(glyph, 14.0).color(glyph_color))
        .child(label(name, 13.0, 400.0, t.text).shrink().truncate());
    if !folder.is_empty() {
        header = header.child(label(folder, 12.0, 400.0, t.dim(0.40)).shrink().truncate());
    }
    if file.generated {
        header = header.child(
            row()
                .items_center()
                .ml(1.0)
                .px(6.0)
                .radius(10.0)
                .fill(if t.dark {
                    hue(0x0017_1717)
                } else {
                    hue(0x00E9_E8E2)
                })
                .child(label("generated", 10.0, 400.0, t.dim(0.62)).h(16.0)),
        );
    }
    header = header.child(el().grow(1.0));
    if file.additions > 0 {
        header = header.child(label(
            &format!("+{}", file.additions),
            11.0,
            400.0,
            stat_ink(t).0,
        ));
    }
    if file.deletions > 0 {
        header = header.child(label(
            &format!("\u{2212}{}", file.deletions),
            11.0,
            400.0,
            stat_ink(t).1,
        ));
    }
    let mut card = col()
        .key(format!("dock-diff-card-{}", file.path))
        .mx(8.0)
        .mb(6.0)
        .radius(6.0)
        .border(1.0, t.wash(0.10))
        .clip_rounded(6.0)
        .child(header);
    // File verbs in the card (v1 `fileActions`): only
    // where the source describes the index truthfully
    // and the daemon reported this file's state.
    let status = if dock.staging() {
        dock.changes
            .data()
            .and_then(|data| data.git.as_ref().ok())
            .and_then(|git| git.files.iter().find(|row| row.path == file.path))
    } else {
        None
    };
    if let Some(status) = status {
        card = card.child(file_action_row(dock, status, On::Yes, t));
    }
    if !open {
        return card;
    }
    // Rich Markdown (v1 FileDiff): a Markdown card opens
    // as its rendered document, Source keeps the patch
    // and line comments; the display-menu toggle turns
    // the preview off everywhere.
    let rich = !file.binary
        && dock.diff_settings.rich_markdown
        && preview_kind(&file.path) == Some(PreviewKind::Markdown);
    let show_preview = rich && !dock.diff_view.markdown_source.contains(&file.path);
    if rich {
        let owned = file.path.clone();
        card = card.child(row().items_center().px(10.0).pt(6.0).child(segmented(
            &format!("markdown-diff-view-{}", file.path),
            &["Preview", "Source"],
            usize::from(!show_preview),
            7.3,
            Tone::Neutral,
            t,
            move |s: &mut State, i: usize| {
                s.dock.set_markdown_source(&owned, On::from(i == 1));
            },
        )));
    }
    if file.binary {
        return card.child(binary_diff_body(dock, file, t));
    }
    if show_preview {
        card = card.child(markdown_diff_body(dock, file, reader, t));
        // Queued comments still show in Preview; the
        // Comment start row is Source-only (v1).
        let ready = dock.diff_view.patches.iter().any(|(kept, state)| {
            kept == &file.path && matches!(state, DiffPatchState::Ready { .. })
        });
        if ready {
            card = card.child(comment_section(dock, &file.path, On::No, None, t));
        }
        return card;
    }
    let state = dock
        .diff_view
        .patches
        .iter()
        .find(|(kept, _)| kept == &file.path)
        .map(|(_, state)| state);
    match state {
        None | Some(DiffPatchState::Loading) => {
            card = card.child(loading_lines(
                &format!("dock-diff-loading-{}", file.path),
                t,
            ));
        }
        Some(DiffPatchState::Failed(reason)) => {
            let retry_path = file.path.clone();
            card = card.child(
                col()
                    .key(format!("dock-diff-problem-{}", file.path))
                    .padding(8.0)
                    .gap(6.0)
                    .child(label(
                        "Couldn\u{2019}t load this diff.",
                        13.0,
                        500.0,
                        t.text,
                    ))
                    .child(label(reason, 12.0, 400.0, t.dim(0.62)).wrap())
                    .child(row().child(button(
                        &format!("dock-diff-retry-{}", file.path),
                        "Retry",
                        t,
                        ButtonKind::Ghost,
                        move |s: &mut State| s.dock.retry_diff_patch(&retry_path),
                    ))),
            );
        }
        Some(DiffPatchState::Ready { patch, truncated }) => {
            // Split/word layouts render their own hunk
            // headers, so the hunk control sits there; a
            // whitespace-filtered patch renumbers hunks,
            // so it keeps the labelled rows, indexed
            // against the raw patch staging uses (v1
            // `headerHunks`).
            let (split, word) = diff_layout(dock);
            let header_hunks = status.is_some()
                && hunk_stageable(file)
                && *truncated == Truncated::No
                && !dock.diff_settings.hide_whitespace
                && (split || word);
            if status.is_some()
                && hunk_stageable(file)
                && *truncated == Truncated::No
                && !header_hunks
            {
                card = card.child(hunk_action_rows(dock, file, patch, t));
            }
            card = card.child(diff_patch_body(dock, file, patch, header_hunks.into(), t));
            if *truncated == Truncated::Yes {
                card = card.child(
                    label(
                        "This diff is too large to show in full. Open the file in your editor to see the remaining changes.",
                        11.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .padding(12.0)
                    .wrap(),
                );
            }
            if status.is_some()
                && let Some(row_) = picked_lines_row(dock, file, patch, *truncated, t)
            {
                card = card.child(row_);
            }
            card = card.child(comment_section(
                dock,
                &file.path,
                On::Yes,
                if status.is_some() && hunk_stageable(file) {
                    dock.hunk_verb()
                } else {
                    None
                },
                t,
            ));
        }
    }
    card
}

/// Rich-Markdown card body (v1 `MarkdownDiff`): the
/// rendered document at the after revision, the last
/// version for a deleted file; a preview that cannot
/// load says so and leaves Source as the way in.
fn markdown_diff_body(
    dock: &Dock,
    file: &ChangeRow,
    reader: &crate::transcript::ReaderState<'_>,
    t: Tokens,
) -> El {
    let load = dock
        .diff_view
        .blobs
        .iter()
        .find(|entry| entry.path == file.path)
        .and_then(|entry| match &entry.card {
            BlobCard::Markdown(load) => Some(load),
            BlobCard::Binary { .. } => None,
        });
    match load {
        None | Some(BlobLoad::Loading) => {
            loading_lines(&format!("dock-markdown-loading-{}", file.path), t)
        }
        Some(BlobLoad::Unavailable) => label(
            "Preview unavailable. Switch to Source to see the diff.",
            11.0,
            400.0,
            t.dim(0.62),
        )
        .padding(12.0)
        .wrap(),
        Some(BlobLoad::Ready(source)) => {
            let mut body = col()
                .key(format!("dock-markdown-diff-{}", file.path))
                .gap(4.0)
                .px(12.0)
                .py(8.0);
            if file.status == "deleted" {
                body = body.child(label(
                    "Deleted file. Showing the last version.",
                    11.0,
                    400.0,
                    t.dim(0.45),
                ));
            }
            if source.trim().is_empty() {
                body.child(label("This file is empty.", 11.0, 400.0, t.dim(0.62)))
            } else {
                body.child(crate::transcript::markdown_el(
                    &format!("dock-markdown-doc-{}", file.path),
                    source,
                    t,
                    reader,
                ))
            }
        }
    }
}

/// Binary card body (v1 `BinaryDiff` meta view): status
/// pill, detected kind, size + delta, short blob ids,
/// expandable header hex. No range reads v1's plain
/// line; the image side-by-side/overlay compare is
/// owed, so raster files paint meta too.
fn binary_diff_body(dock: &Dock, file: &ChangeRow, t: Tokens) -> El {
    let entry = dock
        .diff_view
        .blobs
        .iter()
        .find(|entry| entry.path == file.path);
    let Some(BlobEntry {
        card:
            BlobCard::Binary {
                before,
                after,
                show_hex,
            },
        ..
    }) = entry
    else {
        return label("Binary file changed", 11.0, 400.0, t.dim(0.62)).padding(12.0);
    };
    let (Some(before), Some(after)) = (before, after) else {
        return loading_lines(&format!("dock-binary-loading-{}", file.path), t);
    };
    fn meta(side: &BlobSide) -> Option<(&String, u64, &Option<String>, &String)> {
        match side {
            BlobSide::Meta {
                label,
                size,
                oid,
                header_hex,
            } => Some((label, *size, oid, header_hex)),
            BlobSide::Missing | BlobSide::Error(_) => None,
        }
    }
    let before_meta = meta(before);
    let after_meta = meta(after);
    if let BlobSide::Error(message) = before
        && after_meta.is_none()
    {
        return label(
            &format!("Binary file changed \u{00b7} {message}"),
            11.0,
            400.0,
            t.dim(0.62),
        )
        .padding(12.0)
        .wrap();
    }
    if let BlobSide::Error(message) = after
        && before_meta.is_none()
    {
        return label(
            &format!("Binary file changed \u{00b7} {message}"),
            11.0,
            400.0,
            t.dim(0.62),
        )
        .padding(12.0)
        .wrap();
    }
    let (green, red) = stat_ink(t);
    let badge = match file.status.as_str() {
        "added" => green,
        "deleted" => red,
        _ => t.dim(0.62),
    };
    let kind = after_meta
        .map(|(label, ..)| label.as_str())
        .or_else(|| before_meta.map(|(label, ..)| label.as_str()))
        .unwrap_or("Binary file");
    let mut head = row()
        .items_center()
        .gap(8.0)
        .child(
            row()
                .px(6.0)
                .py(1.0)
                .radius(999.0)
                .fill(badge.alpha(0.14))
                .child(label(binary_status_label(&file.status), 10.0, 600.0, badge)),
        )
        .child(label(kind, 11.0, 500.0, t.dim(0.62)));
    let size_summary = match (before_meta, after_meta) {
        (Some((_, before_size, ..)), Some((_, after_size, ..))) => Some(format!(
            "{} \u{2192} {}",
            format_bytes(before_size),
            format_bytes(after_size)
        )),
        (None, Some((_, size, ..))) => Some(format_bytes(size)),
        (Some((_, size, ..)), None) => Some(format!("{} deleted", format_bytes(size))),
        (None, None) => None,
    };
    if let Some(summary) = size_summary {
        head = head.child(label(&summary, 11.0, 400.0, t.dim(0.45)));
    }
    if let (Some((_, before_size, ..)), Some((_, after_size, ..))) = (before_meta, after_meta) {
        let (delta, sign) = format_byte_delta(before_size, after_size);
        let ink = match sign {
            "add" => green,
            "del" => red,
            _ => t.dim(0.45),
        };
        head = head.child(label(&delta, 11.0, 400.0, ink));
    }
    let short = |side: Option<(&String, u64, &Option<String>, &String)>| {
        side.and_then(|(_, _, oid, _)| {
            oid.as_ref()
                .map(|oid| oid.chars().take(7).collect::<String>())
        })
    };
    let oid_label = match (short(before_meta), short(after_meta)) {
        (Some(before), Some(after)) => Some(format!("{before} \u{2192} {after}")),
        (before, after) => after.or(before),
    };
    if let Some(oid) = oid_label {
        head = head.child(label(&oid, 11.0, 400.0, t.dim(0.45)).font(font(11.0, 400.0).mono()));
    }
    let before_bytes = before_meta.map_or_else(Vec::new, |(_, _, _, hex)| parse_hex(hex));
    let after_bytes = after_meta.map_or_else(Vec::new, |(_, _, _, hex)| parse_hex(hex));
    let has_hex = !before_bytes.is_empty() || !after_bytes.is_empty();
    head = head.child(el().grow(1.0));
    if has_hex {
        let owned = file.path.clone();
        head = head.child(button(
            &format!("binary-hex-toggle-{}", file.path),
            if *show_hex {
                "Hide header"
            } else {
                "Inspect header"
            },
            t,
            ButtonKind::Ghost,
            move |s: &mut State| s.dock.toggle_binary_hex(&owned),
        ));
    }
    let mut body = col()
        .key(format!("dock-binary-diff-{}", file.path))
        .gap(6.0)
        .px(12.0)
        .py(8.0)
        .child(head);
    if *show_hex && has_hex {
        let mut panel = col()
            .gap(6.0)
            .padding(8.0)
            .radius(6.0)
            .border(1.0, t.wash(0.10))
            .fill(t.wash(0.02));
        if !before_bytes.is_empty() {
            panel = panel.child(hex_dump_block(
                if after_bytes.is_empty() {
                    "Deleted header (first 64 bytes)"
                } else {
                    "Before (first 64 bytes)"
                },
                &before_bytes,
                (!after_bytes.is_empty()).then_some(after_bytes.as_slice()),
                red,
                t,
            ));
        }
        if !after_bytes.is_empty() {
            panel = panel.child(hex_dump_block(
                if before_bytes.is_empty() {
                    "Added header (first 64 bytes)"
                } else {
                    "After (first 64 bytes)"
                },
                &after_bytes,
                (!before_bytes.is_empty()).then_some(before_bytes.as_slice()),
                green,
                t,
            ));
        }
        body = body.child(panel);
    }
    body
}

/// One header hex dump (v1 `HexDumpBlock`): offset,
/// bytes with changed ones tinted, ASCII gutter.
fn hex_dump_block(title: &str, bytes: &[u8], other: Option<&[u8]>, tint: Color, t: Tokens) -> El {
    let mut block = col().gap(2.0).child(label(title, 10.0, 600.0, tint));
    for row_data in format_hex_rows(bytes, other, 16) {
        let mut line = row().items_center().gap(8.0).child(
            label(&row_data.offset, 11.0, 400.0, t.dim(0.45))
                .font(font(11.0, 400.0).mono())
                .w(34.0),
        );
        let mut cells = row().items_center().gap(2.0);
        for byte in &row_data.bytes {
            let mut cell = label(
                &byte.hex,
                11.0,
                400.0,
                if byte.changed { tint } else { t.dim(0.62) },
            )
            .font(font(11.0, 400.0).mono())
            .w(18.0)
            .center()
            .radius(2.0);
            if byte.changed {
                cell = cell.fill(tint.alpha(0.16));
            }
            cells = cells.child(cell);
        }
        line = line.child(cells).child(
            label(&row_data.ascii, 11.0, 400.0, t.dim(0.45))
                .font(font(11.0, 400.0).mono())
                .ml(4.0),
        );
        block = block.child(line);
    }
    block
}

/// v1 `--color-background-elevated-secondary` at the
/// default contrast: ink alpha 0.04 light / 0.006 dark
/// (theme.logic derived tokens, contrast curve at 0).
/// Hunk headers and find-lit split cells paint it.
fn elevated_secondary(t: Tokens) -> Color {
    t.wash(if t.dark { 0.006 } else { 0.04 })
}

/// A split cell is find-lit when its line contains the
/// trimmed query, case-insensitive (v1 `SplitDiff`).
fn find_lit(text: &str, needle: &str) -> bool {
    !needle.is_empty() && text.to_lowercase().contains(needle)
}

/// One diff line's text: plain, or word-diff segments with
/// changed runs tinted + semibold (v1 `WordDiffText`).
/// Split rows paint 12/19.8 mono, unified 13/21.45 (v1
/// `SplitDiff` vs `WordUnifiedDiff`).
fn diff_line_text(
    text: &str,
    segments: Option<&[crate::dock_rpc::WordSegment]>,
    ink: Color,
    split: On,
    t: Tokens,
) -> El {
    let (size, lh) = if split == On::Yes {
        (12.0, 19.8)
    } else {
        (13.0, 21.45)
    };
    let Some(segments) = segments.filter(|segs| segs.iter().any(|seg| seg.changed)) else {
        return label(text, size, 400.0, t.text)
            .font(font(size, 400.0).mono().lh(lh))
            .grow(1.0)
            .shrink()
            .truncate();
    };
    let mut joined = String::new();
    let mut spans = Vec::new();
    for segment in segments {
        let start = joined.len();
        joined.push_str(&segment.text);
        if segment.changed {
            spans.push(
                Span::new(start, joined.len())
                    .weight(600.0)
                    .bg(ink.alpha(0.28), 0.0),
            );
        }
    }
    rich(joined, spans)
        .font(font(size, 400.0).mono().lh(lh))
        .color(t.text)
        .grow(1.0)
        .shrink()
        .truncate()
}

/// Effective diff layout (v1 `effectiveDiffLayout`):
/// the thread choice wins over the device default;
/// word segments pair like split.
fn diff_layout(dock: &Dock) -> (bool, bool) {
    let split = match dock.diff_layout_choice.as_deref() {
        Some("split") => true,
        Some("unified") => false,
        _ => dock.diff_settings.layout_split,
    };
    (split, dock.diff_settings.word_diff)
}

/// The stage/unstage control for one hunk (v1
/// `hunkAction`): disabled while a write runs or the
/// fragment cannot be cut (that file stages by file).
fn hunk_button(dock: &Dock, file: &ChangeRow, patch: &str, index: usize, t: Tokens) -> El {
    let verb = dock.hunk_verb().unwrap_or(FileVerb::Stage);
    let fragment = hunk_patch(patch, index);
    let busy = dock.file_busy.is_some() || dock.busy.is_some() || dock.file_blocked(verb).is_some();
    let path = file.path.clone();
    verb_button_labelled(
        format!("{}-hunk-{}-{index}", verb.label().to_lowercase(), file.path),
        &format!("{} hunk", verb.label()),
        format!("{} hunk {} in {}", verb.label(), index + 1, file.path),
        t,
        if busy || fragment.is_none() {
            VerbKind::Disabled
        } else {
            VerbKind::Ghost
        },
        move |s: &mut State| {
            if let Some(fragment) = &fragment {
                s.dock.act_on_hunk(
                    verb,
                    path.clone(),
                    fragment.clone(),
                    format!("hunk {}", index + 1),
                    HunkPick::Whole,
                );
            }
        },
    )
}

/// Stage/unstage just the picked lines (v1 FileDiff
/// line staging, #109): rides the comment pick — click
/// a line, click another to extend. A refused pick
/// paints v1's reason beside the disabled control,
/// never stages in part. `None` where line staging
/// does not apply (no draft here, no staging source,
/// whitespace-filtered or truncated patch: both
/// renumber or drop lines the fragment needs).
fn picked_lines_row(
    dock: &Dock,
    file: &ChangeRow,
    patch: &str,
    truncated: Truncated,
    t: Tokens,
) -> Option<El> {
    let verb = dock.hunk_verb()?;
    if !hunk_stageable(file) || truncated == Truncated::Yes || dock.diff_settings.hide_whitespace {
        return None;
    }
    let draft = dock
        .comment_draft
        .as_ref()
        .filter(|draft| draft.path == file.path)?;
    let start: u64 = draft.start.text.trim().parse().ok()?;
    let end: u64 = draft.end.text.trim().parse().ok()?;
    let verdict = line_range_patch(patch, draft.side, start, end);
    let busy = dock.file_busy.is_some() || dock.busy.is_some() || dock.file_blocked(verb).is_some();
    let (text, kind) = match &verdict {
        Ok(range) => (
            format!(
                "{} {} {}",
                verb.label(),
                range.changed,
                if range.changed == 1 { "line" } else { "lines" }
            ),
            if busy {
                ButtonKind::Disabled
            } else {
                ButtonKind::Secondary
            },
        ),
        Err(_) => (format!("{} lines", verb.label()), ButtonKind::Disabled),
    };
    let path = file.path.clone();
    let mut row_ = row()
        .key(format!("picked-lines-{}", file.path))
        .items_center()
        .justify_end()
        .gap(6.0)
        .mx(8.0)
        .pt(6.0);
    if let Err(reason) = &verdict {
        row_ = row_.child(
            label(reason, 11.0, 400.0, t.dim(0.62))
                .grow(1.0)
                .shrink()
                .truncate(),
        );
    }
    Some(row_.child(button(
        &format!("{}-lines-{}", verb.label().to_lowercase(), file.path),
        &text,
        t,
        kind,
        move |s: &mut State| {
            // The pick closes when the write lands (v1
            // `onActLines`); a failed write keeps it.
            if let Ok(range) = &verdict {
                s.dock.act_on_hunk(
                    verb,
                    path.clone(),
                    range.patch.clone(),
                    format!(
                        "{} changed {}",
                        range.changed,
                        if range.changed == 1 { "line" } else { "lines" }
                    ),
                    HunkPick::Lines,
                );
            }
        },
    )))
}

/// One row per hunk with its stage/unstage control
/// (v1 `HunkActionRows`), for layouts whose hunk
/// headers cannot carry it: each row names its hunk by
/// number and line range so it maps to the header
/// below it. Pad 10/6/2, label 12 secondary, gap 4.
fn hunk_action_rows(dock: &Dock, file: &ChangeRow, patch: &str, t: Tokens) -> El {
    let rows = parse_patch_rows(patch);
    let mut hunks: Vec<(u64, u64, usize, usize)> = Vec::new();
    for row in &rows {
        match row {
            PatchRow::Hunk {
                new_start,
                new_count,
                ..
            } => hunks.push((*new_start, new_start + new_count.saturating_sub(1), 0, 0)),
            PatchRow::Line { kind, .. } => {
                if let Some(hunk) = hunks.last_mut() {
                    match kind {
                        FindLineKind::Add => hunk.2 += 1,
                        FindLineKind::Del => hunk.3 += 1,
                        FindLineKind::Ctx => {}
                    }
                }
            }
        }
    }
    if hunks.is_empty() {
        return el().size(0.0, 0.0);
    }
    let mut col_ = col().pl(10.0).pr(6.0).py(2.0);
    for (index, (start, end, adds, dels)) in hunks.iter().enumerate() {
        col_ = col_.child(
            row()
                .items_center()
                .gap(4.0)
                .child(
                    label(
                        &format!(
                            "Hunk {} \u{b7} Lines {start}-{end} \u{b7} +{adds} \u{2212}{dels}",
                            index + 1
                        ),
                        12.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .grow(1.0)
                    .shrink()
                    .truncate(),
                )
                .child(hunk_button(dock, file, patch, index, t)),
        );
    }
    col_
}

/// Diff patch body: unified 13px mono / split 12px,
/// gutters, sign, add/del wash at 0.08, colorblind
/// palette swaps the inks, 600 rows then Show all.
/// No text changes paints v1's line.
fn diff_patch_body(dock: &Dock, file: &ChangeRow, patch: &str, header_hunks: On, t: Tokens) -> El {
    let rows = parse_patch_rows(patch);
    if rows.is_empty() {
        return label("No text changes", 11.0, 400.0, t.dim(0.62)).padding(12.0);
    }
    // Hide whitespace-only changes (v1 FileDiffCard):
    // the toggle filters the shown patch, a file left
    // with only whitespace says so, and what folded is
    // named under the body.
    let (rows, hidden_label) = if dock.diff_settings.hide_whitespace {
        let filtered = hide_whitespace_only(rows);
        if filtered.whitespace_only {
            return label(
                "Only whitespace changes in this file.",
                11.0,
                400.0,
                t.dim(0.62),
            )
            .padding(12.0);
        }
        let label = whitespace_hidden_label(filtered.hidden_hunks, filtered.hidden_lines);
        (filtered.rows, label)
    } else {
        (rows, None)
    };
    let (add_ink, del_ink) = if dock.diff_settings.palette_colorblind {
        (hue(0x0000_72B2), hue(0x00D5_5E00))
    } else {
        (t.green, t.red)
    };
    let (split, word) = diff_layout(dock);
    // Find lighting reaches split cells only (v1 passes
    // `query` to SplitDiff, never to the unified body).
    let needle = if dock.searching() {
        dock.find_query.text.trim().to_lowercase()
    } else {
        String::new()
    };
    // Segments per line-row index, from each hunk's pairs.
    let mut segments: HashMap<usize, Vec<crate::dock_rpc::WordSegment>> = HashMap::new();
    if word {
        let mut hunk: Vec<usize> = Vec::new();
        let flush = |hunk: &mut Vec<usize>, segments: &mut HashMap<_, _>| {
            let lines: Vec<&PatchRow> = hunk.iter().map(|at| &rows[*at]).collect();
            for (left, right) in crate::dock_rpc::split_pairs(&lines) {
                let (Some(left), Some(right)) = (left, right) else {
                    continue;
                };
                if let (
                    PatchRow::Line {
                        kind: FindLineKind::Del,
                        text: removed,
                        ..
                    },
                    PatchRow::Line {
                        kind: FindLineKind::Add,
                        text: added,
                        ..
                    },
                ) = (lines[left], lines[right])
                {
                    let (removed_segs, added_segs) =
                        crate::dock_rpc::word_diff_segments(removed, added);
                    segments.insert(hunk[left], removed_segs);
                    segments.insert(hunk[right], added_segs);
                }
            }
            hunk.clear();
        };
        for (at, row) in rows.iter().enumerate() {
            match row {
                PatchRow::Hunk { .. } => flush(&mut hunk, &mut segments),
                PatchRow::Line { .. } => hunk.push(at),
            }
        }
        flush(&mut hunk, &mut segments);
    }
    // Picked range highlight (v1 `pickedRows`): the
    // comment pick paints accent wash + accent gutter
    // numbers over the add/del tint, both layouts.
    let picked: Vec<bool> = dock
        .comment_draft
        .as_ref()
        .filter(|draft| draft.path == file.path)
        .and_then(|draft| {
            let start: u64 = draft.start.text.trim().parse().ok()?;
            let end: u64 = draft.end.text.trim().parse().ok()?;
            Some(picked_rows(&rows, draft.side, start, end))
        })
        .unwrap_or_else(|| vec![false; rows.len()]);
    let ink_of = |kind: FindLineKind| match kind {
        FindLineKind::Add => add_ink,
        FindLineKind::Del => del_ink,
        FindLineKind::Ctx => t.dim(0.45),
    };
    let bg_of = |kind: FindLineKind| match kind {
        FindLineKind::Add => add_ink.alpha(0.08),
        FindLineKind::Del => del_ink.alpha(0.08),
        FindLineKind::Ctx => Color::TRANSPARENT,
    };
    let total_lines = rows
        .iter()
        .filter(|row| matches!(row, PatchRow::Line { .. }))
        .count();
    // Split cap counts paired rows (v1 SplitDiff totalRows).
    let total = if split {
        let mut count = 0;
        let mut hunk: Vec<&PatchRow> = Vec::new();
        for row in &rows {
            match row {
                PatchRow::Hunk { .. } => {
                    count += crate::dock_rpc::split_pairs(&hunk).len();
                    hunk.clear();
                }
                PatchRow::Line { .. } => hunk.push(row),
            }
        }
        count + crate::dock_rpc::split_pairs(&hunk).len()
    } else {
        total_lines
    };
    let show_all = dock.diff_view.show_all.contains(&file.path);
    let mut budget = if show_all { usize::MAX } else { DIFF_ROW_CAP };
    let mut body = col().key(format!("dock-diff-body-{}", file.path)).w_full();
    let mut at = 0;
    let mut hunk_index = 0;
    while at < rows.len() {
        match &rows[at] {
            PatchRow::Hunk {
                old_start,
                old_count,
                new_start,
                new_count,
                header,
            } => {
                if budget == 0 {
                    break;
                }
                let text = if header.is_empty() {
                    format!("@@ -{old_start},{old_count} +{new_start},{new_count} @@")
                } else {
                    format!("@@ -{old_start},{old_count} +{new_start},{new_count} @@ {header}")
                };
                let mut head = row()
                    .items_center()
                    .px(8.0)
                    .py(3.0)
                    .fill(elevated_secondary(t))
                    .child(
                        label(&text, 11.0, 400.0, t.dim(0.45))
                            .grow(1.0)
                            .shrink()
                            .truncate(),
                    );
                if header_hunks == On::Yes {
                    head = head.child(hunk_button(dock, file, patch, hunk_index, t));
                }
                body = body.child(head);
                hunk_index += 1;
                at += 1;
            }
            PatchRow::Line { .. } if split => {
                // One hunk's paired rows (v1 SplitDiff cells:
                // gutter, sign, text; right cell hairline).
                let start = at;
                while at < rows.len() && matches!(rows[at], PatchRow::Line { .. }) {
                    at += 1;
                }
                let lines: Vec<&PatchRow> = rows[start..at].iter().collect();
                for (left, right) in crate::dock_rpc::split_pairs(&lines) {
                    if budget == 0 {
                        break;
                    }
                    budget -= 1;
                    let cell = |side_at: Option<usize>, side: Side| {
                        let is_picked = side_at.is_some_and(|at| picked[start + at]);
                        let cell = row().grow(1.0).shrink().items_center().border_sides(
                            if side == Side::Old {
                                [0.0, 0.0, 0.0, 3.0]
                            } else {
                                [0.0; 4]
                            },
                            if is_picked {
                                t.accent()
                            } else {
                                Color::TRANSPARENT
                            },
                        );
                        let Some(side_at) = side_at else {
                            return cell.child(el().size(0.0, 19.8));
                        };
                        let PatchRow::Line {
                            kind,
                            text,
                            old_no,
                            new_no,
                        } = lines[side_at]
                        else {
                            return cell;
                        };
                        let line_no = match side {
                            Side::New => new_no.unwrap_or(0),
                            Side::Old => old_no.unwrap_or(0),
                        };
                        let click_path = file.path.clone();
                        cell.key(format!(
                            "dock-diff-split-{}-{}-{}",
                            file.path,
                            old_no.unwrap_or(0),
                            new_no.unwrap_or(0)
                        ))
                        .role("button")
                        .label(format!("Comment on line {line_no} in {}", file.path))
                        .fill(if is_picked {
                            t.accent().alpha(0.32)
                        } else if find_lit(text, &needle) {
                            elevated_secondary(t)
                        } else {
                            bg_of(*kind)
                        })
                        .hover(t.wash(0.05))
                        .on_press(move |s: &mut State| {
                            s.dock.pick_diff_line(&click_path, side, line_no)
                        })
                        .child(
                            label(
                                &match side {
                                    Side::New => new_no,
                                    Side::Old => old_no,
                                }
                                .map_or_else(String::new, |no| no.to_string()),
                                11.0,
                                if is_picked { 600.0 } else { 400.0 },
                                if is_picked {
                                    t.accent_fg()
                                } else {
                                    t.dim(0.40)
                                },
                            )
                            .w(36.0)
                            .pr(6.0),
                        )
                        .child(label(kind.sign(), 12.0, 400.0, ink_of(*kind)).w(12.0))
                        .child(diff_line_text(
                            text,
                            segments.get(&(start + side_at)).map(Vec::as_slice),
                            ink_of(*kind),
                            On::Yes,
                            t,
                        ))
                    };
                    body = body.child(
                        row()
                            .w_full()
                            .child(cell(left, Side::Old))
                            .child(el().w(1.0).fill(t.border_light()))
                            .child(cell(right, Side::New)),
                    );
                }
            }
            PatchRow::Line {
                kind,
                text,
                old_no,
                new_no,
            } => {
                if budget == 0 {
                    break;
                }
                budget -= 1;
                let (side, line_no) = match (new_no, old_no) {
                    (Some(no), _) => (Side::New, *no),
                    (None, Some(no)) => (Side::Old, *no),
                    (None, None) => (Side::New, 0),
                };
                let click_path = file.path.clone();
                let is_picked = picked[at];
                let gutter = if is_picked {
                    t.accent_fg()
                } else {
                    t.dim(0.40)
                };
                let gutter_weight = if is_picked { 600.0 } else { 400.0 };
                body = body.child(
                    row()
                        .key(format!(
                            "dock-diff-line-{}-{}-{}",
                            file.path,
                            old_no.unwrap_or(0),
                            new_no.unwrap_or(0)
                        ))
                        .role("button")
                        .label(format!("Comment on line {line_no} in {}", file.path))
                        .items_center()
                        .border_sides(
                            [0.0, 0.0, 0.0, 3.0],
                            if is_picked {
                                t.accent()
                            } else {
                                Color::TRANSPARENT
                            },
                        )
                        .fill(if is_picked {
                            t.accent().alpha(0.32)
                        } else {
                            bg_of(*kind)
                        })
                        .hover(t.wash(0.05))
                        .on_press(move |s: &mut State| {
                            s.dock.pick_diff_line(&click_path, side, line_no)
                        })
                        .child(
                            label(
                                &old_no.map_or_else(String::new, |no| no.to_string()),
                                11.0,
                                gutter_weight,
                                gutter,
                            )
                            .w(36.0)
                            .pr(6.0),
                        )
                        .child(
                            label(
                                &new_no.map_or_else(String::new, |no| no.to_string()),
                                11.0,
                                gutter_weight,
                                gutter,
                            )
                            .w(36.0)
                            .pr(6.0),
                        )
                        .child(label(kind.sign(), 12.0, 400.0, ink_of(*kind)).w(12.0))
                        .child(diff_line_text(
                            text,
                            segments.get(&at).map(Vec::as_slice),
                            ink_of(*kind),
                            On::No,
                            t,
                        )),
                );
                at += 1;
            }
        }
    }
    if let Some(hidden) = &hidden_label {
        body = body.child(label(hidden, 11.0, 400.0, t.dim(0.62)).padding(12.0));
    }
    if !show_all && total > DIFF_ROW_CAP {
        let expand_path = file.path.clone();
        body = body.child(
            row()
                .key(format!("dock-diff-show-all-{}", file.path))
                .role("button")
                .label("Show all rows")
                .center()
                .py(6.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    if !s.dock.diff_view.show_all.contains(&expand_path) {
                        s.dock.diff_view.show_all.push(expand_path.clone());
                    }
                })
                .child(label(
                    &format!("Show all {total} rows"),
                    11.0,
                    400.0,
                    t.dim(0.62),
                )),
        );
    }
    body
}

// --- Explorer + editor ------------------------------------------

fn tree_visible(dock: &Dock, path: &str, depth: usize) -> bool {
    // A row paints when every ancestor directory is expanded.
    let mut rest = path;
    for _ in 0..depth {
        let Some((parent, _)) = rest.rsplit_once('/') else {
            return false;
        };
        if !dock.expanded.iter().any(|dir| dir == parent) {
            return false;
        }
        rest = parent;
    }
    true
}

/// One Explorer row on screen (v1 `TreeRow`).
#[derive(Clone, PartialEq, Eq, Debug)]
struct TreeEntry {
    path: String,
    name: String,
    depth: usize,
    kind: TreeKind,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TreeKind {
    File,
    Dir,
    /// Loading / Couldn't read / Empty / No matching
    /// files; `retry` rows re-read their folder.
    State {
        retry: bool,
    },
}

impl TreeEntry {
    fn key(&self) -> String {
        match self.kind {
            TreeKind::State { .. } => format!("dock-file-state-{}", self.path),
            _ => format!("dock-file-{}", self.path),
        }
    }
}

/// Tree key wiring shared by file, directory, and
/// state rows: the row the keyboard lands on takes
/// Rune focus and scrolls into view (v1 container
/// `onKeyDown` + `scrollToRow`).
fn tree_key_handler() -> impl Fn(&mut State, &KeyEvent, &mut rune::Tx) -> bool {
    // Keys route by the dock's focus index, as v1's
    // container handler does, whichever row holds
    // Rune focus.
    move |s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx| {
        let Some(next) = s.dock.tree_key(&ev.key, ev.mods) else {
            return false;
        };
        if let Some(entry) = s.dock.tree_entries().get(next) {
            tx.focus(entry.key(), true);
            tx.scroll_into_view_in("dock-file-tree", entry.key());
        }
        true
    }
}

/// One Explorer tree row (seeded + live share geometry).
#[expect(
    clippy::too_many_arguments,
    reason = "row identity, state, and geometry travel together"
)]
fn tree_row(
    path: &str,
    name: &str,
    depth: usize,
    is_dir: On,
    selected: On,
    expanded: On,
    focused: On,
    index: usize,
    t: Tokens,
) -> El {
    let (is_dir, selected, expanded, focused) = (
        is_dir == On::Yes,
        selected == On::Yes,
        expanded == On::Yes,
        focused == On::Yes,
    );
    // Files paint their registry mark + colour
    // (00aa03d: Cargo.lock is the rust mark, a bare
    // `.lock` the lock glyph, .md the markdown mark);
    // folders keep the pack folder.
    let (glyph, glyph_color) = if is_dir {
        (
            if expanded { &FOLDER_OPEN } else { &FOLDER },
            if expanded { t.text } else { t.dim(0.62) },
        )
    } else {
        crate::file_icons::paint_for_path(path, t)
    };
    let owned = path.to_owned();
    let guide = if depth > 0 {
        el().w(1.0).h(28.0).fill(t.dim(0.07)).absolute(
            13.0 + 14.0 * f32::from(u8::try_from(depth - 1).unwrap_or(0)),
            0.0,
        )
    } else {
        el().size(0.0, 0.0)
    };
    row()
        .key(format!("dock-file-{path}"))
        .role("treeitem")
        .label(name.to_owned())
        .a11y_selected(selected)
        .focusable(true)
        .focus_selected(focused)
        .on_key(tree_key_handler())
        // Pitch 29, selected fill 28 (195-222 in
        // the refs) with the gap below the row.
        .h(28.0)
        .mb(1.0)
        .items_center()
        .gap(6.0)
        .mx(6.0)
        .pl(match depth {
            0 => 6.0,
            1 => 20.0,
            _ => 34.0 + 14.0 * f32::from(u8::try_from(depth - 2).unwrap_or(0)),
        })
        .pr(8.0)
        .radius(6.0)
        .fill(if selected {
            // Selected fill: ref row #1b1b1a dark (wash
            // 0.027 over #151515) / #e9e8e2 light (0.035)
            // in the 6b5042c files refs; 0.035 both
            // painted #1d1d1d dark.
            t.wash(if t.dark { 0.027 } else { 0.035 })
        } else if focused {
            // Keyboard focus fill (v1 `t.selected` under
            // the selected fill).
            t.wash(0.08)
        } else {
            Color::TRANSPARENT
        })
        .hover(t.wash(0.08))
        .on_press(move |s: &mut State| s.dock.tree_press(owned.clone(), is_dir.into(), index))
        .child(el().size(16.0, 16.0).center().child(if is_dir {
            icon(if expanded { &CHEV_D } else { &CHEV_R }, 14.0).color(t.dim(0.64))
        } else {
            el().size(14.0, 14.0)
        }))
        .child(
            el().size(16.0, 16.0)
                .center()
                .child(icon(glyph, 14.0).color(glyph_color)),
        )
        .child(
            label(
                name,
                12.0,
                400.0,
                if selected {
                    // Selected ink core ~198 dark / ~76
                    // light in the 6b5042c files refs;
                    // full text painted ~226 / ~49, dim
                    // 0.87 still ~207 dark with fringe
                    // over the ref (r38 measured).
                    t.dim(if t.dark { 0.78 } else { 0.82 })
                } else {
                    // Tree ink core ~186 dark / ~93
                    // light in the 04b022b refs: dim
                    // 0.80 both modes (0.85 painted
                    // 196 dark / 81 light).
                    t.dim(0.80)
                },
            )
            .grow(1.0)
            .shrink()
            .truncate(),
        )
        .child(guide)
}

/// A tree state row: Loading… / Couldn't read / Empty folder
/// (v1 Explorer row kinds).
fn tree_state_row(dir: &str, depth: usize, text: &str, retry: On, focused: On, t: Tokens) -> El {
    let retry = retry == On::Yes;
    let owned = dir.to_owned();
    let mut row_ = row()
        .key(format!("dock-file-state-{dir}"))
        .focusable(true)
        .focus_selected(focused == On::Yes)
        .fill(if focused == On::Yes {
            t.wash(0.08)
        } else {
            Color::TRANSPARENT
        })
        .on_key(tree_key_handler())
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
        .child(el().size(16.0, 16.0))
        .child(el().size(16.0, 16.0))
        .child(label(text, 12.0, 400.0, t.dim(0.62)).truncate());
    if retry {
        row_ = row_
            .role("button")
            .label(text.to_owned())
            .hover(t.wash(0.08))
            .on_press(move |s: &mut State| {
                s.dock.queue_tree(&owned, Refresh::Force);
            });
    }
    row_
}

/// What a screen reader hears from text search (v1
/// `contentSearchSpoken`): batches stream in, so the
/// spoken line stays "Searching." until the run
/// settles — announcing every batch count would queue
/// stale numbers.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn content_search_spoken(
    done: bool,
    capped: bool,
    matches: usize,
    files: usize,
    failed: bool,
) -> String {
    if failed {
        return "Search failed.".to_owned();
    }
    if !done {
        return "Searching.".to_owned();
    }
    if capped {
        return format!("Showing first {matches} matches.");
    }
    if matches == 0 {
        return "No matches.".to_owned();
    }
    format!(
        "{matches} {} in {files} {}.",
        if matches == 1 { "match" } else { "matches" },
        if files == 1 { "file" } else { "files" }
    )
}

/// The visible status line over text results (v1
/// `ContentResults` status + skipped note).
fn content_status(content: Option<&ContentSearch>) -> String {
    let matches = content.map_or(0, |c| c.matches.len());
    let files = content.map_or(0, |c| {
        c.matches
            .iter()
            .map(|m| m.path.as_str())
            .collect::<std::collections::HashSet<_>>()
            .len()
    });
    let mut status = match content {
        Some(c) if c.done && c.capped => format!("Showing first {matches} matches"),
        Some(c) if c.done && matches > 0 => format!(
            "{matches} {} in {files} {}",
            if matches == 1 { "match" } else { "matches" },
            if files == 1 { "file" } else { "files" }
        ),
        Some(c) if c.done => "No matches".to_owned(),
        _ => format!(
            "Searching\u{2026} {matches} {}",
            if matches == 1 { "match" } else { "matches" }
        ),
    };
    if let Some(c) = content {
        let skipped = [
            (c.skipped_binary > 0).then(|| format!("{} binary", c.skipped_binary)),
            (c.skipped_large > 0).then(|| format!("{} large", c.skipped_large)),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ");
        if !skipped.is_empty() {
            status.push_str(&format!(" \u{b7} Skipped {skipped}"));
        }
    }
    status
}

/// A small pressed-state toggle for the Text search
/// options (v1 `SearchToggle`): h24, radius 7, the
/// selected fill while on, secondary hover.
fn search_toggle(
    key: &'static str,
    text: &'static str,
    name: &'static str,
    on: On,
    t: Tokens,
) -> El {
    let active = on == On::Yes;
    let selected = t.accent().alpha(if t.dark { 0.16 } else { 0.11 });
    let mut btn = row()
        .key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .h(24.0)
        .items_center()
        .px(8.0)
        .radius(7.0)
        .fill(if active { selected } else { Color::TRANSPARENT })
        .hover(t.wash(0.06));
    if active {
        btn = btn.checked(true);
    }
    crate::kit_keyboard_stop(
        btn.on_press(move |s: &mut State| match key {
            "dock-search-case" => s.dock.search_case = !s.dock.search_case,
            _ => s.dock.search_word = !s.dock.search_word,
        })
        .child(label(
            text,
            12.0,
            500.0,
            if active { t.text } else { t.dim(0.58) },
        )),
        t,
        true,
        false,
    )
}

/// Content matches grouped by file (v1
/// `ContentResults`): the count and Stop stay visible
/// while batches stream in; a match opens its file
/// at the line.
fn content_results(dock: &Dock, t: Tokens) -> El {
    let content = dock.content.as_ref();
    let matches: &[crate::dock_rpc::ContentMatch] = content.map_or(&[], |c| c.matches.as_slice());
    let files = matches
        .iter()
        .map(|m| m.path.as_str())
        .collect::<std::collections::HashSet<_>>()
        .len();
    let spoken = content_search_spoken(
        content.is_some_and(|c| c.done),
        content.is_some_and(|c| c.capped),
        matches.len(),
        files,
        dock.content_failed.is_some(),
    );
    let mut head = row()
        .items_center()
        .gap(8.0)
        .pl(12.0)
        .pr(8.0)
        .pt(2.0)
        .pb(6.0)
        .child(
            el().key("dock-content-status")
                .role("status")
                .live_region(LiveRegion::Polite)
                .label(spoken)
                .child(label(&content_status(content), 12.0, 400.0, t.dim(0.58))),
        );
    if content.is_some_and(|c| !c.done) {
        head = head.child(button(
            "dock-content-stop",
            "Stop",
            t,
            ButtonKind::Ghost,
            |s: &mut State| s.dock.stop_content_search(),
        ));
    }
    let mut list = col().key("dock-content-results").w_full().pb(8.0);
    if let Some(reason) = &dock.content_failed {
        list = list.child(error_line(
            "dock-content-problem",
            "read the project files",
            reason,
            Retry::ContentSearch,
            t,
        ));
    }
    let selected = t.accent().alpha(if t.dark { 0.16 } else { 0.11 });
    let mut last_path = "";
    for (index, m) in matches.iter().enumerate() {
        if m.path != last_path {
            last_path = &m.path;
            list = list.child(
                label(&m.path, 12.0, 500.0, t.dim(0.45))
                    .truncate()
                    .pl(12.0)
                    .pr(12.0)
                    .pt(8.0)
                    .pb(2.0),
            );
        }
        let (start, end) = m.match_bytes();
        let spans = if end > start {
            vec![
                Span::new(start, end)
                    .color(t.text)
                    .weight(600.0)
                    .bg(selected, 0.0),
            ]
        } else {
            Vec::new()
        };
        let (path, line) = (m.path.clone(), m.line);
        list = list.child(crate::kit_keyboard_stop(
            row()
                .key(format!("dock-content-match-{}-{}-{index}", m.path, m.line))
                .role("button")
                .label(format!("{} line {}", m.path, m.line))
                .items_center()
                .gap(8.0)
                .px(12.0)
                .py(3.0)
                .hover(t.wash(0.06))
                .on_press(move |s: &mut State| {
                    s.dock.open_content_match(path.clone(), line);
                })
                .child(
                    row().w(28.0).justify_end().child(
                        label(&m.line.to_string(), 12.0, 400.0, t.dim(0.45))
                            .font(font(12.0, 400.0).mono()),
                    ),
                )
                .child(
                    rich(m.text.clone(), spans)
                        .font(font(12.0, 400.0).mono().lh(16.0))
                        .color(t.dim(0.58))
                        .nowrap()
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0),
                ),
            t,
            true,
            false,
        ));
    }
    col()
        .grow(1.0)
        .min_h(0.0)
        .w_full()
        .child(head)
        .child(list.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
}

fn explorer_pane(dock: &Dock, t: Tokens) -> El {
    let query = dock.file_search.text.trim().to_owned();
    // One tab stop for the tree (v1 `tabIndex: 0`
    // container); rows rove by keyboard from there.
    let mut tree = col()
        .key("dock-file-tree")
        .role("tree")
        .label("Project files")
        .focus_group()
        .w_full();
    if !dock.seeded && dock.project_id.is_empty() {
        tree = tree.child(dock_empty(
            "dock-explorer-empty",
            &FOLDER,
            "No project",
            "Open a thread in a project to browse its files.",
            t,
        ));
    } else {
        if !dock.seeded && !query.is_empty() && !dock.text_mode() {
            if let Some(reason) = dock.search.error() {
                tree = tree.child(error_line(
                    "dock-file-search-problem",
                    "search the project files",
                    reason,
                    Retry::Search,
                    t,
                ));
            }
            if dock.search.data().is_none() && dock.search.error().is_none() {
                tree = tree.child(loading_lines("dock-file-search-loading", t));
            }
        } else if !dock.seeded
            && let Some(reason) = dock
                .listings
                .get("")
                .and_then(|load| load.error().map(str::to_owned))
            && dock
                .listings
                .get("")
                .is_some_and(|load| load.data().is_none())
        {
            tree = tree.child(error_line(
                "dock-explorer-problem",
                "read the project files",
                &reason,
                Retry::Tree,
                t,
            ));
        }
        for (index, entry) in dock.tree_entries().iter().enumerate() {
            let focused = On::from(dock.tree_keyboard && index == dock.tree_focus);
            tree = tree.child(match entry.kind {
                TreeKind::State { retry } => tree_state_row(
                    &entry.path,
                    entry.depth,
                    &entry.name,
                    retry.into(),
                    focused,
                    t,
                ),
                TreeKind::File | TreeKind::Dir => tree_row(
                    &entry.path,
                    &entry.name,
                    entry.depth,
                    (entry.kind == TreeKind::Dir).into(),
                    (entry.path == dock.tree_selected).into(),
                    dock.expanded.contains(&entry.path).into(),
                    focused,
                    index,
                    t,
                ),
            });
        }
    }
    // File-search announcer (v1 role status, aria-live
    // polite, zero-size): settled query + count, never
    // the previous count under a new query. Live only;
    // seeded scenes paint no announcer.
    let text_mode = dock.text_mode();
    let spoken = if dock.seeded || text_mode {
        String::new()
    } else {
        file_search_spoken(
            &dock.file_search.text,
            dock.search_key.as_deref().unwrap_or(""),
            if dock.search.loading() {
                None
            } else {
                dock.search.data().map(Vec::len)
            },
            dock.search.error().is_some(),
        )
    };
    col()
        .key("dock-explorer")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        .child(
            el().key("dock-file-search-announcer")
                .role("status")
                .live_region(LiveRegion::Polite)
                .label(spoken)
                .size(0.0, 0.0),
        )
        .child({
            let mut head = row()
                .h(44.0)
                .items_center()
                .gap(8.0)
                .padding(8.0)
                .child(search(
                    "dock-file-search",
                    &dock.file_search,
                    if text_mode {
                        "Search text"
                    } else {
                        "Search files"
                    },
                    if text_mode {
                        "Search text\u{2026}"
                    } else {
                        "Search files\u{2026}"
                    },
                    28.0,
                    On::from(dock.search_focused == "dock-file-search"),
                    t,
                    |s: &mut State| &mut s.dock.file_search,
                ));
            // Copy file (v1 Explorer row menu item, a267c76):
            // the row menu is not ported, so the selected live
            // file copies from the pane header.
            if !dock.seeded && !dock.tree_selected.is_empty() {
                let selected = dock.tree_selected.clone();
                head = head.child(button(
                    "dock-file-copy-file",
                    "Copy file",
                    t,
                    ButtonKind::Secondary,
                    move |s: &mut State| copy_dock_file(s, &selected),
                ));
            }
            head
        })
        .child(if dock.can_text_search && !dock.seeded {
            // Search mode row (v1 `dock-search-mode`):
            // Files/Text segmented sm, plus the Aa/Word
            // toggles in text mode. An older daemon
            // without the feature paints no row.
            let mut mode_row = row()
                .items_center()
                .gap(6.0)
                .px(8.0)
                .pb(6.0)
                .child(segmented(
                    "dock-search-mode",
                    &["Files", "Text"],
                    usize::from(dock.search_text),
                    9.0,
                    Tone::Accent,
                    t,
                    |s: &mut State, i: usize| s.dock.set_search_text(i == 1),
                ));
            if text_mode {
                mode_row = mode_row
                    .child(search_toggle(
                        "dock-search-case",
                        "Aa",
                        "Match case",
                        On::from(dock.search_case),
                        t,
                    ))
                    .child(search_toggle(
                        "dock-search-word",
                        "Word",
                        "Whole word",
                        On::from(dock.search_word),
                        t,
                    ));
            }
            mode_row
        } else {
            row().size(0.0, 0.0)
        })
        .child(if text_mode && !query.is_empty() {
            content_results(dock, t)
        } else {
            tree.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0)
        })
}

/// Tiny Rust tint for the editor, matching v1's semantic
/// classes in the refs: keyword red, definition/parameter/
/// constructor orange, field/`self` blue, function purple,
/// plain types and `async`/`await` in text ink.
fn highlight(line: &str, t: Tokens) -> Vec<Span> {
    // v1's editor theme: Primer light hues stepped a
    // shade darker than the token values (keyword
    // #cc202c, variable #803000, constant #0853b4,
    // entity #7f4cdb, comment #6a737c) — hinted solid
    // stems vs v1 LCD spread, measured +0.08 editor
    // light vs the 8b581ff refs (r19); a further step
    // measured worse. Dark: Primer dark slots below
    // (r38 vs 6b5042c; the earlier dark-dimmed mix
    // measured under the ref cores).
    let (keyword, orange, blue, func, comment, string) = if let Some(syn) = t.syntax {
        // Non-default color theme: v1 curated/derived slots
        // (theme/syntax.ts), contrast-floored on the surface.
        let floor = |c: u32| {
            hue(crate::theme::ensure_contrast(
                c,
                if t.dark { 0x15_1515 } else { 0xF1_F0EA },
                3.0,
            ))
        };
        (
            floor(syn.keyword),
            floor(syn.entity),
            floor(syn.constant),
            floor(syn.func),
            floor(syn.comment),
            floor(syn.string),
        )
    } else if t.dark {
        // Primer dark slots (entity #d2a8ff, variable
        // #ffa657, constant #79c0ff): the dark-dimmed
        // mixes (#bc8cff/#f0883e/#58a6ff) painted every
        // saturated family ~7-13% under the 6b5042c
        // editor-dark ref cores.
        (
            hue(0x00FF_7B72),
            hue(0x00FF_A657),
            hue(0x0079_C0FF),
            hue(0x00D2_A8FF),
            hue(0x008B_949E),
            hue(0x00A5_D6FF),
        )
    } else {
        (
            hue(0x00CC_202C),
            hue(0x0080_3000),
            hue(0x0008_53B4),
            hue(0x007F_4CDB),
            hue(0x006A_737C),
            hue(0x000A_3069),
        )
    };
    // Light syntax ink a step under the Primer cores:
    // hinted solid stems vs v1 LCD spread. Alpha 0.95
    // is the optimum vs the 3a8730e refs too (r36:
    // 0.90 and 0.97 both measured worse, editor light
    // 94.8879 / 94.8938 vs 94.9383).
    let a = if t.dark { 1.0 } else { 0.95 };
    let (keyword, orange, blue, func, comment, string) = (
        keyword.alpha(a),
        orange.alpha(a),
        blue.alpha(a),
        func.alpha(a),
        comment.alpha(a),
        string.alpha(a),
    );
    const KEYWORDS: &[&str] = &[
        "use", "pub", "struct", "impl", "fn", "let", "mut", "match", "if", "else", "return",
        "crate", "enum", "trait", "type", "const", "static", "ref", "move", "loop", "while", "for",
        "in", "break", "continue", "where", "dyn", "unsafe", "extern", "mod", "as",
    ];
    let mut spans = Vec::new();
    if line.trim_start().starts_with("//") {
        let start = line.len() - line.trim_start().len();
        spans.push(Span::new(start, line.len()).color(comment));
        return spans;
    }
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    // Parameter names sit inside the fn signature parens.
    let sig_open = line
        .find("fn ")
        .and_then(|at| line[at..].find('(').map(|open| at + open));
    let mut prev_word = "";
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
            let rest = &line[end..];
            let before = line[..pos].trim_end();
            let colon = rest.starts_with(':') && !rest.starts_with("::");
            let color = if KEYWORDS.contains(&word) {
                Some(keyword)
            } else if matches!(word, "Self" | "Ok" | "Err" | "Result")
                || matches!(prev_word, "struct" | "enum" | "trait" | "type")
            {
                Some(orange)
            } else if word == "self" {
                // `&self` parameter orange, body `self` blue.
                Some(if before.ends_with('&') { orange } else { blue })
            } else if colon && sig_open.is_some_and(|open| pos > open) {
                Some(orange)
            } else if colon && before.is_empty() {
                // Field definition at line start.
                Some(blue)
            } else if rest.trim_start().starts_with('(') && !before.ends_with("::") {
                Some(func)
            } else {
                None
            };
            if let Some(color) = color {
                spans.push(Span::new(pos, end).color(color));
            }
            prev_word = word;
            i = j;
        } else if ch == '"' {
            let mut j = i + 1;
            while j < chars.len() && chars[j].1 != '"' {
                j += 1;
            }
            let end = if j < chars.len() {
                chars[j].0 + 1
            } else {
                line.len()
            };
            spans.push(Span::new(pos, end).color(string));
            i = j + 1;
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
            spans.push(Span::new(pos, end).color(blue));
            i = j;
        } else if ch == '?' || (ch == '=' && !line[..pos].ends_with(['<', '>', '!', '='])) {
            // Assignment, match arm and try operators take
            // the keyword ink in the refs (`=`, `=>`, `?`
            // medians sit on the keyword hue); `->`, `::`
            // and `&` stay plain.
            let end = if line[pos..].starts_with("=>") {
                i += 1;
                pos + 2
            } else {
                pos + 1
            };
            spans.push(Span::new(pos, end).color(keyword));
            i += 1;
        } else {
            i += 1;
        }
    }
    spans
}

/// Syntax spans for the whole live editor buffer (v1
/// FileEditor's native syntax document, reparsed as the
/// text changes): the per-line `highlight` classes at
/// buffer byte offsets, painted over the field with
/// `El::spans` so the `TextEdit` itself stays plain —
/// no marks to drift under typing, undo, or save.
fn editor_spans(text: &str, t: Tokens) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut offset = 0;
    for line in text.split('\n') {
        for span in highlight(line, t) {
            let mut span = span;
            span.start += u32::try_from(offset).unwrap_or(u32::MAX);
            span.end += u32::try_from(offset).unwrap_or(u32::MAX);
            spans.push(span);
        }
        offset += line.len() + 1;
    }
    spans
}

/// The file's indent unit (v1 `codeEditing.indentUnit`,
/// from the text as read): a tab when most indented lines
/// start with one, else 4 spaces only when no 2-space step
/// appears, else 2.
fn indent_unit(text: &str) -> &'static str {
    let (mut tabs, mut two, mut four) = (0usize, 0usize, 0usize);
    let mut seen = 0usize;
    for line in text.split('\n') {
        seen += line.len() + 1;
        if seen > 200_000 {
            break;
        }
        if line.starts_with('\t') {
            tabs += 1;
            continue;
        }
        let spaces = line.len() - line.trim_start().len();
        if spaces == 0 || spaces == line.len() {
            continue;
        }
        if spaces % 4 == 0 {
            four += 1;
        } else if spaces % 2 == 0 {
            two += 1;
        }
    }
    if tabs > two + four {
        "\t"
    } else if four > two * 2 && two == 0 {
        "    "
    } else {
        "  "
    }
}

/// Tab / Shift-Tab in the file editor (v1
/// `codeEditing.codeKeyEdit` tab branch + `indentLines`):
/// Shift-Tab outdents the touched lines, Tab indents them
/// when the selection spans lines and otherwise replaces
/// the selection with one unit. A selection ending at a
/// line start leaves that line out; blank lines inside a
/// multi-line indent stay blank. `None` (outdent with
/// nothing to remove) lets the native key run, as v1.
/// Returns (start, end, text, caret, caret_end) byte
/// offsets into `text`.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn tab_edit(
    text: &str,
    start: usize,
    end: usize,
    shift: bool,
    unit: &str,
) -> Option<(usize, usize, String, usize, usize)> {
    if !shift && !(start != end && text[start..end].contains('\n')) {
        return Some((
            start,
            end,
            unit.to_owned(),
            start + unit.len(),
            start + unit.len(),
        ));
    }
    let line_start = |at: usize| text[..at].rfind('\n').map_or(0, |i| i + 1);
    let from = line_start(start);
    let end_at = if end > start && end == line_start(end) {
        end - 1
    } else {
        end
    };
    let at = end_at.max(from);
    let to = text[at..].find('\n').map_or(text.len(), |i| at + i);
    let lines: Vec<&str> = text[from..to].split('\n').collect();
    let (mut first_delta, mut total) = (0isize, 0isize);
    let mut next = Vec::with_capacity(lines.len());
    for (index, line) in lines.iter().enumerate() {
        let (out, delta) = if shift {
            let mut remove = if line.starts_with('\t') {
                1
            } else {
                let cap = if unit == "\t" { 4 } else { unit.len() };
                cap.min(line.len() - line.trim_start().len())
            };
            while remove > 0 && !line.is_char_boundary(remove) {
                remove -= 1;
            }
            (line[remove..].to_owned(), -(remove as isize))
        } else if line.is_empty() && lines.len() > 1 {
            (String::new(), 0)
        } else {
            (format!("{unit}{line}"), unit.len() as isize)
        };
        if index == 0 {
            first_delta = delta;
        }
        total += delta;
        next.push(out);
    }
    if total == 0 && shift {
        return None;
    }
    let shifted = |at: usize, delta: isize| {
        usize::try_from((at as isize + delta).max(from as isize)).unwrap_or(from)
    };
    let keep_start = start == from && !shift && start != end;
    let caret = if keep_start {
        from
    } else {
        shifted(start, first_delta)
    };
    Some((from, to, next.join("\n"), caret, shifted(end, total)))
}

/// The non-Tab keys v1 `codeEditing.codeKeyEdit` takes
/// over in the file editor (`FileEditor` INTERCEPT).
enum CodeKey {
    Enter,
    Backspace,
    Char(char),
}

/// v1 `OPEN`: the closer an opener pairs with.
fn open_pair(c: char) -> Option<char> {
    match c {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        '"' => Some('"'),
        '\'' => Some('\''),
        '`' => Some('`'),
        _ => None,
    }
}

/// Enter / Backspace / bracket-quote typing in the file
/// editor (v1 `codeEditing.codeKeyEdit` past the tab
/// branch): Enter keeps the line's indent, adds one unit
/// after an opener (or a Python block's `:`), and splits
/// an opener/closer pair onto three lines; Backspace
/// between a pair deletes both sides; typing a closer
/// over itself steps over it (an escaped quote does
/// not); an opener wraps the selection (quotes refuse a
/// multi-line one) or auto-pairs at a caret when what
/// follows is free and, for quotes, what precedes is not
/// a word character, backslash, or the same quote.
/// `None` lets the native key run, as v1. Returns
/// (start, end, text, caret, caret_end) byte offsets.
fn typing_edit(
    text: &str,
    start: usize,
    end: usize,
    key: CodeKey,
    unit: &str,
    path: &str,
) -> Option<(usize, usize, String, usize, usize)> {
    let empty = start == end;
    let previous = text[..start].chars().next_back();
    let next = text[end..].chars().next();
    match key {
        CodeKey::Enter => {
            let from = text[..start].rfind('\n').map_or(0, |i| i + 1);
            let line_to = text[from..].find('\n').map_or(text.len(), |i| from + i);
            let line = &text[from..line_to];
            // The line's indent, cut at the caret when it
            // sits inside that indent.
            let mut indent = "";
            for (i, c) in line.char_indices() {
                if !c.is_whitespace() || i + c.len_utf8() > start - from {
                    break;
                }
                indent = &line[..i + c.len_utf8()];
            }
            let last = text[from..start].trim_end().chars().next_back();
            let opens = matches!(last, Some('(' | '[' | '{'))
                || (path.len() >= 3
                    && path.as_bytes()[path.len() - 3..].eq_ignore_ascii_case(b".py")
                    && last == Some(':'));
            let after_to = text[end..].find('\n').map_or(text.len(), |i| end + i);
            let after = text[end..after_to].trim_start();
            if let Some(closer) = last.filter(|_| opens).and_then(open_pair)
                && after.starts_with(closer)
            {
                let inner = format!("\n{indent}{unit}");
                let caret = start + inner.len();
                return Some((start, end, format!("{inner}\n{indent}"), caret, caret));
            }
            let insert = format!("\n{indent}{}", if opens { unit } else { "" });
            let caret = start + insert.len();
            Some((start, end, insert, caret, caret))
        }
        CodeKey::Backspace => {
            let previous = previous.filter(|_| empty && start > 0)?;
            let pair = open_pair(previous)?;
            (next == Some(pair)).then(|| {
                (
                    start - previous.len_utf8(),
                    end + pair.len_utf8(),
                    String::new(),
                    start - previous.len_utf8(),
                    start - previous.len_utf8(),
                )
            })
        }
        CodeKey::Char(c) => {
            let quote = matches!(c, '"' | '\'' | '`');
            if matches!(c, ')' | ']' | '}' | '"' | '\'' | '`')
                && empty
                && next == Some(c)
                && !(quote && previous == Some('\\'))
            {
                return Some((
                    start,
                    end,
                    String::new(),
                    start + c.len_utf8(),
                    start + c.len_utf8(),
                ));
            }
            let pair = open_pair(c)?;
            if !empty {
                let inner = &text[start..end];
                if quote && inner.contains('\n') {
                    return None;
                }
                return Some((
                    start,
                    end,
                    format!("{c}{inner}{pair}"),
                    start + c.len_utf8(),
                    end + c.len_utf8(),
                ));
            }
            let free_after = next.is_none_or(|n| {
                n.is_whitespace()
                    || matches!(
                        n,
                        ')' | ']' | '}' | '"' | '\'' | '`' | ';' | ',' | '.' | ':'
                    )
            });
            if !free_after {
                return None;
            }
            if quote
                && previous.is_some_and(|p| p.is_alphanumeric() || p == '_' || p == '\\' || p == c)
            {
                return None;
            }
            Some((
                start,
                end,
                format!("{c}{pair}"),
                start + c.len_utf8(),
                start + c.len_utf8(),
            ))
        }
    }
}

/// The save chord (v1 \u{2318}S; Ctrl+S off macOS, as
/// `is_command` reports both): no Shift/Alt variants.
fn save_chord(ev: &KeyEvent) -> bool {
    ev.is_command('s') && !ev.mods.shift && !ev.mods.alt
}

/// The open-in chord (v1 FileViewer keys: \u{2318}\u{21e7}O
/// opens the file in the default editor; Ctrl+Shift+O
/// off macOS, as `is_command` reports both).
fn open_in_chord(ev: &KeyEvent) -> bool {
    ev.is_command('o') && ev.mods.shift && !ev.mods.alt
}

/// Open the dock file in `editor` at the caret line
/// (v1 `openIn` + `openInEditor`): the pick becomes
/// the remembered default, and a failure lands in the
/// notice pill like v1's toastProblem.
fn open_dock_file_in(s: &mut State, editor: &crate::editors::Editor, absolute: &str) {
    let line = s.dock.buffer.as_ref().map_or(1, |buffer| {
        crate::file_find::line_of(
            &buffer.edit.text,
            buffer.edit.focus.min(buffer.edit.text.len()),
        )
    });
    crate::onboarding::save_editor_pref(editor.id);
    if let Err(reason) = crate::editors::open_in_editor(editor, absolute, line) {
        s.rest.notice = Some(reason);
    }
}

/// A poll read says the file is no longer there. The
/// daemon's words are the only signal (no typed code
/// reaches here, same seam as `save_conflicted`).
fn file_gone_reason(reason: &str) -> bool {
    let reason = reason.to_ascii_lowercase();
    [
        "no such file",
        "not found",
        "does not exist",
        "deleted",
        "enoent",
    ]
    .iter()
    .any(|needle| reason.contains(needle))
}

/// Amber notice bar under the editor header (v1 conflict /
/// convert bars: minH 40, amber wash, 12px text, sm buttons).
fn editor_bar(key: &str, text: &str, t: Tokens, actions: Vec<El>) -> El {
    let mut bar = row()
        .key(key.to_owned())
        .items_center()
        .gap(8.0)
        .min_h(40.0)
        .pl(12.0)
        .pr(8.0)
        .py(6.0)
        .fill(if t.dark {
            hue(0x00FF_BA49).alpha(0.10)
        } else {
            hue(0x00BA_7800).alpha(0.08)
        })
        .border_sides([0.0, 0.0, 0.6, 0.0], t.border_light())
        .child(label(text, 12.0, 400.0, t.text).grow(1.0).wrap());
    for action in actions {
        bar = bar.child(action);
    }
    bar
}

/// Copy file outcome into the notice pill (v1
/// toast.success / toastProblem, one line here). The
/// Copy relative/absolute path rows are silent instead:
/// v1 `copyText` shows no toast and swallows a
/// clipboard failure, like Copy contents.
fn copy_notice(s: &mut State, result: Result<String, String>) {
    s.rest.notice = Some(match result {
        Ok(line) => line,
        Err(reason) => reason,
    });
}

/// Copy the file itself for a project-relative path (v1
/// `actOnThreadFile` copy arm, local project root).
fn copy_dock_file(s: &mut State, relative: &str) {
    let result = match crate::copy_file::absolute_file(&s.dock.project_path, relative) {
        Some(absolute) => crate::copy_file::copy_file(&absolute),
        None => Err("Open the conversation again, then retry.".to_owned()),
    };
    copy_notice(s, result);
}

/// Open a held file in its default app (v1
/// `actOnThreadFile` open arm, local project root):
/// failure lands in the notice pill, success is silent
/// like v1 (no toast on open).
pub(crate) fn open_dock_file(s: &mut State, relative: &str) {
    let result = match crate::copy_file::absolute_file(&s.dock.project_path, relative) {
        Some(absolute) => crate::copy_file::open_file(&absolute),
        None => Err("Open the conversation again, then retry.".to_owned()),
    };
    if let Err(reason) = result {
        s.rest.notice = Some(reason);
    }
}

/// Show a file selected in the file manager (v1
/// `actOnThreadFile` reveal arm, local project root):
/// failure lands in the notice pill, success is silent
/// like v1 (no toast on reveal).
fn reveal_dock_file(s: &mut State, relative: &str) {
    let result = match crate::copy_file::absolute_file(&s.dock.project_path, relative) {
        Some(absolute) => crate::copy_file::reveal_file(&absolute),
        None => Err("Open the conversation again, then retry.".to_owned()),
    };
    if let Err(reason) = result {
        s.rest.notice = Some(reason);
    }
}

/// Whether a path names a PDF (v1 `isPdfFile` over
/// `fileExtension`: basename after either slash, a
/// leading or trailing dot is no extension, the rest
/// lowercased). The file menu hides Copy contents for
/// PDFs; their header menu is Reload instead.
fn is_pdf_path(path: &str) -> bool {
    let base = path.rsplit(['/', '\\']).next().unwrap_or(path);
    match base.rfind('.') {
        Some(dot) if dot > 0 && dot + 1 < base.len() => base[dot + 1..].eq_ignore_ascii_case("pdf"),
        _ => false,
    }
}

/// The editor header's path label (v1 FileViewer): the
/// full path with ` › ` separators, but a PDF keeps
/// only its folder — the tab already shows the file
/// name, so a root PDF's label is empty.
fn editor_breadcrumb(path: &str) -> String {
    if is_pdf_path(path) {
        let mut parts: Vec<&str> = path.split('/').collect();
        parts.pop();
        parts.join(" \u{203a} ")
    } else {
        path.replace('/', " \u{203a} ")
    }
}

/// What Copy contents puts on the clipboard (v1
/// FileViewer `contents` item): the live buffer text
/// when a buffer exists (unsaved edits included), else
/// the read's content. `None` is v1's disabled state:
/// no read landed yet, or the file is binary — a buffer
/// alone does not enable it.
fn copy_contents_text(file: Option<&FileData>, buffer: Option<&str>) -> Option<String> {
    let file = file.filter(|file| !file.binary)?;
    Some(buffer.unwrap_or(&file.content).to_owned())
}

/// Whether the menu's Save row is enabled (v1
/// `disabled={!buffer?.dirty || buffer.saving}`).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn save_menu_enabled(dirty: bool, saving: bool) -> bool {
    dirty && !saving
}

/// Whether the menu's Copy file row is enabled (v1
/// `disabled={!threadId || !!buffer?.gone}`; the port's
/// gone state is `file_gone`).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn copy_file_menu_enabled(thread_open: bool, gone: bool) -> bool {
    thread_open && !gone
}

/// Whether the menu's Wrap lines row is enabled (v1
/// `disabled={!!file?.binary}`: only a landed binary
/// read disables it, no read yet stays enabled).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn wrap_menu_enabled(binary: bool) -> bool {
    !binary
}

/// Encodings the Reopen-as submenu offers, in v1's
/// order (FileViewer `MenuSub` encoding).
const REOPEN_ENCODINGS: [&str; 5] = ["UTF-8", "GBK", "Shift_JIS", "CP949", "Windows-1252"];

/// Whether a Reopen-as encoding row is enabled (v1
/// `disabled={!!buffer?.dirty || buffer.saving}`; no
/// buffer yet stays enabled).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn reopen_as_enabled(dirty: bool, saving: bool) -> bool {
    !dirty && !saving
}

/// Whether the editor header offers Preview (v1
/// `canPreview`: a preview kind, a landed read, and
/// neither binary nor truncated; a truncated read
/// paints its code, never a partial preview).
fn can_preview(kind: Option<PreviewKind>, file: Option<&FileData>) -> bool {
    kind.is_some() && file.is_some_and(|file| !file.binary && !file.truncated)
}

/// Leading icon of a file-actions row (v1 FileViewer
/// menu at 4dcaca7): Reveal alone carries one
/// (`icon={N.folder}`); every other ported row is
/// label-only. Send-to's icon arrives with that row.
fn file_action_icon(key: &str) -> Option<&'static Icon> {
    (key == "file-action-reveal").then_some(&FOLDER)
}

/// Editor file-actions menu (v1 FileViewer menu subset:
/// Save, Wrap lines, Reopen as, separator, Open in
/// editors, separator, Open, Reveal, Copy file, Copy
/// relative path, Copy absolute path, Copy contents,
/// in v1's order; Send-to is not ported yet,
/// docs/delta-141-b.md). Save hides for
/// PDFs (their row is Reload, always enabled) and disables
/// unless the buffer is dirty and not saving, with the
/// \u{2318}S shortcut shown as v1. Open/Reveal disable
/// with no thread open (v1 `disabled={!threadId}`); the
/// reveal label is the host file manager's (v1
/// `osLabels`). Copy file disables with no thread or a
/// gone file. Copy relative/absolute path and Copy
/// contents are silent like v1 `copyText` (no toast, a
/// clipboard failure is swallowed); Copy contents hides
/// for PDFs and disables with no text read. Paints in
/// flow under the header while open; seeded scenes keep
/// it closed.
fn file_actions_menu(dock: &Dock, t: Tokens) -> El {
    let relative = dock.file_path.clone();
    let absolute = crate::copy_file::absolute_file(&dock.project_path, &relative);
    let item = |key: &str,
                text: &str,
                shortcut: Option<&str>,
                enabled: bool,
                on_press: Box<dyn Fn(&mut State)>| {
        let mut row_ = row()
            .key(key.to_owned())
            .role("button")
            .label(text.to_owned())
            .h(28.0)
            .items_center()
            .gap(8.0)
            .px(8.0)
            .radius(6.0);
        // v1 MenuItem: optional 16px leading icon, gap
        // 8, ink 0.8 enabled / iconTertiary disabled
        // (port menu-icon ink is dim(0.62), as the +
        // menu paints it).
        if let Some(glyph) = file_action_icon(key) {
            row_ = row_.child(icon(glyph, 16.0).color(if enabled {
                t.dim(0.62)
            } else {
                t.dim(0.34)
            }));
        }
        row_ = row_.child(
            label(
                text,
                13.0,
                400.0,
                if enabled { t.text } else { t.dim(0.45) },
            )
            .grow(1.0),
        );
        if let Some(shortcut) = shortcut {
            row_ = row_.child(label(shortcut, 12.0, 400.0, t.dim(0.45)));
        }
        if enabled {
            row_ = row_.hover(t.wash(0.05)).on_press(move |s: &mut State| {
                s.dock.file_menu = false;
                s.dock.encoding_menu = false;
                on_press(s);
            });
        }
        row_
    };
    let copy_relative = relative.clone();
    let open_relative = relative.clone();
    let reveal_relative = relative.clone();
    let thread_open = !dock.thread_id.is_empty();
    let contents_enabled = dock.file.data().is_some_and(|file| !file.binary);
    let buffer = if dock.seeded {
        None
    } else {
        dock.buffer.as_ref()
    };
    let save_enabled = buffer.is_some_and(|b| save_menu_enabled(b.dirty(), b.saving));
    let mut menu = col()
        .key("dock-file-menu")
        .w(220.0)
        .padding(6.0)
        .gap(2.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    if !is_pdf_path(&dock.file_path) {
        // Wrap lines (v1 `MenuCheckboxItem`): trailing
        // 12px check slot, reserved while unchecked;
        // selecting toggles the persisted pref and keeps
        // the menu open.
        let wrap_on = dock.wrap_lines;
        let wrap_enabled = wrap_menu_enabled(dock.file.data().is_some_and(|file| file.binary));
        let mut wrap_row = row()
            .key("file-action-wrap".to_owned())
            .role("menuitemcheckbox")
            .label("Wrap lines".to_owned())
            .checked(wrap_on)
            .h(28.0)
            .items_center()
            .gap(8.0)
            .px(8.0)
            .radius(6.0)
            .child(
                label(
                    "Wrap lines",
                    13.0,
                    400.0,
                    if wrap_enabled { t.text } else { t.dim(0.45) },
                )
                .grow(1.0),
            )
            .child(el().size(12.0, 12.0).center().child(if wrap_on {
                icon(&CHECK, 12.0).color(t.text)
            } else {
                el().size(12.0, 12.0)
            }));
        if wrap_enabled {
            wrap_row = wrap_row.hover(t.wash(0.05)).on_press(|s: &mut State| {
                s.settings.wrap_lines = !s.settings.wrap_lines;
                let value = if s.settings.wrap_lines {
                    "true"
                } else {
                    "false"
                };
                s.settings.patch("wrap_lines", value);
                s.dock.wrap_lines = s.settings.wrap_lines;
            });
        }
        menu = menu
            .child(item(
                "file-action-save",
                "Save",
                Some("\u{2318}S"),
                save_enabled,
                Box::new(move |s: &mut State| s.dock.save_file(On::No)),
            ))
            .child(wrap_row);
        // Reopen as (v1 `MenuSub` encoding, width 180):
        // paints only on a landed text read; the submenu
        // expands in flow under its row, keeping the menu
        // open like v1's hover submenu. Rows disable
        // while dirty or saving.
        if dock.file.data().is_some_and(|file| !file.binary) {
            let reopen_row = row()
                .key("file-action-reopen-as".to_owned())
                .role("button")
                .label("Reopen as".to_owned())
                .h(28.0)
                .items_center()
                .px(8.0)
                .radius(6.0)
                .hover(t.wash(0.05))
                .on_press(|s: &mut State| {
                    s.dock.encoding_menu = !s.dock.encoding_menu;
                })
                .child(label("Reopen as", 13.0, 400.0, t.text).grow(1.0))
                .child(label("\u{203a}", 12.0, 400.0, t.dim(0.45)));
            menu = menu.child(reopen_row);
            if dock.encoding_menu {
                let enabled = reopen_as_enabled(
                    buffer.is_some_and(FileBuffer::dirty),
                    buffer.is_some_and(|b| b.saving),
                );
                for encoding in REOPEN_ENCODINGS {
                    menu = menu.child(item(
                        &format!("file-encoding-{encoding}"),
                        encoding,
                        None,
                        enabled,
                        Box::new(move |s: &mut State| s.dock.reopen_as(encoding)),
                    ));
                }
            }
        }
        menu = menu.child(tab_menu_separator(t));
    }
    if is_pdf_path(&dock.file_path) {
        // v1: Reload, separator, then Open/Reveal (the
        // Open-in group never paints for PDFs). Reload
        // is always enabled in v1.
        menu = menu
            .child(item(
                "file-action-reload-pdf",
                "Reload",
                None,
                true,
                Box::new(move |s: &mut State| s.dock.reload_pdf()),
            ))
            .child(tab_menu_separator(t));
    } else if !dock.seeded
        && let Some(absolute) = &absolute
        && !crate::editors::installed_editors().is_empty()
    {
        // Open in (v1 FileViewer menu): the installed
        // editors under a quiet label, the preferred
        // one carrying the ⌘⇧O shortcut, then a
        // separator before Open. Live only: detection
        // probes this machine, seeded scenes never
        // paint it. The port's dock reads the local
        // project, so v1's remote-machine guard has no
        // counterpart here (no absolute path, no group).
        let editors = crate::editors::installed_editors();
        let saved = crate::onboarding::load_editor_pref();
        let preferred =
            crate::editors::default_editor(&editors, saved.as_deref()).map(|editor| editor.id);
        menu = menu.child(
            row()
                .key("file-open-in-label".to_owned())
                .px(8.0)
                .py(6.0)
                .child(label("Open in", 12.0, 400.0, t.dim(0.45))),
        );
        for editor in editors {
            let absolute = absolute.clone();
            menu = menu.child(item(
                &format!("file-open-{}", editor.id),
                editor.name,
                (Some(editor.id) == preferred).then_some("\u{2318}\u{21e7}O"),
                true,
                Box::new(move |s: &mut State| {
                    open_dock_file_in(s, &editor, &absolute);
                }),
            ));
        }
        menu = menu.child(tab_menu_separator(t));
    }
    menu = menu
        .child(item(
            "file-action-open",
            "Open",
            None,
            thread_open,
            Box::new(move |s: &mut State| open_dock_file(s, &open_relative)),
        ))
        .child(item(
            "file-action-reveal",
            crate::copy_file::reveal_label(crate::copy_file::Platform::current()),
            None,
            thread_open,
            Box::new(move |s: &mut State| reveal_dock_file(s, &reveal_relative)),
        ))
        .child(item(
            "file-action-copy-file",
            "Copy file",
            None,
            copy_file_menu_enabled(thread_open, dock.file_gone),
            Box::new(move |s: &mut State| copy_dock_file(s, &relative)),
        ))
        .child(item(
            "file-action-copy-relative",
            "Copy relative path",
            None,
            true,
            Box::new(move |_s: &mut State| {
                let _ = crate::copy_file::write_clipboard_text(&copy_relative);
            }),
        ))
        .child(item(
            "file-action-copy-absolute",
            "Copy absolute path",
            None,
            absolute.is_some(),
            Box::new(move |_s: &mut State| {
                if let Some(absolute) = &absolute {
                    let _ = crate::copy_file::write_clipboard_text(absolute);
                }
            }),
        ));
    if !is_pdf_path(&dock.file_path) {
        menu = menu.child(item(
            "file-action-copy-contents",
            "Copy contents",
            None,
            contents_enabled,
            Box::new(move |s: &mut State| {
                // Read at press time like v1 `getBuffer`:
                // unsaved edits are what gets copied.
                if let Some(text) = copy_contents_text(
                    s.dock.file.data(),
                    s.dock.buffer.as_ref().map(|b| b.edit.text.as_str()),
                ) {
                    let _ = crate::copy_file::write_clipboard_text(&text);
                }
            }),
        ));
    }
    row().justify_end().pr(4.0).py(4.0).child(menu)
}

/// One find-bar option toggle (v1 Aa / ab / .* kit
/// IconButtons with `active`): accent ink on the
/// accent-tint `iconButton.activeBg` while on (hover
/// and press keep the tint), tertiary ink off — the
/// regex toggle's `.*` is secondary ink — and the
/// whole-word `ab` underlined.
fn find_option_btn(
    key: &'static str,
    text: &str,
    name: &str,
    on: On,
    size: f32,
    off: Color,
    t: Tokens,
) -> El {
    let active = on == On::Yes;
    let tint = t.accent().alpha(if t.dark { 0.16 } else { 0.11 });
    let mut glyph = label(text, size, 400.0, if active { accent_fg(t) } else { off });
    if key == "file-find-word" {
        glyph = glyph.border_sides(
            [0.0, 0.0, 1.0, 0.0],
            if active { accent_fg(t) } else { off },
        );
    }
    // v1 IconButton `aria-pressed={active || undefined}`:
    // pressed only while on, absent while off (Rune
    // `checked` on a button is the pressed state).
    // v1 wraps each option toggle in a bottom `Tip`
    // carrying its label (Match case / Whole word /
    // Regex); Rune `help` is that tooltip.
    let mut btn = el()
        .key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .help(name.to_owned())
        .help_side(rune::Side::Bottom);
    if active {
        btn = btn.checked(true);
    }
    // v1 IconButton keyboard stop: never disabled,
    // Enter/Space toggle, kit focus ring.
    crate::kit_keyboard_stop(
        btn.size(28.0, 28.0)
            .radius(9.0)
            .center()
            .fill(if active { tint } else { Color::TRANSPARENT })
            .hover(if active { tint } else { t.wash(0.06) })
            .press_fill(if active { tint } else { t.wash(0.09) })
            .on_press(move |s: &mut State| {
                s.dock.toggle_file_find_option(match key {
                    "file-find-case" => "case",
                    "file-find-word" => "word",
                    _ => "regex",
                });
            })
            .child(glyph),
        t,
        true,
        false,
    )
}

/// One find-bar icon button (v1 kit IconButton):
/// labelled, and truly disabled — no hover, press, or
/// tab stop — while `disabled` (prev/next with no
/// matches), glyph in the disabled ink.
#[expect(
    clippy::fn_params_excessive_bools,
    clippy::too_many_arguments,
    reason = "v1-shaped flag parameters; an enum would only rename them"
)]
fn find_icon_btn(
    key: &str,
    glyph: &'static Icon,
    name: &str,
    t: Tokens,
    color: Color,
    disabled: bool,
    overridden: bool,
    on_press: impl Fn(&mut State, &mut rune::Tx) + 'static,
) -> El {
    // v1 IconButton lit glyph: hover or keyboard
    // focus lifts it to `text`, unless disabled or
    // the caller overrode the ink (the open
    // replace toggle's accent).
    let lights = crate::kit_glyph_lights(disabled, false, overridden);
    let mut glyph = icon(glyph, 16.0).color(color);
    if lights {
        glyph = glyph.group_color(t.text);
    }
    let mut btn = el()
        .key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .disabled(disabled)
        .size(28.0, 28.0)
        .radius(9.0)
        .center()
        .hover(t.wash(0.06))
        .press_fill(t.wash(0.09));
    if lights {
        btn = btn.hover_group();
    }
    // v1 IconButton keyboard stop, dropped while
    // disabled (tabIndex -1, no ring).
    crate::kit_keyboard_stop(btn.on_press(on_press).child(glyph), t, !disabled, false)
}

/// Find/replace bar over the editable buffer (v1
/// FileEditor `file-find-bar`: 40px rows, field 240,
/// count, prev/next/close; replace row indented 38).
fn file_find_bar(dock: &Dock, find: &FileFind, t: Tokens) -> El {
    let count = if let Some(error) = &find.error {
        error.clone()
    } else if find.query.text.is_empty() {
        String::new()
    } else if find.count > 0 {
        format!(
            "{} of {}{}",
            find.index.map_or(0, |index| index + 1),
            find.count,
            if find.count >= crate::file_find::MAX_MATCHES {
                "+"
            } else {
                ""
            }
        )
    } else {
        "No results".to_owned()
    };
    let shell = crate::field_shell(t, field_fill(t), find.query_focused, find.error.is_some());
    let mut field = row()
        .key("file-find-shell")
        .w(240.0)
        .shrink()
        .min_w(72.0)
        .h(28.0)
        .items_center()
        .gap(6.0)
        .pl(10.0)
        .pr(8.0)
        .radius(9.0)
        .fill(shell.fill)
        .border(shell.edge_width, shell.edge)
        .hover_border(shell.hover_edge)
        // v1 invalid halo: 3px outline, offset 0.
        .outline(3.0, 0.0, shell.halo)
        .child(icon(&SEARCH, 14.0).color(t.dim(if t.dark { 0.28 } else { 0.34 })))
        .child(
            // v1 kit field `aria-invalid` while the
            // pattern error stands, absent otherwise.
            text_input(&find.query, font(13.0, 400.0))
                .single_line()
                .key("file-find-field")
                .label("Find in file")
                .invalid(find.error.is_some())
                .color(t.text)
                .placeholder("Find", t.dim(0.4))
                .on_edit(|s: &mut State| {
                    &mut s
                        .dock
                        .file_find
                        .get_or_insert_with(|| {
                            Box::new(FileFind {
                                open: true,
                                query: TextEdit::default(),
                                replacement: TextEdit::default(),
                                options: crate::file_find::FindOptions::default(),
                                index: None,
                                count: 0,
                                error: None,
                                seen_query: String::new(),
                                query_focused: false,
                                replacement_focused: false,
                            })
                        })
                        .query
                })
                .on_submit(|s: &mut State, _tx: &mut rune::Tx| {
                    s.dock.select_file_match(crate::rest::Step::Next, None);
                })
                .on_focus_change(|s: &mut State, focused, _: &mut rune::Tx| {
                    if let Some(find) = &mut s.dock.file_find {
                        find.query_focused = focused;
                    }
                })
                .on_key_preview(|s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx| {
                    if ev.key == Key::Enter && ev.mods.shift && !ev.mods.cmd && !ev.mods.ctrl {
                        s.dock.select_file_match(crate::rest::Step::Prev, None);
                        true
                    } else if ev.key == Key::Escape {
                        s.dock.close_file_find();
                        tx.focus("dock-file-input", false);
                        true
                    } else {
                        false
                    }
                })
                .grow(1.0)
                .shrink(),
        );
    if !find.query.text.is_empty() {
        // Kit SearchField clear circle: clears the
        // query inside the field, focus stays put.
        field = field.child(
            el().key("file-find-clear")
                .role("button")
                .label("Clear search")
                .size(16.0, 16.0)
                .radius(8.0)
                .center()
                .fill(t.wash(0.12))
                .hover(t.wash(0.2))
                .on_press(|s: &mut State, tx: &mut rune::Tx| {
                    s.dock.clear_file_find_query();
                    tx.focus("file-find-field", false);
                })
                .child(icon(&X, 9.0).color(if t.dark {
                    hue(0x0018_1818)
                } else {
                    Color::WHITE
                })),
        );
    }
    let mut bar = col()
        .key("file-find-bar")
        .border_sides([0.0, 0.0, 0.6, 0.0], t.border_light())
        .child(
            row()
                .h(40.0)
                .items_center()
                .gap(6.0)
                .pl(4.0)
                .pr(4.0)
                .child(
                    find_icon_btn(
                        "file-find-replace-toggle",
                        if dock.file_replace_open {
                            &CHEV_D
                        } else {
                            &CHEV_R
                        },
                        if dock.file_replace_open {
                            "Hide replace"
                        } else {
                            "Show replace"
                        },
                        t,
                        if dock.file_replace_open {
                            accent_fg(t)
                        } else {
                            t.dim(0.55)
                        },
                        false,
                        dock.file_replace_open,
                        |s: &mut State, _tx: &mut rune::Tx| {
                            s.dock.file_replace_open = !s.dock.file_replace_open;
                        },
                    )
                    // v1 `expanded={replaceOpen}` on the
                    // toggle (aria-expanded, both states),
                    // wrapped in a bottom `Tip` with the
                    // same Show/Hide replace label. The
                    // prev/next/close buttons carry no
                    // Tip in v1, so they get none here.
                    .expanded(dock.file_replace_open)
                    .help(if dock.file_replace_open {
                        "Hide replace"
                    } else {
                        "Show replace"
                    })
                    .help_side(rune::Side::Bottom),
                )
                .child(field)
                .child(find_option_btn(
                    "file-find-case",
                    "Aa",
                    "Match case",
                    find.options.case_sensitive.into(),
                    11.0,
                    t.dim(0.34),
                    t,
                ))
                .child(find_option_btn(
                    "file-find-word",
                    "ab",
                    "Whole word",
                    find.options.whole_word.into(),
                    11.0,
                    t.dim(0.34),
                    t,
                ))
                .child(find_option_btn(
                    "file-find-regex",
                    ".*",
                    "Regex",
                    find.options.regex.into(),
                    if find.options.regex { 11.0 } else { 13.0 },
                    t.dim(0.58),
                    t,
                ))
                .child(
                    // v1 count is a polite status region
                    // (flexShrink 0), label painted inside.
                    row()
                        .key("file-find-count")
                        .role("status")
                        .live_region(LiveRegion::Polite)
                        .label(count.clone())
                        .child(label(
                            &count,
                            12.0,
                            400.0,
                            if find.error.is_some() {
                                t.red
                            } else {
                                t.dim(0.58)
                            },
                        )),
                )
                .child(el().grow(1.0).shrink().min_w(0.0))
                .child(find_icon_btn(
                    "file-find-previous",
                    &CHEV_U,
                    "Previous match",
                    t,
                    t.dim(if find.count > 0 { 0.68 } else { 0.34 }),
                    find.count == 0,
                    false,
                    |s: &mut State, _tx: &mut rune::Tx| {
                        s.dock.select_file_match(crate::rest::Step::Prev, None);
                    },
                ))
                .child(find_icon_btn(
                    "file-find-next",
                    &CHEV_D,
                    "Next match",
                    t,
                    t.dim(if find.count > 0 { 0.68 } else { 0.34 }),
                    find.count == 0,
                    false,
                    |s: &mut State, _tx: &mut rune::Tx| {
                        s.dock.select_file_match(crate::rest::Step::Next, None);
                    },
                ))
                .child(find_icon_btn(
                    "file-find-close",
                    &X,
                    "Close find",
                    t,
                    t.dim(0.68),
                    false,
                    false,
                    // v1 `closeFind` hands focus back to
                    // the editor, as Escape already does.
                    |s: &mut State, tx: &mut rune::Tx| {
                        s.dock.close_file_find();
                        tx.focus("dock-file-input", false);
                    },
                )),
        );
    if dock.file_replace_open {
        let shell = crate::field_shell(t, field_fill(t), find.replacement_focused, false);
        bar = bar.child(
            row()
                .key("file-replace-row")
                .h(40.0)
                .items_center()
                .gap(6.0)
                .pl(38.0)
                .pr(4.0)
                .child(
                    row()
                        .w(240.0)
                        .shrink()
                        .min_w(72.0)
                        .h(28.0)
                        .items_center()
                        .pl(10.0)
                        .pr(8.0)
                        .radius(9.0)
                        .fill(shell.fill)
                        .border(shell.edge_width, shell.edge)
                        .hover_border(shell.hover_edge)
                        .child(
                            text_input(&find.replacement, font(13.0, 400.0))
                                .single_line()
                                .key("file-replace-field")
                                .label("Replace with")
                                .color(t.text)
                                .placeholder("Replace with", t.dim(0.4))
                                .on_edit(|s: &mut State| {
                                    &mut s
                                        .dock
                                        .file_find
                                        .get_or_insert_with(|| {
                                            Box::new(FileFind {
                                                open: true,
                                                query: TextEdit::default(),
                                                replacement: TextEdit::default(),
                                                options: crate::file_find::FindOptions::default(),
                                                index: None,
                                                count: 0,
                                                error: None,
                                                seen_query: String::new(),
                                                query_focused: false,
                                                replacement_focused: false,
                                            })
                                        })
                                        .replacement
                                })
                                .on_submit(|s: &mut State, _tx: &mut rune::Tx| {
                                    s.dock.replace_file_match();
                                })
                                .on_focus_change(|s: &mut State, focused, _: &mut rune::Tx| {
                                    if let Some(find) = &mut s.dock.file_find {
                                        find.replacement_focused = focused;
                                    }
                                })
                                .on_key_preview(
                                    |s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx| {
                                        if ev.key == Key::Escape {
                                            s.dock.close_file_find();
                                            tx.focus("dock-file-input", false);
                                            true
                                        } else {
                                            false
                                        }
                                    },
                                )
                                .grow(1.0)
                                .shrink(),
                        ),
                )
                // v1 kit Buttons: keyboard stops while
                // matches stand, disabled (no stop)
                // with none; the primary's ring sits
                // 2px out, the ghost's touches.
                .child(crate::kit_keyboard_stop(
                    button(
                        "file-replace-one",
                        "Replace",
                        t,
                        if find.count > 0 {
                            ButtonKind::Primary
                        } else {
                            ButtonKind::Disabled
                        },
                        |s: &mut State| s.dock.replace_file_match(),
                    )
                    .disabled(find.count == 0),
                    t,
                    find.count > 0,
                    true,
                ))
                .child(crate::kit_keyboard_stop(
                    button(
                        "file-replace-all",
                        "Replace all",
                        t,
                        if find.count > 0 {
                            ButtonKind::Ghost
                        } else {
                            // v1 ghost disabled: no fill,
                            // unlike the filled primary.
                            ButtonKind::GhostDisabled
                        },
                        |s: &mut State| s.dock.replace_all_file_matches(),
                    )
                    .disabled(find.count == 0),
                    t,
                    find.count > 0,
                    false,
                )),
        );
    }
    bar
}

/// Go to line bar (v1 `file-goto-bar`: field 160, hint
/// `Line {current} of {total}` or the range error).
fn file_goto_bar(goto: &FileGoto, t: Tokens) -> El {
    let shell = crate::field_shell(t, field_fill(t), goto.focused, goto.error.is_some());
    let hint = goto
        .error
        .clone()
        .unwrap_or_else(|| format!("Line {} of {}", goto.current, goto.total));
    row()
        .key("file-goto-bar")
        .h(40.0)
        .items_center()
        .gap(6.0)
        .pl(8.0)
        .pr(4.0)
        .border_sides([0.0, 0.0, 0.6, 0.0], t.border_light())
        .child(
            row()
                .w(160.0)
                .shrink()
                .min_w(96.0)
                .h(28.0)
                .items_center()
                .pl(10.0)
                .pr(8.0)
                .radius(9.0)
                .fill(shell.fill)
                .border(shell.edge_width, shell.edge)
                .hover_border(shell.hover_edge)
                .outline(3.0, 0.0, shell.halo)
                .child(
                    // v1 kit field `aria-invalid` while
                    // the range error stands.
                    text_input(&goto.value, font(13.0, 400.0))
                        .single_line()
                        .key("file-goto-field")
                        .label("Go to line")
                        .invalid(goto.error.is_some())
                        .color(t.text)
                        .placeholder("42, +5, 50%", t.dim(0.4))
                        .on_edit(|s: &mut State| {
                            &mut s
                                .dock
                                .file_goto
                                .get_or_insert_with(|| {
                                    Box::new(FileGoto {
                                        value: TextEdit::default(),
                                        seen_value: String::new(),
                                        error: None,
                                        current: 1,
                                        total: 1,
                                        focused: false,
                                    })
                                })
                                .value
                        })
                        .on_submit(|s: &mut State, tx: &mut rune::Tx| {
                            if s.dock.submit_file_goto() {
                                tx.focus("dock-file-input", false);
                            }
                        })
                        .on_focus_change(|s: &mut State, focused, _: &mut rune::Tx| {
                            if focused {
                                if let Some(goto) = &mut s.dock.file_goto {
                                    goto.focused = true;
                                }
                            } else {
                                s.dock.blur_file_goto();
                            }
                        })
                        .on_key_preview(|s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx| {
                            if ev.key == Key::Escape {
                                s.dock.file_goto = None;
                                tx.focus("dock-file-input", false);
                                true
                            } else {
                                false
                            }
                        })
                        .grow(1.0)
                        .shrink(),
                ),
        )
        .child(
            // v1 hint is a polite status region
            // (flexShrink 1, minWidth 0), truncating
            // label painted inside.
            row()
                .key("file-goto-hint")
                .role("status")
                .live_region(LiveRegion::Polite)
                .label(hint.clone())
                .shrink()
                .min_w(0.0)
                .child(
                    label(
                        &hint,
                        12.0,
                        400.0,
                        if goto.error.is_some() {
                            t.red
                        } else {
                            t.dim(0.58)
                        },
                    )
                    .truncate(),
                ),
        )
}

/// ZIP contents as a plain list (v1 `ArchiveListingView`,
/// 4dcaca7): summary header that wraps, entry rows with
/// middle-truncated names and size/locked meta, nothing
/// unpacked or opened. The name carries v1's hover
/// tooltip with the full breakable path (Rune `help`,
/// top side; v1's align-start has no Rune knob); the
/// middle truncation keeps the file name and extension
/// visible.
fn archive_listing_view(dock: &Dock, listing: &ArchiveListing, size: u64, t: Tokens) -> El {
    // Characters that fit beside the size at 12px, so a long
    // name can cut from the middle and keep its file name.
    // Until the pane measures, a mid width stands in.
    let pane_width = if dock.dock_width > 0.0 {
        dock.dock_width
    } else {
        480.0
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "floored and clamped to at least 24 chars"
    )]
    let name_budget = (((pane_width - 24.0 - 72.0) / 6.4).floor().max(24.0)) as usize;
    let mut rows = col().key("dock-archive-entries").w_full().pt(4.0).pb(8.0);
    for (index, entry) in listing.entries.iter().enumerate() {
        let shown_name = if entry.name.is_empty() {
            "Unnamed entry"
        } else {
            &entry.name
        };
        let meta = archive_entry_meta(entry);
        let mut row_ = row()
            .key(format!("dock-archive-entry-{index}"))
            // Full name as the accessible label: the painted
            // name middle-truncates, so a reader must not
            // inherit the cut.
            .label(shown_name.to_owned())
            .items_center()
            .min_h(24.0)
            .px(12.0)
            .child(
                // v1 wraps only the name (not the meta) in a
                // top `Tip` with the full breakable path,
                // shown even when the name is not cut.
                label(
                    &middle_truncate_name(shown_name, name_budget),
                    12.0,
                    400.0,
                    if entry.directory { t.dim(0.62) } else { t.text },
                )
                .grow(1.0)
                .shrink()
                .truncate()
                .help(breakable_path(shown_name))
                .help_side(rune::Side::Top),
            );
        if !meta.is_empty() {
            row_ = row_.child(label(&meta, 12.0, 400.0, t.dim(0.62)).pl(12.0));
        }
        rows = rows.child(row_);
    }
    if listing.entries.is_empty() {
        // v1 `DockEmpty` with the archive glyph (`N.archive`,
        // archive-02), title only; the document glyph stays
        // for a file Koko could not list (binary note below).
        rows = rows.child(dock_empty(
            "dock-archive-empty",
            &ARCHIVE,
            "This archive is empty",
            "",
            t,
        ));
    }
    col()
        .key("dock-archive-listing")
        .grow(1.0)
        .min_h(0.0)
        .child(
            row()
                .items_center()
                .min_h(32.0)
                .px(12.0)
                .py(6.0)
                .border_sides([0.0, 0.0, 0.6, 0.0], t.border_light())
                .child(
                    label(&archive_summary(listing, size), 12.0, 400.0, t.dim(0.62))
                        .grow(1.0)
                        .shrink()
                        .wrap(),
                ),
        )
        .child(rows.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
}

fn editor_pane(dock: &Dock, reader: &crate::transcript::ReaderState<'_>, t: Tokens) -> El {
    let breadcrumb = editor_breadcrumb(&dock.file_path);
    let buffer = dock.buffer.as_ref().filter(|_| !dock.seeded);
    let name = dock
        .file_path
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or(&dock.file_path);
    let mut header = row()
        .h(36.0)
        .items_center()
        .gap(6.0)
        .pl(10.0)
        .pr(5.0)
        .border_sides([0.0, 0.0, 0.6, 0.0], t.border_light())
        .child(
            label(&breadcrumb, 11.0, 400.0, t.dim(0.57))
                .grow(1.0)
                .shrink()
                .truncate(),
        );
    if let Some(encoding) = buffer.and_then(|b| b.encoding.as_deref()) {
        header = header.child(label(encoding, 11.0, 400.0, t.dim(0.34)));
    }
    if let Some(buffer) = buffer
        && (buffer.saving || buffer.dirty())
    {
        header = header.child(label(
            if buffer.saving {
                "Saving\u{2026}"
            } else if buffer.restored {
                "Restored draft"
            } else {
                "Unsaved"
            },
            11.0,
            400.0,
            t.dim(0.34),
        ));
    }
    // v1 header ends at the preview toggle and the
    // file-actions menu: no Save button (Save is the
    // menu row / \u{2318}S, r75). The toggle paints only
    // when the read can preview (v1 `canPreview`), and
    // its label reads the shown state (`showPreview`),
    // so a binary/truncated read never offers it.
    let kind = preview_kind(&dock.file_path);
    if !dock.seeded
        && can_preview(kind, dock.file.data())
        && let Some(kind) = kind
    {
        header = header.child(button(
            "file-preview-toggle",
            if dock.file_preview {
                if kind == PreviewKind::Table {
                    "Raw"
                } else {
                    "Source"
                }
            } else {
                "Preview"
            },
            t,
            ButtonKind::Secondary,
            |s: &mut State| {
                s.dock.file_preview = !s.dock.file_preview;
                s.dock.sync_fm();
            },
        ));
    }
    let mut pane = col()
        .key("dock-editor")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        // \u{2318}S / Ctrl+S in the live field (or the
        // markdown properties fields) saves the buffer;
        // preview so the field never types the chord.
        // Seeded scenes have no buffer: save is a no-op
        // and nothing paints differently.
        .on_key_preview(|s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx| {
            if save_chord(ev) {
                s.dock.save_file(On::No);
                true
            } else if ev.is_command('f') && !ev.mods.shift && !ev.mods.alt {
                // While the editor has focus ⌘F is the
                // file's, not the thread's (v1 find/keys);
                // no editable buffer falls through.
                if s.dock.open_file_find() {
                    tx.focus("file-find-field", false);
                    true
                } else {
                    false
                }
            } else if ev.is_command('g') && !ev.mods.alt {
                s.dock.file_find_next(if ev.mods.shift {
                    crate::rest::Step::Prev
                } else {
                    crate::rest::Step::Next
                })
            } else if ev.is_command('l') && ev.mods.shift && !ev.mods.alt {
                if s.dock.open_file_goto() {
                    tx.focus("file-goto-field", false);
                    true
                } else {
                    false
                }
            } else if open_in_chord(ev) {
                // v1 FileViewer keys: \u{2318}\u{21e7}O opens
                // in the default editor (saved pick, else
                // first installed), PDFs included; no
                // editor or no absolute path is a quiet
                // no-op, and the chord is consumed either
                // way. Live only, like the menu group:
                // detection probes this machine.
                if !s.dock.seeded
                    && let Some(absolute) =
                        crate::copy_file::absolute_file(&s.dock.project_path, &s.dock.file_path)
                {
                    let saved = crate::onboarding::load_editor_pref();
                    let editors = crate::editors::installed_editors();
                    if let Some(editor) = crate::editors::default_editor(&editors, saved.as_deref())
                    {
                        let editor = editor.clone();
                        open_dock_file_in(s, &editor, &absolute);
                    }
                }
                true
            } else if !ev.mods.cmd
                && !ev.mods.ctrl
                && !ev.mods.alt
                && tx.focused() == Some("dock-file-input")
                && (matches!(ev.key, Key::Tab | Key::Enter | Key::Backspace)
                    || matches!(&ev.key, Key::Text(text)
                        if text.chars().count() == 1
                            && text.starts_with(['(', ')', '[', ']', '{', '}', '"', '\'', '`'])))
            {
                // Code typing in the live editor (v1
                // FileEditor `codeKeyEdit`): Tab indent,
                // Enter keeps indent, brackets/quotes
                // pair. Only while the file field itself
                // has focus, so find, goto, and header
                // controls keep their native keys. The
                // unit comes from the text as read, as v1
                // memoizes it from the initial buffer.
                let path = s.dock.file_path.clone();
                let Some(buffer) = &mut s.dock.buffer else {
                    return false;
                };
                let len = buffer.edit.text.len();
                let start = buffer.edit.anchor.min(buffer.edit.focus).min(len);
                let end = buffer.edit.anchor.max(buffer.edit.focus).min(len);
                if !buffer.edit.text.is_char_boundary(start)
                    || !buffer.edit.text.is_char_boundary(end)
                {
                    return false;
                }
                let unit = indent_unit(&buffer.base);
                let edit = match &ev.key {
                    Key::Tab => tab_edit(&buffer.edit.text, start, end, ev.mods.shift, unit),
                    Key::Enter => {
                        typing_edit(&buffer.edit.text, start, end, CodeKey::Enter, unit, &path)
                    }
                    Key::Backspace => typing_edit(
                        &buffer.edit.text,
                        start,
                        end,
                        CodeKey::Backspace,
                        unit,
                        &path,
                    ),
                    Key::Text(text) => typing_edit(
                        &buffer.edit.text,
                        start,
                        end,
                        CodeKey::Char(text.chars().next().unwrap_or_default()),
                        unit,
                        &path,
                    ),
                    _ => None,
                };
                let Some((from, to, text, caret, caret_end)) = edit else {
                    return false;
                };
                buffer.edit.text.replace_range(from..to, &text);
                buffer.edit.anchor = caret;
                buffer.edit.focus = caret_end;
                true
            } else {
                false
            }
        })
        .child(
            header.child(
                icon_btn(
                    "dock-file-actions",
                    if t.dark { &MORE_DARK } else { &MORE_LIGHT },
                    t,
                    t.dim(0.68),
                    |s: &mut State| {
                        s.dock.file_menu = !s.dock.file_menu;
                        s.dock.encoding_menu = false;
                    },
                )
                // Ref more ink y109-110; mt-1 sat ours
                // y110-111 in the 49fe014 refs.
                .mt(-2.0),
            ),
        );
    if dock.file_menu {
        pane = pane.child(file_actions_menu(dock, t));
    }
    if dock.seeded {
        let mut code = col().key("dock-file-content").w_full().pt(4.0);
        for (i, line) in WEBHOOK_RS.lines().chain([""]).enumerate() {
            code = code.child(code_line(i, line, t, None));
        }
        return pane.child(code.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0));
    }
    // One notice at a time (v1): close-dirty first (it
    // blocks the tab closing), then gone, then conflict;
    // the convert bar next; then the save error line;
    // then the open error.
    if dock.confirm_close && buffer.is_some_and(FileBuffer::dirty) {
        pane = pane.child(editor_bar(
            "dock-file-close-dirty",
            &format!("Unsaved changes to {name}."),
            t,
            vec![
                button(
                    "dock-file-close-keep",
                    "Keep editing",
                    t,
                    ButtonKind::Ghost,
                    |s: &mut State| s.dock.confirm_close = false,
                ),
                button(
                    "dock-file-close-discard",
                    "Discard",
                    t,
                    ButtonKind::Ghost,
                    |s: &mut State| s.dock.discard_and_close(),
                ),
                button(
                    "dock-file-close-save",
                    "Save",
                    t,
                    ButtonKind::Primary,
                    |s: &mut State| s.dock.save_and_close(),
                ),
            ],
        ));
    } else if dock.file_gone && buffer.is_some_and(FileBuffer::dirty) {
        // Deleted on disk (v1 Explorer): the edits are
        // kept here and never saved over the checkout;
        // Copy contents keeps them elsewhere, Reload
        // asks, then discards and re-reads. A clean gone
        // buffer paints no bar.
        let confirm = buffer.is_some_and(|buffer| buffer.confirm_reload);
        pane = if confirm {
            pane.child(editor_bar(
                "dock-file-gone",
                "Reloading discards your edits.",
                t,
                vec![
                    button(
                        "dock-file-gone-cancel",
                        "Keep editing",
                        t,
                        ButtonKind::Ghost,
                        |s: &mut State| {
                            if let Some(buffer) = &mut s.dock.buffer {
                                buffer.confirm_reload = false;
                            }
                        },
                    ),
                    button(
                        "dock-file-gone-discard",
                        "Discard edits",
                        t,
                        ButtonKind::Secondary,
                        |s: &mut State| s.dock.discard_gone_file(),
                    ),
                ],
            ))
        } else {
            pane.child(editor_bar(
                "dock-file-gone",
                &format!(
                    "{name} was deleted on disk. Your edits are kept here \
                     and are not saved over the checkout."
                ),
                t,
                vec![
                    button(
                        "dock-file-gone-copy",
                        "Copy contents",
                        t,
                        ButtonKind::Ghost,
                        |s: &mut State| {
                            let text = s
                                .dock
                                .buffer
                                .as_ref()
                                .map_or_else(String::new, |buffer| buffer.edit.text.clone());
                            let _ = crate::copy_file::write_clipboard_text(&text);
                        },
                    ),
                    button(
                        "dock-file-gone-reload",
                        "Reload",
                        t,
                        ButtonKind::Primary,
                        |s: &mut State| {
                            if let Some(buffer) = &mut s.dock.buffer {
                                buffer.confirm_reload = true;
                            }
                        },
                    ),
                ],
            ))
        };
    } else if let Some(buffer) = buffer
        && buffer.conflict.is_some()
    {
        pane = if buffer.confirm_reload {
            pane.child(editor_bar(
                "dock-file-conflict",
                "Reloading discards your edits.",
                t,
                vec![
                    button(
                        "dock-file-conflict-cancel",
                        "Keep editing",
                        t,
                        ButtonKind::Ghost,
                        |s: &mut State| {
                            if let Some(buffer) = &mut s.dock.buffer {
                                buffer.confirm_reload = false;
                            }
                        },
                    ),
                    button(
                        "dock-file-conflict-discard",
                        "Discard edits",
                        t,
                        ButtonKind::Secondary,
                        |s: &mut State| s.dock.reload_file(),
                    ),
                ],
            ))
        } else {
            let text = if buffer.error.is_some() {
                format!(
                    "Failed to save {name}. The file also changed on disk. \
                     Overwrite it with your edits, or reload it and discard them."
                )
            } else {
                format!(
                    "{name} changed on disk. Overwrite it with your edits, \
                     or reload it and discard them."
                )
            };
            pane.child(editor_bar(
                "dock-file-conflict",
                &text,
                t,
                vec![
                    button(
                        "dock-file-conflict-overwrite",
                        "Overwrite",
                        t,
                        ButtonKind::Ghost,
                        |s: &mut State| s.dock.overwrite_file(),
                    ),
                    button(
                        "dock-file-conflict-reload",
                        "Reload",
                        t,
                        ButtonKind::Primary,
                        |s: &mut State| {
                            if let Some(buffer) = &mut s.dock.buffer {
                                buffer.confirm_reload = true;
                            }
                        },
                    ),
                ],
            ))
        };
    } else if let Some(buffer) = buffer
        && buffer.dirty()
        && let Some((encoding, _)) = &buffer.convert
    {
        pane = pane.child(editor_bar(
            "dock-file-convert",
            &format!(
                "Some characters cannot be saved in {encoding}. Convert this \
                 file to UTF-8, or edit them out and save again."
            ),
            t,
            vec![button(
                "dock-file-convert-utf8",
                "Convert to UTF-8",
                t,
                ButtonKind::Primary,
                |s: &mut State| s.dock.save_file(On::Yes),
            )],
        ));
    } else if let Some(reason) = buffer.and_then(|b| b.error.as_deref()) {
        pane = pane.child(error_line(
            "dock-file-save-problem",
            &format!("save {name}"),
            reason,
            Retry::FileSave,
            t,
        ));
    } else if let Some(reason) = dock.file.error() {
        pane = pane.child(error_line(
            "dock-file-problem",
            "open the file",
            reason,
            Retry::File,
            t,
        ));
    }
    if let Some(goto) = &dock.file_goto {
        pane = pane.child(file_goto_bar(goto, t));
    }
    if let Some(find) = &dock.file_find
        && find.open
    {
        pane = pane.child(file_find_bar(dock, find, t));
    }
    if dock.file_preview
        && let Some(kind) = preview_kind(&dock.file_path)
        && kind != PreviewKind::Markdown
        && let Some(data) = dock.file.data()
        && !data.binary
        && !data.truncated
    {
        let source = buffer.map_or_else(|| data.content.clone(), |b| b.edit.text.clone());
        return pane.child(file_preview_pane(dock, kind, &source, t));
    }
    if dock.file_preview
        && is_markdown(&dock.file_path)
        && let Some(data) = dock.file.data()
        && !data.binary
        && !data.truncated
    {
        let source = buffer.map_or_else(|| data.content.clone(), |b| b.edit.text.clone());
        let access = if buffer.is_some() && data.editable() {
            FmAccess::Editable
        } else {
            FmAccess::ReadOnly
        };
        let conflicted = buffer.is_some_and(|b| b.conflict.is_some());
        return pane.child(markdown_preview(
            dock,
            &source,
            access,
            conflicted.into(),
            reader,
            t,
        ));
    }
    match dock.file.data() {
        Some(data) if data.binary => {
            // A listed ZIP container shows its entries (v1
            // `ArchiveListingView`, 4dcaca7); anything else
            // binary keeps the DockEmpty note.
            match &data.archive {
                Some(listing) if is_zip_container(&dock.file_path) => {
                    pane.child(archive_listing_view(dock, listing, data.size, t))
                }
                _ => {
                    let (title, body) = binary_file_note(&dock.file_path, data.size);
                    // The unreadable note keeps the deliberate
                    // open-outside step (v1 `openOutsideAction`,
                    // 4dcaca7): held archives/office documents
                    // only, live thread only. A listed archive
                    // opens from the file menu instead, so the
                    // action shows once. The press is
                    // synchronous here, so v1's busy/re-entry
                    // guard has no frame to paint.
                    let held_path = dock.file_path.clone();
                    let action = (!dock.seeded
                        && !dock.thread_id.is_empty()
                        && !opens_outside_on_open(&dock.file_path))
                    .then(|| {
                        button(
                            "file-open-outside",
                            "Open outside Koko",
                            t,
                            ButtonKind::Secondary,
                            move |s: &mut State| open_dock_file(s, &held_path),
                        )
                    });
                    // v1 `DockEmpty` with the document glyph
                    // (`N.file`), centred title + body.
                    pane.child(dock_empty_action(
                        "dock-file-binary",
                        &DIFF,
                        &title,
                        &body,
                        action,
                        t,
                    ))
                }
            }
        }
        Some(data) if data.editable() => match buffer {
            Some(buffer) => {
                // Editable buffer (v1 FileEditor geometry:
                // mono 12/20, gutter, pt 4, syntax document
                // over the field): the same highlight
                // classes as the seeded/read-only rows,
                // painted per frame with `El::spans`.
                const MAX_LINES: usize = 5000;
                let lines = (buffer.edit.text.matches('\n').count() + 1).min(MAX_LINES);
                let mut gutter = col().w(44.0).pr(10.0);
                for i in 0..lines {
                    gutter = gutter.child(
                        row().h(20.0).items_center().justify_end().child(
                            label(
                                &format!("{}", i + 1),
                                12.0,
                                400.0,
                                t.dim(if t.dark { 0.32 } else { 0.36 }),
                            )
                            .font(font(12.0, 400.0).mono()),
                        ),
                    );
                }
                // Wrap lines on: the field soft-wraps at
                // the pane width (v1 FileEditor `wrap`).
                // Off: lines break only at newlines and
                // the pane scrolls sideways too.
                let mut field = text_input(&buffer.edit, font(12.0, 400.0).mono().lh(20.0))
                    .key("dock-file-input")
                    .label(format!("Edit {name}"))
                    // Plain code ink as in `code_line`:
                    // ref cores a step under the text
                    // token (dark dim 0.94, light 0.985).
                    .color(if t.dark {
                        t.dim(0.94)
                    } else {
                        t.text.alpha(0.985)
                    })
                    .spans(editor_spans(&buffer.edit.text, t))
                    .return_inserts_newline(true)
                    .on_edit(|s: &mut State| {
                        &mut s.dock.buffer.get_or_insert_with(FileBuffer::empty).edit
                    })
                    .grow(1.0)
                    .min_h(f32::from(u16::try_from(lines).unwrap_or(5000)) * 20.0);
                field = if dock.wrap_lines {
                    field.wrap().shrink()
                } else {
                    field.nowrap()
                };
                let mut content = row()
                    .key("dock-file-content")
                    .w_full()
                    .pt(4.0)
                    // items_start: cross-axis stretch would
                    // clamp gutter/field to the viewport
                    // height and zero the scroll range
                    // (same bug as transcript-scroll).
                    .items_start()
                    .child(gutter)
                    .child(field);
                content = if dock.wrap_lines {
                    content.scroll(ScrollSpec::default())
                } else {
                    content.scroll_xy()
                };
                pane.child(content.grow(1.0).min_h(0.0))
            }
            None => pane.child(loading_lines("dock-file-loading", t).grow(1.0)),
        },
        Some(data) => {
            // Read-only (v1 ReadOnlyNote + painted rows).
            // Paint cap: rows are not virtualized here yet.
            const MAX_LINES: usize = 1000;
            let reason = if data.read_only {
                "This file is outside the workspace".to_owned()
            } else if data.size > crate::dock_rpc::EDITABLE_BYTES {
                {
                    // v1: ceil to tenths of a MiB, one decimal.
                    let tenths = (data.size * 10).div_ceil(1024 * 1024);
                    format!(
                        "This file is {}.{} MB, over the 2 MB the editor opens",
                        tenths / 10,
                        tenths % 10
                    )
                }
            } else {
                "Only part of this file could be read".to_owned()
            };
            let mut code = col().key("dock-file-content").pt(4.0);
            if dock.wrap_lines {
                code = code.w_full();
            }
            let mut count = 0;
            for (i, line) in data.content.lines().enumerate() {
                if i >= MAX_LINES {
                    break;
                }
                count = i + 1;
                code = code.child(code_line(i, line, t, Some(dock.wrap_lines)));
            }
            if data.truncated || data.content.lines().count() > count {
                code = code.child(
                    label(
                        &format!("Showing the first {count} lines of {} bytes.", data.size),
                        11.0,
                        400.0,
                        t.dim(0.45),
                    )
                    .px(10.0)
                    .pt(6.0)
                    .pb(6.0),
                );
            }
            pane.child(
                row()
                    .key("dock-file-read-only")
                    .items_center()
                    .min_h(32.0)
                    .px(12.0)
                    .border_sides([0.0, 0.0, 0.6, 0.0], t.border_light())
                    .child(
                        label(
                            &format!("Read-only. {reason}; open it in your editor to change it."),
                            12.0,
                            400.0,
                            t.dim(0.62),
                        )
                        .wrap(),
                    ),
            )
            .child(
                if dock.wrap_lines {
                    code.scroll(ScrollSpec::default())
                } else {
                    code.scroll_xy()
                }
                .grow(1.0)
                .min_h(0.0),
            )
        }
        None => {
            if dock.file.error().is_some() {
                pane.child(el().grow(1.0))
            } else {
                pane.child(loading_lines("dock-file-loading", t).grow(1.0))
            }
        }
    }
}

// --- file previews beyond Markdown (v1 FilePreview.tsx) -----

/// Table/SVG/HTML/RTF preview dispatch. Markdown keeps its
/// own pane above; SVG paint is owed (no whitelist
/// rasterizer in Rune yet) and names why, pointing at
/// Source like v1's undrawable arm.
fn file_preview_pane(dock: &Dock, kind: PreviewKind, source: &str, t: Tokens) -> El {
    match kind {
        PreviewKind::Table => table_preview(dock, source, t),
        PreviewKind::Html => html_preview(dock, source, t),
        PreviewKind::Rtf => rtf_preview(source, t),
        PreviewKind::Svg => dock_empty(
            "dock-file-svg-preview",
            &ALERT,
            "Couldn't preview this SVG",
            "This SVG couldn't be drawn safely yet. Switch to Source to read it.",
            t,
        ),
        PreviewKind::Markdown => el(),
    }
}

fn preview_footer(key: &str, text: String, t: Tokens) -> El {
    row()
        .key(key.to_owned())
        .items_center()
        .min_h(36.0)
        .pl(12.0)
        .pr(12.0)
        .border_sides([0.6, 0.0, 0.0, 0.0], t.border_light())
        .child(
            label(&text, 12.0, 400.0, t.dim(0.62))
                .grow(1.0)
                .shrink()
                .truncate(),
        )
}

/// CSV/TSV grid (v1 `TablePreview`): header sort toggle,
/// 100-row pages, click/Shift+click rectangle selection,
/// footer notes; copy rides the selection footer button
/// (v1 Ctrl/Cmd+C chord has no dock key seam yet).
fn table_preview(dock: &Dock, source: &str, t: Tokens) -> El {
    let table = match parse_table(source, &dock.file_path) {
        Ok(table) => table,
        Err(error) => {
            return dock_empty(
                "dock-file-table-preview",
                &ALERT,
                "Couldn't preview this table",
                &error,
                t,
            );
        }
    };
    let order: Vec<usize> = match dock.table_sort {
        Some((column, dir)) => sort_table_rows(&table.rows, column, dir),
        None => (0..table.rows.len()).collect(),
    };
    let rows: Vec<&Vec<String>> = order.iter().map(|&i| &table.rows[i]).collect();
    let pages = rows.len().div_ceil(TABLE_PAGE_ROWS).max(1);
    let page = dock.table_page.min(pages - 1);
    let first = page * TABLE_PAGE_ROWS;
    let shown = &rows[first..rows.len().min(first + TABLE_PAGE_ROWS)];
    let widths: Vec<f32> = table
        .header
        .iter()
        .enumerate()
        .map(|(column, name)| {
            let longest = rows
                .iter()
                .take(200)
                .map(|cells| cells.get(column).map_or(0, |c| c.chars().count()))
                .max()
                .unwrap_or(0)
                .max(name.chars().count());
            #[expect(
                clippy::cast_precision_loss,
                reason = "cell lengths are small; v1 width formula"
            )]
            let width = (longest as f32 * 7.0 + 24.0).clamp(88.0, 300.0);
            width
        })
        .collect();
    let bounds = dock.table_sel.map(CellSelection::bounds);

    let mut header = row()
        .key("dock-file-table-header")
        .h(32.0)
        .fill(t.wash(0.04))
        .border_sides([0.0, 0.0, 0.6, 0.0], t.border_light());
    for (column, name) in table.header.iter().enumerate() {
        let active = dock.table_sort.filter(|(c, _)| *c == column);
        let text = match active {
            Some((_, SortDir::Asc)) => format!("{name} \u{2191}"),
            Some((_, SortDir::Desc)) => format!("{name} \u{2193}"),
            None => name.clone(),
        };
        header = header.child(
            row()
                .key(format!("dock-file-table-header-{column}"))
                .role("button")
                .label(format!("Sort by {name}"))
                .w(widths[column])
                .h_full()
                .items_center()
                .px(10.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    s.dock.table_sort = Some(match s.dock.table_sort {
                        Some((c, SortDir::Asc)) if c == column => (column, SortDir::Desc),
                        _ => (column, SortDir::Asc),
                    });
                    s.dock.table_page = 0;
                    s.dock.table_sel = None;
                })
                .child(
                    label(
                        &text,
                        12.0,
                        600.0,
                        if active.is_some() {
                            t.text
                        } else {
                            t.dim(0.62)
                        },
                    )
                    .truncate(),
                ),
        );
    }
    let mut grid = col().key("dock-file-table-grid").child(header);
    for (shown_row, cells) in shown.iter().enumerate() {
        let row_index = first + shown_row;
        let mut row_el = row()
            .key(format!("dock-file-table-row-{row_index}"))
            .h(28.0)
            .border_sides([0.0, 0.0, 0.6, 0.0], t.border_light());
        if shown_row % 2 == 1 {
            row_el = row_el.fill(t.wash(0.03));
        }
        for (column, cell) in cells.iter().enumerate() {
            let selected = bounds.is_some_and(|(fr, lr, fc, lc)| {
                row_index >= fr && row_index <= lr && column >= fc && column <= lc
            });
            let mut cell_el = row()
                .key(format!("dock-file-table-cell-{row_index}-{column}"))
                .role("button")
                .label(format!(
                    "{}, row {}: {cell}",
                    table.header[column],
                    row_index + 1
                ))
                .w(widths[column])
                .h_full()
                .items_center()
                .px(10.0)
                .on_press(move |s: &mut State| {
                    s.dock.table_sel = Some(CellSelection {
                        anchor_row: row_index,
                        anchor_col: column,
                        focus_row: row_index,
                        focus_col: column,
                    });
                    s.dock.table_copy_error = None;
                })
                .on_press_with(Mods::SHIFT, move |s: &mut State| {
                    s.dock.table_sel = Some(match s.dock.table_sel {
                        Some(sel) => CellSelection {
                            focus_row: row_index,
                            focus_col: column,
                            ..sel
                        },
                        None => CellSelection {
                            anchor_row: row_index,
                            anchor_col: column,
                            focus_row: row_index,
                            focus_col: column,
                        },
                    });
                })
                .child(label(cell, 12.0, 400.0, t.text).truncate());
            if selected {
                cell_el = cell_el.fill(t.accent().alpha(0.16));
            }
            row_el = row_el.child(cell_el);
        }
        grid = grid.child(row_el);
    }
    if rows.is_empty() {
        grid = grid.child(
            label("No data rows.", 12.0, 400.0, t.dim(0.62))
                .key("dock-file-table-empty")
                .padding(12.0),
        );
    }

    let mut notes: Vec<String> = Vec::new();
    if table.columns > table.header.len() {
        notes.push(format!(
            "Showing {} of {} columns; the rest are in Raw.",
            table.header.len(),
            table.columns
        ));
    }
    if table.dropped_rows > 0 {
        notes.push(format!(
            "{} rows past the preview limit are in Raw.",
            table.dropped_rows
        ));
    }
    if let Some((fr, lr, fc, lc)) = bounds {
        notes.push(format!("{} \u{d7} {} selected", lr - fr + 1, lc - fc + 1));
    }
    let range = if rows.is_empty() {
        "0 rows".to_owned()
    } else {
        format!(
            "Rows {}\u{2013}{} of {}",
            first + 1,
            first + shown.len(),
            rows.len()
        )
    };
    let footer_text = std::iter::once(range)
        .chain(notes)
        .collect::<Vec<_>>()
        .join(" \u{b7} ");

    let mut pane = col()
        .key("dock-file-table-preview")
        .grow(1.0)
        .min_h(0.0)
        .child(grid.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0));
    if let Some(error) = &dock.table_copy_error {
        pane = pane.child(
            label(
                &format!("Couldn't copy the selected cells: {error}"),
                12.0,
                400.0,
                t.red,
            )
            .key("dock-file-table-copy-problem")
            .px(12.0)
            .pt(8.0)
            .wrap(),
        );
    }
    let mut footer = row()
        .key("dock-file-table-footer")
        .items_center()
        .gap(8.0)
        .min_h(36.0)
        .pl(12.0)
        .pr(4.0)
        .border_sides([0.6, 0.0, 0.0, 0.0], t.border_light())
        .child(
            label(&footer_text, 12.0, 400.0, t.dim(0.62))
                .grow(1.0)
                .truncate(),
        );
    if let Some(selection) = dock.table_sel {
        let copy_rows: Vec<Vec<String>> = rows.iter().map(|cells| (*cells).clone()).collect();
        footer = footer.child(button(
            "dock-file-table-copy",
            "Copy",
            t,
            ButtonKind::Ghost,
            move |s: &mut State| {
                let text = selected_cells_tsv(&copy_rows, selection);
                s.dock.table_copy_error = crate::copy_file::write_clipboard_text(&text).err();
            },
        ));
    }
    if pages > 1 {
        footer = footer
            .child(button(
                "dock-file-table-previous",
                "Previous",
                t,
                if page == 0 {
                    ButtonKind::Disabled
                } else {
                    ButtonKind::Ghost
                },
                move |s: &mut State| {
                    s.dock.table_page = page.saturating_sub(1);
                    s.dock.table_sel = None;
                },
            ))
            .child(label(
                &format!("{} of {pages}", page + 1),
                12.0,
                400.0,
                t.dim(0.45),
            ))
            .child(button(
                "dock-file-table-next",
                "Next",
                t,
                if page + 1 >= pages {
                    ButtonKind::Disabled
                } else {
                    ButtonKind::Ghost
                },
                move |s: &mut State| {
                    s.dock.table_page = (page + 1).min(pages - 1);
                    s.dock.table_sel = None;
                },
            ));
    }
    pane.child(footer)
}

/// HTML report as inert blocks (v1 `HtmlPreview`).
fn html_preview(dock: &Dock, source: &str, t: Tokens) -> El {
    let parsed = match parse_html_preview(source) {
        Ok(parsed) => parsed,
        Err(error) => {
            return dock_empty(
                "dock-file-html-preview",
                &ALERT,
                "Couldn't preview this HTML",
                &error,
                t,
            );
        }
    };
    const HEADING_SIZES: [f32; 6] = [24.0, 20.0, 17.0, 15.0, 14.0, 13.0];
    let mut doc = col()
        .key("dock-file-html-doc")
        .w_full()
        .px(24.0)
        .pt(20.0)
        .pb(24.0)
        .gap(12.0);
    for (at, block) in parsed.blocks.iter().enumerate() {
        let key = format!("dock-file-html-block-{at}");
        doc = doc.child(match block {
            HtmlBlock::Heading { level, text } => {
                let size = HEADING_SIZES[usize::from(level.saturating_sub(1).min(5))];
                label(text, size, 600.0, t.text).key(key).wrap()
            }
            HtmlBlock::Paragraph(text) => label(text, 14.0, 400.0, t.text).key(key).wrap(),
            HtmlBlock::Quote(text) => row()
                .key(key)
                .border_sides([0.0, 0.0, 0.0, 3.0], t.border_light())
                .pl(12.0)
                .child(label(text, 14.0, 400.0, t.dim(0.72)).wrap()),
            HtmlBlock::Item {
                text,
                marker,
                depth,
            } => row()
                .key(key)
                .gap(8.0)
                .pl(
                    #[expect(clippy::cast_precision_loss, reason = "list depth is tiny")]
                    {
                        *depth as f32 * 18.0
                    },
                )
                .child(label(marker, 14.0, 400.0, t.dim(0.72)).w(24.0).items_end())
                .child(label(text, 14.0, 400.0, t.text).wrap().grow(1.0)),
            HtmlBlock::Pre(text) => col()
                .key(key)
                .fill(t.wash(0.04))
                .radius(8.0)
                .padding(12.0)
                .child(
                    label(text, 12.0, 400.0, t.text)
                        .font(font(12.0, 400.0).mono())
                        .wrap(),
                ),
            HtmlBlock::Table(rows) => {
                let mut table_el = col()
                    .key(key)
                    .radius(8.0)
                    .border_sides([0.6, 0.6, 0.6, 0.6], t.border_light());
                for (row_at, (cells, header)) in rows.iter().enumerate() {
                    let mut row_el = row().key(format!("dock-file-html-table-row-{at}-{row_at}"));
                    if *header {
                        row_el = row_el.fill(t.wash(0.04));
                    }
                    if row_at + 1 < rows.len() {
                        row_el = row_el.border_sides([0.0, 0.0, 0.6, 0.0], t.border_light());
                    }
                    for cell in cells {
                        row_el = row_el.child(
                            col().grow(1.0).min_w(88.0).px(10.0).py(6.0).child(
                                label(
                                    cell,
                                    12.0,
                                    if *header { 600.0 } else { 400.0 },
                                    if *header { t.text } else { t.dim(0.72) },
                                )
                                .wrap(),
                            ),
                        );
                    }
                    table_el = table_el.child(row_el);
                }
                table_el
            }
            HtmlBlock::Rule => el().key(key).h(1.0).w_full().fill(t.border_light()),
        });
    }
    // Artifact origin: v1 previews in a webview; ours is
    // static text, so name that and offer the browser
    // (only when the source resolves to a local path).
    let artifact = dock
        .artifact_preview
        .as_deref()
        .is_some_and(|path| path == dock.file_path);
    let browser = artifact
        .then(|| artifact_browser_url(&dock.project_path, &dock.file_path))
        .flatten();
    let footer = if artifact {
        "Static preview \u{2014} no webview here yet, so scripts don\u{2019}t run.".to_owned()
    } else if parsed.truncated {
        format!(
            "Showing the first {} blocks. Scripts, links and images are off. \
             Switch to Source for the rest.",
            parsed.blocks.len()
        )
    } else {
        "Read-only preview. Scripts, links and images are off.".to_owned()
    };
    let mut footer_el = preview_footer("dock-file-html-footer", footer, t);
    if browser.is_some() {
        footer_el = footer_el.child(button(
            "dock-artifact-open-browser",
            "Open in browser",
            t,
            ButtonKind::Ghost,
            |s: &mut State| s.dock.artifact_open_in_browser(),
        ));
    }
    col()
        .key("dock-file-html-preview")
        .grow(1.0)
        .min_h(0.0)
        .child(doc.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
        .child(footer_el)
}

/// RTF as inert styled paragraphs (v1 `RtfPreview`); runs
/// paint as rich spans (bold/italic/underline/strike).
fn rtf_preview(source: &str, t: Tokens) -> El {
    let parsed = match parse_rtf_preview(source) {
        Ok(parsed) => parsed,
        Err(error) => {
            return dock_empty(
                "dock-file-rtf-preview",
                &ALERT,
                "Couldn't preview this RTF",
                &error,
                t,
            );
        }
    };
    let mut doc = col()
        .key("dock-file-rtf-doc")
        .w_full()
        .px(24.0)
        .pt(20.0)
        .pb(24.0)
        .gap(12.0);
    for (at, runs) in parsed.paragraphs.iter().enumerate() {
        let mut text = String::new();
        let mut spans = Vec::new();
        for run in runs {
            let start = text.len();
            text.push_str(&run.text);
            let mut span = Span::new(start, text.len());
            if run.bold {
                span = span.weight(700.0);
            }
            if run.italic {
                span = span.italic();
            }
            if run.underline {
                span = span.underline(t.text);
            }
            if run.small {
                span = span.size(11.0);
            }
            spans.push(span);
        }
        let mut para = rich(text, spans)
            .key(format!("dock-file-rtf-para-{at}"))
            .font(font(14.0, 400.0))
            .color(t.text)
            .wrap();
        // Strike has no Span arm; El::strike ranges ride on
        // top (same seam the terminal pen uses).
        let mut offset = 0usize;
        for run in runs {
            if run.strike {
                para = para.strike(offset, offset + run.text.len(), None);
            }
            offset += run.text.len();
        }
        doc = doc.child(para);
    }
    let footer = if parsed.truncated {
        format!(
            "Showing the first {} paragraphs. Pictures and embedded objects \
             are off. Switch to Source for the rest.",
            parsed.paragraphs.len()
        )
    } else {
        "Read-only preview. Pictures and embedded objects are off.".to_owned()
    };
    col()
        .key("dock-file-rtf-preview")
        .grow(1.0)
        .min_h(0.0)
        .child(doc.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
        .child(preview_footer("dock-file-rtf-footer", footer, t))
}

/// Markdown file preview (v1 `MarkdownPreview`): the
/// front-matter Properties panel over the rendered body,
/// sections split at headings so the outline rail can
/// scroll to a section's own box, task lines drawn as real
/// checkboxes while the file is editable and unconflicted
/// (v1 `canToggleTasks`). The dock column is fixed at
/// 538px here, past v1's 500px narrow cutoff, so the rail
/// always fits; selection/Select-All claim stays owed
/// (docs/owed-md-outline.md).
fn markdown_preview(
    dock: &Dock,
    source: &str,
    access: FmAccess,
    conflicted: On,
    reader: &crate::transcript::ReaderState<'_>,
    t: Tokens,
) -> El {
    let doc = front_matter::split(source);
    let body = doc.as_ref().map_or(source, |doc| doc.body.as_str());
    let (headings, sections) = markdown_preview::split_sections(body);
    let interactive = access == FmAccess::Editable && conflicted == On::No;
    // Task ordinals must match the whole-body scan the
    // toggle runs; a section split that changed what the
    // scanner sees keeps tasks as plain Markdown instead
    // of risking a wrong-line toggle (v1 `previewRows`).
    let section_tasks: Vec<Vec<Segment>> = sections
        .iter()
        .map(|section| markdown_preview::split_task_segments(&section.text))
        .collect();
    let counted: usize = section_tasks
        .iter()
        .flatten()
        .filter(|segment| matches!(segment, Segment::Task(_)))
        .count();
    let tasks_live = interactive && counted == markdown_preview::task_count(body);

    let mut doc_el = col().key("dock-md-doc").w_full().padding(12.0).gap(10.0);
    if let Some(doc) = &doc {
        doc_el = doc_el.child(properties_panel(dock, doc, access, t));
    }
    if let Some(error) = &dock.md_task_error {
        doc_el = doc_el.child(
            label(error, 12.0, 400.0, hue(0x00B7_791F))
                .key("md-task-error")
                .wrap(),
        );
    }
    let mut ordinal = 0usize;
    for (section, segments) in sections.iter().zip(&section_tasks) {
        if section.heading.is_none() && section.text.trim().is_empty() && headings.len() >= 2 {
            continue;
        }
        let key = match section.heading {
            Some(index) => format!("md-section-{index}"),
            None => "md-section-preamble".to_owned(),
        };
        let mut section_el = col().key(key).w_full().gap(4.0);
        if tasks_live {
            for segment in segments {
                match segment {
                    Segment::Markdown(text) => {
                        section_el = section_el.child(crate::transcript::markdown_el(
                            &format!("md-prose-{ordinal}"),
                            text,
                            t,
                            reader,
                        ));
                    }
                    Segment::Task(item) => {
                        section_el = section_el.child(md_task_row(ordinal, item, reader, t));
                        ordinal += 1;
                    }
                }
            }
        } else {
            section_el = section_el.child(crate::transcript::markdown_el(
                &format!("md-prose-{}", section.heading.map_or(0, |i| i + 1)),
                &section.text,
                t,
                reader,
            ));
        }
        doc_el = doc_el.child(section_el);
    }
    let document = doc_el
        .key("dock-file-content")
        .scroll(ScrollSpec::default())
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .min_w(0.0);
    if headings.len() < 2 {
        return document;
    }
    let mut split = row()
        .key("dock-md-preview")
        .grow(1.0)
        .min_h(0.0)
        .child(document);
    if dock.md_hidden {
        split = split.child(
            col()
                .key("md-outline-strip")
                .w(28.0)
                .items_center()
                .pt(6.0)
                .border_sides([0.6, 0.0, 0.0, 0.0], t.border_light())
                .child(md_icon_btn(
                    "md-outline-show",
                    &LIST_TREE,
                    "Show outline",
                    t,
                    |s: &mut State| {
                        s.dock.md_hidden = false;
                        s.dock.save_md_prefs();
                    },
                )),
        );
    } else {
        split = split.child(outline_rail(dock, &headings, t));
    }
    split
}

/// A task label is inline content; drawn on its own, a
/// leading block marker would reparse it as a heading or
/// list (v1 `inlineLabelSource`).
fn inline_label_source(label: &str) -> String {
    if label.starts_with(['#', '>', '-', '+', '*', '=', '~', '`']) {
        return format!("\\{label}");
    }
    let digits = label.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=9).contains(&digits)
        && label[digits..].starts_with(['.', ')'])
        && label[digits + 1..].starts_with([' ', '\t'])
    {
        return format!("{}\\{}", &label[..digits], &label[digits..]);
    }
    label.to_owned()
}

/// One task line (v1 `renderTask`): checkbox, ordered
/// marker when written, inline label (secondary ink once
/// checked).
fn md_task_row(
    ordinal: usize,
    item: &markdown_preview::TaskItem,
    reader: &crate::transcript::ReaderState<'_>,
    t: Tokens,
) -> El {
    let checked = item.checked;
    let mut row_el = row()
        .key(format!("md-task-row-{ordinal}"))
        .items_start()
        .gap(8.0)
        .pl(f32::from(u16::try_from(item.indent.min(12)).unwrap_or(12)) * 10.0)
        .py(2.0);
    if let Some(ordered) = &item.ordered {
        row_el = row_el.child(label(ordered, 14.0, 400.0, t.dim(0.62)).w(22.0).shrink());
    }
    let name = if item.plain_label.is_empty() {
        "Untitled task".to_owned()
    } else {
        item.plain_label.clone()
    };
    row_el = row_el.child(
        el().key(format!("md-task-{ordinal}"))
            .role("checkbox")
            .label(name)
            .a11y_selected(checked)
            .focusable(true)
            .press_on_return()
            .mt(2.0)
            .on_press(move |s: &mut State| {
                s.dock.toggle_md_task(
                    ordinal,
                    if checked {
                        Expected::Checked
                    } else {
                        Expected::Unchecked
                    },
                );
            })
            .child(md_checkbox(checked.into(), t)),
    );
    if !item.label.is_empty() {
        // Checked labels paint secondary ink (v1); the
        // block renderer reads its ink from the tokens.
        let mut label_tokens = t;
        if checked {
            label_tokens.text = t.dim(0.62);
        }
        row_el = row_el.child(
            crate::transcript::markdown_el(
                &format!("md-task-label-{ordinal}"),
                &inline_label_source(&item.label),
                label_tokens,
                reader,
            )
            .grow(1.0)
            .shrink()
            .min_w(0.0),
        );
    }
    row_el
}

/// v1 kit Checkbox: 16px, radius 5; off is a 1.5px ink
/// ring, on is the accent with an on-accent tick.
fn md_checkbox(checked: On, t: Tokens) -> El {
    let on = checked == On::Yes;
    el().size(16.0, 16.0)
        .radius(5.0)
        .center()
        .fill(if on { accent(t) } else { Color::TRANSPARENT })
        .border(1.5, if on { Color::TRANSPARENT } else { t.dim(0.35) })
        .child(if on {
            icon(&CHECK, 11.0).color(t.on_accent())
        } else {
            el().size(11.0, 11.0)
        })
}

/// 24px icon button (v1 kit IconButton sm) for the rail.
fn md_icon_btn(
    key: &str,
    glyph: &'static Icon,
    name: &str,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    el().key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .size(24.0, 24.0)
        .radius(6.0)
        .center()
        .hover(t.wash(0.06))
        .press_fill(t.wash(0.09))
        .on_press(on_press)
        .child(icon(glyph, 14.0).color(t.dim(0.62)))
}

/// The headings rail (v1 `md-outline`): 184px, header with
/// collapse/expand/hide, Depth H1-H6, entries at 24px with
/// fold chevrons and hidden counts. One tab stop with
/// arrow/Home/End roving (Rune `focus_group` on a list);
/// Enter/Space jumps, Left/Right folds.
fn outline_rail(dock: &Dock, headings: &[markdown_preview::Heading], t: Tokens) -> El {
    let shown = markdown_preview::visible(headings, dock.md_depth, &dock.md_collapsed);
    let minimum = headings.iter().map(|h| h.level).min().unwrap_or(1);
    let mut rail = col()
        .key("md-outline")
        .w(184.0)
        .shrink()
        .min_h(0.0)
        .border_sides([0.6, 0.0, 0.0, 0.0], t.border_light())
        .child(
            row()
                .h(36.0)
                .items_center()
                .pl(10.0)
                .pr(4.0)
                .child(label("Outline", 11.0, 600.0, t.dim(0.45)).grow(1.0))
                .child(md_icon_btn(
                    "md-outline-collapse-all",
                    &CHEV_U,
                    "Collapse all headings",
                    t,
                    |s: &mut State| {
                        if let Some(source) = s.dock.file_source() {
                            let doc = front_matter::split(&source);
                            let body = doc
                                .as_ref()
                                .map_or(source.as_str(), |doc| doc.body.as_str());
                            let (headings, _) = markdown_preview::split_sections(body);
                            s.dock.md_collapsed = markdown_preview::collapsible(&headings);
                        }
                    },
                ))
                .child(md_icon_btn(
                    "md-outline-expand-all",
                    &CHEV_D,
                    "Expand all headings",
                    t,
                    |s: &mut State| s.dock.md_collapsed.clear(),
                ))
                .child(md_icon_btn(
                    "md-outline-hide",
                    &PANEL_R,
                    "Hide outline",
                    t,
                    |s: &mut State| {
                        s.dock.md_hidden = true;
                        s.dock.save_md_prefs();
                    },
                )),
        );
    let mut depth_row = row()
        .items_center()
        .gap(1.0)
        .pl(8.0)
        .pr(6.0)
        .pb(8.0)
        .child(label("Depth", 11.0, 400.0, t.dim(0.45)).mr(4.0));
    for depth in 1..=6u8 {
        let selected = dock.md_depth == depth;
        depth_row = depth_row.child(
            row()
                .key(format!("md-outline-depth-{depth}"))
                .role("button")
                .label(format!("Show headings to H{depth}"))
                .a11y_selected(selected)
                .focusable(true)
                .press_on_return()
                .size(20.0, 22.0)
                .center()
                .radius(6.0)
                .fill(if selected {
                    if t.dark {
                        hue(0x001B_1B1A)
                    } else {
                        hue(0x00E9_E8E2)
                    }
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.06))
                .on_press(move |s: &mut State| {
                    s.dock.md_depth = depth;
                    s.dock.save_md_prefs();
                })
                .child(label(
                    &format!("H{depth}"),
                    11.0,
                    if selected { 600.0 } else { 400.0 },
                    if selected { t.text } else { t.dim(0.45) },
                )),
        );
    }
    rail = rail.child(depth_row);
    if shown.is_empty() {
        return rail.child(
            label("No headings at this depth", 11.0, 400.0, t.dim(0.45))
                .pl(10.0)
                .pt(4.0),
        );
    }
    let mut list = col()
        .key("md-outline-list")
        .role("list")
        .focus_group()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .px(4.0)
        .pb(8.0);
    for &index in &shown {
        list = list.child(outline_entry(dock, headings, &shown, index, minimum, t));
    }
    rail.child(list.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
}

/// One rail entry (v1 `OutlineEntry`).
fn outline_entry(
    dock: &Dock,
    headings: &[markdown_preview::Heading],
    shown: &[usize],
    index: usize,
    minimum: u8,
    t: Tokens,
) -> El {
    let heading = &headings[index];
    let parent = markdown_preview::has_children(headings, index);
    let folded = dock.md_collapsed.contains(&index);
    let current = dock.md_active == Some(index);
    let hidden = if folded {
        Some(markdown_preview::hidden_count(
            headings,
            index,
            dock.md_depth,
            &dock.md_collapsed,
        ))
    } else {
        None
    };
    let name = format!(
        "{}, heading {}{}",
        if heading.text.is_empty() {
            "Untitled heading"
        } else {
            &heading.text
        },
        heading.level,
        hidden.map_or_else(String::new, |count| {
            format!(
                ", {count} hidden heading{}",
                if count == 1 { "" } else { "s" }
            )
        })
    );
    let shown_keys: Vec<usize> = shown.to_vec();
    let indent = 2.0 + f32::from((heading.level - minimum).min(4)) * 10.0;
    let mut entry = row()
        .key(format!("md-outline-entry-{index}"))
        .role("button")
        .label(name)
        .a11y_selected(current)
        .focusable(true)
        .focus_selected(current)
        .press_on_return()
        .h(24.0)
        .items_center()
        .pl(indent)
        .pr(6.0)
        .radius(6.0)
        .fill(if current {
            if t.dark {
                hue(0x001B_1B1A)
            } else {
                hue(0x00E9_E8E2)
            }
        } else {
            Color::TRANSPARENT
        })
        .hover(t.wash(0.06))
        .on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.dock.md_active = Some(index);
            tx.scroll_into_view_in("dock-file-content", format!("md-section-{index}"));
        })
        .on_key(
            move |s: &mut State, ev: &rune::KeyEvent, tx: &mut rune::Tx| {
                if ev.mods.cmd || ev.mods.ctrl || ev.mods.alt {
                    return false;
                }
                // Roving (v1 `outlineMoveTarget`): arrows,
                // Home, and End move focus entry to entry
                // and stop at the ends; the list's focus
                // group keeps the rail to one tab stop.
                let move_key = match ev.key {
                    Key::Down => Some(MoveKey::Down),
                    Key::Up => Some(MoveKey::Up),
                    Key::Home => Some(MoveKey::Home),
                    Key::End => Some(MoveKey::End),
                    _ => None,
                };
                if let Some(move_key) = move_key {
                    if let Some(target) =
                        markdown_preview::move_target(&shown_keys, index, move_key)
                    {
                        s.dock.md_active = Some(target);
                        tx.focus(format!("md-outline-entry-{target}"), true);
                    }
                    return true;
                }
                match ev.key {
                    Key::Left if parent && !folded => {
                        s.dock.toggle_md_collapsed(index);
                        true
                    }
                    Key::Right if parent && folded => {
                        s.dock.toggle_md_collapsed(index);
                        true
                    }
                    _ => false,
                }
            },
        );
    entry = entry.child(
        el().key(format!("md-outline-toggle-{index}"))
            .size(14.0, 24.0)
            .center()
            .on_press(move |s: &mut State| {
                if parent {
                    s.dock.toggle_md_collapsed(index);
                }
            })
            .child(if parent {
                icon(if folded { &CHEV_R } else { &CHEV_D }, 11.0).color(t.dim(0.45))
            } else {
                el().size(11.0, 11.0)
            }),
    );
    entry = entry.child(
        label(
            if heading.text.is_empty() {
                "Untitled"
            } else {
                &heading.text
            },
            12.0,
            if current { 600.0 } else { 400.0 },
            if current { t.text } else { t.dim(0.62) },
        )
        .grow(1.0)
        .shrink()
        .truncate(),
    );
    if let Some(count) = hidden {
        entry = entry.child(label(&count.to_string(), 11.0, 400.0, t.dim(0.45)).ml(6.0));
    }
    entry
}

/// One properties field (v1 kit TextField sm): h28 wash,
/// commit on Enter/blur. (v1 Escape-to-clear has no
/// field-local key seam here yet; named in
/// docs/owed-round3.md.)
#[expect(
    clippy::too_many_arguments,
    reason = "field identity + geometry travel together"
)]
fn fm_field(
    dock: &Dock,
    key: String,
    entry_index: usize,
    entry_raw: &str,
    field: FmField,
    item: Option<usize>,
    placeholder: &str,
    t: Tokens,
) -> El {
    let Some(draft) = dock
        .fm_drafts
        .iter()
        .find(|d| d.entry_raw == entry_raw && d.field == field && d.item == item)
    else {
        // Draft sync runs in tick; a field without one
        // paints its placeholder, never a fake edit target.
        return label(placeholder, 13.0, 400.0, t.dim(0.45));
    };
    let raw_edit = entry_raw.to_owned();
    text_input(
        &draft.edit,
        if field == FmField::Key {
            font(12.5, 400.0).mono()
        } else {
            font(13.0, 400.0)
        },
    )
    .key(key)
    .label(placeholder.to_owned())
    .color(t.text)
    .placeholder(placeholder.to_owned(), t.dim(0.45))
    .on_edit(move |s: &mut State| {
        // The draft slot sync_fm seeded; if it vanished
        // (entry changed), edit a scratch slot that the
        // next sync prunes — never the buffer directly.
        let pos = s
            .dock
            .fm_drafts
            .iter()
            .position(|d| d.entry_raw == raw_edit && d.field == field && d.item == item);
        match pos {
            Some(pos) => &mut s.dock.fm_drafts[pos].edit,
            None => {
                s.dock.fm_drafts.push(FmDraft {
                    entry_raw: raw_edit.clone(),
                    field,
                    item,
                    edit: TextEdit::default(),
                });
                let last = s.dock.fm_drafts.len() - 1;
                &mut s.dock.fm_drafts[last].edit
            }
        }
    })
    .on_submit(move |s: &mut State, _: &mut rune::Tx| {
        s.dock.fm_commit(entry_index, field, item);
    })
    .on_focus_change(move |s: &mut State, focused, _: &mut rune::Tx| {
        if !focused {
            // Blur commits (v1); the draft lookup inside
            // is anchored by entry raw.
            s.dock.fm_commit(entry_index, field, item);
        }
    })
    .grow(1.0)
    .shrink()
}

/// Field chrome around `fm_field`.
fn fm_field_box(field: El, t: Tokens) -> El {
    row()
        .h(28.0)
        .items_center()
        .px(8.0)
        .radius(8.0)
        .fill(if t.dark {
            hue(0x0023_2323)
        } else {
            t.wash(0.04)
        })
        .child(field)
}

/// The front-matter Properties panel (v1
/// `FrontMatterProperties`, #1609 fold): header carries
/// count + status/type/created summary while folded; one
/// press opens the editable table. Drafts/errors/add row
/// keep state while folded (they live on `Dock`).
fn properties_panel(dock: &Dock, doc: &front_matter::Doc, access: FmAccess, t: Tokens) -> El {
    let open = dock.fm_open;
    let count = doc.entries.len();
    let summary = front_matter::summary(doc);
    let mut panel = col()
        .key("fm-properties")
        .w_full()
        .radius(10.0)
        .border(0.6, t.dim(0.10));
    let mut header = row()
        .key("fm-properties-header")
        .role("button")
        .label(format!(
            "Properties, {count} {}{}",
            if count == 1 { "property" } else { "properties" },
            if !open && !summary.is_empty() {
                format!(", {summary}")
            } else {
                String::new()
            }
        ))
        .items_center()
        .gap(6.0)
        .px(12.0)
        .py(8.0)
        .hover(t.wash(0.05))
        .on_press(|s: &mut State| {
            s.dock.fm_open = !s.dock.fm_open;
            s.dock.fm_open_set = true;
        })
        .child(icon(if open { &CHEV_D } else { &CHEV_R }, 12.0).color(t.dim(0.45)))
        .child(label("Properties", 11.0, 600.0, t.dim(0.45)));
    if !open && !summary.is_empty() {
        header = header.child(
            label(&summary, 12.0, 400.0, t.dim(0.62))
                .grow(1.0)
                .shrink()
                .truncate(),
        );
    } else {
        header = header.child(el().grow(1.0));
    }
    header = header.child(label(&count.to_string(), 11.0, 400.0, t.dim(0.45)));
    if open {
        header = header.border_sides([0.0, 0.0, 0.6, 0.0], t.dim(0.10));
    }
    panel = panel.child(header);
    if !open {
        return panel;
    }
    for (entry_index, entry) in doc.entries.iter().enumerate() {
        panel = panel.child(fm_row(dock, entry_index, entry, access, t));
    }
    if access == FmAccess::Editable {
        panel = panel.child(fm_add_row(dock, doc, t));
    }
    panel
}

/// One properties table row.
fn fm_row(
    dock: &Dock,
    entry_index: usize,
    entry: &front_matter::Entry,
    access: FmAccess,
    t: Tokens,
) -> El {
    let editable = access == FmAccess::Editable;
    let mut value_col = col().grow(1.0).shrink().gap(4.0);
    match &entry.kind {
        FmKind::Scalar(scalar) => {
            value_col = value_col.child(if editable {
                fm_field_box(
                    fm_field(
                        dock,
                        format!("fm-value-{entry_index}"),
                        entry_index,
                        &entry.raw,
                        FmField::Value,
                        None,
                        if scalar.value.is_empty() {
                            "Empty"
                        } else {
                            "Value"
                        },
                        t,
                    ),
                    t,
                )
            } else {
                label(
                    if scalar.value.is_empty() {
                        "\u{2014}"
                    } else {
                        &scalar.value
                    },
                    13.0,
                    400.0,
                    t.text,
                )
                .wrap()
            });
        }
        FmKind::List { items, .. } => {
            for (item_index, item) in items.iter().enumerate() {
                if editable {
                    value_col = value_col.child(
                        row()
                            .items_center()
                            .gap(4.0)
                            .child(
                                fm_field_box(
                                    fm_field(
                                        dock,
                                        format!("fm-item-{entry_index}-{item_index}"),
                                        entry_index,
                                        &entry.raw,
                                        FmField::Item,
                                        Some(item_index),
                                        "Item",
                                        t,
                                    ),
                                    t,
                                )
                                .grow(1.0)
                                .shrink(),
                            )
                            .child(button(
                                &format!("fm-remove-item-{entry_index}-{item_index}"),
                                "\u{2212}",
                                t,
                                ButtonKind::Ghost,
                                move |s: &mut State| {
                                    s.dock.fm_apply(
                                        &front_matter::Edit::RemoveListItem {
                                            entry: entry_index,
                                            item: item_index,
                                        },
                                        &format!("row-{entry_index}"),
                                    );
                                },
                            )),
                    );
                } else {
                    value_col = value_col.child(
                        label(
                            &format!("\u{2022} {}", item.scalar.value),
                            13.0,
                            400.0,
                            t.text,
                        )
                        .wrap(),
                    );
                }
            }
            if editable {
                value_col = value_col.child(fm_add_item(dock, entry_index, entry, t));
            }
        }
        FmKind::Readonly(display) => {
            for line in display.lines() {
                value_col = value_col.child(
                    label(
                        if line.is_empty() { " " } else { line },
                        12.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .font(font(12.0, 400.0).mono())
                    .wrap(),
                );
            }
            if editable {
                value_col = value_col.child(label(
                    "Edit this value in Source.",
                    11.0,
                    400.0,
                    t.dim(0.45),
                ));
            }
        }
    }
    let mut row_el = row()
        .items_start()
        .gap(8.0)
        .child(col().w(160.0).child(if editable {
            fm_field_box(
                fm_field(
                    dock,
                    format!("fm-key-{entry_index}"),
                    entry_index,
                    &entry.raw,
                    FmField::Key,
                    None,
                    "Property",
                    t,
                ),
                t,
            )
        } else {
            label(&entry.key, 13.0, 400.0, t.text)
                .font(font(12.5, 400.0).mono())
                .truncate()
        }))
        .child(value_col);
    if editable {
        row_el = row_el.child(button(
            &format!("fm-remove-key-{entry_index}"),
            "\u{2212}",
            t,
            ButtonKind::Ghost,
            move |s: &mut State| {
                s.dock.fm_apply(
                    &front_matter::Edit::RemoveKey { entry: entry_index },
                    &format!("row-{entry_index}"),
                );
            },
        ));
    }
    let mut col_el = col()
        .key(format!("fm-row-{entry_index}"))
        .gap(4.0)
        .pl(12.0)
        .pr(8.0)
        .py(8.0)
        .border_sides([0.0, 0.0, 0.6, 0.0], t.dim(0.10))
        .child(row_el);
    // Inline errors: key validation first (v1), then the
    // draft/row error the last commit named.
    let key_error = dock
        .fm_drafts
        .iter()
        .find(|d| d.entry_raw == entry.raw && d.field == FmField::Key)
        .and_then(|draft| {
            // Re-validate against the painted doc shape:
            // duplicate/empty keys name themselves live.
            let trimmed = draft.edit.text.trim();
            if trimmed.is_empty() {
                Some("A key cannot be empty.".to_owned())
            } else {
                None
            }
        });
    let mut errors: Vec<String> = Vec::new();
    if let Some(error) = key_error {
        errors.push(error);
    }
    for (key, error) in &dock.fm_errors {
        if (key.starts_with(&entry.raw) || *key == format!("row-{entry_index}"))
            && !errors.contains(error)
        {
            errors.push(error.clone());
        }
    }
    for error in errors {
        col_el = col_el.child(label(&error, 12.0, 400.0, t.red).wrap());
    }
    col_el
}

/// Add-item row under a list (v1): button, then field +
/// Add/Cancel.
fn fm_add_item(dock: &Dock, entry_index: usize, entry: &front_matter::Entry, t: Tokens) -> El {
    match &dock.fm_adding {
        Some((raw, edit)) if *raw == entry.raw => row()
            .items_center()
            .gap(4.0)
            .child(
                fm_field_box(
                    text_input(edit, font(13.0, 400.0))
                        .key(format!("fm-new-item-{entry_index}"))
                        .label(format!("New item of {}", entry.key))
                        .color(t.text)
                        .placeholder("New item".to_owned(), t.dim(0.45))
                        .on_edit(|s: &mut State| {
                            &mut s
                                .dock
                                .fm_adding
                                .get_or_insert_with(|| (String::new(), TextEdit::default()))
                                .1
                        })
                        .on_submit(move |s: &mut State, _: &mut rune::Tx| {
                            fm_add_item_commit(s, entry_index);
                        })
                        .grow(1.0)
                        .shrink(),
                    t,
                )
                .grow(1.0)
                .shrink(),
            )
            .child(button(
                &format!("fm-add-item-confirm-{entry_index}"),
                "Add",
                t,
                ButtonKind::Secondary,
                move |s: &mut State| fm_add_item_commit(s, entry_index),
            ))
            .child(button(
                &format!("fm-add-item-cancel-{entry_index}"),
                "Cancel",
                t,
                ButtonKind::Ghost,
                |s: &mut State| s.dock.fm_adding = None,
            )),
        _ => {
            let raw = entry.raw.clone();
            row().child(button(
                &format!("fm-add-item-{entry_index}"),
                "Add item",
                t,
                ButtonKind::Ghost,
                move |s: &mut State| {
                    s.dock.fm_adding = Some((raw.clone(), TextEdit::default()));
                },
            ))
        }
    }
}

fn fm_add_item_commit(s: &mut State, entry_index: usize) {
    let Some((_, edit)) = s.dock.fm_adding.clone() else {
        return;
    };
    s.dock.fm_apply(
        &front_matter::Edit::AddListItem {
            entry: entry_index,
            value: edit.text.clone(),
        },
        &format!("row-{entry_index}"),
    );
    if !s.dock.fm_errors.contains_key(&format!("row-{entry_index}")) {
        s.dock.fm_adding = None;
    }
}

/// Add-property row (v1): key + value + Add, live key
/// validation.
fn fm_add_row(dock: &Dock, doc: &front_matter::Doc, t: Tokens) -> El {
    let live_error = if dock.fm_new_key.text.trim().is_empty() {
        None
    } else {
        front_matter::validate_key(doc, &dock.fm_new_key.text, None)
    };
    let error = dock.fm_new_error.clone().or(live_error);
    let mut col_el = col().gap(4.0).px(12.0).py(10.0).child(
        row()
            .items_center()
            .gap(8.0)
            .child(
                col().w(160.0).child(fm_field_box(
                    text_input(&dock.fm_new_key, font(12.5, 400.0).mono())
                        .key("fm-add-key")
                        .label("New property name".to_owned())
                        .color(t.text)
                        .placeholder("Property".to_owned(), t.dim(0.45))
                        .on_edit(|s: &mut State| {
                            s.dock.fm_new_error = None;
                            &mut s.dock.fm_new_key
                        })
                        .on_submit(|s: &mut State, _: &mut rune::Tx| fm_add_key(s))
                        .grow(1.0)
                        .shrink(),
                    t,
                )),
            )
            .child(
                fm_field_box(
                    text_input(&dock.fm_new_value, font(13.0, 400.0))
                        .key("fm-add-value")
                        .label("New property value".to_owned())
                        .color(t.text)
                        .placeholder("Value".to_owned(), t.dim(0.45))
                        .on_edit(|s: &mut State| &mut s.dock.fm_new_value)
                        .on_submit(|s: &mut State, _: &mut rune::Tx| fm_add_key(s))
                        .grow(1.0)
                        .shrink(),
                    t,
                )
                .grow(1.0)
                .shrink(),
            )
            .child(button(
                "fm-add-button",
                "Add",
                t,
                ButtonKind::Secondary,
                |s: &mut State| fm_add_key(s),
            )),
    );
    if let Some(error) = error {
        col_el = col_el.child(label(&error, 12.0, 400.0, t.red).wrap());
    }
    col_el
}

fn fm_add_key(s: &mut State) {
    let key = s.dock.fm_new_key.text.clone();
    let value = s.dock.fm_new_value.text.clone();
    s.dock
        .fm_apply(&front_matter::Edit::AddKey { key, value }, "fm-add");
    match s.dock.fm_errors.get("fm-add").cloned() {
        Some(error) => s.dock.fm_new_error = Some(error),
        None => {
            s.dock.fm_new_key = TextEdit::default();
            s.dock.fm_new_value = TextEdit::default();
            s.dock.fm_new_error = None;
        }
    }
}

/// One painted code row. `wrap` is the Wrap lines pref
/// for live read-only files (v1 FileCode: soft-wrap, or
/// sideways scroll); `None` is the seeded scene, which
/// keeps its truncating rows for parity.
fn code_line(index: usize, line: &str, t: Tokens, wrap: Option<bool>) -> El {
    // Gutter 44: v1 code ink starts x786 in the 49fe014
    // refs (dock x742 + 44); at 43 every mono glyph sat
    // 1px left of its ref stem.
    let mut row_ = row();
    row_ = if wrap == Some(true) {
        // The number stays on the line's first wrapped
        // row; the row grows with the wrapped text.
        row_.min_h(20.0).items_start()
    } else {
        row_.h(20.0).items_center()
    };
    let text = rich(line.to_owned(), highlight(line, t))
        .mt(-1.0)
        .font(font(12.0, 400.0).mono().lh(20.0))
        // Plain code ink is the text token in v1;
        // ref cores sit a step under it (hinted
        // solid stems vs v1 LCD spread): dark dim
        // 0.94, light alpha 0.985 (r19; dim 0.98
        // measured worse in an earlier round).
        .color(if t.dark {
            t.dim(0.94)
        } else {
            t.text.alpha(0.985)
        });
    let text = match wrap {
        Some(true) => text.wrap().grow(1.0).shrink().min_w(0.0),
        Some(false) => text.nowrap(),
        None => text.truncate(),
    };
    row_.child(
        row()
            .w(44.0)
            .h(20.0)
            .items_center()
            .pr(10.0)
            .justify_end()
            .child(
                // Mono digits at code size: ref two-digit
                // numbers span x754-767, y138-146 on line 1
                // (11.5px sat a column right and a row
                // short); proportional Geist only 757-766.
                // Dim split: ref gutter core ~154 light /
                // ~93 dark in the 49fe014 refs.
                label(
                    &format!("{}", index + 1),
                    12.0,
                    400.0,
                    t.dim(if t.dark { 0.32 } else { 0.36 }),
                )
                .font(font(12.0, 400.0).mono()),
            ),
    )
    .child(text)
}

// --- PRs & issues ------------------------------------------------

fn reason_style(reason: &str, tone: ReasonTone, t: Tokens) -> (&'static Icon, Color) {
    match tone {
        ReasonTone::Success => (&CHECK_CIRCLE, t.green),
        ReasonTone::Danger => {
            if reason.ends_with("failing") {
                (&X_CIRCLE, t.red)
            } else {
                (&WARN, t.pack(0x00FA_CE63))
            }
        }
        ReasonTone::Warning => (&WARN, t.pack(0x00FA_CE63)),
        ReasonTone::Info => (
            &CLOCK,
            // Info colour unchanged by the lime theme.
            if t.dark {
                hue(0x008C_C1F4)
            } else {
                hue(0x0001_60BD)
            },
        ),
        // Merged paints purple, glyph and label (v1 #2439).
        ReasonTone::Merged => (&MERGE, t.pr_merged),
        ReasonTone::Neutral => {
            if reason == "Draft" {
                (&PR, t.dim(0.45))
            } else {
                (&CLOCK, t.dim(0.45))
            }
        }
    }
}

/// Seeded pull reason tones (reference rows).
fn seeded_tone(reason: &str) -> ReasonTone {
    match reason {
        "Ready" => ReasonTone::Success,
        "2 failing" => ReasonTone::Danger,
        _ => ReasonTone::Neutral,
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "row paint inputs; a params struct would only rename them"
)]
fn pull_row(
    number: u64,
    title: &str,
    reason: &str,
    tone: ReasonTone,
    additions: Option<u64>,
    deletions: Option<u64>,
    project: &str,
    follow: Option<(bool, String, String)>,
    detail: LinkDetail,
    t: Tokens,
) -> El {
    let (glyph, color) = reason_style(reason, tone, t);
    let mut stats =
        col()
            .items_end()
            .gap(5.0)
            .child(label(&format!("#{number}"), 12.0, 400.0, t.dim(0.34)));
    if additions.is_some() || deletions.is_some() {
        let mut diff = row().gap(6.0);
        if let Some(additions) = additions {
            diff = diff.child(label(&format!("+{additions}"), 12.0, 400.0, stat_ink(t).0));
        }
        if let Some(deletions) = deletions {
            diff = diff.child(label(
                &format!("\u{2212}{deletions}"),
                12.0,
                400.0,
                stat_ink(t).1,
            ));
        }
        stats = stats.child(diff);
    }
    row()
        .key(format!("pr-row-{number}"))
        .role("button")
        .label(title.to_owned())
        .mx(8.0)
        .pl(10.0)
        // Stats ink ends x1252 in the refs, 7px right of
        // a symmetric px10 row.
        .pr(3.0)
        // pt10/pb9/gap3: title and chip land on the ref
        // rows, 58 pitch kept.
        .pt(10.0)
        .pb(9.0)
        .gap(8.0)
        .radius(9.0)
        .hover(t.wash(0.05))
        .on_press(move |s: &mut State| s.dock.open_link_detail(detail.clone()))
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(3.0)
                .child(label(title, 13.0, 500.0, t.text).h(18.0).truncate())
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
                                .child(el().size(6.0, 6.0).radius(3.0).fill(hue(if t.dark {
                                    0x00B0_9DE9
                                } else {
                                    0x008C_74CC
                                })))
                                .child(label(project, 11.5, 500.0, t.dim(0.57))),
                        )
                        .child(
                            row()
                                .items_center()
                                .gap(4.0)
                                .child(icon(glyph, 12.0).color(color))
                                .child(label(
                                    reason,
                                    12.0,
                                    400.0,
                                    if tone == ReasonTone::Merged {
                                        t.pr_merged
                                    } else {
                                        t.dim(0.62)
                                    },
                                )),
                        ),
                ),
        )
        .child(stats)
        .child(match follow {
            // Follow/Following (v1 detail menu + row mark,
            // folded onto the row here: no PR detail surface
            // yet). Pressing toggles the persisted follow;
            // the first poll baselines, announcing nothing old.
            Some((following, project_id, url)) => {
                let title = title.to_owned();
                button(
                    &format!("pr-follow-{number}"),
                    if following { "Following" } else { "Follow" },
                    t,
                    if following {
                        ButtonKind::Secondary
                    } else {
                        ButtonKind::Ghost
                    },
                    move |s: &mut State| {
                        let target = crate::pull_follow::Target {
                            project_id: project_id.clone(),
                            number,
                            repo: None,
                        };
                        if s.features.follow.is_following(&target) {
                            s.features.follow.unfollow(&target);
                        } else {
                            s.features.follow.follow(target, title.clone(), url.clone());
                        }
                    },
                )
            }
            None => el(),
        })
}

#[expect(clippy::too_many_arguments, reason = "v1 issue row fields")]
fn issue_row(
    number: u64,
    title: &str,
    author: &str,
    labels: &[PrLabel],
    linked: &[u64],
    project: &str,
    detail: LinkDetail,
    t: Tokens,
) -> El {
    let mut meta = row().items_center().gap(8.0).child(
        row()
            .h(18.0)
            .items_center()
            .gap(5.0)
            .pl(5.0)
            .pr(6.0)
            .radius(5.0)
            .fill(t.wash(0.06))
            .child(el().size(6.0, 6.0).radius(3.0).fill(hue(if t.dark {
                0x00B0_9DE9
            } else {
                0x008C_74CC
            })))
            .child(label(project, 11.5, 500.0, t.dim(0.62))),
    );
    // v1 `IssueRow`: the first two labels as a 7px
    // colour dot 5px before the name at 12px
    // secondary; the rest is a tertiary count.
    for label_row in labels.iter().take(2) {
        meta = meta.child(
            row()
                .items_center()
                .gap(5.0)
                .child(
                    el().size(7.0, 7.0)
                        .radius(3.5)
                        .fill(label_row.color.map_or_else(|| t.dim(0.72), Color::srgb)),
                )
                .child(label(&label_row.name, 12.0, 400.0, t.dim(0.62)).truncate()),
        );
    }
    if labels.len() > 2 {
        meta = meta.child(label(
            &format!("+{}", labels.len() - 2),
            12.0,
            400.0,
            t.dim(0.45),
        ));
    }
    // v1 `IssueRow`: the labels block grows, so the
    // linked pull requests and the author's 16px
    // avatar sit at the meta row's right end.
    meta = meta.child(el().grow(1.0));
    if let Some(first) = linked.first() {
        let text = if linked.len() > 1 {
            format!("#{first} +{}", linked.len() - 1)
        } else {
            format!("#{first}")
        };
        meta = meta.child(
            row()
                .items_center()
                .gap(3.0)
                .child(icon(&PR, 12.0).color(t.green))
                .child(label(&text, 11.5, 400.0, t.dim(0.62))),
        );
    }
    meta = meta.child(avatar_disc(author));
    row()
        .key(format!("issue-row-{number}"))
        .role("button")
        .label(title.to_owned())
        .mx(8.0)
        .px(10.0)
        .pt(11.0)
        .pb(6.0)
        .gap(8.0)
        .radius(9.0)
        .hover(t.wash(0.05))
        .on_press(move |s: &mut State| s.dock.open_link_detail(detail.clone()))
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(5.0)
                .child(label(title, 13.0, 500.0, t.text).h(18.0).truncate())
                .child(meta),
        )
        .child(label(&format!("#{number}"), 12.0, 400.0, t.dim(0.34)))
}

/// PR description / timeline comment body (v1
/// `GithubMarkdown`): Markdown renders as Markdown —
/// tables as tables — and images written inside table
/// cells preview as compact cards under the body (v1
/// #2441 `TableImageProvider` + compact `GithubImage`;
/// Rune has no daemon image fetch yet, so a card names
/// the image and opens an http(s) source in the browser
/// instead of painting pixels — owed, docs/refs-44e1640.md).
fn pr_markdown(key: &str, src: &str, reader: &crate::transcript::ReaderState<'_>, t: Tokens) -> El {
    let mut body =
        col()
            .key(key.to_owned())
            .w_full()
            .gap(6.0)
            .child(crate::transcript::markdown_el(
                &format!("{key}-md"),
                src,
                t,
                reader,
            ));
    for (index, image) in markdown_preview::table_images(src).into_iter().enumerate() {
        let name = if image.alt.trim().is_empty() {
            "Image".to_owned()
        } else {
            image.alt.clone()
        };
        let source = image.source;
        let openable = source.starts_with("https://") || source.starts_with("http://");
        let mut card = row()
            .key(format!("{key}-table-image-{index}"))
            .items_center()
            .gap(8.0)
            .px(10.0)
            .py(8.0)
            .radius(8.0)
            .border(1.0, t.wash(0.10))
            .child(label(&name, 12.5, 500.0, t.text).truncate())
            .child(label(&source, 12.0, 400.0, t.dim(0.62)).truncate());
        if openable {
            card = card
                .role("button")
                .label(format!("Open image {name}"))
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    s.dock.open_url_pending = Some(source.clone());
                });
        }
        body = body.child(card);
    }
    body
}

/// Published check reports (v1 `Reports` at `4dcaca7`):
/// the Markdown and HTML reports this commit's checks
/// published, under the description. No reports, no
/// section. Markdown renders in place with headings
/// capped; HTML opens as source text only, never
/// rendered. While one artifact reads, other rows are
/// marked disabled instead of taking a dead click.
fn pr_reports_section(
    dock: &Dock,
    reader: &crate::transcript::ReaderState<'_>,
    t: Tokens,
) -> Option<El> {
    let reports = dock.pr_reports.as_ref()?;
    let artifacts = reports.artifacts.as_ref().filter(|rows| !rows.is_empty())?;
    let mut section = col()
        .key("dock-pr-reports")
        .w_full()
        .mt(18.0)
        .pt(16.0)
        .gap(6.0)
        .child(el().h(1.0).w_full().fill(t.wash(0.10)))
        .child(label("Reports", 14.0, 600.0, t.text));
    for artifact in artifacts {
        let open = reports.open_id == Some(artifact.id);
        let busy = reports.busy_id == Some(artifact.id);
        let blocked = reports.busy_id.is_some() && !busy;
        let mut row_el = row()
            .key(format!("dock-pr-report-{}", artifact.id))
            .label(report_artifact_label(artifact))
            .items_center()
            .gap(8.0)
            .min_h(36.0)
            // An expired row pads past the chevron width
            // and gap, so every name shares one left edge.
            .pl(if artifact.expired { 26.0 } else { 6.0 })
            .pr(6.0)
            .radius(7.0)
            .opacity(if blocked { 0.55 } else { 1.0 });
        if !artifact.expired {
            row_el =
                row_el.child(icon(if open { &CHEV_D } else { &CHEV_R }, 12.0).color(t.dim(0.5)));
        }
        row_el = row_el.child(
            label(
                &artifact.name,
                13.5,
                400.0,
                if artifact.expired { t.dim(0.5) } else { t.text },
            )
            .grow(1.0)
            .shrink()
            .truncate(),
        );
        if busy {
            row_el = row_el.child(icon(&SPINNER, 12.0).color(t.dim(0.65)));
        }
        let size = if artifact.expired {
            "Expired".to_owned()
        } else {
            report_size(artifact.size_bytes)
        };
        row_el = row_el.child(label(&size, 12.0, 400.0, t.dim(0.5)));
        if !artifact.expired && !blocked {
            let id = artifact.id;
            row_el = row_el
                .role("button")
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| s.dock.toggle_pr_report(id));
        }
        section = section.child(row_el);
        if !open {
            continue;
        }
        let mut detail = col().pl(20.0).pb(10.0).gap(2.0);
        if let Some((_, text)) = reports.error.as_ref().filter(|(id, _)| *id == artifact.id) {
            let id = artifact.id;
            detail = detail.child(
                row()
                    .items_center()
                    .gap(8.0)
                    .child(label(text, 13.0, 400.0, t.red).grow(1.0).shrink().wrap())
                    .child(button(
                        "dock-pr-report-retry",
                        "Retry",
                        t,
                        ButtonKind::Ghost,
                        move |s: &mut State| s.dock.load_pr_report(id),
                    )),
            );
        }
        match reports.files.get(&artifact.id) {
            Some(files) if files.is_empty() && reports.error.is_none() => {
                detail = detail.child(label(
                    "No Markdown or HTML reports in this artifact.",
                    13.0,
                    400.0,
                    t.dim(0.72),
                ));
            }
            Some(files) => {
                for file in files {
                    detail = detail.child(pr_report_file(reports, file, reader, t));
                }
            }
            None => {}
        }
        section = section.child(detail);
    }
    Some(section)
}

/// One report file row + its opened body (v1 `Reports`
/// file leg): too-large named, HTML source in a mono
/// well, Markdown rendered with capped headings.
fn pr_report_file(
    reports: &PrReports,
    file: &ReportFile,
    reader: &crate::transcript::ReaderState<'_>,
    t: Tokens,
) -> El {
    let open = reports.open_path.as_deref() == Some(file.path.as_str());
    let path = file.path.clone();
    let mut body = col().child(
        row()
            .key(format!("dock-pr-report-file-{}", file.path))
            .role("button")
            .label(report_file_label(file))
            .items_center()
            .gap(8.0)
            .min_h(32.0)
            .pl(6.0)
            .pr(6.0)
            .radius(7.0)
            .hover(t.wash(0.05))
            .on_press(move |s: &mut State| s.dock.toggle_pr_report_file(&path))
            .child(icon(if open { &CHEV_D } else { &CHEV_R }, 12.0).color(t.dim(0.5)))
            .child(
                label(&file.path, 13.0, 400.0, t.text)
                    .grow(1.0)
                    .shrink()
                    .truncate(),
            )
            .child(label(
                if file.too_large {
                    "Too large"
                } else {
                    report_kind_word(&file.kind)
                },
                12.0,
                400.0,
                t.dim(0.5),
            )),
    );
    if !open {
        return body;
    }
    if file.too_large {
        body = body.child(
            label(
                &format!(
                    "This report is {}, too large to open here.",
                    report_size(file.size_bytes)
                ),
                13.0,
                400.0,
                t.dim(0.72),
            )
            .pl(20.0)
            .pb(8.0)
            .wrap(),
        );
    } else if file.kind == "html" {
        let mut source = col()
            .key("dock-pr-report-html-source")
            .ml(20.0)
            .mb(10.0)
            .padding(12.0)
            .radius(8.0)
            .fill(t.wash(0.03))
            .border(1.0, t.wash(0.10));
        for line in file.content.split('\n') {
            source = source.child(
                label(
                    if line.is_empty() { " " } else { line },
                    12.0,
                    400.0,
                    t.dim(0.72),
                )
                .font(font(12.0, 400.0).mono().lh(17.0))
                .wrap(),
            );
        }
        body = body.child(source);
    } else {
        body = body.child(col().pl(20.0).pb(10.0).child(pr_markdown(
            &format!("dock-pr-report-markdown-{}", file.path),
            &cap_report_headings(&file.content),
            reader,
            t,
        )));
    }
    body
}

/// Timeline filter (v1 `TimelineFilter` /
/// `TIMELINE_FILTERS`, pulls/timeline/model.ts).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum TimelineFilter {
    #[default]
    All,
    Comments,
    Reviews,
    Commits,
}

impl TimelineFilter {
    const ALL: [(Self, &'static str, &'static str); 4] = [
        (Self::All, "all", "All"),
        (Self::Comments, "comments", "Comments"),
        (Self::Reviews, "reviews", "Reviews"),
        (Self::Commits, "commits", "Commits"),
    ];

    /// v1 `matchesFilter`: pushes and their force pushes
    /// are the Commits view.
    fn matches(self, kind: &str) -> bool {
        match self {
            Self::All => true,
            Self::Comments => kind == "comment",
            Self::Reviews => kind == "review",
            Self::Commits => kind == "commit" || kind == "force_push",
        }
    }

    fn value(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(filter, _, _)| *filter == self)
            .map(|(_, value, _)| *value)
            .unwrap_or("all")
    }
}

/// v1 `readView` (pulls/viewState.ts): one saved
/// `PrView` with every field validated, defaults for
/// anything missing or malformed. Fields Rune does not
/// paint yet (section/file/query/lines/pages/scroll)
/// still round-trip, so a save never drops them.
fn pr_view_normalized(
    value: Option<&serde_json::Value>,
) -> serde_json::Map<String, serde_json::Value> {
    use serde_json::{Value, json};
    let get = |field: &str| value.and_then(|v| v.get(field));
    let int = |field: &str| {
        get(field).and_then(|v| {
            v.as_i64().or_else(|| {
                v.as_f64()
                    .filter(|n| n.is_finite() && n.fract() == 0.0)
                    .map(|n| {
                        #[expect(
                            clippy::cast_possible_truncation,
                            reason = "finite whole number checked; out-of-range saturates as v1"
                        )]
                        let whole = n as i64;
                        whole
                    })
            })
        })
    };
    let section = get("section")
        .and_then(Value::as_str)
        .filter(|section| matches!(*section, "summary" | "changes" | "timeline"))
        .unwrap_or("summary");
    let file = get("file")
        .and_then(Value::as_str)
        .map(|file| file.chars().take(8192).collect::<String>());
    let query = get("query")
        .and_then(Value::as_str)
        .map_or_else(String::new, |query| query.chars().take(256).collect());
    let mut scroll = serde_json::Map::new();
    if let Some(saved) = get("scroll").and_then(Value::as_object) {
        for (slot, anchor) in saved.iter().skip(saved.len().saturating_sub(12)) {
            let Some(pair) = anchor.as_array().filter(|pair| pair.len() == 2) else {
                continue;
            };
            let finite = pair.iter().all(|n| n.as_f64().is_some_and(f64::is_finite));
            let first_ok = pair[0]
                .as_f64()
                .is_some_and(|n| n.fract() == 0.0 && n >= 0.0);
            if finite && first_ok {
                scroll.insert(slot.clone(), anchor.clone());
            }
        }
    }
    let mut view = serde_json::Map::new();
    view.insert("section".into(), section.into());
    view.insert("file".into(), file.map_or(Value::Null, Value::String));
    view.insert(
        "filePage".into(),
        json!(int("filePage").map_or(1, |n| n.clamp(1, 100))),
    );
    view.insert("query".into(), query.into());
    view.insert(
        "lines".into(),
        json!(
            int("lines")
                .filter(|n| *n >= 600)
                .map_or(600, |n| n.min(9_007_199_254_740_991))
        ),
    );
    view.insert(
        "filter".into(),
        get("filter")
            .and_then(Value::as_str)
            .unwrap_or("all")
            .into(),
    );
    view.insert(
        "inline".into(),
        get("inline")
            .and_then(Value::as_bool)
            .unwrap_or(true)
            .into(),
    );
    view.insert(
        "timelinePages".into(),
        json!(int("timelinePages").map_or(1, |n| n.clamp(1, 300))),
    );
    view.insert("scroll".into(), Value::Object(scroll));
    view
}

/// What the timeline list draws (v1 `TimelineItem`): one
/// event, or a run of commits by one author.
enum TimelineItem<'a> {
    Event(&'a TimelineEvent),
    Push {
        author: &'a str,
        commits: Vec<&'a TimelineEvent>,
    },
}

/// v1 `timelineItems`: filter first, then consecutive
/// commits by the same author collapse into one push;
/// any other event, or another author, ends it.
fn timeline_items(events: &[TimelineEvent], filter: TimelineFilter) -> Vec<TimelineItem<'_>> {
    let mut items: Vec<TimelineItem<'_>> = Vec::new();
    for event in events.iter().filter(|event| filter.matches(&event.kind)) {
        if event.kind != "commit" {
            items.push(TimelineItem::Event(event));
            continue;
        }
        match items.last_mut() {
            Some(TimelineItem::Push { author, commits }) if *author == event.author => {
                commits.push(event);
            }
            _ => items.push(TimelineItem::Push {
                author: &event.author,
                commits: vec![event],
            }),
        }
    }
    items
}

/// Author avatar letter (v1 `Avatar` fallback arm):
/// first grapheme of the login, uppercased; an empty
/// login (gone account) paints no letter. Logins are
/// plain usernames, so the first char is the grapheme.
fn avatar_letter(login: &str) -> String {
    login
        .chars()
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().collect())
}

/// Timeline headline row (v1 TimelineRow): the author's
/// 16px avatar disc (v1 `Avatar`: `oklch(0.62 0.12 hue)`
/// from the login hash, white letter at half size; the
/// picture arm needs the image cache, so the letter arm
/// paints, as in v1 until a picture arrives), then
/// author + verb, the relative time right in tertiary
/// ink; an unparsable stamp paints no time, as in v1.
fn timeline_headline(login: &str, text: &str, ink: Color, created_at: &str, t: Tokens) -> El {
    let mut head = row()
        .gap(6.0)
        .child(avatar_disc(login))
        .child(label(text, 12.0, 500.0, ink).wrap().grow(1.0));
    let when = pr_relative_time(created_at, now_secs());
    if !when.is_empty() {
        head = head.child(label(&when, 12.0, 400.0, t.dim(0.62)));
    }
    head
}

/// Filter chip counts (v1 `filterCounts`): the detail's
/// `timeline_counts` when it arrived (it covers events
/// not loaded yet), else what is held. All is comments +
/// reviews + commits, and force pushes count in neither.
fn timeline_filter_counts(events: &[TimelineEvent], counts: Option<TimelineCounts>) -> [u64; 4] {
    let counts = counts.unwrap_or_else(|| {
        let mut held = TimelineCounts::default();
        for event in events {
            match event.kind.as_str() {
                "comment" => held.comments += 1,
                "review" => held.reviews += 1,
                "commit" => held.commits += 1,
                _ => {}
            }
        }
        held
    });
    [
        counts.comments + counts.reviews + counts.commits,
        counts.comments,
        counts.reviews,
        counts.commits,
    ]
}

/// Filter chip labels (v1 `Timeline.tsx` Segmented
/// options): counts ride only when the detail carried
/// `timeline_counts` or anything has loaded, so the
/// chips paint bare while the first page loads and
/// counted once either source exists.
fn timeline_chip_texts(events: &[TimelineEvent], totals: Option<TimelineCounts>) -> [String; 4] {
    let counts = timeline_filter_counts(events, totals);
    let counted = totals.is_some() || !events.is_empty();
    std::array::from_fn(|at| {
        let text = TimelineFilter::ALL[at].2;
        if counted {
            format!("{text} {}", counts[at])
        } else {
            text.to_owned()
        }
    })
}

/// Overflow line under a review's shown inline
/// comments (v1 TimelineRow): the daemon sends the
/// first 20, so a larger `inline_count` names the rest
/// as on GitHub; shown covering the count says nothing.
fn inline_more_text(count: Option<u64>, shown: usize) -> Option<String> {
    let more = count?.checked_sub(shown as u64).filter(|more| *more > 0)?;
    Some(format!(
        "and {more} more inline {} on GitHub",
        if more == 1 { "comment" } else { "comments" }
    ))
}

/// Clamped timeline-body preview (v1 `Body`): a body
/// past 16 lines previews its first 16, footnote syntax
/// stripped; 16 or fewer paints whole (`None`).
fn timeline_body_preview(body: &str) -> Option<String> {
    if body.split('\n').count() <= 16 {
        return None;
    }
    Some(
        without_footnotes(body)
            .split('\n')
            .take(16)
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

/// Footnote syntax out of a clamped preview (v1
/// `withoutFootnotes`): definitions with their indented
/// continuations never appear, references are omitted,
/// fenced code and inline code spans keep their text.
/// Bodies without footnotes come back unchanged.
fn without_footnotes(source: &str) -> String {
    if !source.contains("[^") {
        return source.to_owned();
    }
    fn fence_marker(line: &str) -> Option<&str> {
        let rest = line.trim_start_matches(' ');
        if line.len() - rest.len() > 3 {
            return None;
        }
        let tick = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
        let run = rest.len() - rest.trim_start_matches(tick).len();
        (run >= 3).then(|| &rest[..run])
    }
    fn dequote(line: &str) -> &str {
        let mut rest = line;
        let spaces = rest.len() - rest.trim_start_matches(' ').len();
        if spaces <= 3 {
            rest = &rest[spaces..];
        }
        if !rest.starts_with('>') {
            return line;
        }
        while let Some(after) = rest.strip_prefix('>') {
            rest = after.strip_prefix(' ').unwrap_or(after);
        }
        rest
    }
    fn definition_label(line: &str) -> Option<&str> {
        let spaces = line.len() - line.trim_start_matches(' ').len();
        if spaces > 3 {
            return None;
        }
        let mut rest = &line[spaces..];
        while let Some(after) = rest.strip_prefix('>') {
            rest = after.strip_prefix(' ').unwrap_or(after);
        }
        let inner = rest.strip_prefix("[^")?;
        let close = inner.find("]:")?;
        let label = &inner[..close];
        (!label.is_empty() && label.trim() == label).then_some(label)
    }
    fn omit_references(line: &str) -> String {
        let chars: Vec<char> = line.chars().collect();
        let mut out = String::new();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '`' {
                let start = i;
                while i < chars.len() && chars[i] == '`' {
                    i += 1;
                }
                let ticks = i - start;
                // The closing run is the same tick count;
                // unclosed, the span runs to the line end.
                let mut end = chars.len();
                let mut j = i;
                while j < chars.len() {
                    if chars[j] == '`' {
                        let run_start = j;
                        while j < chars.len() && chars[j] == '`' {
                            j += 1;
                        }
                        if j - run_start >= ticks {
                            end = run_start + ticks;
                            break;
                        }
                    } else {
                        j += 1;
                    }
                }
                out.extend(&chars[start..end]);
                i = end;
                continue;
            }
            if chars[i] == '['
                && chars.get(i + 1) == Some(&'^')
                && (i == 0 || chars[i - 1] != '!')
                && let Some(close) = chars[i + 2..].iter().position(|c| *c == ']')
            {
                let label: String = chars[i + 2..i + 2 + close].iter().collect();
                let after = i + 2 + close + 1;
                if !label.is_empty() && label.trim() == label && chars.get(after) != Some(&'(') {
                    i = after;
                    if out.ends_with(' ') && chars.get(i).is_some_and(|c| ".,;:!?)]".contains(*c)) {
                        out.pop();
                    }
                    continue;
                }
            }
            out.push(chars[i]);
            i += 1;
        }
        out
    }
    let lines: Vec<&str> = source.split('\n').collect();
    let mut kept: Vec<String> = Vec::new();
    let mut fence: Option<&str> = None;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let marker = fence_marker(line);
        if let Some(open) = fence {
            kept.push(line.to_owned());
            if let Some(close) = marker
                && close.starts_with(open.chars().next().unwrap_or('`'))
                && close.len() >= open.len()
            {
                fence = None;
            }
            i += 1;
            continue;
        }
        if marker.is_some() {
            fence = marker;
            kept.push(line.to_owned());
            i += 1;
            continue;
        }
        if definition_label(line).is_some() {
            // Indented continuations (blanks between) go
            // with the definition.
            let mut end = i + 1;
            let mut j = i + 1;
            while j < lines.len() {
                let next = dequote(lines[j]);
                if next.starts_with("    ") || next.starts_with('\t') {
                    end = j + 1;
                } else if !next.trim().is_empty() {
                    break;
                }
                j += 1;
            }
            // A blank separator after the block goes too
            // when one already precedes it.
            if kept
                .last()
                .is_some_and(|last| dequote(last).trim().is_empty())
                && lines.get(end).is_some_and(|next| next.trim().is_empty())
            {
                end += 1;
            }
            i = end;
            continue;
        }
        kept.push(omit_references(line));
        i += 1;
    }
    kept.join("\n")
}

/// GitLab merge-request URL (v1 `isGitLabMergeRequest`):
/// the path ends `/-/merge_requests/<n>`.
fn is_gitlab_merge_request(url: &str) -> bool {
    let Some((_, rest)) = url.split_once("://") else {
        return false;
    };
    let Some(slash) = rest.find('/') else {
        return false;
    };
    let path = rest[slash..].split(['?', '#']).next().unwrap_or_default();
    let path = path.strip_suffix('/').unwrap_or(path);
    path.rsplit_once("/-/merge_requests/")
        .is_some_and(|(_, number)| {
            !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
        })
}

/// Request noun (v1 Timeline `requestName`): GitLab
/// merge requests read "merge request" in headlines
/// and the empty text, everything else "pull request".
fn pr_request_name(url: &str) -> &'static str {
    if is_gitlab_merge_request(url) {
        "merge request"
    } else {
        "pull request"
    }
}

/// Host word for the timeline-cap link (v1 Timeline
/// footer): GitLab, Bitbucket, else GitHub.
fn pr_host_word(url: &str) -> &'static str {
    if is_gitlab_merge_request(url) {
        "GitLab"
    } else if url.starts_with("https://bitbucket.org/") {
        "Bitbucket"
    } else {
        "GitHub"
    }
}

/// Host title limit (v1 `titleLimit`): GitHub takes
/// 256 characters, GitLab and Bitbucket Cloud 255.
fn title_limit(url: &str) -> usize {
    if is_gitlab_merge_request(url) || url.starts_with("https://bitbucket.org/") {
        255
    } else {
        256
    }
}

/// A rename as it will be sent (v1 `checkTitle`):
/// trimmed, non-empty, one line, within the host
/// limit. Refused here, no request.
fn check_title(raw: &str, limit: usize, noun: &str) -> Result<String, String> {
    let title = raw.trim();
    if title.is_empty() {
        return Err("Write a title before saving.".to_owned());
    }
    if title.contains(['\n', '\r']) {
        return Err(format!("Keep the {noun} title on one line."));
    }
    if title.chars().count() > limit {
        return Err(format!(
            "Keep the {noun} title to {limit} characters or fewer."
        ));
    }
    Ok(title.to_owned())
}

/// A host refusal in words (v1 `actionFailure`): the
/// `Error:` prefix drops, the sentence ends with a
/// period.
fn action_failure(error: &str) -> String {
    let message = error.strip_prefix("Error:").unwrap_or(error).trim();
    if message.ends_with(['.', '!', '?']) {
        message.to_owned()
    } else {
        format!("{message}.")
    }
}

/// Bucket ink (v1 `BUCKET_TONE`): danger, warning
/// amber, success, neutral wash for skipped.
fn check_bucket_color(bucket: CheckBucket, t: Tokens) -> Color {
    match bucket {
        CheckBucket::Failed => t.red,
        CheckBucket::Pending => {
            if t.dark {
                hue(0x00FF_D230).alpha(0.9)
            } else {
                hue(0x00E1_7100)
            }
        }
        CheckBucket::Passed => t.green,
        CheckBucket::Skipped => t.wash(if t.dark { 0.20 } else { 0.18 }),
    }
}

/// One grouped check row (v1 `CheckRow`): bucket glyph,
/// label, subtitle, elapsed; a URL makes it a link
/// (opened in the browser; placing a run inside Koko
/// and Fix-with-agent stay owed).
fn check_group_row(group: &CheckGroup, t: Tokens) -> El {
    let glyph = match group.bucket {
        CheckBucket::Failed => &X_CIRCLE,
        CheckBucket::Passed => &CHECK_CIRCLE,
        CheckBucket::Skipped => &SKIP,
        CheckBucket::Pending => &CLOCK,
    };
    let ink = match group.bucket {
        CheckBucket::Skipped => t.dim(0.62),
        bucket => check_bucket_color(bucket, t),
    };
    let mut text = col()
        .grow(1.0)
        .gap(0.0)
        .child(label(&group.label, 13.0, 400.0, t.text).truncate());
    let subtitle = group.subtitle();
    if !subtitle.is_empty() {
        text = text.child(label(&subtitle, 12.0, 400.0, t.dim(0.62)).truncate());
    }
    let mut row_el = row()
        .key(format!("dock-link-check-{}", group.key))
        .items_center()
        .gap(8.0)
        .px(6.0)
        .py(4.0)
        .radius(7.0)
        .child(icon(glyph, 14.0).color(ink))
        .child(text);
    if !group.elapsed.is_empty() {
        row_el = row_el.child(label(&group.elapsed, 12.0, 400.0, t.dim(0.62)));
    }
    if !group.url.is_empty() {
        let url = group.url.clone();
        row_el = row_el
            .role("link")
            .label(group.label.clone())
            .hover(t.wash(0.08))
            .on_press(move |s: &mut State| {
                if !s.dock.seeded {
                    s.dock.open_url_pending = Some(url.clone());
                }
            });
    }
    row_el
}

/// 16px avatar disc (v1 `Avatar` letter arm, shared by
/// timeline rows and inspector `Person` rows).
fn avatar_disc(login: &str) -> El {
    el().size(16.0, 16.0)
        .radius(8.0)
        .fill(crate::pals_ui::oklch_disc(crate::pals_ui::pal_hue(
            login, None,
        )))
        .center()
        .child(label(&avatar_letter(login), 8.0, 600.0, Color::WHITE))
}

/// State pill word/tone (v1 `StatePill`, Heading.tsx):
/// draft wins the word, open (non-draft) is green,
/// merged purple, everything else secondary on the
/// quiet ink wash. `None` until a state loads.
fn pr_state_word(fetched: &PrDetail) -> Option<(&'static str, u8)> {
    let (state, draft) = (fetched.state.as_str(), fetched.draft);
    if state.is_empty() {
        return None;
    }
    let open = state.eq_ignore_ascii_case("OPEN") && !draft;
    let merged = state.eq_ignore_ascii_case("MERGED");
    let word = if draft {
        "Draft"
    } else if state.eq_ignore_ascii_case("OPEN") {
        "Open"
    } else if merged {
        "Merged"
    } else {
        "Closed"
    };
    // 0 green, 1 merged purple, 2 secondary.
    Some((
        word,
        if open {
            0
        } else if merged {
            1
        } else {
            2
        },
    ))
}

/// The state pill itself: h20 radius6, glyph + word at
/// 12/500, tone at 12% behind (secondary: ink 7%).
fn pr_state_pill(fetched: &PrDetail, t: Tokens) -> Option<El> {
    let (word, tone) = pr_state_word(fetched)?;
    let (ink, fill) = match tone {
        0 => (t.green, t.green.alpha(0.12)),
        1 => (t.pr_merged, t.pr_merged.alpha(0.12)),
        _ => (t.dim(0.72), t.wash(0.07)),
    };
    Some(
        row()
            .key("dock-link-detail-state")
            .items_center()
            .gap(4.0)
            .h(20.0)
            .pl(5.0)
            .pr(7.0)
            .radius(6.0)
            .fill(fill)
            .child(icon(&PR, 13.0).color(ink))
            .child(label(word, 12.0, 500.0, ink)),
    )
}

/// Issue state pill word/tone (v1 `stateWord`,
/// issues/model.ts): anything but CLOSED reads Open
/// green, CLOSED as NOT_PLANNED reads Not planned
/// secondary, any other close reads Closed in the
/// link tone. `None` until a state loads.
fn issue_state_word(state: &str, reason: &str) -> Option<(&'static str, u8)> {
    if state.is_empty() {
        return None;
    }
    // 0 green, 1 link, 2 secondary.
    Some(if !state.eq_ignore_ascii_case("CLOSED") {
        ("Open", 0)
    } else if reason.eq_ignore_ascii_case("NOT_PLANNED") {
        ("Not planned", 2)
    } else {
        ("Closed", 1)
    })
}

/// The issue state pill itself (v1 issue `StatePill`):
/// same h20 radius6 geometry as the pull request
/// pill, target / check / cancel glyph by tone, the
/// tone at 12% behind (secondary: ink 7%).
fn issue_state_pill(state: &str, reason: &str, t: Tokens) -> Option<El> {
    let (word, tone) = issue_state_word(state, reason)?;
    let (ink, fill, glyph) = match tone {
        0 => (t.green, t.green.alpha(0.12), &TARGET),
        1 => (t.accent_fg(), t.accent_fg().alpha(0.12), &CHECK_CIRCLE),
        _ => (t.dim(0.72), t.wash(0.07), &X_CIRCLE),
    };
    Some(
        row()
            .key("dock-link-detail-state")
            .items_center()
            .gap(4.0)
            .h(20.0)
            .pl(5.0)
            .pr(7.0)
            .radius(6.0)
            .fill(fill)
            .child(icon(glyph, 13.0).color(ink))
            .child(label(word, 12.0, 500.0, ink)),
    )
}

/// Inspector person (v1 Sidebar `Person`): avatar disc,
/// then the login at 13px in full ink (no `@`).
fn pr_person(login: &str, t: Tokens) -> El {
    row()
        .items_center()
        .gap(6.0)
        .child(avatar_disc(login))
        .child(label(login, 13.0, 400.0, t.text))
}

/// Status chip (v1 `StatusChip`): 22px, radius 6, the
/// tone at ~11% behind a 14px tone glyph (or a 7px
/// colour dot for labels) and the words at 12/500 in
/// full ink; neutral fills with the quiet wash.
fn pr_status_chip(
    text: &str,
    tone: Option<Color>,
    glyph: Option<&'static Icon>,
    dot: Option<Color>,
    t: Tokens,
) -> El {
    let fill = match tone {
        Some(color) => color.alpha(if t.dark { 0.11 } else { 0.12 }),
        None => t.wash(if t.dark { 0.06 } else { 0.05 }),
    };
    let mut chip = row()
        .items_center()
        .gap(5.0)
        .h(22.0)
        .pl(if glyph.is_some() { 5.0 } else { 7.0 })
        .pr(7.0)
        .radius(6.0)
        .fill(fill);
    if let Some(glyph) = glyph {
        chip = chip.child(icon(glyph, 14.0).color(tone.unwrap_or_else(|| t.dim(0.58))));
    }
    if let Some(dot) = dot {
        chip = chip.child(el().size(7.0, 7.0).radius(3.5).fill(dot));
    }
    chip.child(label(text, 12.0, 500.0, t.text))
}

/// Reviewer state chip (v1 `REVIEWER_CHIP`): changes
/// requested danger, approved success, the rest
/// neutral, each with its glyph.
fn pr_reviewer_chip(state: &str, word: &str, t: Tokens) -> El {
    let (tone, glyph): (Option<Color>, &'static Icon) = match state {
        "changes_requested" => (Some(t.red), &X_CIRCLE),
        "approved" => (Some(t.green), &CHECK_CIRCLE),
        "dismissed" => (None, &SKIP),
        "commented" => (None, &NOTE_ADD),
        _ => (None, &CLOCK),
    };
    pr_status_chip(word, tone, Some(glyph), None, t)
}

/// Label chips (v1 `StatusChip` with a colour dot):
/// neutral chips wrapping, dot neutral when the wire
/// colour did not read as one.
fn pr_label_chips(labels: &[PrLabel], t: Tokens) -> El {
    let mut chips = row().flex_wrap().items_center().gap(6.0);
    for label_row in labels {
        chips = chips.child(pr_status_chip(
            &label_row.name,
            None,
            None,
            Some(label_row.color.map_or_else(|| t.dim(0.72), Color::srgb)),
            t,
        ));
    }
    chips
}

/// Inspector row (v1 `InspectorRow`): 76px secondary
/// label column, values wrapping beside it, min 32px.
fn pr_inspector_row(name: &str, values: El, t: Tokens) -> El {
    row()
        .min_h(32.0)
        .py(5.0)
        .child(
            col()
                .w(76.0)
                .pt(2.0)
                .child(label(name, 12.0, 400.0, t.dim(0.72))),
        )
        .child(values.grow(1.0).min_w(0.0))
}

/// Checks section (v1 `ChecksSection`): summary header,
/// bucket bar, failed/running rows open, passed/skipped
/// folded behind one disclosure counting checks.
fn pr_checks_section(dock: &Dock, fetched: &PrDetail, t: Tokens) -> El {
    let summary = fetched
        .checks_summary
        .unwrap_or_else(|| ChecksSummary::of(&fetched.checks));
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| i64::try_from(elapsed.as_secs()).unwrap_or(0));
    let rows = CheckRows::of(group_checks(&fetched.checks, now));
    let mut section = col().key("dock-link-checks").gap(2.0).child(
        row()
            .items_center()
            .gap(8.0)
            .child(label("Checks", 13.0, 500.0, t.text).grow(1.0))
            .child(label(&summary.line(), 12.0, 400.0, t.dim(0.62))),
    );
    let mut bar = row().key("dock-link-checks-bar").gap(2.0).h(4.0);
    for (bucket, count) in summary.bar_segments() {
        #[expect(
            clippy::cast_precision_loss,
            reason = "check count; bar proportion only"
        )]
        let grow = count as f32;
        bar = bar.child(
            el().h(4.0)
                .radius(2.0)
                .fill(check_bucket_color(bucket, t))
                .grow(grow),
        );
    }
    section = section.child(bar);
    for group in &rows.open {
        section = section.child(check_group_row(group, t));
    }
    if !rows.folded.is_empty() {
        let expanded = dock.pr_checks_expanded;
        let mut fold = row()
            .key("dock-link-checks-fold")
            .role("button")
            .label(rows.folded_words().join(", "))
            .items_center()
            .gap(6.0)
            .px(6.0)
            .h(30.0)
            .radius(7.0)
            .hover(t.wash(0.08))
            .on_press(|s: &mut State| {
                s.dock.pr_checks_expanded = !s.dock.pr_checks_expanded;
            })
            .child(icon(if expanded { &CHEV_D } else { &CHEV_R }, 12.0).color(t.dim(0.62)));
        if rows.passed > 0 {
            fold = fold
                .child(icon(&CHECK_CIRCLE, 13.0).color(t.green))
                .child(label(
                    &format!("{} passed", rows.passed),
                    12.0,
                    400.0,
                    t.dim(0.62),
                ));
        }
        if rows.passed > 0 && rows.skipped > 0 {
            fold = fold.child(label("\u{b7}", 12.0, 400.0, t.dim(0.62)));
        }
        if rows.skipped > 0 {
            fold = fold
                .child(icon(&SKIP, 13.0).color(t.dim(0.62)))
                .child(label(
                    &format!("{} skipped", rows.skipped),
                    12.0,
                    400.0,
                    t.dim(0.62),
                ));
        }
        section = section.child(fold);
        if expanded {
            for group in &rows.folded {
                section = section.child(check_group_row(group, t));
            }
        }
    }
    section
}

/// PR/issue detail (row press): back to the list, the
/// row snapshot at once, then `github.pr.detail` state /
/// body / checks and the `github.pr.page` timeline for
/// a live pull request. Follow + Open-in-browser ride
/// here (v1 detail menu verbs), rename beside the
/// title when permitted; diff/files and merge /
/// review actions stay owed (docs/dockpr-r59.md).
fn link_detail_pane(
    dock: &Dock,
    detail: &LinkDetail,
    follow: &crate::pull_follow::Follow,
    reader: &crate::transcript::ReaderState<'_>,
    t: Tokens,
) -> El {
    let fetched = dock.pr_detail.data();
    // The fetched issue record supersedes the row
    // snapshot once it lands (v1 `detail.issue`).
    let issue_fetched = detail.issue.then(|| dock.issue_detail.data()).flatten();
    let issue_row = issue_fetched.map(|fetched| &fetched.issue);
    let title = fetched
        .map(|fetched| fetched.title.as_str())
        .filter(|title| !title.is_empty())
        .or_else(|| {
            issue_row
                .map(|issue| issue.title.as_str())
                .filter(|title| !title.is_empty())
        })
        .unwrap_or(&detail.title);
    let url = fetched
        .map(|fetched| fetched.url.as_str())
        .filter(|url| !url.is_empty())
        .or_else(|| {
            issue_row
                .map(|issue| issue.url.as_str())
                .filter(|url| !url.is_empty())
        })
        .unwrap_or(&detail.url)
        .to_owned();
    let issue_state = issue_row.map_or(detail.state.as_str(), |issue| &issue.state);
    let issue_reason = issue_row.map_or(detail.state_reason.as_str(), |issue| &issue.state_reason);
    let mut meta: Vec<String> = Vec::new();
    if detail.issue {
        // The state pill below carries the word (v1
        // issue `StatePill`); no state, no pill.
        if issue_state.is_empty() {
            meta.push(format!("Issue #{}", detail.number));
        } else {
            meta.push(format!("#{}", detail.number));
        }
    } else if let Some(fetched) = fetched {
        if fetched.state.is_empty() {
            meta.push(format!("Pull request #{}", detail.number));
        } else {
            // The state pill below carries the word (v1
            // `StatePill`); meta keeps the number.
            meta.push(format!("#{}", detail.number));
        }
        if !fetched.review.is_empty() {
            meta.push(fetched.review.to_lowercase().replace('_', " "));
        }
        if fetched.mergeable.eq_ignore_ascii_case("CONFLICTING") {
            meta.push("conflicts".to_owned());
        }
    } else {
        meta.push(format!("Pull request #{}", detail.number));
        if !detail.reason.is_empty() {
            meta.push(detail.reason.clone());
        }
    }
    let author = issue_row
        .map(|issue| issue.author.as_str())
        .filter(|author| !author.is_empty())
        .unwrap_or(&detail.author);
    if !author.is_empty() {
        meta.push(format!("@{author}"));
    }
    if !detail.head.is_empty() {
        if detail.base.is_empty() {
            meta.push(detail.head.clone());
        } else {
            meta.push(format!("{} \u{2192} {}", detail.head, detail.base));
        }
    }
    if let (Some(additions), Some(deletions)) = (detail.additions, detail.deletions) {
        meta.push(format!("+{additions} \u{2212}{deletions}"));
    }
    // Title with its rename pencil (v1 `Title`): the
    // pencil shows only when the daemon said this
    // account may rename; editing swaps the title for
    // a field at the same place, Enter/blur saves,
    // Escape cancels, a refusal reads under it.
    let noun = pr_request_name(&url);
    let can_rename =
        !detail.issue && !dock.seeded && fetched.is_some_and(|fetched| fetched.can_rename);
    let shown_error = match &dock.pr_title_edit {
        Some(edit) => edit.field_error.clone(),
        None => dock
            .pr_rename_error
            .as_ref()
            .filter(|error| Some(*error) != dock.pr_rename_dismissed.as_ref())
            .map(|error| action_failure(error)),
    };
    let mut title_block = col().key("dock-link-title").gap(4.0);
    if let Some(edit) = &dock.pr_title_edit {
        let invalid = edit.field_error.is_some();
        title_block = title_block.child(
            row().gap(6.0).child(
                row()
                    .grow(1.0)
                    .min_w(0.0)
                    .h(28.0)
                    .items_center()
                    .px(8.0)
                    .radius(8.0)
                    .fill(field_fill(t))
                    .border(1.0, if invalid { t.red } else { t.wash(0.10) })
                    .child(
                        text_input(&edit.edit, font(16.0, 600.0).lh(22.0))
                            .single_line()
                            .key("dock-link-title-input")
                            .label(if noun == "merge request" {
                                "Merge request title"
                            } else {
                                "Pull request title"
                            })
                            .color(t.text)
                            .on_edit(|s: &mut State| {
                                &mut s
                                    .dock
                                    .pr_title_edit
                                    .get_or_insert_with(|| {
                                        Box::new(PrTitleEdit {
                                            edit: TextEdit::default(),
                                            field_error: None,
                                            seen: String::new(),
                                        })
                                    })
                                    .edit
                            })
                            .on_submit(|s: &mut State, tx: &mut rune::Tx| {
                                s.dock.save_pr_title_rename();
                                if s.dock.pr_title_edit.is_none() {
                                    tx.focus("dock-link-title-rename", false);
                                }
                            })
                            .on_focus_change(|s: &mut State, focused, _: &mut rune::Tx| {
                                if !focused {
                                    s.dock.save_pr_title_rename();
                                }
                            })
                            .on_key_preview(|s: &mut State, ev: &KeyEvent, tx: &mut rune::Tx| {
                                if ev.key == Key::Escape {
                                    s.dock.cancel_pr_title_rename();
                                    tx.focus("dock-link-title-rename", false);
                                    true
                                } else {
                                    false
                                }
                            })
                            .grow(1.0)
                            .shrink(),
                    ),
            ),
        );
    } else {
        let mut title_row = row()
            .gap(6.0)
            .child(label(title, 16.0, 600.0, t.text).wrap().grow(1.0));
        if can_rename {
            title_row = title_row.child(
                col().pt(2.0).child(
                    row()
                        .key("dock-link-title-rename")
                        .role("button")
                        .label(format!("Rename {noun} title"))
                        .size(24.0, 24.0)
                        .radius(7.0)
                        .center()
                        .hover(t.wash(0.06))
                        .press_fill(t.wash(0.09))
                        .on_press(|s: &mut State| s.dock.begin_pr_title_rename())
                        .child(icon(&RENAME_TITLE, 14.0).color(t.dim(0.62))),
                ),
            );
        }
        title_block = title_block.child(title_row);
    }
    if let Some(error) = shown_error {
        title_block = title_block.child(
            label(&error, 12.5, 400.0, t.red)
                .key("dock-link-title-error")
                .wrap(),
        );
    }
    let mut body = col()
        .key("dock-link-detail")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        .px(16.0)
        .pt(12.0)
        .gap(10.0)
        .child(row().child(button(
            "dock-link-detail-back",
            "\u{2190} Back",
            t,
            ButtonKind::Ghost,
            |s: &mut State| s.dock.close_link_detail(),
        )))
        .child(title_block);
    if detail.issue {
        if let Some(pill) = issue_state_pill(issue_state, issue_reason, t) {
            body = body.child(pill);
        }
    } else if let Some(fetched) = fetched
        && let Some(pill) = pr_state_pill(fetched, t)
    {
        body = body.child(pill);
    }
    body = body.child(label(&meta.join(" \u{b7} "), 12.0, 400.0, t.dim(0.62)).wrap());
    if detail.issue {
        // v1 issue `Sidebar`, in its order: Assignees,
        // Labels, Milestone, Pull requests — each row
        // always paints, `None` when empty. Values read
        // the fetched record once it lands, the row
        // snapshot before; linked pulls read as plain
        // `#n` labels until the titled detail rows land.
        let none = || row().child(label("None", 13.0, 400.0, t.dim(0.72)));
        let held_assignees = issue_row.map_or(&detail.assignees, |issue| &issue.assignees);
        let assignees = if held_assignees.is_empty() {
            none()
        } else {
            let mut people = row().flex_wrap().items_center().gap(6.0);
            for login in held_assignees {
                people = people.child(pr_person(login, t));
            }
            people
        };
        body = body.child(pr_inspector_row("Assignees", assignees, t));
        let held_labels = issue_row.map_or(&detail.labels, |issue| &issue.labels);
        let labels = if held_labels.is_empty() {
            none()
        } else {
            pr_label_chips(held_labels, t)
        };
        body = body.child(pr_inspector_row("Labels", labels, t));
        let held_milestone = issue_row.map_or(&detail.milestone, |issue| &issue.milestone);
        let milestone = if held_milestone.is_empty() {
            none()
        } else {
            row().child(label(held_milestone, 13.0, 400.0, t.text))
        };
        body = body.child(pr_inspector_row("Milestone", milestone, t));
        let titled = issue_fetched.map_or(&[][..], |fetched| &fetched.pull_requests);
        let held_linked = issue_row.map_or(&detail.linked, |issue| &issue.linked);
        let pulls = if !titled.is_empty() {
            // v1 `LinkedPull`: state glyph + `#n title`,
            // this repository's pull opens here, another
            // repository's in the browser.
            let mut rows = col().gap(2.0);
            for pull in titled {
                let (glyph, ink) = if pull.state.eq_ignore_ascii_case("MERGED") {
                    (&MERGE, t.pr_merged)
                } else if pull.state.eq_ignore_ascii_case("OPEN") {
                    (&PR, t.green)
                } else {
                    (&PR, t.dim(0.72))
                };
                let ours = same_github_repo(&pull.url, &url);
                let (number, pull_title, pull_url, repo) = (
                    pull.number,
                    pull.title.clone(),
                    pull.url.clone(),
                    detail.repo.clone(),
                );
                rows = rows.child(
                    row()
                        .key(format!("dock-link-issue-pull-{number}"))
                        .role("button")
                        .label(format!(
                            "Pull request #{number} {pull_title}, {}",
                            pull.state.to_lowercase()
                        ))
                        .items_center()
                        .gap(6.0)
                        .min_h(26.0)
                        .px(6.0)
                        .radius(7.0)
                        .hover(t.wash(0.06))
                        .on_press(move |s: &mut State| {
                            if ours {
                                s.dock.open_link_detail(LinkDetail {
                                    issue: false,
                                    number,
                                    title: pull_title.clone(),
                                    url: pull_url.clone(),
                                    repo: repo.clone(),
                                    author: String::new(),
                                    head: String::new(),
                                    base: String::new(),
                                    reason: String::new(),
                                    additions: None,
                                    deletions: None,
                                    labels: Vec::new(),
                                    assignees: Vec::new(),
                                    milestone: String::new(),
                                    linked: Vec::new(),
                                    state: String::new(),
                                    state_reason: String::new(),
                                });
                            } else if !pull_url.is_empty() {
                                s.dock.open_url_pending = Some(pull_url.clone());
                            }
                        })
                        .child(icon(glyph, 14.0).color(ink))
                        .child(
                            label(&format!("#{number} {}", pull.title), 13.0, 400.0, t.text)
                                .truncate()
                                .grow(1.0),
                        ),
                );
            }
            rows
        } else if held_linked.is_empty() {
            none()
        } else {
            let mut numbers = col().gap(2.0);
            for number in held_linked {
                numbers = numbers.child(label(&format!("#{number}"), 13.0, 400.0, t.text));
            }
            numbers
        };
        body = body.child(pr_inspector_row("Pull requests", pulls, t));
    }
    let mut actions = row().gap(8.0);
    if !detail.issue && !dock.seeded && !dock.project_id.is_empty() {
        let target = crate::pull_follow::Target {
            project_id: dock.project_id.clone(),
            number: detail.number,
            repo: detail.repo.clone(),
        };
        let following = follow.is_following(&target);
        let (number, title, url) = (detail.number, title.to_owned(), url.clone());
        let project_id = dock.project_id.clone();
        let repo = detail.repo.clone();
        actions = actions.child(button(
            "dock-link-detail-follow",
            if following { "Following" } else { "Follow" },
            t,
            if following {
                ButtonKind::Secondary
            } else {
                ButtonKind::Ghost
            },
            move |s: &mut State| {
                let target = crate::pull_follow::Target {
                    project_id: project_id.clone(),
                    number,
                    repo: repo.clone(),
                };
                if s.features.follow.is_following(&target) {
                    s.features.follow.unfollow(&target);
                } else {
                    s.features.follow.follow(target, title.clone(), url.clone());
                }
            },
        ));
    }
    if !url.is_empty() {
        let url = url.clone();
        actions = actions.child(button(
            "dock-link-detail-open",
            "Open in browser",
            t,
            ButtonKind::Secondary,
            move |s: &mut State| {
                if !s.dock.seeded {
                    s.dock.open_url_pending = Some(url.clone());
                }
            },
        ));
    }
    body = body.child(actions);
    if detail.issue && !dock.seeded {
        // v1 `Reading` + comment rows: the description
        // (placeholder when empty), then comments as
        // timeline comment rows, oldest first; past the
        // fetched page the rest read on GitHub.
        if let Some(reason) = dock.issue_detail.error()
            && issue_fetched.is_none()
        {
            body = body.child(error_line(
                "dock-link-issue-problem",
                "load the issue",
                reason,
                Retry::IssueDetail,
                t,
            ));
        } else if dock.issue_detail.loading() && issue_fetched.is_none() {
            body = body.child(label("Loading issue\u{2026}", 12.0, 400.0, t.dim(0.62)));
        }
        if let Some(fetched) = issue_fetched {
            let description = fetched.body.trim();
            body = body.child(pr_markdown(
                "dock-link-issue-body",
                if description.is_empty() {
                    "No description provided."
                } else {
                    description
                },
                reader,
                t,
            ));
            for (at, comment) in fetched.comments.iter().enumerate() {
                let author = if comment.author.is_empty() {
                    "Someone"
                } else {
                    &comment.author
                };
                body = body.child(timeline_headline(
                    &comment.author,
                    &format!("{author} commented"),
                    t.text,
                    &comment.created_at,
                    t,
                ));
                if !comment.body.trim().is_empty() {
                    // v1 `Body` clamp, as the PR timeline.
                    let key = if comment.id.is_empty() {
                        format!("issue-comment-{at}")
                    } else {
                        comment.id.clone()
                    };
                    let text = comment.body.trim();
                    let preview = timeline_body_preview(text);
                    let expanded = dock.pr_timeline_expanded.contains(&key);
                    let shown = match &preview {
                        Some(preview) if !expanded => preview.as_str(),
                        _ => text,
                    };
                    body = body.child(pr_markdown(
                        &format!("dock-link-issue-comment-{key}"),
                        shown,
                        reader,
                        t,
                    ));
                    if preview.is_some() {
                        body = body.child(button(
                            &format!("dock-link-issue-comment-more-{key}"),
                            if expanded { "Show less" } else { "Show more" },
                            t,
                            ButtonKind::Ghost,
                            move |s: &mut State| s.dock.toggle_pr_timeline_body(&key),
                        ));
                    }
                }
            }
            if fetched.unread() > 0 && !url.is_empty() {
                let url = url.clone();
                body = body.child(row().child(button(
                    "dock-link-issue-more-comments",
                    "Open on GitHub to read the rest",
                    t,
                    ButtonKind::Ghost,
                    move |s: &mut State| {
                        s.dock.open_url_pending = Some(url.clone());
                    },
                )));
            }
        }
    }
    if !detail.issue && !dock.seeded {
        if let Some(reason) = dock.pr_detail.error() {
            body = body.child(error_line(
                "dock-link-detail-problem",
                "load the pull request",
                reason,
                Retry::PullDetail,
                t,
            ));
        } else if dock.pr_detail.loading() && fetched.is_none() {
            body = body.child(label(
                "Loading pull request\u{2026}",
                12.0,
                400.0,
                t.dim(0.62),
            ));
        }
        if let Some(fetched) = fetched {
            // v1 Summary: an empty description still paints
            // its placeholder, reports under it either way.
            let description = fetched.body.trim();
            body = body.child(pr_markdown(
                "dock-link-detail-body",
                if description.is_empty() {
                    "No description provided."
                } else {
                    description
                },
                reader,
                t,
            ));
            // Published reports under the description
            // (v1 Summary + Reports); no reports, no section.
            if let Some(section) = pr_reports_section(dock, reader, t) {
                body = body.child(section);
            }
            // Inspector rows (v1 Sidebar `Details`):
            // 76px label column, Person rows with avatar
            // discs, reviewer/label/queue/auto-merge
            // status chips, head with its copy button.
            {
                let mut people = col().gap(6.0);
                if fetched.reviewer_rows.is_empty() {
                    people = people.child(label("None yet", 13.0, 400.0, t.dim(0.72)));
                }
                for reviewer in &fetched.reviewer_rows {
                    people = people.child(
                        row()
                            .items_center()
                            .gap(6.0)
                            .child(pr_person(&reviewer.login, t))
                            .child(pr_reviewer_chip(&reviewer.state, reviewer.word(), t)),
                    );
                }
                body = body.child(pr_inspector_row("Reviewers", people, t));
            }
            if !fetched.assignees.is_empty() {
                let mut people = row().flex_wrap().items_center().gap(6.0);
                for login in &fetched.assignees {
                    people = people.child(pr_person(login, t));
                }
                body = body.child(pr_inspector_row("Assignees", people, t));
            }
            if !fetched.labels.is_empty() {
                body = body.child(pr_inspector_row(
                    "Labels",
                    pr_label_chips(&fetched.labels, t),
                    t,
                ));
            }
            if let Some(queue) = &fetched.merge_queue {
                let mut text = format!("#{}", queue.position);
                if let Some(by) = &queue.enqueued_by {
                    text.push_str(&format!(" \u{b7} {by}"));
                }
                body = body.child(pr_inspector_row(
                    "Queue",
                    row().child(pr_status_chip(
                        &text,
                        Some(t.accent()),
                        Some(&CLOCK),
                        None,
                        t,
                    )),
                    t,
                ));
            } else if fetched.merge_queue_required && !fetched.base.is_empty() {
                body = body.child(pr_inspector_row(
                    "Queue",
                    row().child(label(
                        &format!("Required for {}", fetched.base),
                        13.0,
                        400.0,
                        t.dim(0.72),
                    )),
                    t,
                ));
            }
            {
                let value = match &fetched.auto_merge {
                    Some(auto) => {
                        let mut text = format!("On \u{b7} {}", auto.method_word());
                        if let Some(by) = &auto.enabled_by {
                            text.push_str(&format!(" \u{b7} {by}"));
                        }
                        row().child(pr_status_chip(
                            &text,
                            Some(t.accent()),
                            Some(&REFRESH),
                            None,
                            t,
                        ))
                    }
                    None => row().child(label("Off", 13.0, 400.0, t.dim(0.72))),
                };
                body = body.child(pr_inspector_row("Auto-merge", value, t));
            }
            if !fetched.head_sha.is_empty() {
                let short: String = fetched.head_sha.chars().take(7).collect();
                let head_copied = dock.pr_head_copied;
                let head_sha = fetched.head_sha.clone();
                body = body.child(pr_inspector_row(
                    "Head",
                    row()
                        .items_center()
                        .gap(6.0)
                        .child(
                            label(&short, 12.0, 400.0, t.text)
                                .font(font(12.0, 400.0).mono().lh(20.0)),
                        )
                        .child(
                            row()
                                .key("dock-link-detail-head-copy")
                                .role("button")
                                .label(if head_copied {
                                    "Copied"
                                } else {
                                    "Copy head commit"
                                })
                                .items_center()
                                .gap(4.0)
                                .px(4.0)
                                .h(20.0)
                                .radius(6.0)
                                .hover(t.wash(0.08))
                                .on_press(move |s: &mut State| {
                                    if crate::copy_file::write_clipboard_text(&head_sha).is_ok() {
                                        s.dock.pr_head_copied = true;
                                    }
                                })
                                .child(
                                    icon(if head_copied { &CHECK } else { &COPY }, 12.0)
                                        .color(if head_copied { t.green } else { t.dim(0.62) }),
                                )
                                .child(label(
                                    if head_copied { "Copied" } else { "Copy" },
                                    12.0,
                                    400.0,
                                    t.dim(0.62),
                                )),
                        ),
                    t,
                ));
            }
            if let Some(comments) = fetched.comment_count {
                body = body.child(pr_inspector_row(
                    "Comments",
                    row()
                        .items_center()
                        .gap(6.0)
                        .child(label(
                            &match comments {
                                0 => "None yet".to_owned(),
                                1 => "1 comment".to_owned(),
                                n => format!("{n} comments"),
                            },
                            13.0,
                            400.0,
                            if comments == 0 { t.dim(0.72) } else { t.text },
                        ))
                        .child(icon(&CHEV_R, 12.0).color(t.dim(0.62))),
                    t,
                ));
            }
            if let Some(files) = fetched.changed_files {
                body = body.child(label(
                    &if files == 1 {
                        "1 file changed".to_owned()
                    } else {
                        format!("{files} files changed")
                    },
                    12.0,
                    400.0,
                    t.dim(0.62),
                ));
            }
            if !fetched.checks.is_empty() {
                body = body.child(pr_checks_section(dock, fetched, t));
            }
        }
        // Timeline (v1 Timeline tab, dock-sized): events
        // oldest first, Load more at the cursor.
        body = body.child(label("Timeline", 13.0, 500.0, t.text));
        // Filter chips (v1 Segmented row above the
        // loading / problem / entries): paint before the
        // first page settles, bare until totals or loaded
        // events give counts (`timeline_chip_texts`).
        {
            let totals = fetched.and_then(|fetched| fetched.timeline_counts);
            let events = dock
                .pr_timeline
                .data()
                .map(|timeline| timeline.events.as_slice())
                .unwrap_or(&[]);
            let texts = timeline_chip_texts(events, totals);
            let mut chips = row().gap(6.0);
            for (at, (filter, value, _)) in TimelineFilter::ALL.into_iter().enumerate() {
                let chosen = dock.pr_timeline_filter == filter;
                chips = chips.child(button(
                    &format!("dock-link-timeline-filter-{value}"),
                    &texts[at],
                    t,
                    if chosen {
                        ButtonKind::Secondary
                    } else {
                        ButtonKind::Ghost
                    },
                    move |s: &mut State| s.dock.set_pr_timeline_filter(filter),
                ));
            }
            // Inline-comments toggle beside the chips
            // (v1 PickerChip, selected = shown).
            let inline = dock.pr_timeline_inline;
            chips = chips.child(button(
                "dock-link-timeline-inline",
                "Inline comments",
                t,
                if inline {
                    ButtonKind::Secondary
                } else {
                    ButtonKind::Ghost
                },
                move |s: &mut State| s.dock.toggle_pr_timeline_inline(),
            ));
            body = body.child(chips);
        }
        if let Some(reason) = dock.pr_timeline.error() {
            body = body.child(error_line(
                "dock-link-timeline-problem",
                "load the timeline",
                reason,
                Retry::PullTimeline,
                t,
            ));
        }
        match dock.pr_timeline.data() {
            None if dock.pr_timeline.loading() => {
                body = body.child(label("Loading timeline\u{2026}", 12.0, 400.0, t.dim(0.62)));
            }
            Some(timeline) => {
                // Opening row (v1 Timeline): synthesized
                // from the detail, leads the history, and
                // matches only the All filter; chip counts
                // above stay loaded-only, as in v1.
                let opened = fetched
                    .and_then(|fetched| fetched.opened_event(detail.number))
                    .filter(|_| dock.pr_timeline_filter == TimelineFilter::All);
                if let Some(opened) = &opened {
                    let author = if opened.author.is_empty() {
                        "Someone"
                    } else {
                        &opened.author
                    };
                    body = body.child(timeline_headline(
                        &opened.author,
                        &format!("{author} {}", opened.headline(pr_request_name(&url))),
                        t.text,
                        &opened.created_at,
                        t,
                    ));
                }
                let items = timeline_items(&timeline.events, dock.pr_timeline_filter);
                if items.is_empty() && opened.is_none() && !dock.pr_timeline.loading() {
                    // v1 `emptyText`, per filter.
                    let filter = dock.pr_timeline_filter;
                    let name = pr_request_name(&url);
                    let text = if filter == TimelineFilter::All {
                        format!("Nothing has happened on this {name} yet.")
                    } else if timeline.has_more {
                        format!("No {} in what has loaded so far.", filter.value())
                    } else {
                        format!("No {} on this {name}.", filter.value())
                    };
                    body = body.child(label(&text, 12.0, 400.0, t.dim(0.62)).wrap());
                }
                for item in items {
                    match item {
                        TimelineItem::Push { author, commits } => {
                            let login = author;
                            let author = if author.is_empty() { "Someone" } else { author };
                            let verb = if commits.len() == 1 {
                                "pushed 1 commit".to_owned()
                            } else {
                                format!("pushed {} commits", commits.len())
                            };
                            // Push time is the first commit's
                            // (v1 `timelineItems`).
                            let when = commits.first().map_or("", |c| c.created_at.as_str());
                            body = body.child(timeline_headline(
                                login,
                                &format!("{author} {verb}"),
                                t.text,
                                when,
                                t,
                            ));
                            // v1 `CommitList`: at most six
                            // rows, then "and N more".
                            for commit in commits.iter().take(6) {
                                let text = if commit.sha.is_empty() {
                                    commit.body.trim().to_owned()
                                } else {
                                    let short: String = commit.sha.chars().take(7).collect();
                                    format!("{short} {}", commit.body.trim())
                                };
                                body = body.child(label(&text, 12.0, 400.0, t.dim(0.62)).wrap());
                            }
                            if commits.len() > 6 {
                                body = body.child(label(
                                    &format!("and {} more", commits.len() - 6),
                                    12.0,
                                    400.0,
                                    t.dim(0.62),
                                ));
                            }
                        }
                        TimelineItem::Event(event) => {
                            let author = if event.author.is_empty() {
                                "Someone"
                            } else {
                                &event.author
                            };
                            let mut headline =
                                format!("{author} {}", event.headline(pr_request_name(&url)));
                            if event.kind == "force_push" && !event.before_sha.is_empty() {
                                let before: String = event.before_sha.chars().take(7).collect();
                                let after: String = event.sha.chars().take(7).collect();
                                headline = format!("{headline} {before} \u{2192} {after}");
                            }
                            // Merged timeline dot/headline purple
                            // (v1 Timeline `merged` tone, #2439).
                            let headline_ink = if event.kind == "merged" {
                                t.pr_merged
                            } else {
                                t.text
                            };
                            body = body.child(timeline_headline(
                                &event.author,
                                &headline,
                                headline_ink,
                                &event.created_at,
                                t,
                            ));
                            if !event.body.trim().is_empty() {
                                // v1 `Body`: past 16 lines the
                                // body clamps to a footnote-free
                                // preview behind Show more.
                                let text = event.body.trim();
                                let preview = timeline_body_preview(text);
                                let expanded = dock.pr_timeline_expanded.contains(&event.id);
                                let shown = match &preview {
                                    Some(preview) if !expanded => preview.as_str(),
                                    _ => text,
                                };
                                body = body.child(pr_markdown(
                                    &format!("dock-link-timeline-body-{}", event.id),
                                    shown,
                                    reader,
                                    t,
                                ));
                                if preview.is_some() {
                                    let id = event.id.clone();
                                    body = body.child(button(
                                        &format!("dock-link-timeline-body-more-{id}"),
                                        if expanded { "Show less" } else { "Show more" },
                                        t,
                                        ButtonKind::Ghost,
                                        move |s: &mut State| s.dock.toggle_pr_timeline_body(&id),
                                    ));
                                }
                            }
                            // Inline comments under a review
                            // (v1 InlineComment): file + line
                            // (or outdated), then the body;
                            // the toggle hides bodies and
                            // the overflow line together.
                            if event.kind == "review" && dock.pr_timeline_inline {
                                for (at, inline) in event.inline_comments.iter().enumerate() {
                                    let anchor = match inline.line {
                                        Some(line) => format!("line {line}"),
                                        None => "outdated".to_owned(),
                                    };
                                    body = body.child(
                                        label(
                                            &format!("{} \u{b7} {anchor}", inline.path),
                                            12.0,
                                            400.0,
                                            t.dim(0.62),
                                        )
                                        .font(font(12.0, 400.0).mono().lh(16.0))
                                        .wrap(),
                                    );
                                    if !inline.body.trim().is_empty() {
                                        body = body.child(pr_markdown(
                                            &format!("dock-link-timeline-inline-{}-{at}", event.id),
                                            inline.body.trim(),
                                            reader,
                                            t,
                                        ));
                                    }
                                }
                                if let Some(more) = inline_more_text(
                                    event.inline_count,
                                    event.inline_comments.len(),
                                ) {
                                    body = body.child(label(&more, 12.0, 400.0, t.dim(0.62)));
                                }
                            }
                        }
                    }
                }
                if timeline.has_more {
                    let busy = dock.pr_timeline.loading();
                    body = body.child(row().child(button(
                        "dock-link-timeline-more",
                        if busy { "Loading\u{2026}" } else { "Load more" },
                        t,
                        ButtonKind::Ghost,
                        |s: &mut State| s.dock.queue_pr_timeline_more(),
                    )));
                }
                // At the held-events cap v1 `full` offers
                // the rest on the host (Load more above
                // still paints while `has_more`, as in v1,
                // and its press no-ops at the cap).
                if timeline.events.len() >= TIMELINE_LIMIT && !url.is_empty() {
                    let target = url.clone();
                    body = body.child(row().child(button(
                        "dock-link-timeline-full",
                        &format!("Open on {} to read the rest", pr_host_word(&url)),
                        t,
                        ButtonKind::Ghost,
                        move |s: &mut State| s.dock.open_url_pending = Some(target.clone()),
                    )));
                }
            }
            None => {}
        }
        // Comment box at the end of the timeline (v1
        // CommentBox): Markdown in, Cmd/Ctrl+Enter or
        // Comment posts, disabled until the detail head
        // the post names has loaded.
        if let Some(reason) = &dock.pr_comment_error {
            body = body.child(
                col()
                    .key("dock-link-comment-problem")
                    .gap(4.0)
                    .child(
                        label(
                            &format!("Couldn\u{2019}t post the comment. {reason}"),
                            12.0,
                            400.0,
                            t.red,
                        )
                        .wrap(),
                    )
                    .child(row().child(button(
                        "dock-link-comment-problem-retry",
                        "Try again",
                        t,
                        ButtonKind::Ghost,
                        |s: &mut State| s.dock.pr_comment_error = None,
                    ))),
            );
        }
        let can_post = fetched.is_some_and(|fetched| !fetched.head_sha.is_empty())
            && !dock.pr_comment.text.trim().is_empty();
        body = body.child(
            col()
                .key("dock-link-comment-box")
                .gap(8.0)
                .child(
                    col()
                        .min_h(64.0)
                        .px(10.0)
                        .py(8.0)
                        .radius(10.0)
                        .fill(field_fill(t))
                        .child(
                            text_input(&dock.pr_comment, font(13.0, 400.0).lh(18.0))
                                .key("dock-link-comment-input")
                                .label("Comment")
                                .color(t.text)
                                .placeholder("Comment", t.dim(0.35))
                                .on_edit(|s: &mut State| &mut s.dock.pr_comment)
                                .on_key_preview(
                                    |s: &mut State, ev: &KeyEvent, _tx: &mut rune::Tx| {
                                        // v1: Cmd/Ctrl+Enter sends, plain Enter
                                        // still adds a line.
                                        if ev.key == Key::Enter && (ev.mods.cmd || ev.mods.ctrl) {
                                            s.dock.send_pr_comment();
                                            return true;
                                        }
                                        false
                                    },
                                )
                                .grow(1.0),
                        ),
                )
                .child(row().child(button(
                    "dock-link-comment-send",
                    "Comment",
                    t,
                    if can_post {
                        ButtonKind::Primary
                    } else {
                        ButtonKind::Disabled
                    },
                    |s: &mut State| s.dock.send_pr_comment(),
                ))),
        );
    }
    body.scroll(ScrollSpec::default())
}

fn links_pane(
    dock: &Dock,
    follow: &crate::pull_follow::Follow,
    reader: &crate::transcript::ReaderState<'_>,
    t: Tokens,
) -> El {
    if let Some(detail) = &dock.links_detail {
        return link_detail_pane(dock, detail, follow, reader, t);
    }
    let project = &dock.project_name;
    let noun = if dock.links_kind == 0 {
        "pull requests"
    } else {
        "issues"
    };
    let query = dock.links_search.text.trim().to_lowercase();
    let mut list = col().key("dock-links-list").w_full();
    if dock.seeded {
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
            list = list.child(pull_row(
                u64::from(pull.number),
                pull.title,
                pull.reason,
                seeded_tone(pull.reason),
                Some(u64::from(pull.additions)),
                Some(u64::from(pull.deletions)),
                project,
                None,
                LinkDetail {
                    issue: false,
                    number: u64::from(pull.number),
                    title: pull.title.to_owned(),
                    url: String::new(),
                    repo: None,
                    author: String::new(),
                    head: String::new(),
                    base: String::new(),
                    reason: pull.reason.to_owned(),
                    additions: Some(u64::from(pull.additions)),
                    deletions: Some(u64::from(pull.deletions)),
                    labels: Vec::new(),
                    assignees: Vec::new(),
                    milestone: String::new(),
                    linked: Vec::new(),
                    state: String::new(),
                    state_reason: String::new(),
                },
                t,
            ));
        }
    } else if dock.project_id.is_empty() {
        return dock_empty(
            "dock-links-empty",
            &PR,
            "No Git repository",
            "Open a thread in a Git project to see its pull requests and issues.",
            t,
        );
    } else if !dock.connected && dock.links.data().is_none() {
        return dock_empty(
            "dock-links-offline",
            &PR,
            "Machine offline",
            "Pull requests and issues will load when this machine reconnects.",
            t,
        );
    } else {
        if let Some(reason) = dock.links.error() {
            list = list.child(error_line(
                "dock-links-problem",
                &format!("load the {noun}"),
                reason,
                // A failed later page retries the page,
                // keeping loaded issues; a failed first
                // page retries the list.
                if dock.links_kind == 1 && dock.links.data().is_some_and(|data| data.has_more) {
                    Retry::LinksMore
                } else {
                    Retry::Links
                },
                t,
            ));
        }
        match dock.links.data() {
            Some(data) => {
                for failure in &data.failures {
                    list = list.child(
                        label(failure, 13.0, 400.0, t.dim(0.62))
                            .px(16.0)
                            .pt(8.0)
                            .wrap(),
                    );
                }
                // v1: sort first (stack-aware), then search-match.
                let pulls: Vec<_> = sort_linked_pulls(&data.pulls, dock.links_sort)
                    .into_iter()
                    .map(|i| &data.pulls[i])
                    .filter(|pull| pull_matches(pull, &query))
                    .collect();
                let issues: Vec<_> = data
                    .issues
                    .iter()
                    .filter(|issue| issue_matches(issue, &query))
                    .collect();
                let empty = if dock.links_kind == 0 {
                    pulls.is_empty()
                } else {
                    issues.is_empty()
                };
                if empty && dock.links.error().is_none() {
                    let state = ["open ", "closed ", ""][dock.links_state.min(2)];
                    let title = if query.is_empty() {
                        format!("No {state}{noun}")
                    } else {
                        format!("No matching {noun}")
                    };
                    let mut empty_col = col()
                        .key("dock-links-empty")
                        .px(20.0)
                        .pt(20.0)
                        .gap(8.0)
                        .child(label(&title, 14.0, 500.0, t.text));
                    if !query.is_empty() {
                        empty_col = empty_col.child(row().child(button(
                            "dock-links-clear",
                            "Clear search",
                            t,
                            ButtonKind::Secondary,
                            |s: &mut State| {
                                s.dock.links_search = TextEdit::default();
                            },
                        )));
                    }
                    list = list.child(empty_col);
                }
                if dock.links_kind == 0 {
                    for pull in pulls {
                        let target = crate::pull_follow::Target {
                            project_id: dock.project_id.clone(),
                            number: pull.number,
                            repo: None,
                        };
                        list = list.child(pull_row(
                            pull.number,
                            &pull.title,
                            &pull.reason,
                            pull.tone,
                            pull.additions,
                            pull.deletions,
                            project,
                            Some((
                                follow.is_following(&target),
                                dock.project_id.clone(),
                                pull.url.clone(),
                            )),
                            LinkDetail {
                                issue: false,
                                number: pull.number,
                                title: pull.title.clone(),
                                url: pull.url.clone(),
                                repo: pull.repo.clone(),
                                author: pull.author.clone(),
                                head: pull.head.clone(),
                                base: pull.base.clone(),
                                reason: pull.reason.clone(),
                                additions: pull.additions,
                                deletions: pull.deletions,
                                labels: Vec::new(),
                                assignees: Vec::new(),
                                milestone: String::new(),
                                linked: Vec::new(),
                                state: String::new(),
                                state_reason: String::new(),
                            },
                            t,
                        ));
                    }
                } else {
                    for issue in issues {
                        list = list.child(issue_row(
                            issue.number,
                            &issue.title,
                            &issue.author,
                            &issue.labels,
                            &issue.linked,
                            project,
                            LinkDetail {
                                issue: true,
                                number: issue.number,
                                title: issue.title.clone(),
                                url: issue.url.clone(),
                                repo: issue.repo.clone(),
                                author: issue.author.clone(),
                                head: String::new(),
                                base: String::new(),
                                reason: String::new(),
                                additions: None,
                                deletions: None,
                                labels: issue.labels.clone(),
                                assignees: issue.assignees.clone(),
                                milestone: issue.milestone.clone(),
                                linked: issue.linked.clone(),
                                state: issue.state.clone(),
                                state_reason: issue.state_reason.clone(),
                            },
                            t,
                        ));
                    }
                    if data.has_more && query.is_empty() {
                        let busy = dock.links.loading();
                        list = list.child(row().px(16.0).pt(8.0).pb(12.0).child(button(
                            "dock-links-more",
                            if busy {
                                "Loading\u{2026}"
                            } else {
                                "Show more issues"
                            },
                            t,
                            if busy {
                                ButtonKind::Disabled
                            } else {
                                ButtonKind::Secondary
                            },
                            |s: &mut State| s.dock.queue_links_more(),
                        )));
                    }
                }
            }
            None => {
                if dock.links.error().is_none() {
                    list = list.child(
                        col()
                            .padding(20.0)
                            .gap(8.0)
                            .child(label(
                                &format!("Loading {noun}\u{2026}"),
                                12.0,
                                400.0,
                                t.dim(0.62),
                            ))
                            .child(loading_lines("dock-links-loading", t)),
                    );
                }
            }
        }
    }
    // v1 LinkedItems header row 2: state segmented, Sort menu
    // (pull requests only), search.
    let mut state_row = row().items_center().gap(8.0).child(segmented(
        "dock-links-state",
        &["Open", "Closed", "All"],
        dock.links_state,
        // 9.35: ref track ends x890, ours x888 at pad 9.
        9.35,
        Tone::Neutral,
        t,
        |s: &mut State, i: usize| s.dock.links_pick(None, Some(i)),
    ));
    if dock.links_kind == 0 {
        state_row = state_row.child(
            row()
                .key("dock-links-sort-trigger")
                .role("button")
                .label(format!("Sort: {}", dock.links_sort.label()))
                .a11y_selected(dock.links_sort_open)
                .h(24.0)
                .items_center()
                .gap(2.0)
                .pl(8.0)
                .pr(7.0)
                .radius(8.0)
                // Dark fill #262626: wash 0.05 painted #212121, a
                // step darker than the ref Sort pill (04b022b pulls).
                .fill(if t.dark {
                    hue(0x0026_2626)
                } else {
                    t.wash(0.05)
                })
                .hover(t.wash(0.08))
                .on_press(|s: &mut State| {
                    s.dock.links_sort_open = !s.dock.links_sort_open;
                })
                .child(label("Sort", 12.0, 500.0, t.text))
                .child(icon(&CHEV_D, 12.0).color(t.dim(0.62))),
        );
    }
    let state_row = state_row.child(
        search(
            "dock-links-search",
            &dock.links_search,
            if dock.links_kind == 0 {
                "Search pull requests"
            } else {
                "Search issues"
            },
            if dock.links_kind == 0 {
                "Search pull requests"
            } else {
                "Search issues"
            },
            24.0,
            On::from(dock.search_focused == "dock-links-search"),
            t,
            |s: &mut State| &mut s.dock.links_search,
        )
        // Ref Sort-to-search gap is ~2px, not the row's 8; ml-7
        // puts the icon/placeholder ink on the ref columns
        // (ml-6 sat both 1px right, 04b022b pulls). Issues have
        // no Sort pill, so no pull-back there.
        .ml(if dock.links_kind == 0 { -7.0 } else { 0.0 }),
    );
    let mut pane = col()
        .key("dock-links")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        .child(
            col()
                .pl(12.0)
                .pr(13.0)
                .pt(12.0)
                .pb(12.0)
                .gap(8.0)
                .child(
                    row()
                        .items_center()
                        .gap(8.0)
                        // mt-4: ref track y105-128; mt-3 sat
                        // y106-129 (04b022b pulls, r23).
                        .child(
                            segmented(
                                "dock-links-kind",
                                &["Pull requests", "Issues"],
                                dock.links_kind,
                                // 9.5: ref thumb/track end
                                // x839/896, pad 9 painted
                                // x838/895 with Issues and
                                // the project label 1-2px
                                // left (04b022b pulls).
                                9.5,
                                Tone::Neutral,
                                t,
                                |s: &mut State, i: usize| s.dock.links_pick(Some(i), None),
                            )
                            .mt(-4.0),
                        )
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
                            |s: &mut State| s.dock.queue_links(Refresh::Force),
                        )),
                )
                .child(state_row),
        )
        .child(list.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0));
    if dock.links_sort_open && dock.links_kind == 0 {
        pane = pane.child(links_sort_menu(dock, t));
    }
    pane
}

/// v1 Sort menu (`Menu width={208} align="end"`): the four
/// `LINKED_SORTS`, current checked, pick closes. Anchored under
/// the header's second row, right edge at the Sort pill's.
fn links_sort_menu(dock: &Dock, t: Tokens) -> El {
    let mut menu = col()
        .key("dock-links-sort")
        .w(208.0)
        .padding(6.0)
        .gap(2.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    for sort in LINKED_SORTS {
        let checked = dock.links_sort == sort;
        menu = menu.child(
            row()
                .key(format!("dock-links-sort-{}", sort.value()))
                .role("button")
                .label(sort.label())
                .a11y_selected(checked)
                .h(28.0)
                .items_center()
                .gap(6.0)
                .px(8.0)
                .radius(6.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    s.dock.links_sort = sort;
                    s.dock.links_sort_open = false;
                })
                .child(el().size(14.0, 14.0).center().child(if checked {
                    icon(&CHECK, 12.0).color(t.text)
                } else {
                    el().size(12.0, 12.0)
                }))
                .child(label(sort.label(), 13.0, 400.0, t.text).grow(1.0)),
        );
    }
    menu.absolute(12.0, 72.0)
}

/// `file://` URL for an artifact source, for the
/// browser fallback: absolute against the local project
/// root, Windows separators/drive spelled as a URL.
/// `None` when a relative path has no root to resolve
/// against (remote/unknown project) — never guess one.
fn artifact_browser_url(root: &str, path: &str) -> Option<String> {
    let absolute = crate::copy_file::absolute_file(root, path)?;
    let slashed = absolute.replace('\\', "/");
    // `C:/...` needs the empty-host slash and a bare
    // drive colon, which `file_uri` would escape.
    let bytes = slashed.as_bytes();
    if bytes.len() > 2 && bytes.get(1) == Some(&b':') && bytes.get(2) == Some(&b'/') {
        let rest = crate::copy_file::file_uri(slashed.get(2..)?);
        let drive = slashed.get(..1)?;
        return Some(format!("file:///{drive}:{}", rest.get(7..)?));
    }
    Some(crate::copy_file::file_uri(&slashed))
}

// --- Artifacts ---------------------------------------------------

struct Artifact {
    key: &'static str,
    title: &'static str,
    status: ArtifactStatus,
    path: &'static str,
    url: Option<&'static str>,
}

fn artifact_card(
    key: &str,
    title: &str,
    status: ArtifactStatus,
    publish_busy: On,
    path: Option<String>,
    url: Option<String>,
    t: Tokens,
) -> El {
    let publish_busy = publish_busy == On::Yes;
    let published = url.is_some();
    // v1 Artifacts card verbs: Preview and the publish
    // check need a source path, Open/Share need the
    // publication URL, and no publish check is offered
    // while one is already publishing.
    let mut actions = row().gap(8.0).mt(13.0);
    if let Some(preview_path) = path.clone() {
        actions = actions.child(button(
            &format!("{key}-preview"),
            "Preview",
            t,
            ButtonKind::Secondary,
            move |s: &mut State| {
                s.dock.artifact_preview_open(preview_path.clone());
            },
        ));
    }
    if published {
        let open_url = url.clone();
        let share_url = url.clone();
        actions = actions
            .child(button(
                &format!("{key}-open"),
                "Open in Claude",
                t,
                ButtonKind::Secondary,
                move |s: &mut State| {
                    if !s.dock.seeded
                        && let Some(url) = &open_url
                    {
                        s.dock.open_url_pending = Some(url.clone());
                    }
                },
            ))
            .child(
                button(
                    &format!("{key}-share"),
                    "Share and versions",
                    t,
                    ButtonKind::Ghost,
                    move |s: &mut State| {
                        if !s.dock.seeded
                            && let Some(url) = &share_url
                        {
                            s.dock.open_url_pending = Some(url.clone());
                        }
                    },
                )
                // ml1: ref Share/Ask ink starts
                // x946/1077; the Open pill paints 1px
                // narrow and both ghosts sat 1px left
                // (04b022b previews).
                .ml(1.0),
            );
    }
    if let Some(publish_path) = path
        && status != ArtifactStatus::Publishing
    {
        actions = actions.child(button(
            &format!("{key}-{}", if published { "update" } else { "publish" }),
            if publish_busy {
                "Sending\u{2026}"
            } else if published {
                "Ask to update publication"
            } else {
                "Check publishing options"
            },
            t,
            if publish_busy {
                ButtonKind::Disabled
            } else {
                ButtonKind::Ghost
            },
            move |s: &mut State| {
                s.dock.artifact_publish(publish_path.clone(), url.clone());
            },
        ));
    }
    col()
        .key(key.to_owned())
        .h(102.0)
        .ml(12.0)
        .mr(13.0)
        .mb(12.0)
        .pt(12.0)
        .pb(12.0)
        .pl(13.0)
        .pr(11.0)
        .radius(14.0)
        // Dark card fill is the code-surface tone
        // #1b1b1a in the refs; wash 0.035 painted
        // #1d1d1d. Light explicit #e9e8e2 measured
        // worse than wash (text fringe over the card),
        // so light keeps wash 0.035 (04b022b previews).
        .fill(if t.dark {
            hue(0x001B_1B1A)
        } else {
            t.wash(0.035)
        })
        .border(1.0, t.dim(0.08))
        .child(label(title, 14.0, 500.0, t.text).h(20.0).pt(3.0).truncate())
        .child(
            // Status core ~146 dark / ~128 light in
            // the 04b022b refs: dim 0.56 (0.62 painted
            // 155 dark / 119 light).
            label(status.label(), 12.0, 400.0, t.dim(0.56))
                .h(16.0)
                .pt(2.0)
                .mt(4.0),
        )
        .child(actions)
}

/// Empty-list line, painted and spoken (v1 `emptyText`
/// for a claude-code thread; the dock holds no provider,
/// so the painted line is this one for every thread).
const ARTIFACTS_EMPTY_TEXT: &str =
    "Preview a local file or check whether Claude has a publishing tool available.";

/// Spoken summary for the artifacts announcer (v1
/// `artifactsSpoken(loaded, listBusy, entries.length,
/// before !== null, !!error, emptyText)`): silent until
/// the first list settles, "Loading artifacts." while a
/// refresh or Load-earlier runs over shown rows, then
/// the shown count. Seeded scenes speak their two
/// painted cards (notes-pane precedent).
fn artifacts_announcer_line(dock: &Dock) -> String {
    if dock.seeded {
        return artifacts_spoken(ArtifactsPane {
            loaded: true,
            loading: false,
            shown: 2,
            earlier: false,
            failed: false,
            empty_text: ARTIFACTS_EMPTY_TEXT,
        });
    }
    artifacts_spoken(ArtifactsPane {
        // v1 `loaded` settles on failure too.
        loaded: dock.artifacts.data().is_some() || dock.artifacts.error().is_some(),
        // v1 `listBusy`: list fetch or Load earlier, never
        // a publish.
        loading: dock.artifacts.loading() || dock.artifacts_busy,
        shown: dock.artifacts.data().map_or(0, Vec::len),
        earlier: dock.artifacts_next.is_some(),
        failed: dock.artifacts.error().is_some() || dock.artifacts_error.is_some(),
        empty_text: ARTIFACTS_EMPTY_TEXT,
    })
}

fn artifacts_pane(dock: &Dock, t: Tokens) -> El {
    let mut pane = col()
        .key("dock-artifacts")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        // Polite announcer (v1 `artifacts-announcer`, role
        // status, aria-live polite, zero-size absolute).
        .child(announcer(
            "artifacts-announcer",
            artifacts_announcer_line(dock),
        ))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .pl(12.0)
                .pr(13.0)
                .pt(12.0)
                .mb(12.0)
                .child(
                    // mt2: ref title ink y112-122, ours
                    // sat 1px high beside the exact
                    // Refresh ghost (04b022b previews).
                    label("Artifacts", 14.0, 500.0, t.text).grow(1.0).mt(2.0),
                )
                .child(button(
                    "artifacts-refresh",
                    "Refresh",
                    t,
                    if dock.publish_busy || dock.artifacts_busy || dock.artifacts.loading() {
                        ButtonKind::Disabled
                    } else {
                        ButtonKind::Ghost
                    },
                    |s: &mut State| s.dock.queue_artifacts(Refresh::Force),
                )),
        );
    if !dock.seeded {
        if let Some(reason) = dock
            .artifacts
            .error()
            .map(str::to_owned)
            .or_else(|| dock.artifacts_error.clone())
        {
            pane = pane.child(error_line(
                "dock-artifacts-problem",
                "load the artifacts",
                &reason,
                Retry::Artifacts,
                t,
            ));
        }
        if let Some(notice) = &dock.artifacts_notice {
            pane = pane.child(
                label(notice, 12.0, 400.0, t.dim(0.62))
                    .key("artifacts-notice")
                    .px(12.0)
                    .pb(8.0)
                    .wrap(),
            );
        }
    }
    pane = pane.child(
        col()
            .pl(12.0)
            .pr(13.0)
            .pb(16.0)
            .gap(8.0)
            .child(
                row()
                    .h(28.0)
                    .items_center()
                    // pl10: ref placeholder ink starts
                    // x756 dark / x757 light, px8 sat 2px
                    // left in the 04b022b refs.
                    .pl(10.0)
                    .pr(8.0)
                    .radius(9.0)
                    .fill(field_fill(t))
                    .child(
                        text_input(&dock.artifact_path, font(13.0, 400.0))
                            .key("artifact-path")
                            .label("Artifact file path")
                            .color(t.text)
                            // 0.43: ink-scale sim k=0.95 vs 6b5042c previews
                            // refs, light field-box fails 690->623 (r42).
                            .placeholder("artifacts/dashboard.html", t.dim(0.43))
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
                        if dock.artifact_path.text.trim().is_empty() {
                            ButtonKind::Disabled
                        } else {
                            ButtonKind::Secondary
                        },
                        |s: &mut State| {
                            let path = s.dock.artifact_path.text.clone();
                            s.dock.artifact_preview_open(path);
                        },
                    ))
                    .child(
                        button(
                            "artifact-publish",
                            "Check publishing options",
                            t,
                            if dock.artifact_path.text.trim().is_empty() || dock.publish_busy {
                                ButtonKind::Disabled
                            } else {
                                ButtonKind::Secondary
                            },
                            |s: &mut State| {
                                let path = s.dock.artifact_path.text.clone();
                                s.dock.artifact_publish(path, None);
                            },
                        )
                        // ml1: ref pill x837-993; the
                        // Preview file pill paints 1px
                        // narrow and this sat 1px left
                        // (04b022b previews).
                        .ml(1.0),
                    ),
            ),
    );
    let mut list = col().key("artifacts-list").w_full();
    if dock.seeded {
        for artifact in [
            Artifact {
                key: "artifact-41",
                title: "Webhook retry dashboard",
                status: ArtifactStatus::Published,
                path: "artifacts/webhook-retry-dashboard.html",
                url: Some("https://claude.ai/artifacts/webhook-retry-dashboard"),
            },
            Artifact {
                key: "artifact-38",
                title: "Rollout checklist",
                status: ArtifactStatus::Completed,
                path: "artifacts/rollout-checklist.html",
                url: None,
            },
        ] {
            list = list.child(artifact_card(
                artifact.key,
                artifact.title,
                artifact.status,
                On::No,
                Some(artifact.path.to_owned()),
                artifact.url.map(str::to_owned),
                t,
            ));
        }
    } else if dock.thread_id.is_empty() {
        list = list.child(
            label(
                "Open a thread to see its artifacts.",
                12.0,
                400.0,
                t.dim(0.62),
            )
            .px(12.0)
            .wrap(),
        );
    } else {
        match dock.artifacts.data() {
            Some(items) if !items.is_empty() => {
                for item in items {
                    list = list.child(artifact_card(
                        &format!("artifact-{}", item.seq),
                        &item.title,
                        item.status,
                        dock.publish_busy.into(),
                        item.path.clone(),
                        item.url.clone(),
                        t,
                    ));
                }
                if dock.artifacts_next.is_some() {
                    list = list.child(row().px(12.0).pt(4.0).pb(12.0).child(button(
                        "artifacts-older",
                        if dock.artifacts_busy {
                            "Loading\u{2026}"
                        } else {
                            "Load earlier artifacts"
                        },
                        t,
                        if dock.artifacts_busy {
                            ButtonKind::Disabled
                        } else {
                            ButtonKind::Ghost
                        },
                        |s: &mut State| s.dock.artifacts_older(),
                    )));
                }
            }
            _ => {
                if dock.artifacts.error().is_none() {
                    let text = if dock.artifacts.loading() {
                        "Loading artifacts\u{2026}"
                    } else {
                        ARTIFACTS_EMPTY_TEXT
                    };
                    list = list.child(
                        label(text, 12.0, 400.0, t.dim(0.62))
                            .key("artifacts-empty")
                            .px(12.0)
                            .wrap(),
                    );
                }
            }
        }
    }
    pane.child(list.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
}

// --- Notes ---------------------------------------------------------

/// A note row's second line (v1 `noteSnippet`): stale and
/// undated notes say why instead of previewing.
enum NoteSnippet {
    /// Plain preview text.
    Preview(String),
    /// "May be outdated · {file} changed", warning dot.
    Stale(String),
    /// "Undated, before {Mon D}" (dimmer ink).
    Undated(String),
}

/// Who wrote a note (v1 `noteAuthor`): no writing thread =
/// the user. The dock holds no thread list, so a writing
/// thread reads "An agent" (v1's unknown-thread word);
/// Coordinator/thread-title naming is owed with a thread
/// feed into the dock.
fn note_author(note: &NoteRow) -> &'static str {
    if note.created_by_thread.is_none() {
        "You"
    } else {
        "An agent"
    }
}

/// "Oct 26" from a `YYYY-MM-DD` prefix (v1 `monthDay`;
/// read as written, no timezone shift).
fn month_day(value: &str) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut parts = value.splitn(3, '-');
    let (Some(_year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next()) else {
        return String::new();
    };
    let month: usize = month.parse().unwrap_or(0);
    let day: u32 = day.get(..2).unwrap_or("").parse().unwrap_or(0);
    match MONTHS.get(month.wrapping_sub(1)) {
        Some(name) if day > 0 => format!("{name} {day}"),
        _ => String::new(),
    }
}

fn note_snippet(note: &NoteRow, history_since: Option<&str>) -> NoteSnippet {
    if let Some(path) = &note.stale_path {
        let file = path
            .rsplit('/')
            .find(|part| !part.is_empty())
            .unwrap_or(path);
        return NoteSnippet::Stale(format!("May be outdated \u{b7} {file} changed"));
    }
    if note.category.is_none() && note.undated {
        let day = history_since.map(month_day).unwrap_or_default();
        return NoteSnippet::Undated(if day.is_empty() {
            "Undated".to_owned()
        } else {
            format!("Undated, before {day}")
        });
    }
    NoteSnippet::Preview(
        note.preview
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// Note sections in v1 `NOTE_GROUPS` order: (wire category
/// or group key, section label).
const NOTE_GROUPS: [(&str, &str); 6] = [
    ("preference", "Preferences"),
    ("decision", "Decisions"),
    ("convention", "Conventions"),
    ("gotcha", "Gotchas"),
    ("other", "Other"),
    ("undated", "Undated"),
];

fn note_group_key(note: &NoteRow) -> &str {
    match note.category.as_deref() {
        Some(category) if NOTE_GROUPS[..4].iter().any(|(key, _)| *key == category) => {
            // Leak-free: return the matched const key.
            NOTE_GROUPS
                .iter()
                .find(|(key, _)| *key == category)
                .map_or("other", |(key, _)| key)
        }
        _ if note.undated && note.category.is_none() => "undated",
        _ => "other",
    }
}

/// v1 `Ring` (`notes/kit.tsx` at 4dcaca7): 12px
/// checklist ring, r 4.75 stroke 1.4, faint track
/// (stroke-opacity 0.32) under a round-capped arc for
/// the done share from the top. Painted here in a 24
/// viewBox (x2) as one icon; bodies are `&'static str`,
/// so each share quantized to 0.5% is leaked once into
/// a bounded cache (<= 201 bodies, rail-ring pattern).
/// Ink is the when-label dim: v1 colours both
/// `muted(t, 0.55)`, calibrated to dim 0.34 below.
fn checklist_ring(done: u64, total: u64, t: Tokens) -> El {
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<u16, &'static Icon>>> = OnceLock::new();
    #[expect(clippy::cast_possible_truncation, reason = "quantized 0..=200")]
    #[expect(clippy::cast_sign_loss, reason = "clamped share")]
    let step = if total == 0 {
        0
    } else {
        let done = u32::try_from(done.min(total)).unwrap_or(u32::MAX);
        let total = u32::try_from(total).unwrap_or(u32::MAX);
        ((f64::from(done) / f64::from(total)) * 200.0).round() as u16
    };
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = match cache.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    let ring = *guard.entry(step).or_insert_with(|| {
        let body: &'static str = Box::leak(checklist_ring_body(step).into_boxed_str());
        let name: &'static str = Box::leak(format!("note-checklist-ring-{step}").into_boxed_str());
        Box::leak(Box::new(Icon {
            name,
            view: 24.0,
            body,
        }))
    });
    icon(ring, 12.0).color(t.dim(0.34))
}

/// Track + done-share arc for `checklist_ring`, share
/// `step / 200` clockwise from the top (v1 rotates its
/// dasharray -90deg; an arc path needs no transform).
fn checklist_ring_body(step: u16) -> String {
    let track = "<circle cx=\"12\" cy=\"12\" r=\"9.5\" fill=\"none\" \
        stroke=\"currentColor\" stroke-opacity=\"0.32\" stroke-width=\"2.8\"/>";
    if step == 0 {
        return track.to_owned();
    }
    let share = f64::from(step.min(200)) / 200.0;
    let angle = share * std::f64::consts::TAU;
    let (x, y) = (12.0 + 9.5 * angle.sin(), 12.0 - 9.5 * angle.cos());
    let large = u8::from(share > 0.5);
    // A full share ends where it starts; split at the
    // bottom so the arc does not collapse to nothing.
    let arc = if step >= 200 {
        "M12 2.5A9.5 9.5 0 1 1 12 21.5A9.5 9.5 0 1 1 12 2.5".to_owned()
    } else {
        format!("M12 2.5A9.5 9.5 0 {large} 1 {x:.2} {y:.2}")
    };
    format!(
        "{track}<path d=\"{arc}\" fill=\"none\" stroke=\"currentColor\" \
         stroke-width=\"2.8\" stroke-linecap=\"round\"/>"
    )
}

fn note_row(
    id: &str,
    title: &str,
    author: &str,
    snippet: NoteSnippet,
    when: &str,
    checklist: Option<(u64, u64)>,
    t: Tokens,
) -> El {
    let mut title_row = row().items_center().gap(8.0).child(
        label(title, 14.0, 400.0, t.text)
            .h(21.0)
            .grow(1.0)
            .shrink()
            .truncate(),
    );
    if let Some((done, total)) = checklist {
        title_row = title_row.child(checklist_ring(done, total, t));
    }
    // When ink core ~94 dark / ~164 light in the
    // 04b022b refs: dim 0.34 both modes (0.55 painted
    // 148 dark / 115 light).
    title_row = title_row.child(label(when, 13.0, 400.0, t.dim(0.34)));
    let open_id = id.to_owned();
    let open_title = title.to_owned();
    // Author + snippet (v1 NoteRow second line): author
    // caps so a long name never hides the snippet.
    let (snippet_text, snippet_dim, stale) = match &snippet {
        NoteSnippet::Preview(text) => (text.clone(), 0.36, false),
        NoteSnippet::Stale(text) => (text.clone(), 0.36, true),
        NoteSnippet::Undated(text) => (text.clone(), 0.30, false),
    };
    // gap 7: snippet stems snap 1px left of the ref
    // past the author (9f61367 notes refs; +1 shift
    // sim cuts snippet-band fails ~880 dark/959 light).
    let mut second = row().gap(7.0).h(19.5);
    if stale {
        second = second.child(el().size(6.0, 6.0).mt(6.0).radius(3.0).fill(hue(if t.dark {
            0x00E9_CC20
        } else {
            0x00F0_B100
        })));
    }
    second = second.child(
        label(author, 13.0, 400.0, t.dim(snippet_dim))
            .h(19.5)
            .shrink()
            .truncate(),
    );
    if !snippet_text.is_empty() {
        second = second.child(
            label(
                &format!("\u{b7} {snippet_text}"),
                13.0,
                400.0,
                t.dim(snippet_dim),
            )
            .h(19.5)
            .grow(1.0)
            .shrink()
            .truncate(),
        );
    }
    col()
        .key(format!("dock-note-{id}"))
        .role("button")
        .label(title.to_owned())
        .on_press(move |s: &mut State| s.dock.open_note(&open_id, &open_title))
        .h(55.0)
        .pt(8.0)
        .gap(2.0)
        .mx(6.0)
        .px(8.0)
        .radius(6.0)
        .hover(t.wash(0.05))
        .child(title_row)
        .child(second)
}

fn notes_section(text: &str, count: Option<usize>, top_pad: f32, t: Tokens) -> El {
    let mut section = row()
        .h(28.0 + top_pad)
        .items_center()
        .gap(6.0)
        .pl(14.0)
        .pr(6.0)
        .pt(top_pad)
        .child(label(text, 13.0, 400.0, t.dim(0.34)));
    // Section count names every note in the section, not
    // only the rows shown (v1 DockSection count, dimmer).
    if let Some(count) = count {
        section = section.child(label(&count.to_string(), 13.0, 400.0, t.dim(0.26)));
    }
    section
}

fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| i64::try_from(elapsed.as_secs()).unwrap_or(0))
}

/// Note editor fields (v1 `NoteEditor` subset: plain
/// markdown text fields — rich formatting, slash menu and
/// images are owed, docs/notes-r29.md). Full editor fills
/// the pane; compact is the thread-note card.
fn note_editor_view(editor: &NoteEditor, t: Tokens) -> El {
    if editor.loading {
        return label("Loading note\u{2026}", 13.0, 400.0, t.dim(0.6))
            .key("dock-note-loading")
            .pl(14.0)
            .pt(8.0);
    }
    let mut col_ = col().key("dock-note-editor").gap(6.0);
    if !editor.compact {
        col_ = col_.child(
            text_input(&editor.title, font(18.0, 600.0).lh(24.0))
                .single_line()
                .key("note-editor-title")
                .label("Title")
                .color(t.text)
                .placeholder("Untitled", t.dim(0.35))
                .on_edit(|s: &mut State| s.dock.editor_title())
                .h(28.0),
        );
    }
    col_ = col_.child(
        text_input(&editor.body, font(14.0, 400.0).lh(20.0))
            .key("note-editor-body")
            .label("Note")
            .color(t.text)
            // Placeholder ink 0.27: 0.31 painted ~13% over
            // the 6b5042c notes ref cores (r42 sim k=0.87
            // cuts placeholder-box fails 793->99 dark,
            // 531->37 light).
            .placeholder("Write something. Type / for formatting", t.dim(0.27))
            .on_edit(|s: &mut State| s.dock.editor_body())
            .grow(1.0)
            .min_h(if editor.compact { 80.0 } else { 0.0 }),
    );
    if editor.saving {
        col_ = col_.child(
            label("Saving\u{2026}", 11.0, 400.0, t.dim(0.34)).key("dock-note-editor-saving"),
        );
    }
    if let Some(reason) = &editor.error {
        col_ = col_.child(
            label(
                &format!("Couldn\u{2019}t save the note. {reason}"),
                12.0,
                400.0,
                t.red,
            )
            .key("dock-note-editor-error")
            .wrap(),
        );
    }
    col_
}

fn notes_pane(dock: &Dock, t: Tokens) -> El {
    if let Some(editor) = &dock.note_editor
        && !editor.compact
    {
        return col()
            .key("dock-notes")
            .grow(1.0)
            .w_full()
            .min_h(0.0)
            .px(14.0)
            .pt(8.0)
            .pb(12.0)
            .gap(8.0)
            .child(row().h(28.0).items_center().gap(6.0).child(button(
                "dock-note-back",
                "\u{2190} Notes",
                t,
                ButtonKind::Ghost,
                |s| s.dock.close_editor(),
            )))
            .child(note_editor_view(editor, t).grow(1.0).min_h(0.0));
    }
    let project = &dock.project_name;
    let mut list = col().key("dock-notes-list").w_full();
    // Spoken summary (v1 a29d4c6 notesPaneSpoken): counts
    // by section for the announcer below; seeded counts
    // are the painted rows.
    let mut spoken = String::new();
    if dock.seeded {
        spoken = notes_pane_spoken(NotesPane {
            loaded: true,
            failed: false,
            scope: project,
            sections: &notes_pane_spoken_sections(
                (PINNED_NOTES.len(), PINNED_NOTES.len()),
                &[NotesPaneGroup {
                    key: "other",
                    label: "Other",
                    count: RECENT_NOTES.len(),
                }],
                &[("other", RECENT_NOTES.len())],
            ),
        });
        list = list.child(notes_section("Pinned", Some(PINNED_NOTES.len()), 0.0, t));
        for note in &PINNED_NOTES {
            list = list.child(note_row(
                note.title,
                note.title,
                "You",
                NoteSnippet::Preview(note.preview.to_owned()),
                note.when,
                note.checklist
                    .map(|(done, total)| (u64::from(done), u64::from(total))),
                t,
            ));
        }
        list = list.child(notes_section("Recent", Some(RECENT_NOTES.len()), 8.0, t));
        for note in &RECENT_NOTES {
            list = list.child(note_row(
                note.title,
                note.title,
                "You",
                NoteSnippet::Preview(note.preview.to_owned()),
                note.when,
                note.checklist
                    .map(|(done, total)| (u64::from(done), u64::from(total))),
                t,
            ));
        }
    } else {
        match dock.notes.data() {
            Some(rows) => {
                let now = now_secs();
                let own_id = dock.note_saved.as_deref();
                let in_scope = |note: &NoteRow| {
                    if dock.project_id.is_empty() {
                        note.scope == "global"
                    } else {
                        note.scope != "global"
                            && note.project_id.as_deref() == Some(dock.project_id.as_str())
                    }
                };
                let mut pinned: Vec<_> = rows
                    .iter()
                    .filter(|note| {
                        !note.deleted
                            && Some(note.id.as_str()) != own_id
                            && note.pinned
                            && (in_scope(note) || note.scope == "global")
                    })
                    .collect();
                let mut recent: Vec<_> = rows
                    .iter()
                    .filter(|note| {
                        !note.deleted
                            && Some(note.id.as_str()) != own_id
                            && !note.pinned
                            && in_scope(note)
                    })
                    .collect();
                pinned.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
                recent.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
                // Section counts name every note in the
                // section, not only the rows shown (v1).
                let pinned_count = pinned.len();
                let group_counts: Vec<(&str, usize)> = NOTE_GROUPS
                    .iter()
                    .map(|(key, _)| {
                        (
                            *key,
                            recent.iter().filter(|n| note_group_key(n) == *key).count(),
                        )
                    })
                    .collect();
                let pinned_shown = pinned.len().min(8);
                pinned.truncate(8);
                recent.truncate(50usize.saturating_sub(pinned.len()));
                // v1 groupNotes omits empty categories, so
                // uncategorized alone reads as Recent.
                let groups: Vec<NotesPaneGroup<'_>> = NOTE_GROUPS
                    .iter()
                    .zip(&group_counts)
                    .filter(|(_, (_, count))| *count > 0)
                    .map(|((key, label), (_, count))| NotesPaneGroup {
                        key,
                        label,
                        count: *count,
                    })
                    .collect();
                let shown: Vec<(&str, usize)> = NOTE_GROUPS
                    .iter()
                    .map(|(key, _)| {
                        (
                            *key,
                            recent.iter().filter(|n| note_group_key(n) == *key).count(),
                        )
                    })
                    .collect();
                let scope = if dock.project_id.is_empty() {
                    "Global"
                } else if dock.project_name.is_empty() {
                    "this project"
                } else {
                    &dock.project_name
                };
                spoken = notes_pane_spoken(NotesPane {
                    loaded: true,
                    failed: dock.notes.error().is_some(),
                    scope,
                    sections: &notes_pane_spoken_sections(
                        (pinned_count, pinned_shown),
                        &groups,
                        &shown,
                    ),
                });
                let history_since = dock.notes_history_since.as_deref();
                let row_el = |note: &NoteRow| {
                    let title = if note.title.trim().is_empty() {
                        "Untitled note"
                    } else {
                        &note.title
                    };
                    note_row(
                        &note.id,
                        title,
                        note_author(note),
                        note_snippet(note, history_since),
                        &relative_time(&note.updated_at, now),
                        (note.checklist.1 > 0).then_some(note.checklist),
                        t,
                    )
                };
                let mut lead = true;
                if !pinned.is_empty() {
                    list = list.child(notes_section("Pinned", Some(pinned_count), 0.0, t));
                    lead = false;
                    for note in pinned {
                        list = list.child(row_el(note));
                    }
                }
                // Coordinator history sits under its
                // category; a project with none keeps the
                // single "Recent" run (v1 groupNotes).
                let only_other = recent.iter().all(|n| note_group_key(n) == "other");
                for (key, label_text) in NOTE_GROUPS {
                    let group: Vec<_> =
                        recent.iter().filter(|n| note_group_key(n) == key).collect();
                    if group.is_empty() {
                        continue;
                    }
                    let count = group_counts
                        .iter()
                        .find(|(k, _)| *k == key)
                        .map_or(group.len(), |(_, count)| *count);
                    let label_text = if key == "other" && only_other {
                        "Recent"
                    } else {
                        label_text
                    };
                    list = list.child(notes_section(
                        label_text,
                        Some(count),
                        if lead { 0.0 } else { 8.0 },
                        t,
                    ));
                    lead = false;
                    for note in group {
                        list = list.child(row_el(note));
                    }
                }
            }
            None => {
                if dock.notes.error().is_none() {
                    list = list.child(
                        label("Loading notes\u{2026}", 11.0, 400.0, t.dim(0.6))
                            .key("dock-notes-loading")
                            .pl(14.0)
                            .pt(8.0),
                    );
                }
            }
        }
    }
    list = list.child(
        // pl4: ref centred ink x956-1052, ours sat
        // 2px left of centre (04b022b notes).
        row().h(40.0).pl(4.0).justify_center().child(
            button(
                "dock-all-notes",
                "Show all in Notes",
                t,
                ButtonKind::Ghost,
                |s| {
                    // No Notes page yet (docs/notes-r29.md):
                    // refresh the full list here and say so,
                    // never a dead press.
                    s.dock.queue_notes(Refresh::Force);
                    s.dock.note_notice = Some(
                        "The Notes page is not ported yet; all notes are listed here.".to_owned(),
                    );
                },
            )
            .mt(4.0),
        ),
    );
    let mut pane = col()
        .key("dock-notes")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        // Announcer (v1 role status, aria-live polite,
        // zero-size): keyed by thread plus line so a thread
        // switch remounts it even when counts and scope
        // match (v1 clear-then-fill refill identity; the
        // 50ms fill beat has no render-loop seam here).
        .child(
            el().key(format!(
                "dock-notes-announcer-{}",
                notes_pane_spoken_key(&dock.thread_id, &spoken)
            ))
            .role("status")
            .live_region(LiveRegion::Polite)
            .label(spoken)
            .size(0.0, 0.0),
        )
        .child(
            row()
                .h(36.0)
                .items_center()
                .gap(8.0)
                .pl(14.0)
                .pr(6.0)
                .child(el().size(14.0, 14.0).center().child(
                    el().size(7.0, 7.0).radius(3.5).fill(hue(if t.dark {
                        0x00B0_9DE9
                    } else {
                        0x008C_74CC
                    })),
                ))
                .child(
                    label(project, 14.0, 500.0, t.dim(0.85))
                        .grow(1.0)
                        .shrink()
                        .truncate(),
                )
                .child(icon_btn("dock-new-note", &NOTE_ADD, t, t.dim(0.68), |s| {
                    s.dock.note_new();
                })),
        )
        .child(notes_section("This thread", None, 0.0, t));
    // A saved thread note paints its preview (v1 swaps in the
    // note editor); otherwise the autosaving field.
    let own = if dock.seeded {
        None
    } else {
        dock.notes.data().and_then(|rows| {
            rows.iter()
                .find(|note| note.thread_id.as_deref() == Some(dock.thread_id.as_str()))
        })
    };
    pane = match own {
        // Saved thread note: compact editor in place (v1
        // ThreadNote), loaded by apply() on list settle.
        Some(note)
            if dock
                .note_editor
                .as_ref()
                .is_some_and(|e| e.compact && e.id == note.id) =>
        {
            let Some(editor) = dock.note_editor.as_ref() else {
                return pane.child(list.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0));
            };
            pane.child(
                col().pl(8.0).pr(9.0).pb(16.0).child(
                    col()
                        .min_h(96.0)
                        .px(10.0)
                        .py(8.0)
                        .radius(10.0)
                        .fill(t.wash(0.05))
                        .child(note_editor_view(editor, t)),
                ),
            )
        }
        // pl8/pr9: ref thread-note card x742-1262; px8
        // painted x742-1263 (04b022b notes, r23).
        Some(note) => pane.child(col().pl(8.0).pr(9.0).pb(16.0).child(note_row(
            &note.id,
            if note.title.trim().is_empty() {
                "Thread note"
            } else {
                &note.title
            },
            note_author(note),
            note_snippet(note, dock.notes_history_since.as_deref()),
            &relative_time(&note.updated_at, now_secs()),
            (note.checklist.1 > 0).then_some(note.checklist),
            t,
        ))),
        None => pane.child(
            col().pl(8.0).pr(9.0).pb(16.0).child(
                col()
                    .h(96.0)
                    .px(10.0)
                    .py(8.0)
                    .radius(10.0)
                    .fill(t.wash(0.05))
                    .child(
                        text_input(&dock.note, font(14.0, 400.0).lh(20.0))
                            .key("thread-note-new")
                            .label("Thread note")
                            .color(t.text)
                            .placeholder(
                                "Ideas, reminders, to-dos. Type / for formatting",
                                // 0.27, not 0.31: see note_editor_view (r42).
                                t.dim(0.27),
                            )
                            .on_edit(|s: &mut State| &mut s.dock.note)
                            .grow(1.0),
                    ),
            ),
        ),
    };
    if !dock.seeded {
        if dock.note_saving {
            pane = pane.child(
                label("Saving\u{2026}", 11.0, 400.0, t.dim(0.34))
                    .key("dock-note-saving")
                    .pl(14.0)
                    .pb(4.0),
            );
        }
        if let Some(reason) = &dock.note_error {
            pane = pane.child(error_line(
                "dock-note-problem",
                "save the note",
                reason,
                Retry::Notes,
                t,
            ));
        }
        if let Some(reason) = dock.notes.error() {
            pane = pane.child(error_line(
                "dock-notes-problem",
                "load the notes",
                reason,
                Retry::Notes,
                t,
            ));
        }
    }
    pane.child(list.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
}

// --- dock shell ----------------------------------------------------

/// The dock column: tab strip + active pane, 538 wide, content
/// fill, left hairline, right card radius (v1 DockShell).
pub fn view(
    dock: &Dock,
    follow: &crate::pull_follow::Follow,
    reader: &crate::transcript::ReaderState<'_>,
    t: Tokens,
) -> El {
    let pane = match dock.active {
        None => empty_pane(dock, t),
        Some(Tab::Changes) => changes_pane(dock, t),
        Some(Tab::Diff) => diff_pane(dock, reader, t),
        Some(Tab::Explorer) => explorer_pane(dock, t),
        Some(Tab::File) => editor_pane(dock, reader, t),
        Some(Tab::Links) => links_pane(dock, follow, reader, t),
        Some(Tab::Artifacts) => artifacts_pane(dock, t),
        Some(Tab::Notes) => notes_pane(dock, t),
        Some(Tab::AgentBrowser) => {
            crate::agent_browser::panel(&dock.browser, &dock.thread_id, dock.thread_busy, t)
        }
    };
    let mut shell = col()
        .key("right-dock")
        .w(WIDTH)
        // No h_full: stretch to the card row so the frame
        // row paints under the shell (refs: card bottom
        // y811, frame below; card mb8 cross-axis shrink is
        // a shell-wide residual, not dock-local).
        .min_h(0.0)
        .fill(t.content)
        .corners([0.0, 12.0, 12.0, 0.0])
        .border_sides([0.6, 0.6, 0.6, 0.0], t.card_edge())
        .clip_rounded(12.0)
        .child(tab_strip(dock, t))
        .child(pane);
    if dock.add_open {
        shell = shell.child(add_menu(dock, t));
    }
    if let Some(menu) = tab_menu(dock, t) {
        shell = shell.child(menu);
    }
    shell
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checklist_ring_body_paints_track_and_done_share_arc() {
        // v1 Ring at 4dcaca7: faint track always, arc
        // clockwise from the top for the done share.
        let none = checklist_ring_body(0);
        assert!(none.contains("stroke-opacity=\"0.32\""));
        assert!(!none.contains("<path"));
        // Half done ends at the bottom, small-arc side.
        assert!(checklist_ring_body(100).contains("M12 2.5A9.5 9.5 0 0 1 12.00 21.50"));
        // Seeded 2/3 (step 133) is a large arc ending in
        // the lower-left quadrant.
        assert!(checklist_ring_body(133).contains("0 1 1 3.82 16.84"));
        // Full share splits at the bottom, never collapses.
        assert_eq!(checklist_ring_body(200).matches('A').count(), 2);
    }

    #[test]
    fn button_and_field_fills_match_the_52d4680_previews_refs() {
        // previews refs: dark secondary pill #2c2c2b on
        // the #1b1b1a card (wash 0.075, not 0.05's
        // #272726), disabled #1d1d1d dark / #e8e8e2
        // light (wash 0.036 both), path field #232323
        // dark / wash light like every other dock field.
        let dark = Tokens::of(crate::Mode::Dark);
        let light = Tokens::of(crate::Mode::Light);
        assert_eq!(button_fill(ButtonKind::Secondary, dark), dark.wash(0.075));
        assert_eq!(button_fill(ButtonKind::Secondary, light), light.wash(0.05));
        assert_eq!(button_fill(ButtonKind::Disabled, dark), dark.wash(0.036));
        assert_eq!(button_fill(ButtonKind::Disabled, light), light.wash(0.036));
        // v1 kit Button: a disabled ghost keeps no
        // fill (`rest` is transparent unless filled),
        // so Replace all with no matches paints no
        // pill where the disabled primary does.
        assert_eq!(
            button_fill(ButtonKind::GhostDisabled, dark),
            Color::TRANSPARENT
        );
        assert_eq!(
            button_fill(ButtonKind::GhostDisabled, light),
            Color::TRANSPARENT
        );
        assert_eq!(field_fill(dark), hue(0x0023_2323));
        assert_eq!(field_fill(light), light.wash(0.04));
    }

    #[test]
    fn archive_and_office_files_hold_outside_opens() {
        // v1 previewFiles.test.ts at 3a8730e.
        for path in [
            "bundle.zip",
            "src.tar.gz",
            "notes.DOCX",
            "book.xlsm",
            "deck.pptx",
            "sheet.ods",
            "book.xlsb",
            "template.xltm",
            "letter.dotm",
            "theme.potm",
            "show.ppsx",
            "show.PPSM",
            "data.gz",
            "data.bz2",
            "data.xz",
            "data.zst",
            "app.jar",
            "app.war",
            "app.ear",
            "book.epub",
            "setup.dmg",
            "image.iso",
        ] {
            assert!(!opens_outside_on_open(path), "{path}");
        }
        for path in ["report.pdf", "clip.mp4", "photo.png", "data.csv", "zip"] {
            assert!(opens_outside_on_open(path), "{path}");
        }
        assert_eq!(
            binary_file_note("bundle.zip", 1536),
            (
                "Archive file".to_owned(),
                "1.5 KB. Koko could not list this archive, and nothing in this file has been unpacked."
                    .to_owned(),
            )
        );
        let office = binary_file_note("book.xlsx", 2 * 1024 * 1024);
        assert_eq!(office.0, "Office document");
        assert!(office.1.contains("2 MB"), "{}", office.1);
        assert_eq!(
            binary_file_note("blob.bin", 42),
            (
                "Binary file".to_owned(),
                "Open this file in your editor to view it.".to_owned(),
            )
        );
        assert_eq!(binary_file_note("book.epub", 42).0, "Archive file");
        assert_eq!(binary_file_note("book.xlsb", 42).0, "Office document");
        // v1 previewFiles.test.ts at 4dcaca7: ZIP containers
        // that failed to list vs archives with no listing.
        assert!(
            binary_file_note("app.jar", 42)
                .1
                .contains("could not list this archive")
        );
        for path in [
            "src.tar",
            "bundle.7z",
            "bundle.rar",
            "setup.dmg",
            "image.iso",
            "book.epub",
        ] {
            assert!(
                binary_file_note(path, 42)
                    .1
                    .contains("does not preview archives yet"),
                "{path}"
            );
        }
        assert!(
            binary_file_note("bundle.zip", 3 * 1024u64.pow(4))
                .1
                .contains("3 TB.")
        );
        for path in ["bundle.zip", "app.JAR", "site.war", "app.ear"] {
            assert!(is_zip_container(path), "{path}");
        }
        for path in ["book.docx", "book.epub", "src.tar", "photo.png", "zip"] {
            assert!(!is_zip_container(path), "{path}");
        }
    }

    #[test]
    fn archive_listing_summary_meta_and_middle_truncation() {
        use crate::dock_rpc::{ArchiveEntry, ArchiveListing};
        let entry = |name: &str, size: u64, directory: bool, encrypted: bool| ArchiveEntry {
            name: name.to_owned(),
            size,
            compressed_size: size,
            directory,
            encrypted,
        };
        let listing = ArchiveListing {
            entries: vec![
                entry("docs/", 0, true, false),
                entry("secret.txt", 1536, false, true),
                entry("locked/", 0, true, true),
            ],
            total_entries: 3,
            truncated: false,
        };
        assert_eq!(
            archive_summary(&listing, 2048),
            "3 entries \u{b7} 2 KB \u{b7} nothing has been unpacked"
        );
        assert_eq!(archive_entry_meta(&listing.entries[0]), "");
        assert_eq!(
            archive_entry_meta(&listing.entries[1]),
            "1.5 KB \u{b7} locked"
        );
        assert_eq!(archive_entry_meta(&listing.entries[2]), "locked");
        let capped = ArchiveListing {
            entries: listing.entries,
            total_entries: 1234,
            truncated: true,
        };
        assert_eq!(
            archive_summary(&capped, 2048),
            "Showing first 3 of 1,234 entries \u{b7} 2 KB \u{b7} nothing has been unpacked"
        );
        let single = ArchiveListing {
            entries: vec![entry("only.txt", 1, false, false)],
            total_entries: 1,
            truncated: false,
        };
        assert!(archive_summary(&single, 42).starts_with("1 entry \u{b7} 42 B"));
        // v1 previewFiles.test.ts middleTruncateName cases.
        let path = "documentation/user-guide/advanced-configuration/workspaces-and-folders/deeply-nested-entry-name-for-truncation-check.md";
        let cut = middle_truncate_name(path, 72);
        assert_eq!(cut.chars().count(), 72);
        assert!(cut.starts_with("documentation/user"), "{cut}");
        assert!(
            cut.ends_with("deeply-nested-entry-name-for-truncation-check.md"),
            "{cut}"
        );
        let single_name = middle_truncate_name(
            "a-very-long-single-file-name-without-any-directory-separators-that-keeps-going-past-the-pane-edge-for-the-tooltip-check.txt",
            72,
        );
        assert_eq!(single_name.chars().count(), 72);
        assert!(single_name.ends_with("tooltip-check.txt"), "{single_name}");
        assert_eq!(middle_truncate_name("short.txt", 72), "short.txt");
        // v1 breakablePath: ZWSP after each slash/hyphen,
        // nothing else touched (tooltip label, r85).
        assert_eq!(
            breakable_path("docs/user-guide/file.txt"),
            "docs/\u{200b}user-\u{200b}guide/\u{200b}file.txt"
        );
        assert_eq!(breakable_path("docs/"), "docs/\u{200b}");
        assert_eq!(breakable_path("Unnamed entry"), "Unnamed entry");
        // 1023.5 promotion (v1 fileSizeLabel): just under
        // 1 MB reads 1 MB, never 1024 KB.
        assert_eq!(file_size_label(1_048_064), "1 MB");
        assert_eq!(file_size_label(1_048_063), "1023 KB");
        assert_eq!(file_size_label(1023), "1023 B");
    }

    #[test]
    fn content_search_streams_caps_and_drops_stale_runs() {
        use crate::dock_rpc::{ContentMatch, DockData, DockFetch};
        let hit = |line: u64| ContentMatch {
            path: "src/lib.rs".into(),
            line,
            text: "let needle = 1;".into(),
            match_start: 4,
            match_end: 10,
        };
        let mut dock = live_dock();
        dock.can_text_search = true;
        dock.set_search_text(true);
        dock.file_search = TextEdit::new("needle");
        dock.take_pending();
        // Debounce: the wanted key clears to searching
        // at once, the first batch waits 300ms.
        dock.tick(10.0);
        assert!(dock.content.is_some());
        assert!(dock.take_pending().is_empty());
        dock.tick(10.31);
        let pending = dock.take_pending();
        assert_eq!(pending.len(), 1);
        let DockFetch::ContentSearch { run, cursor, .. } = &pending[0] else {
            panic!("content fetch queued");
        };
        assert!(cursor.is_none());
        let run = *run;
        // A batch with a cursor appends and chains.
        dock.apply(
            &pending[0],
            Ok(DockData::ContentSearch {
                run,
                matches: vec![hit(3)],
                next_cursor: Some("c2".into()),
                skipped_binary: 2,
                skipped_large: 0,
            }),
        );
        let chained = dock.take_pending();
        assert_eq!(chained.len(), 1);
        assert_eq!(
            content_status(dock.content.as_ref()),
            "Searching\u{2026} 1 match \u{b7} Skipped 2 binary"
        );
        // Stop supersedes: the chained batch's answer
        // drops, matches stand, status settles.
        dock.stop_content_search();
        dock.apply(
            &chained[0],
            Ok(DockData::ContentSearch {
                run,
                matches: vec![hit(9)],
                next_cursor: None,
                skipped_binary: 0,
                skipped_large: 0,
            }),
        );
        assert_eq!(dock.content.as_ref().unwrap().matches.len(), 1);
        assert!(dock.content.as_ref().unwrap().done);
        // Cap: 1000 matches with a cursor left settles
        // capped and queues nothing more.
        dock.retry(Retry::ContentSearch);
        let pending = dock.take_pending();
        let DockFetch::ContentSearch { run, .. } = &pending[0] else {
            panic!("retry fetch queued");
        };
        let run = *run;
        dock.apply(
            &pending[0],
            Ok(DockData::ContentSearch {
                run,
                matches: (0..1005).map(hit).collect(),
                next_cursor: Some("more".into()),
                skipped_binary: 0,
                skipped_large: 1,
            }),
        );
        let content = dock.content.as_ref().unwrap();
        assert_eq!(content.matches.len(), CONTENT_MATCH_CAP);
        assert!(content.done && content.capped);
        assert!(dock.take_pending().is_empty());
        assert_eq!(
            content_status(dock.content.as_ref()),
            "Showing first 1000 matches \u{b7} Skipped 1 large"
        );
    }

    #[test]
    fn file_search_results_refresh_on_disk_poll() {
        use crate::dock_rpc::{DockData, DockFetch};
        let mut dock = live_dock();
        dock.choose(Tab::Explorer);
        dock.file_search = TextEdit::new("rs");
        dock.take_pending();
        // Typed search settles after the 200ms debounce.
        dock.tick(0.0);
        dock.tick(0.21);
        let pending = dock.take_pending();
        assert_eq!(pending.len(), 1);
        assert!(matches!(
            pending[0],
            DockFetch::Search { explicit: true, .. }
        ));
        dock.apply(&pending[0], Ok(DockData::Search(vec!["a.rs".into()])));
        // Settled results keep the poll ticking; the
        // timed refresh asks at +10s, not before, and
        // is not explicit (miss window may skip it).
        assert!(dock.needs_tick());
        dock.tick(1.0);
        dock.tick(10.9);
        assert!(dock.take_pending().is_empty());
        dock.tick(11.0);
        let pending = dock.take_pending();
        assert_eq!(pending.len(), 1);
        assert!(matches!(
            pending[0],
            DockFetch::Search {
                explicit: false,
                ..
            }
        ));
        // Same paths: painted state stands as-is.
        dock.apply(&pending[0], Ok(DockData::Search(vec!["a.rs".into()])));
        assert_eq!(
            dock.search.data().map(Vec::as_slice),
            Some(["a.rs".to_owned()].as_slice())
        );
        // A failed refresh keeps the results and raises
        // no error line (v1 catch).
        dock.tick(12.0);
        dock.tick(22.0);
        let pending = dock.take_pending();
        assert_eq!(pending.len(), 1);
        dock.apply(&pending[0], Err("offline".into()));
        assert_eq!(
            dock.search.data().map(Vec::as_slice),
            Some(["a.rs".to_owned()].as_slice())
        );
        assert!(dock.search.error().is_none());
        // Different paths swap in (checkout moved).
        dock.tick(23.0);
        dock.tick(33.0);
        let pending = dock.take_pending();
        assert_eq!(pending.len(), 1);
        dock.apply(&pending[0], Ok(DockData::Search(vec!["b.rs".into()])));
        assert_eq!(
            dock.search.data().map(Vec::as_slice),
            Some(["b.rs".to_owned()].as_slice())
        );
        // Text mode never timed-refreshes file results.
        dock.can_text_search = true;
        dock.set_search_text(true);
        assert!(dock.search_refresh_query().is_none());
    }

    #[test]
    fn repo_filter_and_file_search_spoken_match_v1() {
        // v1 diffRepoFilter.ts: hidden for one repo with
        // no filter; chosen repo stays when it goes clean.
        assert_eq!(diff_repo_options(["a/api"].into_iter(), None), None);
        assert_eq!(
            diff_repo_options(["a/api", "a/web", "a/api", ""].into_iter(), None),
            Some(vec!["a/api".to_owned(), "a/web".to_owned()])
        );
        assert_eq!(
            diff_repo_options(["a/web"].into_iter(), Some("a/api")),
            Some(vec!["a/web".to_owned(), "a/api".to_owned()])
        );
        assert_eq!(
            diff_repo_empty_label(Some("a/api"), 3).as_deref(),
            Some("No changes in api. Other repositories have changes.")
        );
        assert_eq!(diff_repo_empty_label(Some("a/api"), 0), None);
        assert_eq!(diff_repo_empty_label(None, 3), None);
        // v1 fileSearchStatus.ts.
        assert_eq!(file_search_spoken("  ", "", None, false), "");
        assert_eq!(
            file_search_spoken("rs", "r", Some(3), false),
            "Searching files."
        );
        assert_eq!(
            file_search_spoken("rs", "rs", None, false),
            "Searching files."
        );
        assert_eq!(
            file_search_spoken("rs", "rs", Some(0), false),
            "No files match \u{201c}rs\u{201d}."
        );
        assert_eq!(
            file_search_spoken("rs", "rs", Some(1), false),
            "1 file matches \u{201c}rs\u{201d}."
        );
        assert_eq!(
            file_search_spoken("rs", "rs", Some(80), false),
            "Showing 80 files matching \u{201c}rs\u{201d}. More may be available."
        );
        assert_eq!(file_search_spoken("rs", "rs", Some(3), true), "");
        // v1 contentSearchStatus.ts.
        assert_eq!(
            content_search_spoken(false, false, 3, 1, false),
            "Searching."
        );
        assert_eq!(
            content_search_spoken(true, false, 0, 0, false),
            "No matches."
        );
        assert_eq!(
            content_search_spoken(true, false, 1, 1, false),
            "1 match in 1 file."
        );
        assert_eq!(
            content_search_spoken(true, true, 1000, 40, false),
            "Showing first 1000 matches."
        );
        assert_eq!(
            content_search_spoken(true, false, 2, 1, true),
            "Search failed."
        );
        // v1 diffFilesSpoken.ts: browsing All and unready
        // states stay silent; repository/path filters speak.
        assert_eq!(diff_files_spoken(true, 12, 12, None, false), "");
        assert_eq!(diff_files_spoken(false, 0, 0, Some("api"), false), "");
        assert_eq!(
            diff_files_spoken(true, 3, 12, Some("api"), false),
            "3 of 12 files shown in api."
        );
        assert_eq!(
            diff_files_spoken(true, 2, 12, None, true),
            "2 of 12 files shown."
        );
        assert_eq!(
            diff_files_spoken(true, 0, 12, Some("apps/web"), true),
            "0 of 12 files shown in web."
        );
        // v1 DiffPane find count aria-label: silent idle,
        // "Searching." until the last patch lands.
        assert_eq!(find_spoken(false, false, "3 matches"), "");
        assert_eq!(find_spoken(true, true, "3 matches"), "Searching.");
        assert_eq!(find_spoken(true, false, "3 matches"), "3 matches");
        // v1 DiffBaseMenu branchSpoken: browsing silent,
        // query speaks count + page slice, no-match line
        // matches the painted row (no period).
        assert_eq!(base_spoken("", 70, 0), "");
        assert_eq!(base_spoken("  ", 70, 32), "");
        assert_eq!(
            base_spoken(" fix ", 1, 0),
            "1 branch matches \u{201c}fix\u{201d}."
        );
        assert_eq!(
            base_spoken("feat", 70, 32),
            "70 branches match \u{201c}feat\u{201d}. Showing 33 to 64."
        );
        assert_eq!(
            base_spoken("feat", 70, 64),
            "70 branches match \u{201c}feat\u{201d}. Showing 65 to 70."
        );
        assert_eq!(
            base_spoken("zzz", 0, 0),
            "No branches match \u{201c}zzz\u{201d}"
        );
    }

    #[test]
    fn highlight_matches_v1_semantic_classes() {
        let t = Tokens::of(crate::Mode::Light);
        // Field definition coloured, its type plain.
        assert_eq!(highlight("    orders: Orders,", t).len(), 1);
        // pub/fn/handle/&self/event/Result coloured;
        // async and the plain types are not.
        let sig = "pub async fn handle(&self, event: Event) -> Result<Ack, Error> {";
        assert_eq!(highlight(sig, t).len(), 6);
        // let/self/get plus the `=` and `?` operators
        // coloured; await plain.
        let body = "let order = self.orders.get(event.order_id).await?;";
        assert_eq!(highlight(body, t).len(), 5);
    }

    #[test]
    fn editor_spans_offset_each_line_into_the_buffer() {
        let t = Tokens::of(crate::Mode::Dark);
        let text = "// note\npub fn main() {}";
        let spans = editor_spans(text, t);
        // Comment line whole, then pub/fn/main on line 2,
        // every range inside its own line's bytes.
        assert_eq!(spans.len(), 4);
        assert_eq!((spans[0].start, spans[0].end), (0, 7));
        let line2 = u32::try_from(text.find('\n').unwrap() + 1).unwrap();
        assert!(spans[1..].iter().all(|s| s.start >= line2));
        assert_eq!(&text[spans[1].start as usize..spans[1].end as usize], "pub");
        assert!(editor_spans("", t).is_empty());
    }

    #[test]
    fn split_find_lighting_matches_v1() {
        // v1 SplitDiff: trimmed lowercase needle, lit per
        // cell; a blank query lights nothing.
        assert!(find_lit("let Needle = 1;", "needle"));
        assert!(!find_lit("let hay = 1;", "needle"));
        assert!(!find_lit("needle", ""));
    }

    #[test]
    fn changes_filter_matches_path_and_old_path() {
        // v1 f6b138f model test, ported: anywhere,
        // case-insensitive, old paths, blank restores all.
        let local = [
            ("src/Auth/Login.tsx", None),
            ("docs/auth.md", Some("docs/signin.md")),
            ("src/api.ts", None),
        ];
        let paths = |q: &str| {
            filter_files(&local, q, |f| (f.0, f.1))
                .iter()
                .map(|f| f.0)
                .collect::<Vec<_>>()
        };
        assert_eq!(paths("AUTH"), ["src/Auth/Login.tsx", "docs/auth.md"]);
        assert_eq!(paths("signin"), ["docs/auth.md"]);
        assert_eq!(paths("  ").len(), 3);
        assert!(paths("missing").is_empty());
        // Composed name, decomposed query (and back).
        let accented = [("src/caf\u{e9}.ts", None)];
        assert_eq!(
            filter_files(&accented, "cafe\u{301}", |f| (f.0, f.1)).len(),
            1
        );
        let decomposed = [("src/cafe\u{301}.ts", None)];
        assert_eq!(
            filter_files(&decomposed, "caf\u{e9}", |f| (f.0, f.1)).len(),
            1
        );
    }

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
    fn diff_tab_opens_cards_and_loads_patches() {
        // v1 DiffPane mode `all`: Open all lands on the
        // diff tab, hand-written cards open by default
        // (generated collapsed), patches load per open
        // card, a change row focuses its one file, and a
        // line click starts then extends a comment draft.
        let mut dock = comment_dock();
        dock.diff_settings.default_open = true;
        let fetch = DockFetch::Changes {
            thread_id: "t1".into(),
            source: DiffSource::Thread,
            explicit: false,
        };
        let row = |path: &str, generated: bool| ChangeRow {
            path: path.into(),
            old_path: None,
            additions: 1,
            deletions: 1,
            generated,
            binary: false,
            status: "modified".into(),
            repo: None,
        };
        dock.changes_key = Some(("t1".into(), DiffSource::Thread));
        dock.apply(
            &fetch,
            Ok(DockData::Changes(Box::new(ChangesData {
                git: Ok(GitRow::default()),
                files: Ok(vec![row("src/a.ts", false), row("Cargo.lock", true)]),
                base: None,
                turns: Vec::new(),
                range: None,
            }))),
        );
        dock.take_pending();
        dock.open_diff(None);
        assert_eq!(dock.active, Some(Tab::Diff));
        assert_eq!(Tab::Diff.label(&dock), "All changes");
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::DiffPatch {
                thread_id: "t1".into(),
                source: DiffSource::Thread,
                path: "src/a.ts".into(),
            }],
            "only the open hand-written card loads"
        );
        // Expanding the generated card loads its patch.
        dock.toggle_diff_card("Cargo.lock");
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::DiffPatch {
                thread_id: "t1".into(),
                source: DiffSource::Thread,
                path: "Cargo.lock".into(),
            }]
        );
        // Collapse-all closes both; expand-all reopens
        // without refetching loaded patches.
        let patch_fetch = DockFetch::DiffPatch {
            thread_id: "t1".into(),
            source: DiffSource::Thread,
            path: "src/a.ts".into(),
        };
        dock.apply(
            &patch_fetch,
            Ok(DockData::DiffPatch {
                patch: COMMENT_PATCH.into(),
                truncated: Truncated::No,
            }),
        );
        dock.set_all_diff_cards(On::No);
        assert!(!dock.diff_card_open(&row("src/a.ts", false)));
        dock.set_all_diff_cards(On::Yes);
        assert!(dock.diff_card_open(&row("Cargo.lock", true)));
        assert!(dock.take_pending().is_empty(), "loaded patches stand");
        // A failed patch paints its error and retry reloads.
        let lock_fetch = DockFetch::DiffPatch {
            thread_id: "t1".into(),
            source: DiffSource::Thread,
            path: "Cargo.lock".into(),
        };
        dock.apply(&lock_fetch, Err("daemon exploded".into()));
        assert!(matches!(
            dock.diff_view.patches[1].1,
            DiffPatchState::Failed(_)
        ));
        dock.retry_diff_patch("Cargo.lock");
        assert_eq!(dock.take_pending(), vec![lock_fetch]);
        // Focused tab holds one file and labels by basename.
        dock.open_diff(Some("src/a.ts".into()));
        assert_eq!(Tab::Diff.label(&dock), "a.ts");
        assert_eq!(dock.diff_tab_files().len(), 1);
        // Line click starts a draft; second click extends.
        dock.pick_diff_line("src/a.ts", Side::New, 2);
        dock.pick_diff_line("src/a.ts", Side::New, 4);
        let draft = dock.comment_draft.as_ref().expect("draft started");
        assert_eq!(draft.start.text, "2");
        assert_eq!(draft.end.text, "4");
        // Context switch drops the diff tab with the thread.
        dock.set_context("t2", "p2", "Other", "/work/other", Link::Online);
        assert!(!dock.tabs.contains(&Tab::Diff));
        assert!(dock.diff_view.focus.is_none());
    }

    #[test]
    fn diff_cards_load_markdown_and_binary_blobs() {
        // v1 MarkdownDiff/BinaryDiff: an open Markdown
        // card reads its document at the after revision,
        // a binary card both meta sides (added side
        // missing without a fetch), Source stops the
        // preview load, settles land per leg.
        let mut dock = comment_dock();
        dock.diff_settings.default_open = true;
        let row = |path: &str, binary: bool, status: &str| ChangeRow {
            path: path.into(),
            old_path: None,
            additions: 1,
            deletions: 1,
            generated: false,
            binary,
            status: status.into(),
            repo: None,
        };
        dock.changes_key = Some(("t1".into(), DiffSource::Thread));
        dock.apply(
            &DockFetch::Changes {
                thread_id: "t1".into(),
                source: DiffSource::Thread,
                explicit: false,
            },
            Ok(DockData::Changes(Box::new(ChangesData {
                git: Ok(GitRow::default()),
                files: Ok(vec![
                    row("README.md", false, "modified"),
                    row("logo.png", true, "added"),
                    row("data.db", true, "modified"),
                ]),
                base: None,
                turns: Vec::new(),
                range: Some(crate::dock_rpc::DiffRange {
                    from: "aaa".into(),
                    to: "bbb".into(),
                    repos: Vec::new(),
                }),
            }))),
        );
        dock.take_pending();
        dock.open_diff(None);
        let pending = dock.take_pending();
        let blobs: Vec<&DockFetch> = pending
            .iter()
            .filter(|fetch| matches!(fetch, DockFetch::DiffBlob { .. }))
            .collect();
        assert_eq!(blobs.len(), 4, "markdown + added-after + both db sides");
        assert!(blobs.contains(&&DockFetch::DiffBlob {
            thread_id: "t1".into(),
            path: "README.md".into(),
            want: BlobWant::Markdown,
            rev: "bbb".into(),
            blob_path: "README.md".into(),
            repo: None,
        }));
        assert!(
            !blobs.iter().any(|fetch| matches!(
                fetch,
                DockFetch::DiffBlob { path, want: BlobWant::BinaryBefore, .. } if path == "logo.png"
            )),
            "added before side never fetches"
        );
        // Settling the markdown leg readies the preview;
        // Source then Preview does not refetch it.
        let md_fetch = DockFetch::DiffBlob {
            thread_id: "t1".into(),
            path: "README.md".into(),
            want: BlobWant::Markdown,
            rev: "bbb".into(),
            blob_path: "README.md".into(),
            repo: None,
        };
        dock.apply(
            &md_fetch,
            Ok(DockData::DiffBlob {
                want: BlobWant::Markdown,
                outcome: BlobOutcome::Markdown(Some("# Hi".into())),
            }),
        );
        assert!(matches!(
            dock.diff_view.blobs[0].card,
            BlobCard::Markdown(BlobLoad::Ready(_))
        ));
        dock.set_markdown_source("README.md", On::Yes);
        dock.set_markdown_source("README.md", On::No);
        assert!(dock.take_pending().is_empty(), "loaded preview stands");
        // Binary sides settle independently; hex toggles.
        let db_before = DockFetch::DiffBlob {
            thread_id: "t1".into(),
            path: "data.db".into(),
            want: BlobWant::BinaryBefore,
            rev: "aaa".into(),
            blob_path: "data.db".into(),
            repo: None,
        };
        dock.apply(
            &db_before,
            Ok(DockData::DiffBlob {
                want: BlobWant::BinaryBefore,
                outcome: BlobOutcome::Binary(BlobSide::Meta {
                    label: "SQLite database".into(),
                    size: 1000,
                    oid: Some("abcdef123".into()),
                    header_hex: "53514c".into(),
                }),
            }),
        );
        dock.toggle_binary_hex("data.db");
        let entry = dock
            .diff_view
            .blobs
            .iter()
            .find(|entry| entry.path == "data.db")
            .expect("db entry");
        assert!(matches!(
            &entry.card,
            BlobCard::Binary {
                before: Some(BlobSide::Meta { size: 1000, .. }),
                after: None,
                show_hex: true,
            }
        ));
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
        dock.expanded.retain(|p| p != "src");
        assert!(!tree_visible(&dock, "src/payments/webhook.rs", 2));
        assert!(tree_visible(&dock, "Cargo.toml", 0));
    }

    #[test]
    fn explorer_tree_keyboard_matches_v1() {
        // Seeded files scene, docs/tests folded: docs,
        // src, payments, mod/retry/webhook.rs, lib/main/
        // orders.rs, tests, Cargo.lock/toml, README.md.
        let mut dock = Dock::seeded("files");
        assert_eq!(dock.tree_entries().len(), 13);
        assert_eq!(dock.tree_entries()[0].name, "docs");
        let key = |dock: &mut Dock, key: Key| dock.tree_key(&key, Mods::default());
        // Down/Up clamp at the ends; Home/End jump.
        assert_eq!(key(&mut dock, Key::Up), Some(0));
        assert_eq!(key(&mut dock, Key::Down), Some(1));
        assert_eq!(key(&mut dock, Key::End), Some(12));
        assert_eq!(key(&mut dock, Key::Down), Some(12));
        assert_eq!(key(&mut dock, Key::Home), Some(0));
        // Page moves v1's fallback page of 9 rows.
        assert_eq!(key(&mut dock, Key::PageDown), Some(9));
        assert_eq!(key(&mut dock, Key::PageUp), Some(0));
        // Right opens the folded docs, Right again steps
        // in; Left from the child returns to the parent,
        // Left again folds it.
        assert_eq!(key(&mut dock, Key::Right), Some(0));
        assert!(dock.expanded.contains(&"docs".to_owned()));
        assert_eq!(dock.tree_entries().len(), 14);
        assert_eq!(key(&mut dock, Key::Right), Some(1));
        assert_eq!(key(&mut dock, Key::Left), Some(0));
        assert_eq!(key(&mut dock, Key::Left), Some(0));
        assert!(!dock.expanded.contains(&"docs".to_owned()));
        assert_eq!(key(&mut dock, Key::Right), Some(0));
        // Typeahead: "re" lands on retry.rs; repeating
        // one character cycles through its matches.
        assert_eq!(key(&mut dock, Key::Text("r".into())), Some(1));
        assert_eq!(key(&mut dock, Key::Text("e".into())), Some(5));
        assert_eq!(dock.tree_entries()[5].name, "retry.rs");
        dock.tree_typeahead.clear();
        dock.tree_typeahead_at = None;
        assert_eq!(key(&mut dock, Key::Text("c".into())), Some(11));
        assert_eq!(key(&mut dock, Key::Text("c".into())), Some(12));
        assert_eq!(key(&mut dock, Key::Text("c".into())), Some(11));
        // Enter on a directory toggles it; Enter on the
        // seeded webhook opens the file tab.
        assert_eq!(key(&mut dock, Key::Home), Some(0));
        assert_eq!(key(&mut dock, Key::Enter), Some(0));
        assert!(!dock.expanded.contains(&"docs".to_owned()));
        dock.tree_focus = 5;
        assert_eq!(dock.tree_entries()[5].name, "webhook.rs");
        assert_eq!(key(&mut dock, Key::Enter), Some(5));
        assert_eq!(dock.active, Some(Tab::File));
        // Cmd/Ctrl/Alt keys are not the tree's.
        let cmd = Mods {
            cmd: true,
            ..Mods::default()
        };
        assert_eq!(dock.tree_key(&Key::Down, cmd), None);
        // Live: Enter on a file opens a kept tab (not
        // the click preview); an error row retries.
        let mut live = live_dock();
        live.listings.insert(
            String::new(),
            Load::Ready(vec![
                EntryRow {
                    name: "a.rs".into(),
                    path: "a.rs".into(),
                    is_dir: false,
                },
                EntryRow {
                    name: "gone".into(),
                    path: "gone".into(),
                    is_dir: true,
                },
            ]),
        );
        live.expanded.push("gone".into());
        live.listings
            .insert("gone".into(), Load::Failed("nope".into(), None));
        assert_eq!(live.tree_entries().len(), 3);
        assert_eq!(live.tree_entries()[2].kind, TreeKind::State { retry: true });
        live.take_pending();
        assert_eq!(key(&mut live, Key::Enter), Some(0));
        assert_eq!(live.file_path, "a.rs");
        assert!(live.preview_file.is_none(), "kept tab, not preview");
        live.tree_focus = 2;
        assert_eq!(key(&mut live, Key::Text(" ".into())), Some(2));
        assert!(
            live.take_pending()
                .iter()
                .any(|fetch| matches!(fetch, DockFetch::Tree { path, .. } if path == "gone")),
            "error row Space retries its folder"
        );
    }

    fn live_dock() -> Dock {
        let mut dock = Dock::default();
        dock.set_context("t1", "p1", "Live", "/work/app", Link::Online);
        dock.toggle();
        dock
    }

    #[test]
    fn link_row_press_opens_detail_and_issues_page() {
        let mut dock = live_dock();
        dock.take_pending();
        let snapshot = LinkDetail {
            issue: false,
            number: 7,
            title: "Retry".into(),
            url: "https://x/pull/7".into(),
            repo: Some("member".into()),
            author: "ana".into(),
            head: "feat".into(),
            base: "main".into(),
            reason: "Needs review".into(),
            additions: Some(3),
            deletions: Some(1),
            labels: Vec::new(),
            assignees: Vec::new(),
            milestone: String::new(),
            linked: Vec::new(),
            state: String::new(),
            state_reason: String::new(),
        };
        dock.open_link_detail(snapshot.clone());
        let fetch = DockFetch::PullDetail {
            project_id: "p1".into(),
            number: 7,
            repo: Some("member".into()),
        };
        let timeline = DockFetch::PullTimeline {
            project_id: "p1".into(),
            number: 7,
            repo: Some("member".into()),
            page: 1,
            cursor: None,
        };
        assert_eq!(dock.take_pending(), vec![fetch.clone(), timeline]);
        assert!(dock.pr_detail.loading());
        assert!(dock.pr_timeline.loading());
        // A settle for another PR never paints here.
        dock.apply(
            &DockFetch::PullDetail {
                project_id: "p1".into(),
                number: 8,
                repo: None,
            },
            Ok(DockData::PullDetail(Box::new(PrDetail {
                title: "Other".into(),
                ..PrDetail::default()
            }))),
        );
        assert!(dock.pr_detail.data().is_none());
        dock.apply(
            &fetch,
            Ok(DockData::PullDetail(Box::new(PrDetail {
                title: "Retry".into(),
                state: "OPEN".into(),
                ..PrDetail::default()
            }))),
        );
        assert_eq!(
            dock.pr_detail.data().map(|d| d.state.as_str()),
            Some("OPEN")
        );
        // Kind/state pick closes the detail; an issue
        // reads `github.issue.detail` (v1 `useIssue`).
        dock.links_pick(Some(1), None);
        assert!(dock.links_detail.is_none());
        dock.take_pending();
        dock.open_link_detail(LinkDetail {
            issue: true,
            ..snapshot
        });
        let issue_fetch = DockFetch::IssueDetail {
            project_id: "p1".into(),
            number: 7,
            repo: Some("member".into()),
        };
        assert_eq!(dock.take_pending(), vec![issue_fetch.clone()]);
        assert!(dock.issue_detail.loading());
        // A settle for another issue never paints here.
        dock.apply(
            &DockFetch::IssueDetail {
                project_id: "p1".into(),
                number: 8,
                repo: None,
            },
            Ok(DockData::IssueDetail(Box::new(
                crate::dock_rpc::IssueDetail {
                    issue: crate::dock_rpc::IssueRow {
                        number: 8,
                        title: "Other".into(),
                        url: String::new(),
                        repo: None,
                        author: String::new(),
                        labels: Vec::new(),
                        assignees: Vec::new(),
                        milestone: String::new(),
                        linked: Vec::new(),
                        state: String::new(),
                        state_reason: String::new(),
                    },
                    body: String::new(),
                    comments: Vec::new(),
                    comment_count: 0,
                    pull_requests: Vec::new(),
                },
            ))),
        );
        assert!(dock.issue_detail.data().is_none());
        dock.apply(&issue_fetch, Err("nope".into()));
        assert_eq!(dock.issue_detail.error(), Some("nope"));
        dock.close_link_detail();
        assert!(dock.issue_detail.data().is_none());
        // Issues paging: Show more asks at the loaded
        // count and appends; no has_more, no fetch.
        dock.links_kind = 1;
        dock.links_key = Some(("p1".into(), LinksKind::Issues, "open".into()));
        let issue = |number: u64| crate::dock_rpc::IssueRow {
            number,
            title: format!("i{number}"),
            url: String::new(),
            repo: None,
            author: String::new(),
            labels: Vec::new(),
            assignees: Vec::new(),
            milestone: String::new(),
            linked: Vec::new(),
            state: String::new(),
            state_reason: String::new(),
        };
        dock.links = Load::Ready(LinksData {
            issues: vec![issue(1), issue(2)],
            has_more: true,
            ..LinksData::default()
        });
        dock.queue_links_more();
        let page = DockFetch::Links {
            project_id: "p1".into(),
            kind: LinksKind::Issues,
            state: "open".into(),
            offset: 2,
        };
        assert_eq!(dock.take_pending(), vec![page.clone()]);
        dock.apply(
            &page,
            Ok(DockData::Links(LinksData {
                issues: vec![issue(2), issue(3)],
                has_more: false,
                ..LinksData::default()
            })),
        );
        let loaded = dock.links.data().expect("issues loaded");
        assert_eq!(
            loaded.issues.iter().map(|i| i.number).collect::<Vec<_>>(),
            [1, 2, 3]
        );
        dock.queue_links_more();
        assert!(dock.take_pending().is_empty());
    }

    #[test]
    fn pr_reports_list_once_per_head_and_toggle() {
        use crate::dock_rpc::{ReportArtifact, ReportFile, ReportsAnswer};
        let mut dock = live_dock();
        dock.take_pending();
        dock.open_link_detail(LinkDetail {
            issue: false,
            number: 7,
            title: "Retry".into(),
            url: String::new(),
            repo: None,
            author: String::new(),
            head: String::new(),
            base: String::new(),
            reason: String::new(),
            additions: None,
            deletions: None,
            labels: Vec::new(),
            assignees: Vec::new(),
            milestone: String::new(),
            linked: Vec::new(),
            state: String::new(),
            state_reason: String::new(),
        });
        dock.take_pending();
        let detail_fetch = DockFetch::PullDetail {
            project_id: "p1".into(),
            number: 7,
            repo: None,
        };
        let landed = |dock: &mut Dock, head: &str| {
            dock.apply(
                &detail_fetch,
                Ok(DockData::PullDetail(Box::new(PrDetail {
                    state: "OPEN".into(),
                    head_sha: head.into(),
                    ..PrDetail::default()
                }))),
            );
        };
        landed(&mut dock, "abc123");
        let list = DockFetch::PullReports {
            project_id: "p1".into(),
            repo: None,
            head_sha: "abc123".into(),
            artifact_id: 0,
        };
        assert_eq!(dock.take_pending(), vec![list.clone()]);
        // Same head again: never re-listed (v1 effect key).
        landed(&mut dock, "abc123");
        assert!(dock.take_pending().is_empty());
        let artifact = |id: u64, expired: bool| ReportArtifact {
            id,
            name: format!("report-{id}"),
            size_bytes: 812,
            run_id: 1,
            expired,
        };
        dock.apply(
            &list,
            Ok(DockData::PullReports(ReportsAnswer {
                artifacts: vec![artifact(9, false), artifact(10, true)],
                files: Vec::new(),
            })),
        );
        // Expired never opens; opening reads once, busy
        // blocks the other row, held files never re-read.
        dock.toggle_pr_report(10);
        assert!(dock.take_pending().is_empty());
        dock.toggle_pr_report(9);
        let read = DockFetch::PullReports {
            project_id: "p1".into(),
            repo: None,
            head_sha: "abc123".into(),
            artifact_id: 9,
        };
        assert_eq!(dock.take_pending(), vec![read.clone()]);
        dock.toggle_pr_report(9);
        dock.toggle_pr_report(9);
        assert!(dock.take_pending().is_empty(), "busy blocks re-toggle read");
        dock.apply(&read, Err("download refused".into()));
        let reports = dock.pr_reports.as_ref().expect("reports held");
        assert_eq!(reports.error.as_ref().map(|(id, _)| *id), Some(9));
        assert!(reports.busy_id.is_none());
        dock.load_pr_report(9);
        assert_eq!(dock.take_pending(), vec![read.clone()]);
        dock.apply(
            &read,
            Ok(DockData::PullReports(ReportsAnswer {
                artifacts: Vec::new(),
                files: vec![ReportFile {
                    path: "coverage.md".into(),
                    kind: "markdown".into(),
                    size_bytes: 12,
                    content: "# Coverage".into(),
                    too_large: false,
                }],
            })),
        );
        dock.toggle_pr_report(9);
        dock.toggle_pr_report(9);
        assert!(
            dock.take_pending().is_empty(),
            "held files paint, no re-read"
        );
        dock.toggle_pr_report_file("coverage.md");
        assert_eq!(
            dock.pr_reports
                .as_ref()
                .and_then(|r| r.open_path.as_deref()),
            Some("coverage.md")
        );
        // A moved head resets the section and re-lists; a
        // failed list paints no section, not an error.
        landed(&mut dock, "def456");
        let relist = DockFetch::PullReports {
            project_id: "p1".into(),
            repo: None,
            head_sha: "def456".into(),
            artifact_id: 0,
        };
        assert_eq!(dock.take_pending(), vec![relist.clone()]);
        dock.apply(&relist, Err("gone".into()));
        assert_eq!(
            dock.pr_reports
                .as_ref()
                .and_then(|r| r.artifacts.as_ref().map(Vec::len)),
            Some(0)
        );
        dock.close_link_detail();
        assert!(dock.pr_reports.is_none());
    }

    #[test]
    fn pr_comment_box_draft_send_and_failure_follow_v1() {
        // v1 CommentBox + drafts.ts: draft kept per pull
        // request across close/open, send posts trimmed
        // words as an optimistic pending row and clears
        // box + draft, failure drops the row and returns
        // the words.
        let mut dock = live_dock();
        dock.take_pending();
        let detail = LinkDetail {
            issue: false,
            number: 7,
            title: "Retry".into(),
            url: String::new(),
            repo: None,
            author: String::new(),
            head: String::new(),
            base: String::new(),
            reason: String::new(),
            additions: None,
            deletions: None,
            labels: Vec::new(),
            assignees: Vec::new(),
            milestone: String::new(),
            linked: Vec::new(),
            state: String::new(),
            state_reason: String::new(),
        };
        dock.open_link_detail(detail.clone());
        dock.take_pending();
        // No head loaded yet: send is a no-op.
        dock.pr_comment = TextEdit::new("  ship it  ");
        dock.send_pr_comment();
        assert!(dock.take_pending().is_empty());
        // Draft survives close/open (v1 readDraft).
        dock.close_link_detail();
        assert_eq!(
            dock.pr_comment_drafts,
            [("pr:p1/:7".to_owned(), "  ship it  ".to_owned())]
        );
        dock.open_link_detail(detail);
        dock.take_pending();
        assert_eq!(dock.pr_comment.text, "  ship it  ");
        dock.apply(
            &DockFetch::PullDetail {
                project_id: "p1".into(),
                number: 7,
                repo: None,
            },
            Ok(DockData::PullDetail(Box::new(PrDetail {
                state: "OPEN".into(),
                head_sha: "abc123".into(),
                ..PrDetail::default()
            }))),
        );
        dock.take_pending();
        dock.pr_timeline = Load::Ready(PrTimeline::default());
        dock.send_pr_comment();
        let post = DockFetch::PullComment {
            project_id: "p1".into(),
            number: 7,
            repo: None,
            head_sha: "abc123".into(),
            body: "ship it".into(),
            pending_id: "pending:1".into(),
        };
        assert_eq!(dock.take_pending(), vec![post.clone()]);
        assert!(dock.pr_comment.text.is_empty());
        assert!(dock.pr_comment_drafts.is_empty(), "send drops the draft");
        let held = dock.pr_timeline.data().expect("timeline held");
        assert_eq!(held.events.len(), 1);
        assert_eq!(held.events[0].id, "pending:1");
        assert_eq!(held.events[0].author, "You");
        assert_eq!(held.events[0].body, "ship it");
        // Failure: row drops, words return, error shows.
        dock.apply(&post, Err("signed out".into()));
        assert!(dock.pr_timeline.data().expect("held").events.is_empty());
        assert_eq!(dock.pr_comment.text, "ship it");
        assert_eq!(dock.pr_comment_error.as_deref(), Some("signed out"));
        // Empty draft never posts.
        dock.pr_comment = TextEdit::new("   ");
        dock.send_pr_comment();
        assert!(dock.take_pending().is_empty());
    }

    #[test]
    fn pr_title_rename_check_optimistic_and_rollback_follow_v1() {
        // v1 model.test rename arm + Heading Title +
        // useReview.rename.
        assert_eq!(
            check_title("  Fix the thing  ", 256, "pull request"),
            Ok("Fix the thing".to_owned())
        );
        assert!(check_title(&"\u{e9}".repeat(256), 256, "pull request").is_ok());
        assert_eq!(
            check_title("   ", 256, "pull request"),
            Err("Write a title before saving.".to_owned())
        );
        assert!(check_title("two\nlines", 256, "pull request").is_err());
        assert_eq!(
            check_title(&"\u{e9}".repeat(257), 256, "pull request"),
            Err("Keep the pull request title to 256 characters or fewer.".to_owned())
        );
        assert!(check_title(&"x".repeat(256), 255, "merge request").is_err());
        assert_eq!(title_limit("https://github.com/acme/api/pull/1"), 256);
        assert_eq!(
            title_limit("https://gitlab.com/acme/api/-/merge_requests/1"),
            255
        );
        assert_eq!(
            title_limit("https://bitbucket.org/acme/api/pull-requests/1"),
            255
        );
        assert_eq!(action_failure("Error: no access"), "no access.");
        assert_eq!(action_failure("Already done!"), "Already done!");

        let mut dock = live_dock();
        dock.take_pending();
        dock.open_link_detail(LinkDetail {
            issue: false,
            number: 7,
            title: "Retry".into(),
            url: "https://github.com/acme/api/pull/7".into(),
            repo: None,
            author: String::new(),
            head: String::new(),
            base: String::new(),
            reason: String::new(),
            additions: None,
            deletions: None,
            labels: Vec::new(),
            assignees: Vec::new(),
            milestone: String::new(),
            linked: Vec::new(),
            state: String::new(),
            state_reason: String::new(),
        });
        dock.take_pending();
        let detail_fetch = DockFetch::PullDetail {
            project_id: "p1".into(),
            number: 7,
            repo: None,
        };
        // Read-only viewer: no edit begins.
        dock.apply(
            &detail_fetch,
            Ok(DockData::PullDetail(Box::new(PrDetail {
                title: "Retry".into(),
                url: "https://github.com/acme/api/pull/7".into(),
                ..PrDetail::default()
            }))),
        );
        dock.take_pending();
        dock.begin_pr_title_rename();
        assert!(dock.pr_title_edit.is_none());
        // Permitted: draft starts from the fetched title.
        dock.apply(
            &detail_fetch,
            Ok(DockData::PullDetail(Box::new(PrDetail {
                title: "Retry".into(),
                url: "https://github.com/acme/api/pull/7".into(),
                can_rename: true,
                ..PrDetail::default()
            }))),
        );
        dock.take_pending();
        dock.begin_pr_title_rename();
        let edit = dock.pr_title_edit.as_ref().expect("editing");
        assert_eq!(edit.edit.text, "Retry");
        // Refused save keeps the field open, no request.
        dock.pr_title_edit.as_mut().expect("editing").edit = TextEdit::new("  ");
        dock.save_pr_title_rename();
        assert_eq!(
            dock.pr_title_edit
                .as_ref()
                .and_then(|edit| edit.field_error.as_deref()),
            Some("Write a title before saving.")
        );
        assert!(dock.take_pending().is_empty());
        // Unchanged closes with no request.
        dock.pr_title_edit.as_mut().expect("editing").edit = TextEdit::new(" Retry ");
        dock.save_pr_title_rename();
        assert!(dock.pr_title_edit.is_none());
        assert!(dock.take_pending().is_empty());
        // Changed shows at once and posts the rename.
        dock.begin_pr_title_rename();
        dock.pr_title_edit.as_mut().expect("editing").edit = TextEdit::new("  Retry harder  ");
        dock.save_pr_title_rename();
        let rename = DockFetch::PullRename {
            project_id: "p1".into(),
            number: 7,
            repo: None,
            title: "Retry harder".into(),
            previous: "Retry".into(),
        };
        assert_eq!(dock.take_pending(), vec![rename.clone()]);
        assert_eq!(
            dock.pr_detail.data().map(|fetched| fetched.title.as_str()),
            Some("Retry harder")
        );
        assert_eq!(
            dock.links_detail.as_ref().map(|open| open.title.as_str()),
            Some("Retry harder")
        );
        // A second rename in flight is refused.
        dock.begin_pr_title_rename();
        dock.pr_title_edit.as_mut().expect("editing").edit = TextEdit::new("Again");
        dock.save_pr_title_rename();
        assert!(dock.take_pending().is_empty());
        assert_eq!(
            dock.pr_detail.data().map(|fetched| fetched.title.as_str()),
            Some("Retry harder")
        );
        // Refusal rolls back and names the reason.
        dock.apply(&rename, Err("Error: title locked".into()));
        assert!(!dock.pr_rename_busy);
        assert_eq!(
            dock.pr_detail.data().map(|fetched| fetched.title.as_str()),
            Some("Retry")
        );
        assert_eq!(dock.pr_rename_error.as_deref(), Some("Error: title locked"));
        // Accept refetches the detail.
        dock.begin_pr_title_rename();
        assert_eq!(
            dock.pr_rename_dismissed.as_deref(),
            Some("Error: title locked")
        );
        dock.pr_title_edit.as_mut().expect("editing").edit = TextEdit::new("Retry harder");
        dock.save_pr_title_rename();
        assert_eq!(dock.take_pending(), vec![rename.clone()]);
        dock.apply(&rename, Ok(DockData::PullRename));
        assert!(!dock.pr_rename_busy);
        assert_eq!(dock.take_pending(), vec![detail_fetch]);
        // Escape cancels with no request.
        dock.begin_pr_title_rename();
        dock.cancel_pr_title_rename();
        assert!(dock.pr_title_edit.is_none());
        assert!(dock.take_pending().is_empty());
    }

    #[test]
    fn timeline_filters_and_collapses_pushes() {
        // v1 timeline/model.ts: filter first (force pushes
        // ride Commits), then same-author commit runs
        // collapse; counts exclude force pushes and All is
        // comments + reviews + commits.
        let event = |id: &str, kind: &str, author: &str| TimelineEvent {
            id: id.into(),
            kind: kind.into(),
            author: author.into(),
            ..TimelineEvent::default()
        };
        let events = vec![
            event("1", "comment", "ana"),
            event("2", "commit", "ana"),
            event("3", "commit", "ana"),
            event("4", "commit", "bo"),
            event("5", "force_push", "ana"),
            event("6", "review", "bo"),
            event("7", "merged", "ana"),
        ];
        assert_eq!(timeline_filter_counts(&events, None), [5, 1, 1, 3]);
        // The detail's totals cover unloaded events and
        // win over what is held (v1 `filterCounts`).
        let totals = TimelineCounts {
            comments: 9,
            reviews: 2,
            commits: 14,
        };
        assert_eq!(
            timeline_filter_counts(&events, Some(totals)),
            [25, 9, 2, 14]
        );
        let all = timeline_items(&events, TimelineFilter::All);
        assert_eq!(all.len(), 6);
        match &all[1] {
            TimelineItem::Push { author, commits } => {
                assert_eq!(*author, "ana");
                assert_eq!(commits.len(), 2);
            }
            TimelineItem::Event(_) => panic!("ana commits collapse"),
        }
        // Filtering first joins commits a comment separated.
        let commits = timeline_items(&events, TimelineFilter::Commits);
        assert_eq!(commits.len(), 3);
        assert!(matches!(&commits[2], TimelineItem::Event(e) if e.kind == "force_push"));
        assert_eq!(timeline_items(&events, TimelineFilter::Comments).len(), 1);
        assert_eq!(timeline_items(&events, TimelineFilter::Reviews).len(), 1);
        // Chips paint before the first page settles:
        // bare with neither totals nor loaded events,
        // counted from totals alone while loading, and
        // from held events once anything has loaded
        // (v1 Segmented count condition).
        assert_eq!(
            timeline_chip_texts(&[], None),
            ["All", "Comments", "Reviews", "Commits"]
        );
        assert_eq!(
            timeline_chip_texts(&[], Some(totals)),
            ["All 25", "Comments 9", "Reviews 2", "Commits 14"]
        );
        assert_eq!(
            timeline_chip_texts(&events, None),
            ["All 5", "Comments 1", "Reviews 1", "Commits 3"]
        );
        // Inline overflow (v1 TimelineRow): only the
        // unshown remainder is named, singular at one.
        assert_eq!(inline_more_text(None, 0), None);
        assert_eq!(inline_more_text(Some(2), 2), None);
        assert_eq!(
            inline_more_text(Some(3), 2).as_deref(),
            Some("and 1 more inline comment on GitHub")
        );
        assert_eq!(
            inline_more_text(Some(25), 20).as_deref(),
            Some("and 5 more inline comments on GitHub")
        );
    }

    #[test]
    fn timeline_body_clamp_and_cap_host_follow_v1() {
        // v1 `Body`: 16 lines paint whole, the 17th
        // clamps to the first 16 behind Show more.
        let sixteen = (1..=16)
            .map(|n| format!("line {n}"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(timeline_body_preview(&sixteen), None);
        let tall = format!("{sixteen}\nline 17");
        assert_eq!(timeline_body_preview(&tall).as_deref(), Some(&*sixteen));
        // v1 `withoutFootnotes`: definitions (with
        // continuations) and references go, fenced and
        // inline code keep theirs, a space before
        // punctuation goes with its reference.
        assert_eq!(
            without_footnotes("plain text"),
            "plain text",
            "no footnotes, unchanged"
        );
        assert_eq!(
            without_footnotes("see this [^1].\n\n[^1]: the note\n    more note\n\nafter"),
            "see this.\n\nafter"
        );
        assert_eq!(
            without_footnotes("`[^1]` stays\n\n```\n[^2]: fenced\n```"),
            "`[^1]` stays\n\n```\n[^2]: fenced\n```"
        );
        assert_eq!(without_footnotes("> quoted [^a]\n> [^a]: def"), "> quoted ");
        // A footnote definition inside the clamped range
        // leaves the preview; the expanded body is the
        // original (paint chooses by expanded state).
        let noted = format!("intro [^1]\n{sixteen}\n[^1]: note");
        let preview = timeline_body_preview(&noted).expect("tall body clamps");
        // v1 keeps the space before a removed reference
        // (only space-before-punctuation goes, as in the
        // quoted case above), so "intro " keeps its space.
        assert!(preview.starts_with("intro \nline 1"), "{preview}");
        assert!(!preview.contains("[^1]"), "{preview}");
        // Host word (v1 Timeline footer + client
        // `isGitLabMergeRequest`).
        assert_eq!(pr_host_word("https://github.com/o/r/pull/7"), "GitHub");
        assert_eq!(
            pr_host_word("https://gitlab.com/o/r/-/merge_requests/7"),
            "GitLab"
        );
        assert_eq!(
            pr_host_word("https://gitlab.example.com/o/r/-/merge_requests/7/"),
            "GitLab"
        );
        assert_eq!(
            pr_host_word("https://bitbucket.org/o/r/pull-requests/7"),
            "Bitbucket"
        );
        assert!(!is_gitlab_merge_request(
            "https://gitlab.com/o/r/-/issues/7"
        ));
        assert!(!is_gitlab_merge_request("not a url"));
        // Request noun (v1 Timeline `requestName` +
        // `describe`): GitLab headlines and empty text
        // read "merge request", other hosts keep "pull
        // request".
        assert_eq!(
            pr_request_name("https://gitlab.com/o/r/-/merge_requests/7"),
            "merge request"
        );
        assert_eq!(
            pr_request_name("https://github.com/o/r/pull/7"),
            "pull request"
        );
        assert_eq!(pr_request_name(""), "pull request");
        for (kind, id, want) in [
            ("ready_for_review", "opened:7", "opened this merge request"),
            (
                "ready_for_review",
                "e1",
                "marked this merge request as ready for review",
            ),
            (
                "converted_to_draft",
                "e2",
                "converted this merge request to a draft",
            ),
            ("merged", "e3", "merged this merge request"),
            ("closed", "e4", "closed this merge request"),
            ("reopened", "e5", "reopened this merge request"),
        ] {
            let event = TimelineEvent {
                id: id.into(),
                kind: kind.into(),
                ..TimelineEvent::default()
            };
            assert_eq!(event.headline("merge request"), want);
        }
        // Avatar disc (v1 `Avatar` letter arm +
        // `avatarHue`): first letter uppercased, empty
        // login letterless, hue hashed h = h*31 + unit
        // mod 360 over UTF-16 units (the pal_hue port).
        assert_eq!(avatar_letter("ana"), "A");
        assert_eq!(avatar_letter("bo"), "B");
        assert_eq!(avatar_letter(""), "");
        assert_eq!(crate::pals_ui::pal_hue("ana", None), 244);
        assert_eq!(crate::pals_ui::pal_hue("", None), 0);
        // State pill (v1 `StatePill`): draft wins the
        // word, open green, merged purple, else
        // secondary; no state, no pill.
        let state = |state: &str, draft: bool| PrDetail {
            state: state.to_owned(),
            draft,
            ..PrDetail::default()
        };
        assert_eq!(pr_state_word(&state("OPEN", false)), Some(("Open", 0)));
        assert_eq!(pr_state_word(&state("OPEN", true)), Some(("Draft", 2)));
        assert_eq!(pr_state_word(&state("MERGED", false)), Some(("Merged", 1)));
        assert_eq!(pr_state_word(&state("CLOSED", false)), Some(("Closed", 2)));
        assert_eq!(pr_state_word(&state("", false)), None);
        // Issue pill (v1 `stateWord`): not closed is
        // Open, NOT_PLANNED its own muted word, any
        // other close Closed in the link tone.
        assert_eq!(issue_state_word("OPEN", ""), Some(("Open", 0)));
        assert_eq!(issue_state_word("CLOSED", "COMPLETED"), Some(("Closed", 1)));
        assert_eq!(
            issue_state_word("CLOSED", "NOT_PLANNED"),
            Some(("Not planned", 2))
        );
        assert_eq!(issue_state_word("", ""), None);
        // Expanded state toggles per event and resets
        // with the detail (v1 `Body` local state).
        let mut dock = live_dock();
        dock.toggle_pr_timeline_body("e1");
        dock.toggle_pr_timeline_body("e2");
        dock.toggle_pr_timeline_body("e1");
        assert_eq!(dock.pr_timeline_expanded, ["e2"]);
        dock.close_link_detail();
        assert!(dock.pr_timeline_expanded.is_empty());
    }

    #[test]
    fn pr_view_restores_filter_and_inline_per_pull_request() {
        // v1 viewState.ts: filter + inline survive close
        // and reopen per PR; other saved fields round-trip
        // normalized; the store keeps the newest 80.
        let dir = std::env::temp_dir().join(format!("koko-rune-pr-views-{}", std::process::id()));
        let path = dir.join("device-prefs.json");
        let detail = |number: u64| LinkDetail {
            issue: false,
            number,
            title: "Retry".into(),
            url: String::new(),
            repo: Some("member".into()),
            author: "ana".into(),
            head: String::new(),
            base: String::new(),
            reason: String::new(),
            additions: None,
            deletions: None,
            labels: Vec::new(),
            assignees: Vec::new(),
            milestone: String::new(),
            linked: Vec::new(),
            state: String::new(),
            state_reason: String::new(),
        };
        let mut dock = live_dock();
        dock.load_pr_views_from(path.clone());
        dock.open_link_detail(detail(7));
        assert_eq!(dock.pr_timeline_filter, TimelineFilter::All);
        assert!(dock.pr_timeline_inline);
        dock.set_pr_timeline_filter(TimelineFilter::Reviews);
        dock.toggle_pr_timeline_inline();
        dock.close_link_detail();
        // Another PR starts on the defaults; #7 restores.
        dock.open_link_detail(detail(8));
        assert_eq!(dock.pr_timeline_filter, TimelineFilter::All);
        assert!(dock.pr_timeline_inline);
        dock.open_link_detail(detail(7));
        assert_eq!(dock.pr_timeline_filter, TimelineFilter::Reviews);
        assert!(!dock.pr_timeline_inline);
        // The file holds the full normalized view under
        // the v1 dock key, siblings preserved on save.
        let saved: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).expect("prefs written"))
                .expect("prefs parse");
        let view = &saved["pulls.views"]["koko.dock.links.t1.p1.member:7"];
        assert_eq!(view["filter"], "reviews");
        assert_eq!(view["inline"], false);
        assert_eq!(view["section"], "summary");
        assert_eq!(view["lines"], 600);
        // Malformed saved values read as defaults (v1
        // readView), unknown filter as All (Timeline).
        let bad = pr_view_normalized(Some(&serde_json::json!({
            "section": "nope", "filePage": 0, "lines": 12,
            "filter": "bogus", "inline": "yes",
            "timelinePages": 999,
            "scroll": { "timeline:all": [3, 1.5], "bad": [-1, 0] }
        })));
        assert_eq!(bad["section"], "summary");
        assert_eq!(bad["filePage"], 1);
        assert_eq!(bad["lines"], 600);
        assert_eq!(bad["timelinePages"], 300);
        assert_eq!(bad["scroll"]["timeline:all"][0], 3);
        assert!(bad["scroll"].get("bad").is_none());
        // LRU: touching #7 moves it newest; past 80 the
        // oldest drops.
        for number in 100..185 {
            dock.open_link_detail(detail(number));
            dock.set_pr_timeline_filter(TimelineFilter::Comments);
        }
        assert_eq!(dock.pr_views.len(), 80);
        assert!(!dock.pr_views.contains_key("koko.dock.links.t1.p1.member:7"));
        drop(std::fs::remove_dir_all(dir));
    }

    #[test]
    fn pr_timeline_pages_at_cursor_and_drops_stale() {
        use crate::dock_rpc::TimelineEvent;
        let mut dock = live_dock();
        dock.take_pending();
        dock.open_link_detail(LinkDetail {
            issue: false,
            number: 7,
            title: "Retry".into(),
            url: String::new(),
            repo: None,
            author: "ana".into(),
            head: String::new(),
            base: String::new(),
            reason: String::new(),
            additions: None,
            deletions: None,
            labels: Vec::new(),
            assignees: Vec::new(),
            milestone: String::new(),
            linked: Vec::new(),
            state: String::new(),
            state_reason: String::new(),
        });
        dock.take_pending();
        let event = |id: &str| TimelineEvent {
            id: id.into(),
            kind: "comment".into(),
            author: "bo".into(),
            ..TimelineEvent::default()
        };
        let first = DockFetch::PullTimeline {
            project_id: "p1".into(),
            number: 7,
            repo: None,
            page: 1,
            cursor: None,
        };
        // A settle for another PR never paints here.
        dock.apply(
            &DockFetch::PullTimeline {
                project_id: "p1".into(),
                number: 8,
                repo: None,
                page: 1,
                cursor: None,
            },
            Ok(DockData::PullTimeline(PrTimeline {
                events: vec![event("x")],
                page: 1,
                ..PrTimeline::default()
            })),
        );
        assert!(dock.pr_timeline.data().is_none());
        dock.apply(
            &first,
            Ok(DockData::PullTimeline(PrTimeline {
                events: vec![event("a"), event("b")],
                next_cursor: Some("page-2".into()),
                has_more: true,
                page: 1,
            })),
        );
        dock.queue_pr_timeline_more();
        let second = DockFetch::PullTimeline {
            project_id: "p1".into(),
            number: 7,
            repo: None,
            page: 2,
            cursor: Some("page-2".into()),
        };
        assert_eq!(dock.take_pending(), vec![second.clone()]);
        // In flight: Load more sends nothing twice.
        dock.queue_pr_timeline_more();
        assert!(dock.take_pending().is_empty());
        dock.apply(
            &second,
            Ok(DockData::PullTimeline(PrTimeline {
                events: vec![event("b"), event("c")],
                next_cursor: None,
                has_more: false,
                page: 2,
            })),
        );
        let held = dock.pr_timeline.data().expect("timeline held");
        assert_eq!(
            held.events
                .iter()
                .map(|e| e.id.as_str())
                .collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
        assert!(!held.has_more);
        dock.queue_pr_timeline_more();
        assert!(dock.take_pending().is_empty());
        dock.close_link_detail();
        assert!(dock.pr_timeline.data().is_none());
    }

    #[test]
    fn pr_timeline_pages_restore_save_and_stop_on_error() {
        // v1 Timeline + useTimeline: the saved page
        // extent rebuilds itself page by page on open,
        // a deeper manual extent saves, an error stops
        // the rebuild until Retry, another PR wants 1.
        let mut dock = live_dock();
        dock.pr_views.insert(
            "koko.dock.links.t1.p1.member:7".into(),
            serde_json::json!({ "timelinePages": 3 }),
        );
        let detail = |number: u64| LinkDetail {
            issue: false,
            number,
            title: "Retry".into(),
            url: String::new(),
            repo: Some("member".into()),
            author: "ana".into(),
            head: String::new(),
            base: String::new(),
            reason: String::new(),
            additions: None,
            deletions: None,
            labels: Vec::new(),
            assignees: Vec::new(),
            milestone: String::new(),
            linked: Vec::new(),
            state: String::new(),
            state_reason: String::new(),
        };
        let fetch = |page: u64, cursor: Option<&str>| DockFetch::PullTimeline {
            project_id: "p1".into(),
            number: 7,
            repo: Some("member".into()),
            page,
            cursor: cursor.map(str::to_owned),
        };
        let settle = |dock: &mut Dock, page: u64, has_more: bool| {
            dock.apply(
                &fetch(page, (page > 1).then_some("next")),
                Ok(DockData::PullTimeline(PrTimeline {
                    events: Vec::new(),
                    next_cursor: has_more.then(|| "next".to_owned()),
                    has_more,
                    page,
                })),
            );
        };
        dock.open_link_detail(detail(7));
        assert_eq!(dock.pr_timeline_pages_wanted, 3);
        dock.take_pending();
        settle(&mut dock, 1, true);
        assert_eq!(dock.take_pending(), vec![fetch(2, Some("next"))]);
        settle(&mut dock, 2, true);
        assert_eq!(dock.take_pending(), vec![fetch(3, Some("next"))]);
        // Wanted extent reached: no fourth page queues,
        // and the saved extent has not shrunk or grown.
        settle(&mut dock, 3, true);
        assert!(dock.take_pending().is_empty());
        let saved =
            |dock: &Dock| dock.pr_views["koko.dock.links.t1.p1.member:7"]["timelinePages"].clone();
        assert_eq!(saved(&dock), 3);
        // Manual Load more past it saves the new extent.
        dock.queue_pr_timeline_more();
        assert_eq!(dock.take_pending(), vec![fetch(4, Some("next"))]);
        settle(&mut dock, 4, true);
        assert_eq!(saved(&dock), 4);
        // Reopen wants 4; an error mid-rebuild stops it,
        // Retry resumes at the cursor and it continues.
        dock.close_link_detail();
        assert_eq!(dock.pr_timeline_pages_wanted, 1);
        dock.open_link_detail(detail(7));
        assert_eq!(dock.pr_timeline_pages_wanted, 4);
        dock.take_pending();
        settle(&mut dock, 1, true);
        assert_eq!(dock.take_pending(), vec![fetch(2, Some("next"))]);
        dock.apply(&fetch(2, Some("next")), Err("offline".into()));
        assert!(dock.take_pending().is_empty());
        dock.retry(Retry::PullTimeline);
        assert_eq!(dock.take_pending(), vec![fetch(2, Some("next"))]);
        settle(&mut dock, 2, false);
        assert!(dock.take_pending().is_empty());
        // Another PR never inherits the extent.
        dock.open_link_detail(detail(8));
        assert_eq!(dock.pr_timeline_pages_wanted, 1);
    }

    #[test]
    fn pr_timeline_remembered_reopen_expiry_and_cap() {
        // v1 `useTimeline` `remembered`: a settled
        // non-empty timeline reopens from the 30s cache
        // with no page-1 read (a hit short of the wanted
        // extent still rebuilds), expiry refetches, an
        // empty timeline is never held, past 8 the
        // oldest drops.
        use crate::dock_rpc::TimelineEvent;
        let mut dock = live_dock();
        dock.take_pending();
        let detail = |number: u64| LinkDetail {
            issue: false,
            number,
            title: "Retry".into(),
            url: String::new(),
            repo: Some("member".into()),
            author: "ana".into(),
            head: String::new(),
            base: String::new(),
            reason: String::new(),
            additions: None,
            deletions: None,
            labels: Vec::new(),
            assignees: Vec::new(),
            milestone: String::new(),
            linked: Vec::new(),
            state: String::new(),
            state_reason: String::new(),
        };
        let fetch = |page: u64, cursor: Option<&str>| DockFetch::PullTimeline {
            project_id: "p1".into(),
            number: 7,
            repo: Some("member".into()),
            page,
            cursor: cursor.map(str::to_owned),
        };
        let detail_fetch = DockFetch::PullDetail {
            project_id: "p1".into(),
            number: 7,
            repo: Some("member".into()),
        };
        let event = |id: &str| TimelineEvent {
            id: id.into(),
            kind: "comment".into(),
            author: "bo".into(),
            ..TimelineEvent::default()
        };
        dock.open_link_detail(detail(7));
        assert_eq!(
            dock.take_pending(),
            vec![detail_fetch.clone(), fetch(1, None)]
        );
        dock.apply(
            &fetch(1, None),
            Ok(DockData::PullTimeline(PrTimeline {
                events: vec![event("a")],
                next_cursor: Some("next".into()),
                has_more: true,
                page: 1,
            })),
        );
        // Reopen inside the window: cache paints, only
        // the detail read queues.
        dock.close_link_detail();
        dock.open_link_detail(detail(7));
        assert_eq!(dock.take_pending(), vec![detail_fetch.clone()]);
        assert_eq!(dock.pr_timeline.data().map(|t| t.page), Some(1));
        // A hit short of the wanted extent rebuilds on.
        dock.pr_views.insert(
            "koko.dock.links.t1.p1.member:7".into(),
            serde_json::json!({ "timelinePages": 2 }),
        );
        dock.close_link_detail();
        dock.open_link_detail(detail(7));
        assert_eq!(
            dock.take_pending(),
            vec![detail_fetch.clone(), fetch(2, Some("next"))]
        );
        dock.apply(
            &fetch(2, Some("next")),
            Ok(DockData::PullTimeline(PrTimeline {
                events: vec![event("b")],
                next_cursor: None,
                has_more: false,
                page: 2,
            })),
        );
        // An error settle keeps the remembered extent.
        dock.apply(&fetch(2, Some("next")), Err("offline".into()));
        dock.close_link_detail();
        dock.open_link_detail(detail(7));
        assert_eq!(dock.take_pending(), vec![detail_fetch.clone()]);
        assert_eq!(dock.pr_timeline.data().map(|t| t.page), Some(2));
        // Past 30s the entry is dead: page 1 refetches.
        dock.pr_timeline_remembered[0].2 =
            std::time::Instant::now() - std::time::Duration::from_secs(1);
        dock.close_link_detail();
        dock.open_link_detail(detail(7));
        assert_eq!(dock.take_pending(), vec![detail_fetch, fetch(1, None)]);
        assert!(dock.pr_timeline.data().is_none());
        // Empty never remembers; the cap drops oldest.
        dock.remember_pr_timeline("empty".into(), &PrTimeline::default());
        assert!(dock.remembered_pr_timeline("empty").is_none());
        for n in 0..9 {
            dock.remember_pr_timeline(
                format!("p{n}"),
                &PrTimeline {
                    events: vec![event("x")],
                    page: 1,
                    ..PrTimeline::default()
                },
            );
        }
        assert_eq!(dock.pr_timeline_remembered.len(), 8);
        assert!(dock.remembered_pr_timeline("p0").is_none());
        assert!(dock.remembered_pr_timeline("p8").is_some());
    }

    #[test]
    fn artifact_publish_queues_behind_a_busy_thread() {
        // v1 Artifacts `publish`: a running or
        // approval-waiting thread takes the capability
        // check via `queue.add`, an idle one via
        // `threads.send`; a second press while one is in
        // flight sends nothing.
        let mut dock = live_dock();
        dock.take_pending();
        dock.thread_busy = true;
        dock.artifact_publish("artifacts/report.html".into(), None);
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::Publish {
                thread_id: "t1".into(),
                path: "artifacts/report.html".into(),
                url: None,
                running: true,
            }]
        );
        dock.artifact_publish("artifacts/report.html".into(), None);
        assert!(dock.take_pending().is_empty(), "busy hold");
        let fetch = DockFetch::Publish {
            thread_id: "t1".into(),
            path: "artifacts/report.html".into(),
            url: None,
            running: true,
        };
        dock.apply(
            &fetch,
            Ok(DockData::Notice(
                "Publishing capability check queued.".into(),
            )),
        );
        assert_eq!(
            dock.artifacts_notice.as_deref(),
            Some("Publishing capability check queued.")
        );
        dock.thread_busy = false;
        dock.artifact_publish(
            "artifacts/report.html".into(),
            Some("https://claude.ai/artifacts/report".into()),
        );
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::Publish {
                thread_id: "t1".into(),
                path: "artifacts/report.html".into(),
                url: Some("https://claude.ai/artifacts/report".into()),
                running: false,
            }]
        );
    }

    #[test]
    fn artifact_preview_names_fallback_and_opens_browser() {
        // No webview substrate: Preview records its origin
        // (footer names the static fallback) and the
        // browser verb queues the source `file://` URL.
        let mut dock = live_dock();
        dock.take_pending();
        dock.artifact_preview_open("artifacts/my report#.html".into());
        assert_eq!(dock.file_path, "artifacts/my report#.html");
        assert!(dock.file_preview, "html opens in Preview");
        dock.artifact_open_in_browser();
        assert_eq!(
            dock.open_url_pending.as_deref(),
            Some("file:///work/app/artifacts/my%20report%23.html")
        );
        // A different open file is not the artifact: the
        // fallback verb queues nothing for it.
        dock.open_url_pending = None;
        dock.open_file("src/main.rs".into());
        dock.artifact_open_in_browser();
        assert_eq!(dock.open_url_pending, None);
        // URL spelling: Windows drive, absolute passthrough,
        // relative with no root refused.
        assert_eq!(
            artifact_browser_url(r"C:\work\app", r"artifacts\a b.html").as_deref(),
            Some("file:///C:/work/app/artifacts/a%20b.html")
        );
        assert_eq!(
            artifact_browser_url("", "/tmp/a.html").as_deref(),
            Some("file:///tmp/a.html")
        );
        assert_eq!(artifact_browser_url("", "artifacts/a.html"), None);
    }

    #[test]
    fn artifacts_announcer_line_follows_v1_states() {
        // v1 ArtifactsPane: silent until the first list
        // settles; a failed first load stays silent (the
        // error line speaks); refresh / Load-earlier over
        // rows says Loading; then the count, with the
        // earlier-available tail while a cursor remains.
        let row = |seq| ArtifactRow {
            seq,
            title: format!("Artifact {seq}"),
            path: None,
            url: None,
            status: ArtifactStatus::Completed,
        };
        let mut dock = Dock::default();
        assert_eq!(artifacts_announcer_line(&dock), "");
        dock.artifacts = Load::Failed("offline".into(), None);
        assert_eq!(artifacts_announcer_line(&dock), "");
        dock.artifacts = Load::Ready(Vec::new());
        assert_eq!(artifacts_announcer_line(&dock), ARTIFACTS_EMPTY_TEXT);
        dock.artifacts = Load::Ready(vec![row(1)]);
        dock.artifacts_next = Some(1);
        assert_eq!(
            artifacts_announcer_line(&dock),
            "1 artifact shown. Earlier artifacts are available."
        );
        dock.artifacts_busy = true;
        assert_eq!(artifacts_announcer_line(&dock), "Loading artifacts.");
        dock.artifacts_busy = false;
        dock.artifacts = Load::Loading(Some(vec![row(1), row(2)]));
        assert_eq!(artifacts_announcer_line(&dock), "Loading artifacts.");
        // Seeded scenes speak the two painted cards.
        assert_eq!(
            artifacts_announcer_line(&Dock::seeded("previews")),
            "2 artifacts shown."
        );
    }

    const COMMENT_PATCH: &str = "diff --git a/src/a.ts b/src/a.ts\n--- a/src/a.ts\n+++ b/src/a.ts\n@@ -1,4 +1,4 @@\n const a = 1\n-const b = 2\n+const b = 3\n const c = 4\n const d = 5\n";

    fn comment_dock() -> Dock {
        // Never read or write the real saved queue in tests.
        let mut dock = Dock {
            comments_loaded: true,
            ..Dock::default()
        };
        dock.set_context("t1", "p1", "Live", "/work/app", Link::Online);
        dock.toggle();
        dock.choose(Tab::Changes);
        let _ = dock.take_pending();
        dock
    }

    #[test]
    fn comment_start_loads_patch_then_queues_and_sends() {
        let mut dock = comment_dock();
        // Comment button: patch loads first, editor opens on
        // the first changed line when it settles.
        dock.start_comment("src/a.ts");
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::CommentPatch {
                thread_id: "t1".into(),
                source: DiffSource::Thread,
                path: "src/a.ts".into(),
            }]
        );
        dock.apply(
            &DockFetch::CommentPatch {
                thread_id: "t1".into(),
                source: DiffSource::Thread,
                path: "src/a.ts".into(),
            },
            Ok(DockData::CommentPatch {
                patch: COMMENT_PATCH.into(),
                truncated: Truncated::No,
            }),
        );
        let draft = dock.comment_draft.as_ref().expect("editor open");
        assert_eq!(draft.side, Side::Old, "first changed line is the removal");
        assert_eq!(draft.start.text, "2");
        // Widen to the added line on the new side and queue.
        let draft = dock.comment_draft.as_mut().expect("editor open");
        draft.side = Side::New;
        draft.start = TextEdit::new("2");
        draft.end = TextEdit::new("3");
        draft.text = TextEdit::new("why 3?");
        dock.submit_comment();
        assert!(dock.comment_draft.is_none());
        assert_eq!(
            dock.notice.as_deref(),
            Some("Comment queued on src/a.ts:2-3")
        );
        assert_eq!(dock.queued_comments().len(), 1);
        assert_eq!(dock.queued_comments()[0].source, "thread");
        // Send to composer: serialized block, queue cleared.
        let (text, count) = dock.take_comments_text().expect("queued text");
        assert_eq!(count, 1);
        assert!(
            text.contains("Review comment on `src/a.ts#L2-L3` (lines 2-3):"),
            "{text}"
        );
        assert!(text.contains("+const b = 3"), "{text}");
        assert!(dock.queued_comments().is_empty());
        assert!(dock.take_comments_text().is_none());
    }

    #[test]
    fn turn_comment_rechecks_stale_against_thread_patch() {
        let mut dock = comment_dock();
        // A turn-anchored all-added comment, as queued earlier.
        assert!(dock.comment_queue.queue(
            "t1",
            DiffComment {
                id: "c1".into(),
                path: "src/a.ts".into(),
                side: Side::New,
                start_line: 2,
                end_line: 2,
                quoted: diff_comments::quote_range(
                    COMMENT_PATCH,
                    "src/a.ts",
                    Side::New,
                    2,
                    2,
                    diff_comments::MAX_QUOTED_LINES,
                ),
                truncated: None,
                text: "why 3?".into(),
                stale: false,
                source: "turn:old".into(),
            },
        ));
        // The recheck load is queued once per refresh.
        dock.queue_comment_rechecks();
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::CommentPatch {
                thread_id: "t1".into(),
                source: DiffSource::Thread,
                path: "src/a.ts".into(),
            }]
        );
        // A later turn changed the line: stale on settle, and
        // no second recheck queues for the same refresh.
        dock.apply(
            &DockFetch::CommentPatch {
                thread_id: "t1".into(),
                source: DiffSource::Thread,
                path: "src/a.ts".into(),
            },
            Ok(DockData::CommentPatch {
                patch: COMMENT_PATCH.replace("const b = 3", "const b = 30"),
                truncated: Truncated::No,
            }),
        );
        assert!(dock.queued_comments()[0].stale);
        dock.queue_comment_rechecks();
        assert!(dock.take_pending().is_empty());
    }

    #[test]
    fn truncated_patch_never_revalidates_or_rechecks() {
        let mut dock = comment_dock();
        assert!(dock.comment_queue.queue(
            "t1",
            DiffComment {
                id: "c1".into(),
                path: "src/a.ts".into(),
                side: Side::New,
                start_line: 2,
                end_line: 2,
                quoted: diff_comments::quote_range(
                    COMMENT_PATCH,
                    "src/a.ts",
                    Side::New,
                    2,
                    2,
                    diff_comments::MAX_QUOTED_LINES,
                ),
                truncated: None,
                text: "why 3?".into(),
                stale: false,
                source: "turn:old".into(),
            },
        ));
        dock.apply(
            &DockFetch::CommentPatch {
                thread_id: "t1".into(),
                source: DiffSource::Thread,
                path: "src/a.ts".into(),
            },
            Ok(DockData::CommentPatch {
                patch: String::new(),
                truncated: Truncated::Yes,
            }),
        );
        assert!(!dock.queued_comments()[0].stale, "truncated proves nothing");
    }

    #[test]
    fn branch_source_asks_candidates_once_and_pick_rediffs() {
        let mut dock = live_dock();
        dock.choose(Tab::Changes);
        let _ = dock.take_pending();
        // Branch source: automatic diff + one candidates ask.
        dock.pick_source(Source::Branch);
        assert_eq!(
            dock.take_pending(),
            vec![
                DockFetch::Changes {
                    thread_id: "t1".into(),
                    source: DiffSource::Branch { base: None },
                    explicit: false,
                },
                DockFetch::Branches {
                    project_id: "p1".into()
                },
            ]
        );
        // A failed ask is silent; it is not re-asked.
        dock.apply(
            &DockFetch::Branches {
                project_id: "p1".into(),
            },
            Err("no git".into()),
        );
        dock.pick_source(Source::Thread);
        dock.pick_source(Source::Branch);
        assert!(
            !dock
                .take_pending()
                .iter()
                .any(|f| matches!(f, DockFetch::Branches { .. })),
            "candidates asked once per project"
        );
        // Candidates land; picking one re-diffs against it
        // and the caption names it; Automatic returns.
        dock.apply(
            &DockFetch::Branches {
                project_id: "p1".into(),
            },
            Ok(DockData::Branches(vec![
                BranchRow {
                    name: "main".into(),
                    is_current: true,
                },
                BranchRow {
                    name: "release/1".into(),
                    is_current: false,
                },
            ])),
        );
        dock.base_picker.base_menu = true;
        dock.pick_base(Some("release/1".into()));
        assert!(!dock.base_picker.base_menu);
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::Changes {
                thread_id: "t1".into(),
                source: DiffSource::Branch {
                    base: Some("release/1".into())
                },
                explicit: false,
            }]
        );
        assert!(Source::Branch.label(&dock).contains("release/1"));
        // Same pick again: no re-diff. Automatic: re-diff.
        dock.pick_base(Some("release/1".into()));
        assert!(dock.take_pending().is_empty());
        dock.pick_base(None);
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::Changes {
                thread_id: "t1".into(),
                source: DiffSource::Branch { base: None },
                explicit: false,
            }]
        );
        // Another project's candidates never land here.
        dock.apply(
            &DockFetch::Branches {
                project_id: "other".into(),
            },
            Ok(DockData::Branches(vec![])),
        );
        assert_eq!(dock.base_picker.bases.len(), 2);
    }

    #[test]
    fn onboarding_diff_default_writes_device_store() {
        let mut dock = live_dock();
        // Seeded + no path: picks stay in memory, the
        // real device prefs are never read or written.
        dock.seeded = true;
        dock.diff_settings_path = None;
        dock.set_diff_layout_default(crate::settings::On::Yes);
        assert!(dock.diff_settings.layout_split);
        // Sibling choices survive the layout-only pick.
        dock.set_diff_settings(DiffSettings {
            word_diff: true,
            ..dock.diff_settings
        });
        dock.set_diff_layout_default(crate::settings::On::No);
        assert!(!dock.diff_settings.layout_split);
        assert!(dock.diff_settings.word_diff);
    }

    #[test]
    fn diff_display_layout_and_copy_patch_wire_like_v1() {
        let mut dock = live_dock();
        // Never write the real device prefs in tests.
        dock.diff_settings_path = None;
        dock.choose(Tab::Changes);
        let _ = dock.take_pending();
        // Layout pick: optimistic check + threads.update
        // fetch carrying the rollback choice.
        dock.diff_display_open = true;
        dock.choose_diff_layout(Some("split".into()));
        assert!(!dock.diff_display_open);
        assert_eq!(dock.diff_layout_choice.as_deref(), Some("split"));
        let fetch = DockFetch::DiffLayout {
            thread_id: "t1".into(),
            layout: Some("split".into()),
            prev: None,
        };
        assert_eq!(dock.take_pending(), vec![fetch.clone()]);
        // Refused write rolls the checked row back + names it.
        dock.apply(&fetch, Err("daemon said no".into()));
        assert_eq!(dock.diff_layout_choice, None);
        assert!(
            dock.notice
                .as_deref()
                .is_some_and(|n| n.contains("remember the diff layout")),
            "{:?}",
            dock.notice
        );
        // Device settings pick applies in memory here
        // (no prefs path in tests, nothing written).
        dock.set_diff_settings(DiffSettings {
            hide_whitespace: true,
            ..dock.diff_settings
        });
        assert!(dock.diff_settings.hide_whitespace);
        // Copy patch queues the whole-source load once;
        // a truncated answer refuses with v1's reason and
        // never touches the clipboard.
        dock.copy_patch();
        assert!(dock.diff_copying);
        let fetch = DockFetch::CopyPatch {
            thread_id: "t1".into(),
            source: DiffSource::Thread,
        };
        assert_eq!(dock.take_pending(), vec![fetch.clone()]);
        dock.apply(
            &fetch,
            Ok(DockData::CopyPatch {
                patch: "diff".into(),
                truncated: Truncated::Yes,
                binary: Vec::new(),
                files: 1,
            }),
        );
        assert!(!dock.diff_copying);
        assert_eq!(
            dock.notice.as_deref(),
            Some("This diff is too large to copy in full, so no patch was copied.")
        );
    }

    #[test]
    fn batch_selection_queues_one_write_and_clears() {
        use crate::dock_rpc::{ChangeRow, ChangesData, DockData, DockFetch, GitRow};

        let mut dock = live_dock();
        dock.choose(Tab::Changes);
        dock.pick_source(Source::Uncommitted);
        let _ = dock.take_pending();
        let fetch = DockFetch::Changes {
            thread_id: "t1".into(),
            source: DiffSource::Uncommitted,
            explicit: false,
        };
        let file = |path: &str| ChangeRow {
            path: path.into(),
            old_path: None,
            additions: 1,
            deletions: 0,
            generated: false,
            binary: false,
            status: "modified".into(),
            repo: None,
        };
        dock.apply(
            &fetch,
            Ok(DockData::Changes(Box::new(ChangesData {
                git: Ok(GitRow {
                    is_git: true,
                    branch: Some("main".into()),
                    dirty_files: 3,
                    ..GitRow::default()
                }),
                files: Ok(vec![file("a.txt"), file("b.txt"), file("c.txt")]),
                base: None,
                turns: Vec::new(),
                range: None,
            }))),
        );
        // Cmd-click a, Shift-click c: range of three.
        dock.click_change("a.txt", SelectionClick::Toggle);
        dock.click_change("c.txt", SelectionClick::Range);
        assert_eq!(dock.selected_paths, ["a.txt", "b.txt", "c.txt"]);
        // One daemon call carries every path.
        dock.act_on_files(FileVerb::Stage, dock.selected_paths.clone());
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::GitFiles {
                thread_id: "t1".into(),
                verb: FileVerb::Stage,
                paths: vec!["a.txt".into(), "b.txt".into(), "c.txt".into()],
            }]
        );
        // A second write while one runs names the hold.
        dock.act_on_files(FileVerb::Discard, vec!["a.txt".into()]);
        assert_eq!(
            dock.notice.as_deref(),
            Some("Stage is running in this repository.")
        );
        // Settle clears selection + confirming, refreshes.
        dock.confirming_batch_discard = true;
        dock.apply(
            &DockFetch::GitFiles {
                thread_id: "t1".into(),
                verb: FileVerb::Stage,
                paths: vec!["a.txt".into()],
            },
            Ok(DockData::Notice("Staged 3 files".into())),
        );
        assert!(dock.selected_paths.is_empty());
        assert!(!dock.confirming_batch_discard);
        assert_eq!(dock.notice.as_deref(), Some("Staged 3 files"));
        // Source change clears a fresh selection.
        dock.click_change("a.txt", SelectionClick::Plain);
        dock.pick_source(Source::Staged);
        assert!(dock.selected_paths.is_empty());
    }

    #[test]
    fn hunk_stage_queues_fragment_and_settles() {
        // v1 actOnHunk: uncommitted stages, staged
        // unstages, one daemon call carries the fragment;
        // busy is a silent no-op; settle notices and
        // refreshes (which clears loaded card patches).
        let mut dock = live_dock();
        dock.choose(Tab::Diff);
        dock.pick_source(Source::Uncommitted);
        let _ = dock.take_pending();
        assert_eq!(dock.hunk_verb(), Some(FileVerb::Stage));
        let fragment = crate::dock_rpc::hunk_patch(COMMENT_PATCH, 0).expect("fragment");
        dock.act_on_hunk(
            FileVerb::Stage,
            "src/a.ts".into(),
            fragment.clone(),
            "hunk 1".into(),
            HunkPick::Whole,
        );
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::GitHunk {
                thread_id: "t1".into(),
                verb: FileVerb::Stage,
                path: "src/a.ts".into(),
                patch: fragment.clone(),
                what: "hunk 1".into(),
                line_pick: false,
            }]
        );
        // Second hunk while one runs: nothing queued.
        dock.act_on_hunk(
            FileVerb::Stage,
            "src/a.ts".into(),
            fragment,
            "hunk 1".into(),
            HunkPick::Whole,
        );
        assert!(dock.take_pending().is_empty());
        dock.apply(
            &DockFetch::GitHunk {
                thread_id: "t1".into(),
                verb: FileVerb::Stage,
                path: "src/a.ts".into(),
                patch: String::new(),
                what: "hunk 1".into(),
                line_pick: false,
            },
            Ok(DockData::Notice("Staged hunk 1 in src/a.ts".into())),
        );
        assert_eq!(dock.notice.as_deref(), Some("Staged hunk 1 in src/a.ts"));
        assert!(dock.file_busy.is_none());
        let _ = dock.take_pending();
        dock.pick_source(Source::Staged);
        assert_eq!(dock.hunk_verb(), Some(FileVerb::Unstage));
        dock.pick_source(Source::Branch);
        assert_eq!(dock.hunk_verb(), None);
    }

    #[test]
    fn picked_lines_row_gates_on_staging_pick() {
        // v1 line staging (#109): the row mounts only
        // where staging applies to a stageable file with
        // an unfiltered, untruncated patch and a pick on
        // that file; the fragment queues through the same
        // GitHunk write as a whole hunk.
        let mut dock = live_dock();
        dock.choose(Tab::Diff);
        dock.pick_source(Source::Uncommitted);
        let _ = dock.take_pending();
        let file = ChangeRow {
            path: "src/a.ts".into(),
            old_path: None,
            additions: 1,
            deletions: 1,
            generated: false,
            binary: false,
            status: "modified".into(),
            repo: None,
        };
        let t = Tokens::of(crate::Mode::Light);
        // No pick yet: no row.
        assert!(picked_lines_row(&dock, &file, COMMENT_PATCH, Truncated::No, t).is_none());
        dock.pick_diff_line("src/a.ts", Side::New, 2);
        assert!(picked_lines_row(&dock, &file, COMMENT_PATCH, Truncated::No, t).is_some());
        // Truncated / whitespace-filtered patches refuse.
        assert!(picked_lines_row(&dock, &file, COMMENT_PATCH, Truncated::Yes, t).is_none());
        dock.diff_settings.hide_whitespace = true;
        assert!(picked_lines_row(&dock, &file, COMMENT_PATCH, Truncated::No, t).is_none());
        dock.diff_settings.hide_whitespace = false;
        // A non-staging source drops the row whole.
        dock.pick_source(Source::Branch);
        assert!(picked_lines_row(&dock, &file, COMMENT_PATCH, Truncated::No, t).is_none());
        dock.pick_source(Source::Uncommitted);
        let _ = dock.take_pending();
        // The picked fragment queues as one GitHunk write
        // and a busy second press queues nothing.
        let range = crate::dock_rpc::line_range_patch(COMMENT_PATCH, Side::New, 2, 2)
            .expect("picked addition");
        assert!(dock.act_on_hunk(
            FileVerb::Stage,
            "src/a.ts".into(),
            range.patch.clone(),
            "1 changed line".into(),
            HunkPick::Lines,
        ));
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::GitHunk {
                thread_id: "t1".into(),
                verb: FileVerb::Stage,
                path: "src/a.ts".into(),
                patch: range.patch,
                what: "1 changed line".into(),
                line_pick: true,
            }]
        );
        assert!(!dock.act_on_hunk(
            FileVerb::Stage,
            "src/a.ts".into(),
            String::new(),
            "hunk 1".into(),
            HunkPick::Whole
        ));
    }

    #[test]
    fn find_in_diff_loads_patches_and_counts_visible_only() {
        use crate::dock_rpc::{ChangeRow, ChangesData, DockData, DockFetch, GitRow};

        let mut dock = live_dock();
        dock.choose(Tab::Changes);
        let _ = dock.take_pending();
        let file = |path: &str, binary: bool| ChangeRow {
            path: path.into(),
            old_path: None,
            additions: 1,
            deletions: 0,
            generated: false,
            binary,
            status: "modified".into(),
            repo: None,
        };
        dock.apply(
            &DockFetch::Changes {
                thread_id: "t1".into(),
                source: DiffSource::Thread,
                explicit: false,
            },
            Ok(DockData::Changes(Box::new(ChangesData {
                git: Ok(GitRow::default()),
                files: Ok(vec![
                    file("a.txt", false),
                    file("b.txt", false),
                    file("logo.png", true),
                ]),
                base: None,
                turns: Vec::new(),
                range: None,
            }))),
        );
        // Typing queues one patch load at a time (v1), text
        // files only: binary never loads.
        dock.find_query.text = "needle".into();
        assert!(dock.tick(0.0));
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::FindPatch {
                thread_id: "t1".into(),
                source: DiffSource::Thread,
                path: "a.txt".into(),
            }]
        );
        dock.apply(
            &DockFetch::FindPatch {
                thread_id: "t1".into(),
                source: DiffSource::Thread,
                path: "a.txt".into(),
            },
            Ok(DockData::FindPatch {
                patch: "@@ -1,2 +1,2 @@\n-old needle\n+new needle\n".into(),
                truncated: Truncated::Yes,
            }),
        );
        assert_eq!(dock.find_truncated, Truncated::Yes);
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::FindPatch {
                thread_id: "t1".into(),
                source: DiffSource::Thread,
                path: "b.txt".into(),
            }],
            "next file loads after the first settles"
        );
        // A failed load simply has no matches; nothing queues.
        dock.apply(
            &DockFetch::FindPatch {
                thread_id: "t1".into(),
                source: DiffSource::Thread,
                path: "b.txt".into(),
            },
            Err("gone".into()),
        );
        assert!(dock.take_pending().is_empty());
        let (matches, visible_text) = dock.find_matches();
        assert_eq!(visible_text, 2);
        assert_eq!(matches.iter().map(|(_, m)| m.count).sum::<usize>(), 2);
        // Filtering b.txt out keeps a.txt counted; filtering
        // a.txt out drops its loaded patch from the count
        // (e98b792 visible-only).
        dock.changes_filter.text = "b.txt".into();
        let (matches, _) = dock.find_matches();
        assert_eq!(matches.iter().map(|(_, m)| m.count).sum::<usize>(), 0);
        // Source change clears loaded patches; the query
        // stays and reloads against the new diff.
        dock.pick_source(Source::Staged);
        assert!(dock.find_patches.is_empty());
        assert_eq!(dock.find_query.text, "needle");
    }

    #[test]
    fn live_panes_queue_fetches_once_and_drop_stale() {
        use crate::dock_rpc::{ChangesData, DockData, DockFetch, GitRow};

        let mut dock = live_dock();
        dock.choose(Tab::Changes);
        dock.choose(Tab::Explorer);
        dock.choose(Tab::Changes);
        let pending = dock.take_pending();
        assert_eq!(
            pending,
            vec![
                DockFetch::Changes {
                    thread_id: "t1".into(),
                    source: DiffSource::Thread,
                    explicit: false,
                },
                DockFetch::Tree {
                    project_id: "p1".into(),
                    path: String::new(),
                    explicit: false,
                },
            ],
            "one fetch per pane, deduped on re-choose"
        );
        // A settle for another thread is stale and dropped.
        let stale = DockFetch::Changes {
            thread_id: "other".into(),
            source: DiffSource::Thread,
            explicit: false,
        };
        dock.apply(
            &stale,
            Ok(DockData::Changes(Box::new(ChangesData {
                git: Ok(GitRow::default()),
                files: Ok(Vec::new()),
                base: None,
                turns: Vec::new(),
                range: None,
            }))),
        );
        assert!(dock.changes.data().is_none(), "stale settle dropped");
        // The real settle lands; an error settle keeps data.
        let fetch = DockFetch::Changes {
            thread_id: "t1".into(),
            source: DiffSource::Thread,
            explicit: false,
        };
        dock.apply(
            &fetch,
            Ok(DockData::Changes(Box::new(ChangesData {
                git: Ok(GitRow {
                    is_git: true,
                    branch: Some("main".into()),
                    dirty_files: 2,
                    ..GitRow::default()
                }),
                files: Ok(Vec::new()),
                base: None,
                turns: Vec::new(),
                range: None,
            }))),
        );
        assert!(dock.changes.data().is_some());
        dock.queue_changes(Refresh::Force);
        assert_eq!(dock.take_pending().len(), 1, "refresh refetches");
        dock.apply(&fetch, Err("daemon exploded".into()));
        assert_eq!(dock.changes.error(), Some("daemon exploded"));
        assert!(dock.changes.data().is_some(), "old rows stay painted");
    }

    #[test]
    fn context_switch_resets_and_refetches_open_tabs() {
        let mut dock = live_dock();
        dock.choose(Tab::Notes);
        assert_eq!(dock.take_pending(), vec![DockFetch::Notes]);
        dock.set_context("t2", "p2", "Other", "/work/other", Link::Online);
        assert_eq!(dock.thread_id, "t2");
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::Notes],
            "open tab refetched for the new thread"
        );
        // Reconnect refetches; a steady context does not.
        dock.set_context("t2", "p2", "Other", "/work/other", Link::Offline);
        assert!(dock.take_pending().is_empty());
        dock.set_context("t2", "p2", "Other", "/work/other", Link::Online);
        assert_eq!(dock.take_pending(), vec![DockFetch::Notes]);
        dock.set_context("t2", "p2", "Other", "/work/other", Link::Online);
        assert!(dock.take_pending().is_empty());
    }

    #[test]
    fn commit_source_waits_for_history_then_diffs_head() {
        use crate::dock_rpc::{CommitRow, DockData};

        let mut dock = live_dock();
        dock.choose(Tab::Changes);
        dock.take_pending();
        dock.pick_source(Source::Commit);
        let pending = dock.take_pending();
        assert_eq!(pending.len(), 1, "history first, no blind diff");
        assert!(matches!(pending[0], DockFetch::History { .. }));
        let fetch = pending[0].clone();
        dock.apply(
            &fetch,
            Ok(DockData::History {
                commits: vec![CommitRow {
                    hash: "a41f9c2e".into(),
                    author: "Grope".into(),
                    date: "2026-12-09T08:42:00Z".into(),
                    subject: "Retry".into(),
                    parents: vec!["9f31c2a".into()],
                    refs: vec!["main".into()],
                    is_head: true,
                    message: String::new(),
                }],
                has_more: false,
            }),
        );
        assert_eq!(dock.commit_hash.as_deref(), Some("a41f9c2e"));
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::Changes {
                thread_id: "t1".into(),
                source: DiffSource::Commit {
                    commit: "a41f9c2e".into(),
                },
                explicit: false,
            }],
            "newest commit diffed once history lands"
        );
    }

    #[test]
    fn note_autosave_debounces_and_tree_expand_fetches() {
        let mut dock = live_dock();
        dock.choose(Tab::Notes);
        dock.take_pending();
        dock.note = TextEdit::new("remember this");
        assert!(!dock.tick(10.0), "typing starts the debounce");
        assert!(!dock.tick(10.4), "still inside 500ms");
        assert!(dock.tick(10.6), "autosave fires after the pause");
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::NoteSave {
                thread_id: "t1".into(),
                body: "remember this".into(),
            }]
        );
        assert!(dock.note_saving);
        dock.tree_press("src".into(), On::Yes, 1);
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::Tree {
                project_id: "p1".into(),
                path: "src".into(),
                explicit: false,
            }],
            "expanding a folder lists it"
        );
        dock.tree_press("src/lib.rs".into(), On::No, 2);
        assert_eq!(dock.active, Some(Tab::File));
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::File {
                project_id: "p1".into(),
                path: "src/lib.rs".into(),
                encoding: None,
            }],
            "opening a file reads it"
        );
    }

    #[test]
    fn note_author_snippet_and_groups_match_v1() {
        let mut note = note_row("n1", "project", None);
        assert_eq!(note_author(&note), "You");
        assert_eq!(note_group_key(&note), "other");
        assert!(matches!(
            note_snippet(&note, None),
            NoteSnippet::Preview(text) if text == "First"
        ));
        note.created_by_thread = Some("t9".into());
        assert_eq!(note_author(&note), "An agent");
        note.category = Some("gotcha".into());
        assert_eq!(note_group_key(&note), "gotcha");
        note.stale_path = Some("src/auth/session.ts".into());
        assert!(matches!(
            note_snippet(&note, None),
            NoteSnippet::Stale(text)
                if text == "May be outdated \u{b7} session.ts changed"
        ));
        note.stale_path = None;
        note.category = None;
        note.undated = true;
        assert_eq!(note_group_key(&note), "undated");
        assert!(matches!(
            note_snippet(&note, Some("2026-10-25")),
            NoteSnippet::Undated(text) if text == "Undated, before Oct 25"
        ));
        assert_eq!(month_day("2026-01-03T00:00:00Z"), "Jan 3");
        assert_eq!(month_day("junk"), "");
    }

    fn note_row(id: &str, scope: &str, thread_id: Option<&str>) -> NoteRow {
        NoteRow {
            id: id.into(),
            scope: scope.into(),
            project_id: Some("p1".into()),
            thread_id: thread_id.map(str::to_owned),
            title: "Rollout".into(),
            preview: "First".into(),
            checklist: (0, 0),
            pinned: false,
            revision: 3,
            updated_at: "2026-12-09T09:20:00Z".into(),
            deleted: false,
            created_by_thread: None,
            category: None,
            stale_path: None,
            undated: false,
        }
    }

    fn note_detail(id: &str, scope: &str, body: &str, revision: u64) -> NoteDetail {
        NoteDetail {
            id: id.into(),
            scope: scope.into(),
            project_id: Some("p1".into()),
            thread_id: None,
            title: "Rollout".into(),
            body: body.into(),
            revision,
            deleted: false,
        }
    }

    #[test]
    fn note_editor_open_autosave_and_quick_capture() {
        let mut dock = live_dock();
        // Open Notes destination selects the tab + fetches.
        dock.open_notes_tab();
        assert_eq!(dock.active, Some(Tab::Notes));
        assert!(dock.open);
        assert_eq!(dock.take_pending(), vec![DockFetch::Notes]);
        // Row open reads the full note into the editor.
        dock.open_note("n1", "Rollout");
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::NoteGet { id: "n1".into() }]
        );
        dock.apply(
            &DockFetch::NoteGet { id: "n1".into() },
            Ok(DockData::Note(note_detail("n1", "project", "First\n", 3))),
        );
        let editor = dock.note_editor.as_ref().expect("editor");
        assert!(!editor.loading && !editor.dirty());
        // Edit debounces 500ms into notes.update at base rev.
        dock.note_editor.as_mut().unwrap().body = TextEdit::new("First\nSecond\n");
        assert!(!dock.tick(20.0));
        assert!(!dock.tick(20.4));
        assert!(dock.tick(20.6));
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::NoteUpdate {
                id: "n1".into(),
                expected_revision: 3,
                title: Some("Rollout".into()),
                body: "First\nSecond\n".into(),
            }]
        );
        // Typed during save stays dirty; settle moves base.
        dock.note_editor.as_mut().unwrap().body = TextEdit::new("First\nSecond\nThird\n");
        dock.apply(
            &DockFetch::NoteUpdate {
                id: "n1".into(),
                expected_revision: 3,
                title: Some("Rollout".into()),
                body: "First\nSecond\n".into(),
            },
            Ok(DockData::Note(note_detail(
                "n1",
                "project",
                "First\nSecond\n",
                4,
            ))),
        );
        assert_eq!(dock.take_pending(), vec![DockFetch::Notes]);
        let editor = dock.note_editor.as_ref().unwrap();
        assert_eq!(editor.revision, 4);
        assert!(editor.dirty(), "typed-during-save not lost");
        // Back flushes immediately.
        dock.close_editor();
        assert!(dock.note_editor.is_none());
        assert!(matches!(
            dock.take_pending()[0],
            DockFetch::NoteUpdate {
                expected_revision: 4,
                ..
            }
        ));
        // New note creates empty and opens on settle.
        dock.new_note();
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::NoteCreate {
                project_id: Some("p1".into()),
                title: String::new(),
                body: String::new(),
                open: true,
            }]
        );
        dock.apply(
            &DockFetch::NoteCreate {
                project_id: Some("p1".into()),
                title: String::new(),
                body: String::new(),
                open: true,
            },
            Ok(DockData::Note(note_detail("n9", "project", "", 1))),
        );
        assert_eq!(dock.note_editor.as_ref().unwrap().id, "n9");
        dock.take_pending();
        // Quick capture: empty closes, typed saves with a
        // derived title, refusal keeps the draft.
        dock.open_quick();
        dock.quick_save();
        assert!(dock.quick_note().is_none(), "empty draft just closes");
        dock.open_quick();
        dock.quick_body().text = "# Ship it\n\ndetails".into();
        dock.quick_save();
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::NoteCreate {
                project_id: Some("p1".into()),
                title: "Ship it".into(),
                body: "# Ship it\n\ndetails".into(),
                open: false,
            }]
        );
        dock.apply(
            &DockFetch::NoteCreate {
                project_id: Some("p1".into()),
                title: "Ship it".into(),
                body: "# Ship it\n\ndetails".into(),
                open: false,
            },
            Err("offline".into()),
        );
        assert!(dock.quick_note().is_some(), "draft kept on refusal");
        assert_eq!(dock.quick_scope().unwrap().2, Some("offline"));
        dock.quick_save();
        dock.take_pending();
        dock.apply(
            &DockFetch::NoteCreate {
                project_id: Some("p1".into()),
                title: "Ship it".into(),
                body: "# Ship it\n\ndetails".into(),
                open: false,
            },
            Ok(DockData::Note(note_detail("n10", "project", "x", 1))),
        );
        assert!(dock.quick_note().is_none());
        assert_eq!(dock.take_note_notice().as_deref(), Some("Note saved"));
    }

    #[test]
    fn note_tabs_gallery_close_reopen_and_persist() {
        let mut dock = live_dock();
        dock.open_notes_tab();
        dock.take_pending();
        // Two notes open as tabs beside the gallery;
        // the editor follows the active tab.
        dock.open_note("n1", "One");
        dock.open_note("n2", "Two");
        assert_eq!(dock.note_tabs().tabs(), ["n1", "n2"]);
        assert_eq!(dock.note_tabs().active(), Some("n2"));
        assert_eq!(dock.note_editor.as_ref().unwrap().id, "n2");
        dock.take_pending();
        // mod+1 selects the pinned gallery (list),
        // tabs stay open; mod+9 the last note.
        assert!(dock.number_note_tab(1));
        assert!(dock.note_editor.is_none(), "gallery shows the list");
        assert_eq!(dock.note_tabs().tabs(), ["n1", "n2"]);
        dock.take_pending();
        assert!(dock.number_note_tab(9));
        assert_eq!(dock.note_editor.as_ref().unwrap().id, "n2");
        dock.take_pending();
        // Ctrl+Tab cycles through the gallery.
        assert!(dock.cycle_note_tabs(1));
        assert_eq!(dock.note_tabs().active(), None);
        dock.take_pending();
        assert!(dock.cycle_note_tabs(1));
        assert_eq!(dock.note_tabs().active(), Some("n1"));
        dock.take_pending();
        // mod+W closes n1, neighbour n2 activates;
        // reopen restores n1 at its index once the
        // list knows it.
        assert!(dock.close_active_note_tab());
        assert_eq!(dock.note_tabs().tabs(), ["n2"]);
        assert_eq!(dock.note_editor.as_ref().unwrap().id, "n2");
        dock.set_notes_for_test(vec![
            note_row("n1", "project", None),
            note_row("n2", "project", None),
        ]);
        dock.take_pending();
        assert!(dock.reopen_note_tab());
        assert_eq!(dock.note_tabs().tabs(), ["n1", "n2"]);
        assert_eq!(dock.note_editor.as_ref().unwrap().id, "n1");
        // Persisted strip round-trips through prefs.
        let dir = std::env::temp_dir().join(format!("koko-rune-note-tabs-{}", std::process::id()));
        let path = dir.join("device-prefs.json");
        dock.note_tabs_path = Some(path.clone());
        dock.save_note_tabs();
        let mut restored = live_dock();
        restored.load_note_tabs_from(path);
        assert_eq!(restored.note_tabs().tabs(), ["n1", "n2"]);
        assert_eq!(restored.note_tabs().active(), Some("n1"));
        drop(std::fs::remove_dir_all(dir));
    }

    #[test]
    fn saved_thread_note_loads_compact_editor() {
        let mut dock = live_dock();
        dock.choose(Tab::Notes);
        dock.take_pending();
        dock.apply(
            &DockFetch::Notes,
            Ok(DockData::Notes {
                rows: vec![note_row("n1", "thread", Some("t1"))],
                history_since: None,
            }),
        );
        // Compact editor loads instead of painting preview.
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::NoteGet { id: "n1".into() }]
        );
        let mut detail = note_detail("n1", "thread", "remember\n", 2);
        detail.thread_id = Some("t1".into());
        dock.apply(
            &DockFetch::NoteGet { id: "n1".into() },
            Ok(DockData::Note(detail)),
        );
        let editor = dock.note_editor.as_ref().unwrap();
        assert!(editor.compact && !editor.loading);
        // Thread-note autosave omits title (v1 session).
        dock.note_editor.as_mut().unwrap().body = TextEdit::new("remember more\n");
        dock.tick(30.0);
        assert!(dock.tick(30.6));
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::NoteUpdate {
                id: "n1".into(),
                expected_revision: 2,
                title: None,
                body: "remember more\n".into(),
            }]
        );
    }

    fn file_data(content: &str, version: &str) -> crate::dock_rpc::FileData {
        crate::dock_rpc::FileData {
            content: content.into(),
            truncated: false,
            binary: false,
            size: content.len() as u64,
            version: Some(version.into()),
            encoding: None,
            read_only: false,
            archive: None,
        }
    }

    fn open_live_file(dock: &mut Dock, path: &str, content: &str, version: &str) {
        dock.open_file(path.into());
        dock.take_pending();
        let fetch = DockFetch::File {
            project_id: "p1".into(),
            path: path.into(),
            encoding: None,
        };
        dock.apply(&fetch, Ok(DockData::File(file_data(content, version))));
    }

    #[test]
    fn copy_contents_prefers_buffer_and_hides_for_pdf() {
        // v1 FileViewer contents item at 4dcaca7: buffer
        // text wins, else the read; no read or a binary
        // read disables even with a buffer; PDFs hide it.
        let text = file_data("disk\n", "v1");
        assert_eq!(
            copy_contents_text(Some(&text), Some("unsaved\n")).as_deref(),
            Some("unsaved\n")
        );
        assert_eq!(
            copy_contents_text(Some(&text), None).as_deref(),
            Some("disk\n")
        );
        assert_eq!(copy_contents_text(None, Some("unsaved\n")), None);
        let mut binary = file_data("", "v1");
        binary.binary = true;
        assert_eq!(copy_contents_text(Some(&binary), Some("x")), None);
        for path in ["report.pdf", "docs/Report.PDF", "a\\b.Pdf"] {
            assert!(is_pdf_path(path), "{path}");
        }
        for path in [".pdf", "report.pdf.", "report.pdf.txt", "pdf", "a.b/report"] {
            assert!(!is_pdf_path(path), "{path}");
        }
    }

    #[test]
    fn editor_breadcrumb_keeps_only_the_folder_for_pdfs() {
        // v1 FileViewer header at 4dcaca7: full path,
        // folder only for a PDF (the tab names the file).
        assert_eq!(
            editor_breadcrumb("src/payments/webhook.rs"),
            "src \u{203a} payments \u{203a} webhook.rs"
        );
        assert_eq!(editor_breadcrumb("docs/Report.PDF"), "docs");
        assert_eq!(editor_breadcrumb("a/b/c.pdf"), "a \u{203a} b");
        assert_eq!(editor_breadcrumb("report.pdf"), "");
        assert_eq!(editor_breadcrumb("README.md"), "README.md");
    }

    #[test]
    fn reload_pdf_rereads_only_a_live_pdf() {
        // v1 FileViewer Reload at 4dcaca7: the open PDF
        // re-reads from disk even with a landed read;
        // other files and seeded scenes never fetch.
        let mut dock = live_dock();
        open_live_file(&mut dock, "docs/report.pdf", "", "v1");
        dock.reload_pdf();
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::File {
                project_id: "p1".into(),
                path: "docs/report.pdf".into(),
                encoding: None,
            }]
        );
        open_live_file(&mut dock, "notes.txt", "hi\n", "v1");
        dock.reload_pdf();
        assert!(dock.take_pending().is_empty(), "non-PDF reload is a no-op");
        dock.seeded = true;
        dock.file_path = "docs/report.pdf".into();
        dock.reload_pdf();
        assert!(dock.take_pending().is_empty(), "seeded reload is a no-op");
    }

    #[test]
    fn file_menu_reveal_alone_carries_the_folder_icon() {
        // v1 FileViewer menu at 4dcaca7: Reveal is
        // `icon={N.folder}`; Save/Open/Copy rows and
        // the PDF Reload row paint no leading icon.
        assert!(std::ptr::eq(
            file_action_icon("file-action-reveal").expect("reveal icon"),
            &FOLDER
        ));
        for key in [
            "file-action-save",
            "file-action-reload-pdf",
            "file-action-open",
            "file-action-copy-file",
            "file-action-copy-relative",
            "file-action-copy-absolute",
            "file-action-copy-contents",
        ] {
            assert!(file_action_icon(key).is_none(), "{key} is label-only");
        }
    }

    #[test]
    fn file_menu_save_and_copy_file_enablement() {
        // v1 FileViewer menu at 4dcaca7: Save disables
        // unless dirty and not saving; Copy file disables
        // with no thread or a gone file.
        assert!(save_menu_enabled(true, false));
        assert!(!save_menu_enabled(false, false));
        assert!(!save_menu_enabled(true, true));
        assert!(copy_file_menu_enabled(true, false));
        assert!(!copy_file_menu_enabled(false, false));
        assert!(!copy_file_menu_enabled(true, true));
        // Wrap lines disables only on a binary read and
        // starts on (v1 `koko.files.wrap` default).
        assert!(wrap_menu_enabled(false));
        assert!(!wrap_menu_enabled(true));
        assert!(live_dock().wrap_lines);
        // Reopen-as rows disable while dirty or saving,
        // in v1's encoding order.
        assert!(reopen_as_enabled(false, false));
        assert!(!reopen_as_enabled(true, false));
        assert!(!reopen_as_enabled(false, true));
        assert_eq!(
            REOPEN_ENCODINGS,
            ["UTF-8", "GBK", "Shift_JIS", "CP949", "Windows-1252"]
        );
        // Preview offers only on a landed, whole, text
        // read of a previewable kind (v1 `canPreview`).
        let whole = file_data("# hi\n", "v1");
        assert!(can_preview(Some(PreviewKind::Markdown), Some(&whole)));
        assert!(!can_preview(None, Some(&whole)));
        assert!(!can_preview(Some(PreviewKind::Markdown), None));
        let mut cut = whole.clone();
        cut.truncated = true;
        assert!(!can_preview(Some(PreviewKind::Markdown), Some(&cut)));
        let mut binary = whole;
        binary.binary = true;
        assert!(!can_preview(Some(PreviewKind::Table), Some(&binary)));
    }

    #[test]
    fn binary_and_video_files_auto_open_outside_once() {
        // v1 FileViewer auto-open effect at 4dcaca7:
        // binary or video, thread open, never a PDF or a
        // held archive/office document.
        assert!(auto_open_outside("blob.bin", true, true));
        assert!(!auto_open_outside("blob.bin", false, true));
        for path in ["clip.mp4", "clip.MOV", "a/b.mkv", "clip.webm", "clip.avi"] {
            assert!(auto_open_outside(path, false, true), "{path}");
        }
        assert!(!auto_open_outside("bundle.zip", true, true));
        assert!(!auto_open_outside("book.docx", true, true));
        assert!(!auto_open_outside("report.pdf", true, true));
        assert!(!auto_open_outside("blob.bin", true, false));
        // The landed read queues one outside open; the
        // disk poll re-read does not queue another, and a
        // read that stops auto-opening re-arms it.
        let mut dock = live_dock();
        dock.open_file("blob.bin".into());
        dock.take_pending();
        let fetch = DockFetch::File {
            project_id: "p1".into(),
            path: "blob.bin".into(),
            encoding: None,
        };
        let mut binary = file_data("", "v1");
        binary.binary = true;
        dock.apply(&fetch, Ok(DockData::File(binary.clone())));
        assert_eq!(dock.take_outside_open().as_deref(), Some("blob.bin"));
        dock.apply(&fetch, Ok(DockData::File(binary.clone())));
        assert_eq!(dock.take_outside_open(), None);
        dock.apply(&fetch, Ok(DockData::File(file_data("text\n", "v2"))));
        assert_eq!(dock.take_outside_open(), None);
        dock.apply(&fetch, Ok(DockData::File(binary)));
        assert_eq!(dock.take_outside_open().as_deref(), Some("blob.bin"));
    }

    #[test]
    fn reopen_as_rereads_with_encoding_only_when_clean() {
        // v1 `reopenAs` at 4dcaca7: a clean buffer
        // re-reads decoded as the chosen encoding; a
        // dirty one never reinterprets its edits.
        let mut dock = live_dock();
        open_live_file(&mut dock, "notes.txt", "caf\u{e9}\n", "v1");
        dock.reopen_as("GBK");
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::File {
                project_id: "p1".into(),
                path: "notes.txt".into(),
                encoding: Some("GBK".into()),
            }]
        );
        // The landed re-read adopts text and encoding.
        let fetch = DockFetch::File {
            project_id: "p1".into(),
            path: "notes.txt".into(),
            encoding: Some("GBK".into()),
        };
        let mut reread = file_data("decoded\n", "v1");
        reread.encoding = Some("GBK".into());
        dock.apply(&fetch, Ok(DockData::File(reread)));
        let buffer = dock.buffer.as_ref().unwrap();
        assert_eq!(buffer.edit.text, "decoded\n");
        assert_eq!(buffer.encoding.as_deref(), Some("GBK"));
        assert!(!buffer.dirty());
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("edited\n");
        dock.reopen_as("UTF-8");
        assert!(dock.take_pending().is_empty(), "dirty reopen is a no-op");
    }

    #[test]
    fn editor_save_dirty_cycle_and_typed_during_save() {
        let mut dock = live_dock();
        open_live_file(&mut dock, "src/lib.rs", "fn main() {}\n", "v1");
        assert!(!dock.file_dirty());
        dock.save_file(On::No);
        assert!(dock.take_pending().is_empty(), "clean save is a no-op");
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("fn main() { hi(); }\n");
        assert!(dock.file_dirty(), "edit dirties against base");
        dock.save_file(On::No);
        let pending = dock.take_pending();
        assert_eq!(
            pending,
            vec![DockFetch::FileSave {
                project_id: "p1".into(),
                path: "src/lib.rs".into(),
                content: "fn main() { hi(); }\n".into(),
                expected_version: Some("v1".into()),
                encoding: None,
                convert_to_utf8: false,
            }],
            "v1 files.write frame"
        );
        assert!(dock.buffer.as_ref().unwrap().saving);
        dock.save_file(On::No);
        assert!(dock.take_pending().is_empty(), "one write at a time");
        // Typed during the save: still dirty after it lands.
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("fn main() { hi(); yo(); }\n");
        dock.apply(
            &pending[0],
            Ok(DockData::FileSaved {
                version: "v2".into(),
                size: 21,
            }),
        );
        let buffer = dock.buffer.as_ref().unwrap();
        assert!(!buffer.saving);
        assert_eq!(buffer.base, "fn main() { hi(); }\n");
        assert_eq!(buffer.version.as_deref(), Some("v2"));
        assert!(buffer.dirty(), "typed-during-save stays unsaved");
        // Typing back to base is clean again.
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("fn main() { hi(); }\n");
        assert!(!dock.file_dirty());
    }

    #[test]
    fn kept_draft_survives_restart_and_restores() {
        // v1 fileBuffers.ts kept copies at 4dcaca7: dirty
        // edits write after the 300ms pause, come back as
        // a restored draft on the next open, raise the
        // conflict when the disk moved on, clear when the
        // text already matches disk, and go for good on
        // save/reload/discard.
        let path =
            std::env::temp_dir().join(format!("koko-rune-kept-drafts-{}.json", std::process::id()));
        drop(std::fs::remove_file(&path));
        let mut dock = live_dock();
        dock.load_kept_drafts_from(path.clone());
        open_live_file(&mut dock, "src/lib.rs", "base\n", "v1");
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine\n");
        dock.tick(10.0);
        assert!(!path.exists(), "write debounces behind typing");
        dock.tick(10.31);
        let raw = std::fs::read_to_string(&path).unwrap();
        let stored: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let draft = &stored["p:p1\0src/lib.rs"];
        assert_eq!(draft["text"], "mine\n");
        assert_eq!(draft["baseVersion"], "v1");

        // Restart: same disk version restores as unsaved.
        let mut dock = live_dock();
        dock.load_kept_drafts_from(path.clone());
        open_live_file(&mut dock, "src/lib.rs", "base\n", "v1");
        let buffer = dock.buffer.as_ref().unwrap();
        assert_eq!(buffer.edit.text, "mine\n");
        assert!(buffer.dirty() && buffer.restored && buffer.conflict.is_none());
        // Saving clean drops the mark and the copy.
        dock.save_file(On::No);
        let pending = dock.take_pending();
        dock.apply(
            &pending[0],
            Ok(DockData::FileSaved {
                version: "v2".into(),
                size: 5,
            }),
        );
        assert!(!dock.buffer.as_ref().unwrap().restored);
        dock.tick(20.0);
        assert!(!path.exists(), "saved copy clears at once");

        // Disk moved on since the edits: restored into
        // the conflict bar, Reload clears the copy.
        std::fs::write(
            &path,
            serde_json::json!({
                "p:p1\0src/lib.rs": {
                    "text": "mine\n",
                    "baseVersion": "v0",
                    "at": now_epoch_ms(),
                }
            })
            .to_string(),
        )
        .unwrap();
        let mut dock = live_dock();
        dock.load_kept_drafts_from(path.clone());
        open_live_file(&mut dock, "src/lib.rs", "newer\n", "v1");
        let buffer = dock.buffer.as_ref().unwrap();
        assert!(buffer.restored && buffer.conflict.is_some());
        dock.reload_file();
        assert!(!dock.buffer.as_ref().unwrap().dirty());
        assert!(!path.exists(), "reload clears the copy");

        // Identical text restores nothing and clears.
        std::fs::write(
            &path,
            serde_json::json!({
                "p:p1\0src/lib.rs": {
                    "text": "base\n",
                    "baseVersion": "v0",
                    "at": now_epoch_ms(),
                }
            })
            .to_string(),
        )
        .unwrap();
        let mut dock = live_dock();
        dock.load_kept_drafts_from(path.clone());
        open_live_file(&mut dock, "src/lib.rs", "base\n", "v1");
        let buffer = dock.buffer.as_ref().unwrap();
        assert!(!buffer.dirty() && !buffer.restored);
        assert!(!path.exists(), "identical copy clears");

        // Bounds: stale copies prune on read, the store
        // caps at the newest 20.
        let now = now_epoch_ms();
        let (drafts, pruned) = parse_kept_drafts(
            &serde_json::json!({
                "old": { "text": "x", "baseVersion": null, "at": now - DRAFT_MAX_AGE_MS - 1 },
                "fresh": { "text": "y", "baseVersion": "v1", "at": now },
                "junk": { "text": 3 },
            }),
            now,
        );
        assert!(pruned && drafts.len() == 1 && drafts.contains_key("fresh"));
        let many: std::collections::BTreeMap<String, KeptDraft> = (0..25)
            .map(|i| {
                (
                    format!("k{i}"),
                    KeptDraft {
                        text: "x".into(),
                        base_version: None,
                        at: i,
                    },
                )
            })
            .collect();
        let capped = capped_kept_drafts(&many);
        assert_eq!(capped.len(), DRAFT_KEEP);
        assert!(capped.contains_key("k24") && !capped.contains_key("k4"));
        drop(std::fs::remove_file(&path));
    }

    #[test]
    fn editor_conflict_overwrite_and_reload() {
        let mut dock = live_dock();
        open_live_file(&mut dock, "src/lib.rs", "base\n", "v1");
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine\n");
        dock.save_file(On::No);
        let pending = dock.take_pending();
        dock.apply(
            &pending[0],
            Err("src/lib.rs changed on disk since it was read".into()),
        );
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::File {
                project_id: "p1".into(),
                path: "src/lib.rs".into(),
                encoding: None,
            }],
            "conflict re-reads the disk"
        );
        let fetch = DockFetch::File {
            project_id: "p1".into(),
            path: "src/lib.rs".into(),
            encoding: None,
        };
        dock.apply(&fetch, Ok(DockData::File(file_data("theirs\n", "v2"))));
        let buffer = dock.buffer.as_ref().unwrap();
        assert_eq!(buffer.edit.text, "mine\n", "edits kept");
        assert!(buffer.conflict.is_some(), "conflict bar raised");
        dock.save_file(On::No);
        assert!(dock.take_pending().is_empty(), "no save over a conflict");
        // Overwrite: keep edits against v2, save at once.
        dock.overwrite_file();
        let pending = dock.take_pending();
        assert!(matches!(
            &pending[0],
            DockFetch::FileSave {
                expected_version: Some(version),
                content,
                ..
            } if version == "v2" && content == "mine\n"
        ));
        dock.apply(
            &pending[0],
            Ok(DockData::FileSaved {
                version: "v3".into(),
                size: 5,
            }),
        );
        assert!(!dock.file_dirty());
        // Reload path: dirty again, disk moves, discard.
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine2\n");
        dock.apply(&fetch, Ok(DockData::File(file_data("theirs2\n", "v4"))));
        assert!(dock.buffer.as_ref().unwrap().conflict.is_some());
        dock.reload_file();
        let buffer = dock.buffer.as_ref().unwrap();
        assert_eq!(buffer.edit.text, "theirs2\n");
        assert_eq!(buffer.version.as_deref(), Some("v4"));
        assert!(!buffer.dirty());
    }

    #[test]
    fn disk_text_landing_keeps_caret_and_undo() {
        // v1 FileEditor `replace` at 4dcaca7: text from
        // disk lands as one edit of the changed span, so
        // the caret/selection stay (shifted past a
        // change before them) and undo restores the
        // previous text. A clean buffer following an
        // external change and a conflict Reload both
        // show disk text this way.
        let mut dock = live_dock();
        open_live_file(&mut dock, "src/lib.rs", "one\ntwo\nthree\n", "v1");
        let buffer = dock.buffer.as_mut().unwrap();
        buffer.edit.anchor = 4;
        buffer.edit.focus = 7;
        let fetch = DockFetch::File {
            project_id: "p1".into(),
            path: "src/lib.rs".into(),
            encoding: None,
        };
        dock.apply(
            &fetch,
            Ok(DockData::File(file_data("zero\none\ntwo\nthree\n", "v2"))),
        );
        let buffer = dock.buffer.as_mut().unwrap();
        assert_eq!(buffer.edit.text, "zero\none\ntwo\nthree\n");
        assert_eq!(
            (buffer.edit.anchor, buffer.edit.focus),
            (9, 12),
            "selection shifts past the inserted line"
        );
        assert!(!buffer.dirty());
        buffer.edit.undo();
        assert_eq!(buffer.edit.text, "one\ntwo\nthree\n", "undo undoes it");
        buffer.edit.redo();
        assert_eq!(buffer.edit.text, "zero\none\ntwo\nthree\n");

        // Reload discarding edits: carets inside and
        // after the changed span shift by its length
        // delta (v1 `shift`), never before its start.
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine\ntwo\nthree\n");
        dock.apply(
            &fetch,
            Ok(DockData::File(file_data("theirs\ntwo\nthree\n", "v3"))),
        );
        assert!(dock.buffer.as_ref().unwrap().conflict.is_some());
        let buffer = dock.buffer.as_mut().unwrap();
        buffer.edit.anchor = 2;
        buffer.edit.focus = 8;
        dock.reload_file();
        let buffer = dock.buffer.as_ref().unwrap();
        assert_eq!(buffer.edit.text, "theirs\ntwo\nthree\n");
        assert_eq!(
            (buffer.edit.anchor, buffer.edit.focus),
            (4, 10),
            "inside and after both shift by the delta"
        );
        assert!(!buffer.dirty());
    }

    #[test]
    fn editor_convert_bar_and_error_retry() {
        let mut dock = live_dock();
        open_live_file(&mut dock, "src/lib.rs", "base\n", "v1");
        dock.buffer.as_mut().unwrap().encoding = Some("GBK".into());
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("caf\u{e9}\n");
        dock.save_file(On::No);
        let pending = dock.take_pending();
        assert!(matches!(
            &pending[0],
            DockFetch::FileSave {
                encoding: Some(encoding),
                convert_to_utf8: false,
                ..
            } if encoding == "GBK"
        ));
        dock.apply(
            &pending[0],
            Err("some characters cannot be saved in GBK.".into()),
        );
        let buffer = dock.buffer.as_ref().unwrap();
        assert_eq!(
            buffer.convert.as_ref().map(|(enc, _)| enc.as_str()),
            Some("GBK")
        );
        assert!(buffer.error.is_none(), "convert bar is the notice");
        dock.save_file(On::No);
        assert!(
            dock.take_pending().is_empty(),
            "same text waits for the convert choice"
        );
        dock.save_file(On::Yes);
        let pending = dock.take_pending();
        assert!(matches!(
            &pending[0],
            DockFetch::FileSave {
                convert_to_utf8: true,
                ..
            }
        ));
        dock.apply(&pending[0], Err("permission denied".into()));
        assert_eq!(
            dock.buffer.as_ref().unwrap().error.as_deref(),
            Some("permission denied")
        );
        assert!(dock.file_dirty(), "failed save keeps edits");
    }

    #[test]
    fn editor_dirty_buffer_survives_file_switch() {
        let mut dock = live_dock();
        open_live_file(&mut dock, "src/lib.rs", "base\n", "v1");
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine\n");
        open_live_file(&mut dock, "src/main.rs", "other\n", "v1");
        assert!(dock.file_dirty(), "stashed edits still unsaved");
        assert_eq!(dock.buffer.as_ref().unwrap().edit.text, "other\n");
        dock.open_file("src/lib.rs".into());
        dock.take_pending();
        assert_eq!(
            dock.buffer.as_ref().unwrap().edit.text,
            "mine\n",
            "switching back restores the draft"
        );
        // The re-read still holding base keeps the draft.
        let fetch = DockFetch::File {
            project_id: "p1".into(),
            path: "src/lib.rs".into(),
            encoding: None,
        };
        dock.apply(&fetch, Ok(DockData::File(file_data("base\n", "v1"))));
        assert!(dock.file_dirty());
        assert!(dock.buffer.as_ref().unwrap().conflict.is_none());
    }

    #[test]
    fn editor_save_settles_after_tab_close() {
        let mut dock = live_dock();
        open_live_file(&mut dock, "src/lib.rs", "base\n", "v1");
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine\n");
        dock.save_file(On::No);
        let pending = dock.take_pending();
        // Closing mid-save waits for the settle (v1 tab
        // activity `saving` keeps its tab).
        dock.close(Tab::File);
        assert!(dock.tabs.contains(&Tab::File), "saving tab stays");
        dock.apply(
            &pending[0],
            Ok(DockData::FileSaved {
                version: "v2".into(),
                size: 5,
            }),
        );
        let buffer = dock.buffer.as_ref().unwrap();
        assert!(!buffer.saving);
        assert_eq!(buffer.version.as_deref(), Some("v2"));
        assert!(!buffer.dirty(), "saved text is the new base");
        assert!(!dock.file_dirty(), "no stranded stash entry");
        // A failed save likewise keeps the tab and lands
        // the error on the buffer, edits kept.
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine2\n");
        dock.save_file(On::No);
        let pending = dock.take_pending();
        dock.close(Tab::File);
        assert!(dock.tabs.contains(&Tab::File), "saving tab stays");
        dock.apply(&pending[0], Err("permission denied".into()));
        let buffer = dock.buffer.as_ref().unwrap();
        assert!(!buffer.saving);
        assert_eq!(buffer.error.as_deref(), Some("permission denied"));
        assert!(buffer.dirty());
        // A clean close drops the buffer; reopening rebuilds
        // it from the painted read instead of loading.
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine\n");
        dock.close(Tab::File);
        assert!(dock.buffer.is_none());
        dock.open_file("src/lib.rs".into());
        dock.take_pending();
        let buffer = dock.buffer.as_ref().unwrap();
        assert_eq!(buffer.edit.text, "mine\n");
        assert!(!buffer.dirty());
    }

    #[test]
    fn tab_indent_matches_v1_code_editing() {
        // Unit from the file as read (v1 `indentUnit`).
        assert_eq!(indent_unit("\ta\n\tb\n  c\n"), "\t");
        assert_eq!(indent_unit("    a\n    b\n"), "    ");
        assert_eq!(indent_unit("    a\n  b\n"), "  ");
        assert_eq!(indent_unit("a\nb\n"), "  ");
        // Caret Tab inserts one unit; a single-line
        // selection is replaced by it.
        assert_eq!(
            tab_edit("ab", 1, 1, false, "  "),
            Some((1, 1, "  ".into(), 3, 3))
        );
        assert_eq!(
            tab_edit("abcd", 1, 3, false, "\t"),
            Some((1, 3, "\t".into(), 2, 2))
        );
        // Multi-line Tab indents touched lines, blank
        // lines stay blank, a selection starting at the
        // line start keeps its start.
        assert_eq!(
            tab_edit("a\n\nb\nc", 0, 4, false, "  "),
            Some((0, 4, "  a\n\n  b".into(), 0, 8))
        );
        // Selection ending at a line start leaves it out.
        assert_eq!(
            tab_edit("a\nb", 0, 2, false, "  "),
            Some((0, 1, "  a".into(), 0, 4))
        );
        // Shift-Tab removes up to one unit (a tab counts
        // as one), caret clamped to the line start, and
        // nothing to remove falls through to native.
        assert_eq!(
            tab_edit("    a\n\tb", 2, 7, true, "    "),
            Some((0, 8, "a\nb".into(), 0, 2))
        );
        assert_eq!(tab_edit("a\nb", 0, 3, true, "  "), None);
    }

    #[test]
    fn typing_matches_v1_code_editing() {
        let enter = |text: &str, at: usize, path: &str| {
            typing_edit(text, at, at, CodeKey::Enter, "  ", path)
        };
        // Enter keeps indent; after an opener it adds a
        // unit, and a pair splits onto three lines.
        assert_eq!(enter("  foo", 5, "a.rs"), Some((5, 5, "\n  ".into(), 8, 8)));
        assert_eq!(
            enter("  foo(", 6, "a.rs"),
            Some((6, 6, "\n    ".into(), 11, 11))
        );
        assert_eq!(
            enter("  foo()", 6, "a.rs"),
            Some((6, 6, "\n    \n  ".into(), 11, 11))
        );
        // Caret inside the indent cuts it there.
        assert_eq!(
            enter("    foo", 2, "a.rs"),
            Some((2, 2, "\n  ".into(), 5, 5))
        );
        // A Python block opens after `:` (any case);
        // other files do not.
        assert_eq!(enter("if x:", 5, "a.PY"), Some((5, 5, "\n  ".into(), 8, 8)));
        assert_eq!(enter("if x:", 5, "a.rs"), Some((5, 5, "\n".into(), 6, 6)));
        // Backspace between a pair deletes both sides;
        // a selection or a lone opener falls through.
        assert_eq!(
            typing_edit("()", 1, 1, CodeKey::Backspace, "  ", "a.rs"),
            Some((0, 2, String::new(), 0, 0))
        );
        assert_eq!(
            typing_edit("()", 0, 1, CodeKey::Backspace, "  ", "a.rs"),
            None
        );
        assert_eq!(
            typing_edit("(x", 1, 1, CodeKey::Backspace, "  ", "a.rs"),
            None
        );
        let typed = |text: &str, start: usize, end: usize, c: char| {
            typing_edit(text, start, end, CodeKey::Char(c), "  ", "a.rs")
        };
        // Typing a closer over itself steps over it,
        // unless the quote is escaped.
        assert_eq!(typed("()", 1, 1, ')'), Some((1, 1, String::new(), 2, 2)));
        assert_eq!(typed("\\\"", 1, 1, '"'), None);
        // An opener wraps the selection, keeping it
        // selected; quotes refuse a multi-line one.
        assert_eq!(typed("foo", 0, 3, '('), Some((0, 3, "(foo)".into(), 1, 4)));
        assert_eq!(typed("a\nb", 0, 3, '"'), None);
        // At a caret an opener auto-pairs only when what
        // follows is free; a quote after a word character
        // stays a plain apostrophe (native).
        assert_eq!(typed("foo ", 4, 4, '('), Some((4, 4, "()".into(), 5, 5)));
        assert_eq!(typed("foo", 0, 0, '('), None);
        assert_eq!(typed("don", 3, 3, '\''), None);
        assert_eq!(typed("= ", 2, 2, '"'), Some((2, 2, "\"\"".into(), 3, 3)));
    }

    #[test]
    fn editor_save_and_open_in_chords_and_gone_reason() {
        use rune::Mods;
        let ev = |key: Key, mods: Mods| KeyEvent { key, mods };
        let cmd = Mods {
            cmd: true,
            ctrl: true,
            ..Mods::default()
        };
        assert!(save_chord(&ev(Key::Command('s'), cmd)));
        assert!(!save_chord(&ev(
            Key::Command('s'),
            Mods { shift: true, ..cmd }
        )));
        assert!(!save_chord(&ev(Key::Text("s".into()), Mods::default())));
        // ⌘⇧O needs Shift and no Alt; plain ⌘O and a
        // typed o never open an editor.
        assert!(open_in_chord(&ev(
            Key::Command('o'),
            Mods { shift: true, ..cmd }
        )));
        assert!(!open_in_chord(&ev(Key::Command('o'), cmd)));
        assert!(!open_in_chord(&ev(
            Key::Command('o'),
            Mods {
                shift: true,
                alt: true,
                ..cmd
            }
        )));
        assert!(!open_in_chord(&ev(
            Key::Text("O".into()),
            Mods {
                shift: true,
                ..Mods::default()
            }
        )));
        assert!(file_gone_reason("src/lib.rs: No such file or directory"));
        assert!(file_gone_reason("file not found"));
        assert!(!file_gone_reason("permission denied"));
    }

    #[test]
    fn editor_disk_poll_gone_bar_never_saves_over_checkout() {
        let mut dock = live_dock();
        open_live_file(&mut dock, "src/lib.rs", "base\n", "v1");
        // First tick polls at once; the next waits 2s.
        assert!(dock.tick(10.0));
        assert_eq!(
            dock.take_pending(),
            vec![DockFetch::File {
                project_id: "p1".into(),
                path: "src/lib.rs".into(),
                encoding: None,
            }]
        );
        assert!(!dock.tick(11.9), "no poll inside 2s");
        assert!(dock.needs_tick(), "editor keeps the poll alive");
        // Disk moves under a clean buffer: follows it.
        let fetch = DockFetch::File {
            project_id: "p1".into(),
            path: "src/lib.rs".into(),
            encoding: None,
        };
        dock.apply(&fetch, Ok(DockData::File(file_data("newer\n", "v2"))));
        assert_eq!(dock.buffer.as_ref().unwrap().edit.text, "newer\n");
        // Deleted under edits: gone bar, edits kept, a
        // transient error does not clear it or the editor.
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine\n");
        dock.apply(&fetch, Err("src/lib.rs: no such file".into()));
        assert!(dock.file_gone);
        assert_eq!(dock.buffer.as_ref().unwrap().edit.text, "mine\n");
        assert!(dock.file.data().is_some(), "editor stays painted");
        dock.apply(&fetch, Err("permission denied".into()));
        assert!(dock.file_gone, "transient error keeps the gone bar");
        // Save never recreates it over the checkout
        // (v1 `saveBuffer` returns false while gone):
        // no write queues, edits and the bar stay.
        dock.save_file(On::No);
        assert!(dock.take_pending().is_empty(), "gone buffer queues no save");
        assert!(dock.file_gone && dock.file_dirty());
        // Reload's second click discards the edits and
        // re-reads the path; still missing lands as the
        // open error, tab kept.
        dock.discard_gone_file();
        assert!(!dock.file_gone && dock.buffer.is_none());
        assert!(dock.tabs.contains(&Tab::File), "tab stays");
        let pending = dock.take_pending();
        assert_eq!(pending, vec![fetch.clone()]);
        dock.apply(&pending[0], Err("file not found".into()));
        assert!(dock.file.error().is_some(), "open error paints");
        // Reappearing on disk opens fresh via the read.
        dock.apply(&fetch, Ok(DockData::File(file_data("mine\n", "v3"))));
        assert!(!dock.file_gone && !dock.file_dirty());
        assert_eq!(dock.buffer.as_ref().unwrap().edit.text, "mine\n");
    }

    #[test]
    fn editor_autosave_debounces_and_never_overwrites() {
        let mut dock = live_dock();
        open_live_file(&mut dock, "src/lib.rs", "base\n", "v1");
        dock.tick(0.0);
        dock.take_pending();
        // Pref off: typing never saves.
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine\n");
        dock.tick(0.1);
        dock.tick(5.0);
        assert!(
            !dock
                .take_pending()
                .iter()
                .any(|fetch| matches!(fetch, DockFetch::FileSave { .. })),
            "autosave off"
        );
        // Pref on: the default 2s after the last edit, once.
        dock.autosave = true;
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine2\n");
        dock.tick(6.0);
        dock.take_pending();
        dock.tick(7.9);
        assert!(
            !dock
                .take_pending()
                .iter()
                .any(|fetch| matches!(fetch, DockFetch::FileSave { .. })),
            "still typing pause"
        );
        dock.tick(8.0);
        assert!(dock.take_pending().iter().any(|fetch| matches!(
            fetch,
            DockFetch::FileSave { content, .. } if content == "mine2\n"
        )));
        // Conflicted or gone buffers are never autosaved.
        let mut dock = live_dock();
        dock.autosave = true;
        open_live_file(&mut dock, "src/lib.rs", "base\n", "v1");
        dock.tick(0.0);
        dock.take_pending();
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine\n");
        dock.buffer.as_mut().unwrap().conflict = Some(file_data("theirs\n", "v2"));
        dock.tick(0.1);
        dock.tick(5.0);
        assert!(
            !dock
                .take_pending()
                .iter()
                .any(|fetch| matches!(fetch, DockFetch::FileSave { .. })),
            "conflict waits for the bar"
        );
        dock.buffer.as_mut().unwrap().conflict = None;
        dock.file_gone = true;
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine2\n");
        dock.tick(6.0);
        dock.tick(9.0);
        assert!(
            !dock
                .take_pending()
                .iter()
                .any(|fetch| matches!(fetch, DockFetch::FileSave { .. })),
            "gone waits for the bar"
        );
    }

    #[test]
    fn autosave_delay_normalizes_and_gates_the_save() {
        // v1 autosave.test.ts delay cases.
        assert_eq!(normalize_autosave_delay(Some(2000.0)), 2000);
        assert_eq!(normalize_autosave_delay(Some(100.0)), 500);
        assert_eq!(normalize_autosave_delay(Some(99_000.0)), 10_000);
        assert_eq!(normalize_autosave_delay(Some(1300.0)), 1500);
        assert_eq!(normalize_autosave_delay(None), 2000);
        assert_eq!(normalize_autosave_delay(Some(f64::NAN)), 2000);
        // A 5s delay holds the save past the old 1s mark.
        let mut dock = live_dock();
        dock.autosave = true;
        dock.autosave_delay_ms = 5000;
        open_live_file(&mut dock, "src/lib.rs", "base\n", "v1");
        dock.tick(0.0);
        dock.take_pending();
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine\n");
        dock.tick(0.1);
        dock.tick(4.9);
        assert!(
            !dock
                .take_pending()
                .iter()
                .any(|fetch| matches!(fetch, DockFetch::FileSave { .. })),
            "delay not yet idle"
        );
        dock.tick(5.1);
        assert!(dock.take_pending().iter().any(|fetch| matches!(
            fetch,
            DockFetch::FileSave { content, .. } if content == "mine\n"
        )));
    }

    #[test]
    fn editor_close_dirty_asks_save_discard_keep() {
        let mut dock = live_dock();
        open_live_file(&mut dock, "src/lib.rs", "base\n", "v1");
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine\n");
        dock.close(Tab::File);
        assert!(dock.confirm_close, "dirty close asks");
        assert!(dock.tabs.contains(&Tab::File), "tab stays");
        dock.confirm_close = false;
        dock.close(Tab::File);
        assert!(dock.confirm_close, "asking again on next close");
        // Save: closes once the save lands clean.
        dock.save_and_close();
        assert!(!dock.confirm_close && dock.close_after_save);
        let pending = dock.take_pending();
        dock.apply(
            &pending[0],
            Ok(DockData::FileSaved {
                version: "v2".into(),
                size: 5,
            }),
        );
        assert!(!dock.tabs.contains(&Tab::File), "saved, then closed");
        assert!(!dock.file_dirty());
        // Discard: edits dropped, nothing stashed.
        dock.open_file("src/lib.rs".into());
        dock.take_pending();
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine2\n");
        dock.close(Tab::File);
        dock.discard_and_close();
        assert!(!dock.tabs.contains(&Tab::File));
        assert!(!dock.file_dirty(), "discarded, not stashed");
        // Failed save-and-close stays open with the error.
        dock.open_file("src/lib.rs".into());
        dock.take_pending();
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("mine3\n");
        dock.close(Tab::File);
        dock.save_and_close();
        let pending = dock.take_pending();
        dock.apply(&pending[0], Err("permission denied".into()));
        assert!(dock.tabs.contains(&Tab::File), "failure stays open");
        assert!(!dock.close_after_save);
        assert!(dock.file_dirty(), "edits kept");
    }

    #[test]
    fn editor_file_tabs_preview_and_kept_follow_v1() {
        // v1 dock/store.test.ts preview cases: a preview
        // open replaces the clean preview in place, a kept
        // open adds beside it, reopening focuses instead
        // of duplicating, and a kept reopen promotes.
        let mut dock = live_dock();
        dock.choose(Tab::Explorer);
        dock.open_file_preview("first.ts".into());
        dock.open_file_preview("next.ts".into());
        assert_eq!(dock.file_tabs, ["next.ts"]);
        assert_eq!(dock.preview_file.as_deref(), Some("next.ts"));
        // Dirty preview is never replaced.
        open_live_file(&mut dock, "next.ts", "saved\n", "v1");
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("unsaved\n");
        dock.open_file_preview("third.ts".into());
        assert_eq!(dock.file_tabs, ["next.ts", "third.ts"]);
        assert_eq!(dock.preview_file.as_deref(), Some("third.ts"));
        assert!(dock.file_dirty_path("next.ts"), "draft kept in its tab");
        // Kept open beside the preview; reopening it
        // focuses, reopening the preview promotes it.
        dock.open_file("fourth.ts".into());
        assert_eq!(dock.file_tabs, ["next.ts", "third.ts", "fourth.ts"]);
        assert_eq!(dock.preview_file.as_deref(), Some("third.ts"));
        dock.open_file("fourth.ts".into());
        assert_eq!(dock.file_tabs.len(), 3, "no duplicate tab");
        dock.open_file("third.ts".into());
        assert_eq!(dock.file_path, "third.ts");
        assert_eq!(dock.preview_file, None, "kept reopen promotes");
        // Closing the shown clean file shows its neighbour;
        // closing a dirty inactive file asks over it.
        dock.close_file("third.ts");
        assert_eq!(dock.file_tabs, ["next.ts", "fourth.ts"]);
        assert_eq!(dock.file_path, "fourth.ts");
        dock.close_file("next.ts");
        assert_eq!(dock.file_path, "next.ts", "dirty close switches to it");
        assert!(dock.confirm_close);
        assert_eq!(dock.file_tabs, ["next.ts", "fourth.ts"], "tab stays");
        dock.discard_and_close();
        assert_eq!(dock.file_tabs, ["fourth.ts"]);
        assert_eq!(dock.file_path, "fourth.ts");
        assert!(!dock.file_dirty(), "discarded, not stashed");
        // Last file tab closing drops the File slot.
        dock.close_file("fourth.ts");
        assert!(dock.file_tabs.is_empty());
        assert!(!dock.tabs.contains(&Tab::File));
    }

    #[test]
    fn editor_find_replace_and_goto_follow_v1() {
        let mut dock = Dock::default();
        // No editable buffer: no find bar (v1 read-only).
        assert!(!dock.open_file_find());
        assert!(!dock.open_file_goto());
        let mut buffer = FileBuffer::empty();
        buffer.base = "Cat cat\nscatter cat\n".into();
        buffer.edit = TextEdit::new(&buffer.base);
        dock.buffer = Some(buffer);
        // Selection seeds the query; typing re-selects.
        dock.buffer.as_mut().unwrap().edit.anchor = 0;
        dock.buffer.as_mut().unwrap().edit.focus = 3;
        assert!(dock.open_file_find());
        assert_eq!(dock.file_find.as_ref().unwrap().query.text, "Cat");
        dock.file_find.as_mut().unwrap().query.text = "cat".into();
        dock.tick(1.0);
        let find = dock.file_find.as_ref().unwrap();
        assert_eq!((find.index, find.count), (Some(0), 4));
        // ⌘G steps and wraps; ⇧⌘G steps back.
        assert!(dock.file_find_next(crate::rest::Step::Next));
        assert_eq!(dock.file_find.as_ref().unwrap().index, Some(1));
        assert!(dock.file_find_next(crate::rest::Step::Prev));
        assert_eq!(dock.file_find.as_ref().unwrap().index, Some(0));
        assert!(dock.file_find_next(crate::rest::Step::Prev));
        assert_eq!(dock.file_find.as_ref().unwrap().index, Some(3));
        // Whole word drops the scatter match.
        dock.toggle_file_find_option("word");
        assert_eq!(dock.file_find.as_ref().unwrap().count, 3);
        // Replace one advances; replace all finishes.
        dock.file_find.as_mut().unwrap().replacement.text = "dog".into();
        dock.replace_file_match();
        assert!(dock.buffer.as_ref().unwrap().edit.text.contains("dog"));
        dock.replace_all_file_matches();
        assert_eq!(
            dock.buffer.as_ref().unwrap().edit.text,
            "dog dog\nscatter dog\n"
        );
        assert!(dock.buffer.as_ref().unwrap().dirty());
        // Bad pattern names itself, count zero.
        dock.toggle_file_find_option("regex");
        dock.file_find.as_mut().unwrap().query.text = "(".into();
        dock.tick(2.0);
        let find = dock.file_find.as_ref().unwrap();
        assert_eq!(find.error.as_deref(), Some("Bad pattern"));
        assert_eq!(find.count, 0);
        // The clear circle empties the query and its
        // error/count with it (v1 SearchField clear).
        dock.clear_file_find_query();
        let find = dock.file_find.as_ref().unwrap();
        assert!(find.query.text.is_empty());
        assert_eq!((find.index, find.count), (None, 0));
        assert!(find.error.is_none());
        // Closing keeps options/replacement for the
        // next open on this file (v1 separate state);
        // the query resets, and ⌘G falls through.
        dock.file_find.as_mut().unwrap().query.text = "dog".into();
        dock.close_file_find();
        let find = dock.file_find.as_ref().unwrap();
        assert!(!find.open);
        assert!(find.query.text.is_empty());
        assert!(find.options.whole_word && find.options.regex);
        assert_eq!(find.replacement.text, "dog");
        assert!(!dock.file_find_next(crate::rest::Step::Next));
        dock.buffer.as_mut().unwrap().edit.anchor = 0;
        dock.buffer.as_mut().unwrap().edit.focus = 0;
        assert!(dock.open_file_find());
        let find = dock.file_find.as_ref().unwrap();
        assert!(find.open && find.query.text.is_empty());
        assert!(find.options.whole_word && find.options.regex);
        assert_eq!(find.replacement.text, "dog");
        // ⌘F while open keeps the standing query.
        dock.file_find.as_mut().unwrap().query.text = "dog".into();
        assert!(dock.open_file_find());
        assert_eq!(dock.file_find.as_ref().unwrap().query.text, "dog");
        // Go to line: range error stays, good entry lands.
        assert!(dock.open_file_goto());
        dock.file_goto.as_mut().unwrap().value.text = "9".into();
        assert!(!dock.submit_file_goto());
        assert_eq!(
            dock.file_goto.as_ref().unwrap().error.as_deref(),
            Some("Line 1 to 3")
        );
        // Editing the entry drops the range error (v1
        // goto `onChange`).
        dock.file_goto.as_mut().unwrap().value.text = "2".into();
        dock.tick(3.0);
        assert!(dock.file_goto.as_ref().unwrap().error.is_none());
        dock.file_goto.as_mut().unwrap().value.text = "2:3".into();
        assert!(dock.submit_file_goto());
        assert!(dock.file_goto.is_none());
        assert_eq!(dock.buffer.as_ref().unwrap().edit.focus, 10);
        // Blur dismisses the bar, range error and all
        // (v1 goto `onBlur`); a second blur is a no-op.
        assert!(dock.open_file_goto());
        dock.file_goto.as_mut().unwrap().value.text = "9".into();
        assert!(!dock.submit_file_goto());
        dock.blur_file_goto();
        assert!(dock.file_goto.is_none());
        dock.blur_file_goto();
        assert!(dock.file_goto.is_none());
        // A file switch closes both bars.
        dock.open_file("src/other.rs".into());
        assert!(dock.file_find.is_none());
    }

    #[test]
    fn search_focus_claims_and_releases_by_key() {
        // Shared `search` fields (r73): focus paints
        // only the claimed field; a late blur from the
        // previous field keeps the next one's edge.
        let mut dock = Dock::default();
        assert!(dock.search_focused.is_empty());
        dock.note_search_focus("diff-find", On::Yes);
        assert_eq!(dock.search_focused, "diff-find");
        dock.note_search_focus("diff-files-filter", On::Yes);
        dock.note_search_focus("diff-find", On::No);
        assert_eq!(dock.search_focused, "diff-files-filter");
        dock.note_search_focus("diff-files-filter", On::No);
        assert!(dock.search_focused.is_empty());
    }

    #[test]
    fn field_shell_matches_kit_states() {
        // v1 kit FieldShell + controls `field`: rest,
        // focus (1.5 accent edge, acc(0.07) wash),
        // invalid (1px #e02e2a winning over focus, wash
        // stays), hover ink(0.10) at rest only.
        for t in [
            Tokens::of(crate::Mode::Dark),
            Tokens::of(crate::Mode::Light),
        ] {
            let rest = crate::field_shell(t, field_fill(t), false, false);
            assert_eq!(rest.fill, field_fill(t));
            assert_eq!((rest.edge_width, rest.edge), (1.0, Color::TRANSPARENT));
            assert_eq!(rest.hover_edge, t.wash(0.10));
            let focused = crate::field_shell(t, field_fill(t), true, false);
            assert_eq!(focused.fill, accent(t).alpha(0.07));
            assert_eq!((focused.edge_width, focused.edge), (1.5, accent(t)));
            assert_eq!(focused.hover_edge, focused.edge);
            let invalid = crate::field_shell(t, field_fill(t), true, true);
            assert_eq!(invalid.fill, accent(t).alpha(0.07));
            assert_eq!((invalid.edge_width, invalid.edge), (1.0, hue(0x00E0_2E2A)));
            assert_eq!(invalid.hover_edge, invalid.edge);
            // The 3px halo is field.invalidRing
            // rgba(224,46,42,0.18), invalid only.
            assert_eq!(invalid.halo, hue(0x00E0_2E2A).alpha(0.18));
            assert_eq!(rest.halo, Color::TRANSPARENT);
            assert_eq!(focused.halo, Color::TRANSPARENT);
            let invalid_rest = crate::field_shell(t, field_fill(t), false, true);
            assert_eq!(invalid_rest.fill, field_fill(t));
            assert_eq!(invalid_rest.edge, hue(0x00E0_2E2A));
            assert_eq!(invalid_rest.hover_edge, invalid_rest.edge);
            // A caller's own rest tone (thread bar over
            // its popover) stands at rest and under an
            // invalid edge; focus wash replaces it.
            let popover = crate::field_shell(t, t.popover_field, false, true);
            assert_eq!(popover.fill, t.popover_field);
            let popover_focused = crate::field_shell(t, t.popover_field, true, false);
            assert_eq!(popover_focused.fill, accent(t).alpha(0.07));
        }
    }

    #[test]
    fn kit_focus_ring_matches_controls() {
        // v1 controls.ts `focus: acc(0.85)`;
        // focusOutline.ts: 2px, offset 0, or 2px out
        // on an accent-filled (primary) control.
        for t in [
            Tokens::of(crate::Mode::Dark),
            Tokens::of(crate::Mode::Light),
        ] {
            assert_eq!(
                crate::kit_focus_ring(t, false),
                (2.0, 0.0, accent(t).alpha(0.85))
            );
            assert_eq!(
                crate::kit_focus_ring(t, true),
                (2.0, 2.0, accent(t).alpha(0.85))
            );
        }
    }

    #[test]
    fn kit_glyph_lights_only_unoverridden_rest_ink() {
        // v1 kit/IconButton.tsx: lit ink loses to
        // disabled, active, and caller colour.
        assert!(crate::kit_glyph_lights(false, false, false));
        assert!(!crate::kit_glyph_lights(true, false, false));
        assert!(!crate::kit_glyph_lights(false, true, false));
        assert!(!crate::kit_glyph_lights(false, false, true));
    }

    #[test]
    fn dock_tab_label_keeps_a_character_whole_at_the_cap() {
        // v1 dock/store.test.ts at fa16153.
        let family = "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}";
        assert_eq!(
            dock_tab_label(&format!("  {}{family}  ", "a".repeat(79))),
            "a".repeat(79)
        );
        assert_eq!(
            dock_tab_label(&format!("{}{family}", "a".repeat(72))),
            format!("{}{family}", "a".repeat(72))
        );
        assert_eq!(dock_tab_label("  Changes  "), "Changes");
        assert_eq!(dock_tab_label("   "), "");
    }

    #[test]
    fn tab_menu_rename_move_and_bulk_close_follow_v1() {
        // v1 dock/documents.tsx DockTabMenu: rename sticks
        // (empty clears, preview tab keeps open), move
        // swaps within the strip, bulk close skips dirty
        // file tabs and keeps the menu's chip shown.
        let mut dock = live_dock();
        dock.choose(Tab::Changes);
        dock.choose(Tab::Explorer);
        dock.open_file_preview("first.ts".into());
        dock.open_file("second.ts".into());
        // Rename the preview file chip: label sticks and
        // the preview mark drops (kept open).
        dock.preview_file = Some("first.ts".into());
        dock.open_tab_menu(TabRef::File("first.ts".into()));
        dock.begin_tab_rename();
        dock.tab_rename.text = "  My notes  ".into();
        dock.commit_tab_rename();
        assert_eq!(
            dock.chip_label(&TabRef::File("first.ts".into())),
            "My notes"
        );
        assert_eq!(dock.preview_file, None, "renamed preview keeps open");
        assert!(dock.tab_menu.is_none());
        // Empty rename clears the override.
        dock.open_tab_menu(TabRef::File("first.ts".into()));
        dock.begin_tab_rename();
        dock.tab_rename.text = " ".into();
        dock.commit_tab_rename();
        assert_eq!(
            dock.chip_label(&TabRef::File("first.ts".into())),
            "first.ts"
        );
        // Move panel and file chips; ends are no-ops.
        dock.move_tab(&TabRef::Panel(Tab::Explorer), -1);
        assert_eq!(dock.tabs[0], Tab::Explorer);
        dock.move_tab(&TabRef::Panel(Tab::Explorer), -1);
        assert_eq!(dock.tabs[0], Tab::Explorer, "left end stays");
        dock.move_tab(&TabRef::File("second.ts".into()), -1);
        assert_eq!(dock.file_tabs, ["second.ts", "first.ts"]);
        // Dirty second.ts: close others from Changes keeps
        // Changes and the dirty file tab, drops the rest.
        open_live_file(&mut dock, "second.ts", "saved\n", "v1");
        dock.buffer.as_mut().unwrap().edit = TextEdit::new("unsaved\n");
        assert!(dock.any_dirty_tab());
        dock.bulk_close_tabs(BulkClose::Others(&TabRef::Panel(Tab::Changes)));
        assert_eq!(dock.tabs, [Tab::Changes, Tab::File]);
        assert_eq!(dock.file_tabs, ["second.ts"], "dirty tab stays");
        assert_eq!(dock.active, Some(Tab::Changes));
        // Close all still spares the dirty tab.
        dock.bulk_close_tabs(BulkClose::All);
        assert_eq!(dock.tabs, [Tab::File]);
        assert_eq!(dock.file_tabs, ["second.ts"]);
        assert!(dock.file_dirty_path("second.ts"), "edits kept");
    }

    #[test]
    fn dock_strip_persists_per_thread_with_rename_and_foreign_tabs() {
        // v1 dock/store.ts: the strip saves per thread
        // (`koko.dock.thread.<id>`) and restoreChoice
        // validates it back; tabs Rune cannot paint yet
        // survive the round trip instead of being erased.
        let dir = std::env::temp_dir().join(format!("koko-rune-dock-state-{}", std::process::id()));
        let path = dir.join("device-prefs.json");
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            &path,
            serde_json::json!({
                "koko.notes.tabs": {"tabs": [], "active": null},
                "koko.dock.thread.t1": {
                    "open": true,
                    "tabs": ["changes", "swarm", "file:project:src/a.rs",
                             "file:project:../escape.rs", "changes", "bogus",
                             "file:thread:notes.md"],
                    "tab": "file:project:src/a.rs",
                    "width": 640,
                    "instant": true,
                    "labels": {"changes": "  Work  ", "swarm": "Deck",
                               "file:project:src/a.rs": "Alpha",
                               "notes": "closed tab label"},
                    "preview": "file:project:src/a.rs",
                },
            })
            .to_string(),
        )
        .unwrap();
        let mut dock = live_dock();
        dock.restore_dock_state_from(path.clone());
        assert!(dock.open);
        assert_eq!(dock.tabs, [Tab::Changes, Tab::File]);
        assert_eq!(dock.file_tabs, ["src/a.rs"]);
        assert_eq!(dock.active, Some(Tab::File));
        assert_eq!(dock.file_path, "src/a.rs");
        assert_eq!(dock.preview_file.as_deref(), Some("src/a.rs"));
        assert_eq!(dock.chip_label(&TabRef::Panel(Tab::Changes)), "Work");
        assert_eq!(dock.chip_label(&TabRef::File("src/a.rs".into())), "Alpha");
        assert_eq!(dock.dock_width, 640.0);
        // Rename through the tab menu, then the tick
        // drain persists it; sibling prefs survive.
        dock.open_tab_menu(TabRef::Panel(Tab::Changes));
        dock.begin_tab_rename();
        dock.tab_rename.text = "Renamed".into();
        dock.commit_tab_rename();
        dock.tick(10.0);
        let doc: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert!(doc.get("koko.notes.tabs").is_some(), "siblings kept");
        let saved = &doc["koko.dock.thread.t1"];
        assert_eq!(
            saved["tabs"],
            serde_json::json!([
                "changes",
                "swarm",
                "file:project:src/a.rs",
                "file:thread:notes.md"
            ]),
            "foreign tabs kept, unsafe/unknown dropped"
        );
        assert_eq!(saved["labels"]["changes"], "Renamed");
        assert_eq!(saved["labels"]["swarm"], "Deck");
        assert_eq!(saved["width"], 640.0);
        assert_eq!(saved["instant"], false);
        // A fresh dock for the same thread restores the
        // rename; another thread starts from DEFAULT.
        let mut again = live_dock();
        again.restore_dock_state_from(path.clone());
        assert_eq!(again.chip_label(&TabRef::Panel(Tab::Changes)), "Renamed");
        let mut other = Dock {
            thread_id: "t2".into(),
            ..Dock::default()
        };
        other.restore_dock_state_from(path);
        assert!(!other.open && other.tabs.is_empty() && other.active.is_none());
        drop(std::fs::remove_dir_all(dir));
    }

    #[test]
    fn seeded_dock_never_fetches() {
        let mut dock = Dock::seeded("changes");
        dock.set_context("t1", "p1", "Live", "/work/app", Link::Online);
        dock.choose(Tab::Notes);
        dock.tick(100.0);
        assert!(dock.take_pending().is_empty());
        assert_eq!(dock.project_name, "Alpha Service");
    }
}
