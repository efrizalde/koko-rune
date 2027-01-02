//! R3 projects: sidebar org controls + create/search.
//! v1 record: docs/projects-r3.md (b482d8f `sidebar/rows.tsx`
//! SectionLabel/AddProjectButton, `sidebar/model.ts` filter,
//! `sidebar/activity.ts` sections, `groups/add.ts` create).
//! Repository create picks folders with the system panel
//! (v1 6b5042c `dialogs/NewProject.tsx`): one folder appends
//! an optimistic card and queues `projects.add { path, name }`
//! for poll; several ask which is Main, create that, then
//! open the folders review for the rest (Save is
//! `projects.roots.apply`, nothing granted before it). Group
//! create picks the parent folder with the system panel and
//! opens the v1 checklist sheet (`dialogs/
//! GroupProject.tsx` + `groups/Checklist.tsx`): the sheet
//! sends `projects.scan_repos { path }`, nothing ticked, and
//! `Add group` (enabled at 2+ members) appends the optimistic
//! card and sends `projects.add { path, name, kind: "group",
//! members }`. Both settles fold through [`settle_add`]:
//! success adopts the daemon id (and closes the sheet),
//! failure removes the card and names the error in the sheet
//! (group) or under the section header (repository). Menus,
//! the create dialog, the sheet, and the search palette live
//! in `overlay`.

mod overlay;
pub mod recent;

pub(crate) use overlay::{FOLDER_PLUS, FOLDERS, Kind as AddKind, TAG, pick_folders};
pub use overlay::{draft_picker, overlay};
pub use recent::logical_key_for;

use rune::{Color, El, TextEdit, col, el, icon, row};

use crate::{
    ALERT, ANTENNA, ARCHIVE, CHECK, CHEV_D, CHEV_R, FOLDER, HOURGLASS, LAYERS, MAIL, MARK, PIN,
    State, Status, Tokens, WORKING_RING, glyph, hue, label,
};

/// v1 `pinFilled`: the pinned state's filled pin
/// (hover Unpin + resting status glyph), where the
/// outline `PIN` is the unpinned hover action.
static PIN_FILLED: rune::Icon = glyph(
    "pin-filled",
    r#"<path d=\"M14.5 3.5a2.8 2.8 0 0 1 4 4L13 13l-4-4Z\" fill=\"currentColor\" stroke=\"currentColor\" stroke-width=\"1.7\" stroke-linejoin=\"round\"/><path d=\"m9.5 14.5-4.5 4.5M7 10l7 7\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\"/>"#,
);

/// v1 `statusMonitoring` (nav/glyphs.ts `radar-02`):
/// the monitoring state's radar sweep.
pub(crate) static RADAR: rune::Icon = glyph(
    "status-monitoring",
    r#"<path d="M12 12 19.5 4.5M12 5a7 7 0 1 0 7 7M12 8.5a3.5 3.5 0 1 0 3.5 3.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/><circle cx="12" cy="12" r="1.4" fill="currentColor"/>"#,
);

/// v1 `N.stop` (nav/glyphs.ts `stop-filled`): the
/// stopped child's filled square.
static CHILD_STOP: rune::Icon = glyph(
    "child-stop",
    r#"<rect x="6" y="6" width="12" height="12" rx="2.5" fill="currentColor"/>"#,
);

/// v1 `A.dismissThread` (motion/actionGlyphs.ts):
/// the Line set `archive-x`, stroke 1.75.
static DISMISS_CHILD: rune::Icon = glyph(
    "dismiss-child",
    r#"<path d=\"M21 12 V7 L12 2.5 L3 7 V17 L12 21.5\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.75\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/><path d=\"M3 7 L12 11.5 L21 7 M12 11.5 V21.5\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.75\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/><path d=\"M7.5 4.75 L16.5 9.25 V11.5\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.75\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/><path d=\"M15.5 15.5 L20.5 20.5M20.5 15.5 L15.5 20.5\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.75\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>"#,
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum View {
    #[default]
    Projects,
    Activity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    #[default]
    All,
    Pinned,
    Working,
}

/// v1 `ThreadActivityState` (`threads.list` activity
/// summary `state`): background work the thread's own
/// status word does not carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityState {
    Working,
    Monitoring,
}

/// v1 `PendingRequestKind`: what a waiting request
/// asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingKind {
    Approval,
    Question,
}

impl PendingKind {
    /// v1 `pendingBadge` words for this kind.
    pub fn badge(self) -> &'static str {
        match self {
            Self::Approval => "Pending approval",
            Self::Question => "Needs input",
        }
    }
}

/// v1 `ThreadPending`: what the thread's own waiting
/// request asks for, and what its delegated agents
/// wait on. At least one leg is always set.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pending {
    pub own: Option<PendingKind>,
    pub child: Option<PendingKind>,
}

/// One thread's live signals from the last list read
/// (v1 nav `activity` + `pending` at 4dcaca7).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Signals {
    pub activity: Option<ActivityState>,
    pub pending: Option<Pending>,
}

impl Signals {
    /// Any waiting request, own or delegated (v1
    /// `nav.pending[id]` presence).
    pub fn waiting(self) -> bool {
        self.pending.is_some()
    }

    /// A delegated descendant waits (v1
    /// `pending[id]?.child`): the blocked claim.
    pub fn child_waiting(self) -> bool {
        self.pending.is_some_and(|pending| pending.child.is_some())
    }

    /// v1 `pendingBadge(status, pending)`: an
    /// awaiting-approval row names its own wait
    /// ("Pending" while the daemon names no kind);
    /// otherwise a waiting delegated agent names its.
    pub fn badge(self, th: &crate::Thread) -> Option<&'static str> {
        if th.status == Status::Pending {
            Some(
                self.pending
                    .and_then(|pending| pending.own)
                    .map_or("Pending", PendingKind::badge),
            )
        } else {
            self.pending
                .and_then(|pending| pending.child)
                .map(PendingKind::badge)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Menu {
    #[default]
    None,
    View,
    Filter,
    Add,
}

/// Daemon-shaped create request. `scan` runs
/// `projects.scan_repos { path }` for the checklist sheet;
/// otherwise `projects.add { path, name }`, plus
/// `kind: "group"` and `members` when `group`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddRequest {
    pub path: String,
    pub name: String,
    pub group: bool,
    /// Active space the add lands in (v1
    /// `addProjectToCurrentSpace`); `None` = no space
    /// active, the daemon default decides.
    pub space_id: Option<String>,
    /// Member paths relative to `path` (`.` = the folder
    /// itself), daemon order; group adds only.
    pub members: Vec<String>,
    pub scan: bool,
    /// Extra folders picked with the main one (v1
    /// NewProject): reviewed after the add settles, saved
    /// only by `projects.roots.apply`.
    pub extra_folders: Vec<String>,
}

/// One repository the scan found (v1 `RepoCandidate`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// Relative to the group folder; `.` for itself.
    pub path: String,
    pub name: String,
    /// Current branch, or the short SHA when detached.
    pub branch: Option<String>,
    pub detached: bool,
    /// A submodule of this candidate path: listed dimmed,
    /// not selectable (v1 `isSelectable`).
    pub submodule_of: Option<String>,
    /// Came from "Add folder…" rather than the scan.
    pub added: bool,
}

impl Candidate {
    pub fn selectable(&self) -> bool {
        self.submodule_of.is_none()
    }
}

/// A settled `projects.scan_repos` (v1
/// `ProjectsScanReposResult`, fields the sheet paints).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scan {
    pub path: String,
    /// Folder name, the default project name.
    pub name: String,
    /// `.` first, then by path (daemon order).
    pub candidates: Vec<Candidate>,
    /// Set when the folder is already a project.
    pub existing_project_id: Option<String>,
}

/// What a settled [`AddRequest`] carries back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// `projects.add` answered: the daemon project id.
    Added(String),
    /// `projects.scan_repos` answered for the sheet.
    Scanned(Box<Scan>),
}

/// The v1 "New group project" checklist sheet state.
#[derive(Debug)]
pub struct Sheet {
    pub path: String,
    pub name: TextEdit,
    pub scan: Option<Scan>,
    /// Ticked member paths, daemon order; starts empty —
    /// nothing is ticked until the user ticks it.
    pub selected: Vec<String>,
    pub loading: bool,
    /// Scan/add failure line, painted in the sheet (v1
    /// `error`); toggling a row clears it.
    pub error: Option<String>,
    /// `projects.add` is out: "Adding…", cancel/add disabled,
    /// the sheet stays until the project exists.
    pub busy: bool,
}

impl Sheet {
    /// v1 `canAdd`: scanned, 2+ members, not already a
    /// project, named, not busy.
    pub fn can_add(&self) -> bool {
        self.scan
            .as_ref()
            .is_some_and(|scan| scan.existing_project_id.is_none())
            && selection_error(&self.selected).is_none()
            && !self.busy
            && !self.name.text.trim().is_empty()
    }
}

/// v1 NewProject sheet: several folders picked at once,
/// picker order never decides Main.
#[derive(Debug)]
pub struct NewProject {
    pub paths: Vec<String>,
    pub main: String,
    pub busy: bool,
    pub error: Option<String>,
}

/// Folders review after a multi-folder create (the bounded
/// slice of v1 `dialogs/Folders.tsx` this lane ships: main
/// pinned, extras removable, Save applies the whole list;
/// alias/access/browse/add-existing stay owed).
#[derive(Debug)]
pub struct FoldersReview {
    pub project_id: String,
    pub main_path: String,
    pub extras: Vec<String>,
    pub busy: bool,
    pub error: Option<String>,
}

/// One background clone (v1 `ProjectClone`, a29d4c6
/// `dialogs/CloneProject.tsx` + `projectClone.ts`): the
/// daemon owns the clone, its folder checks and failure
/// classes; the sheet only words what it reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneStatus {
    Cloning,
    Failed,
    Done,
}

/// Live clone progress (v1 `CloneProgress`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneProgress {
    /// `fetching` or `checking-out`.
    pub phase: String,
    pub percent: i64,
    pub bytes_done: Option<u64>,
    pub bytes_per_sec: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneRow {
    pub id: String,
    pub name: String,
    pub path: String,
    pub shallow: bool,
    pub status: CloneStatus,
    pub progress: Option<CloneProgress>,
    /// Failure hint/title the daemon reported (v1
    /// `problem.hint ?? problem.title`).
    pub problem: Option<String>,
}

/// One `projects.clone.*` call. Mutations re-read the list
/// before settling, exactly v1's `act()` (run, then load).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CloneCall {
    List,
    Start {
        url: String,
        /// `None` = daemon picks beside the other projects.
        folder: Option<String>,
        shallow: bool,
        space_id: Option<String>,
    },
    Cancel {
        clone_id: String,
    },
    Retry {
        clone_id: String,
        shallow: bool,
    },
    Dismiss {
        clone_id: String,
    },
}

impl CloneCall {
    /// v1 `act(run, action)` wording for a refused call.
    pub fn action(&self) -> &'static str {
        match self {
            Self::List => "read the clones",
            Self::Start { .. } => "start the clone",
            Self::Cancel { .. } => "cancel the clone",
            Self::Retry { .. } => "try the clone again",
            Self::Dismiss { .. } => "dismiss the clone",
        }
    }
}

/// What a settled [`CloneCall`] carries back: the re-read
/// list, plus the mutation's own refusal when it failed
/// (v1 names it, then still loads).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneOutcome {
    pub clones: Vec<CloneRow>,
    pub error: Option<String>,
}

/// The v1 "Clone a repository" sheet (500 wide). Closing
/// leaves a running clone going; reopening re-reads the
/// list and shows it again.
#[derive(Debug, Default)]
pub struct CloneSheet {
    pub url: TextEdit,
    pub folder: TextEdit,
    pub shallow: bool,
    /// A `projects.clone.start` is out ("Starting…").
    pub busy: bool,
    pub error: Option<String>,
    pub clones: Vec<CloneRow>,
    /// A clone call is out; the 1s poll waits for it.
    pub in_flight: bool,
    /// Last poll send (poll-clock seconds).
    pub last_poll: f64,
}

impl CloneSheet {
    pub fn any_cloning(&self) -> bool {
        self.clones.iter().any(|c| c.status == CloneStatus::Cloning)
    }
}

/// Whether the daemon answers `projects.clone.*` (v1
/// `supportsProjectClone`, feature `projects.clone.v1`);
/// without it the clone menu entry stays hidden.
pub fn clone_supported(s: &State) -> bool {
    s.features
        .local_features
        .iter()
        .any(|f| f == crate::protocol::PROJECTS_CLONE_FEATURE)
}

/// v1 `looksLikeRepositoryAddress`: a quick check before
/// calling the daemon — something git takes as an address.
pub fn looks_like_repository_address(text: &str) -> bool {
    let value = text.trim();
    if value.is_empty()
        || value.chars().any(char::is_whitespace)
        || value.starts_with('-')
        || value.contains("::")
    {
        return false;
    }
    if ["https://", "http://", "ssh://", "git://", "file://"]
        .iter()
        .any(|scheme| value.starts_with(scheme))
        || value.starts_with('/')
    {
        return true;
    }
    // Windows path `C:\…`.
    let bytes = value.as_bytes();
    if bytes.len() > 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\' {
        return true;
    }
    // scp-like `git@host:org/repo`.
    let word = |part: &str| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '-'))
    };
    match value.split_once('@') {
        Some((user, rest)) => match rest.split_once(':') {
            Some((host, _)) => word(user) && word(host),
            None => false,
        },
        None => false,
    }
}

/// One line for a clone's state (v1 `cloneStatusLine` +
/// `cloneProgressLabel`): live progress, its failure hint,
/// or that it was added.
pub fn clone_status_line(clone: &CloneRow) -> String {
    match clone.status {
        CloneStatus::Done => format!("Added {}", clone.name),
        CloneStatus::Failed => clone
            .problem
            .clone()
            .unwrap_or_else(|| "The clone failed.".to_owned()),
        CloneStatus::Cloning => {
            let Some(progress) = &clone.progress else {
                return "Adding\u{2026}".to_owned();
            };
            let phase = if progress.phase == "checking-out" {
                "Checking out"
            } else {
                "Cloning"
            };
            let mut parts = vec![format!("{phase} {}%", progress.percent)];
            if let Some(bytes) = progress.bytes_done {
                parts.push(crate::dock_rpc::format_bytes(bytes));
            }
            if let Some(rate) = progress.bytes_per_sec {
                parts.push(format!("{}/s", crate::dock_rpc::format_bytes(rate)));
            }
            parts.join(" \u{b7} ")
        }
    }
}

#[derive(Debug, Default)]
pub struct Create {
    pub group: bool,
    pub path: TextEdit,
    pub name: TextEdit,
}

/// Manual settled mark (v1 nav `settled`, persisted
/// in prefs under that key): the `last_seq` when the
/// reader settled the thread by hand and when (unix
/// ms, v1 `Date.now()`). v1 writes it only when the
/// daemon's settle answer carries no `older_at` (a
/// daemon too old for the field); locally it is
/// recorded at the optimistic settle and cleared
/// once a list read shows the daemon stamp, newer
/// events, or a running/awaiting row
/// (`noteConfirmedThread`), on reopen, on pin, and
/// on a refused settle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettledMark {
    pub seq: i64,
    pub at: i64,
}

/// One row's mark as the row model reads it: raw
/// presence stamps Reopen in Projects/Recents
/// (`settleOf`/Recents read `nav.settled` presence),
/// while `at` is set only when the mark is live for
/// Activity grouping (v1 `manual`: seq-matched,
/// read, unmentioned, no attention filter), where
/// it also orders the open Settled section.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Mark {
    pub present: bool,
    pub at: Option<i64>,
}

#[derive(Debug, Default)]
pub struct Ui {
    pub view: View,
    pub filter: Filter,
    /// Agent dimension (v1 `SidebarFilter.agent`): only
    /// threads of this provider kind paint.
    pub agent: Option<String>,
    /// Tag dimension (v1 `SidebarFilter.tag`): only
    /// threads carrying this tag paint (case-insensitive).
    pub tag: Option<String>,
    /// Bell attention filter (v1 `attentionFilter`): only
    /// threads needing attention paint, in both views.
    pub attention: bool,
    /// Waved-off attention claims by thread id: the
    /// `last_seq` at dismissal (v1 `attentionDismissals`,
    /// persisted in nav prefs under that key); newer
    /// events bring a blocked/failed claim back.
    pub dismissals: std::collections::HashMap<String, i64>,
    /// Manual settled marks by thread id (see
    /// [`SettledMark`]).
    pub settled_marks: std::collections::BTreeMap<String, SettledMark>,
    /// Live activity per thread id (v1 nav `activity`,
    /// from `threads.list` summaries; session-only,
    /// replaced whole on each list read, local rows
    /// winning an id another machine also lists).
    pub activity: std::collections::HashMap<String, ActivityState>,
    /// Waiting requests per thread id (v1 nav
    /// `pending`, same read and merge as `activity`).
    pub pending: std::collections::HashMap<String, Pending>,
    /// Settled threads per project still on the
    /// daemon (v1 state `omitted`): the Show-more
    /// counts in both views, replaced whole on each
    /// list read. Session-only; a relaunch re-reads
    /// the bounded first list.
    pub omitted: Vec<(String, u64)>,
    /// Finished-unseen marks by thread id (v1 nav
    /// `automaticUnread`, persisted as prefs `unread`):
    /// the relaunch record rows seed from in
    /// `apply_lists`; poll syncs present local rows
    /// back into it, so every set/clear site records
    /// without its own save, and a thread missing
    /// from a list keeps its mark. The manual mark
    /// rides this record too until the daemon's
    /// `threads.unread.set` lands (v1's fallback for
    /// a daemon without the method).
    pub automatic_unread: std::collections::BTreeSet<String>,
    /// Unsettled `@you` reminders (v1 `mentionReminders`,
    /// persisted in nav prefs under that key), oldest
    /// first; the bell menu reads them newest first.
    pub mentions: Vec<crate::attention::MentionReminder>,
    /// Last deadline wake reminded about per thread
    /// (v1 nav `snoozeWokeSeen`, persisted in nav
    /// prefs under that key): one reminder per snooze,
    /// however many restarts see the marker.
    pub snooze_woke_seen: std::collections::BTreeMap<String, String>,
    /// Bell right-click menu anchor (window points, v1
    /// `ContextMenu at`); `None` = closed.
    pub bell_menu: Option<(f32, f32)>,
    /// Thread the below-fold pill last scrolled to; rows
    /// up to it count as revealed, so the pill leaves
    /// like v1's exit once its named row is in view.
    /// Rune reports no scroll offset, so a manual scroll
    /// past the fold cannot retire it (named in
    /// docs/pal-r47.md).
    pub pill_revealed: Option<String>,
    /// Row key the pill asked to reveal; poll scrolls it
    /// into view (v1 `focusRow`).
    pub pill_scroll: Option<String>,
    /// Show-current-thread outline (v1 `revealedId`):
    /// flat row index + deadline (ms); the row paints
    /// the focus ring until it passes (1600ms).
    pub reveal_outline: Option<(usize, u64)>,
    /// Row the reveal press asked to scroll to:
    /// (activity list?, flat index); poll scrolls it
    /// into its list (v1 `scrollToItem`, two rows of
    /// context is the renderer's own margin here).
    pub reveal_scroll: Option<(bool, usize)>,
    pub hide_empty: bool,
    /// Sidebar thread row under the pointer (v1 row
    /// `useHover`): its resting glyph swaps for the
    /// pin + archive/settle/wake actions.
    pub hover_thread: Option<usize>,
    /// Activity section header under the pointer (v1
    /// `ActivityHeader` `useHover`): hovering Settled
    /// undims its chevron, label and count.
    pub hover_activity_section: Option<&'static str>,
    /// ThreadPeek hover state (v1 `ThreadPeek` dwell):
    /// the row, its anchor, and whether it opened.
    pub peek: Option<crate::thread_cue::Peek>,
    /// When the last peek closed (ms); gliding to an
    /// adjacent row inside the skip window opens the
    /// next peek at once (v1 `TOOLTIP_SKIP_MS`).
    pub peek_closed_at_ms: Option<u64>,
    /// Last thread-row press (flat index, ms) for the
    /// double-click rename entry (v1 `clickCount === 2`).
    pub last_row_press: Option<(usize, u64)>,
    /// Activity sections folded shut (v1 nav
    /// `activityCollapsed`), persisted in sidebar
    /// prefs; Settled is the inverse flag below,
    /// closed until opened and never persisted.
    pub activity_collapsed: std::collections::BTreeSet<&'static str>,
    /// Settled section open (v1 `activityCollapsed
    /// .settled === false`); picking the Projects
    /// view forgets it (`rememberedActivitySections`),
    /// and prefs never carry it, so a relaunch also
    /// starts Settled closed.
    pub activity_settled_open: bool,
    /// Threads whose nested children the reader
    /// expanded or folded (v1 nav `sidebarExpanded`):
    /// session-only, absent reads open in Activity
    /// (v1 `activityRows` passes `() => true` as the
    /// default), so only a fold is ever recorded
    /// against the default.
    pub children_expanded: std::collections::HashMap<String, bool>,
    /// Child rows the reader dismissed (v1 nav
    /// `dismissed`): session-only, starts empty each
    /// launch like v1's nav state. A dismissal ends
    /// that child's last run, not the child: it
    /// paints again while viewed or working (v1
    /// `dismissedChildren`, sidebar/model.ts).
    pub dismissed_children: std::collections::BTreeSet<String>,
    /// Group each project's threads by worktree (v1
    /// nav `groupByWorktree`, a29d4c6 #267): main-checkout
    /// threads keep the plain list, each worktree follows
    /// as a labeled cluster. View-only; default off.
    pub group_by_worktree: bool,
    /// Worktree clusters folded shut, by
    /// [`worktree_fold_key`] (v1 `worktreeFolded`).
    pub worktree_folded: std::collections::BTreeSet<String>,
    /// Recents (free chats) folded shut (v1
    /// `collapsed[FREE_CHAT_PROJECT_ID]`); a filter
    /// or the bell forces the section open.
    pub recents_collapsed: bool,
    /// Project cards folded shut, by project id (v1
    /// `collapsed`, persisted in nav prefs beside
    /// Recents under the free-chat id). The cards
    /// themselves carry the live flag; this set is
    /// the relaunch record `apply_lists` seeds from
    /// and poll syncs back into.
    pub collapsed_projects: std::collections::BTreeSet<String>,
    /// Projects whose Settled group the reader
    /// opened (v1 `olderOpen`, persisted).
    pub older_open: std::collections::BTreeSet<String>,
    /// Projects whose Snoozed group the reader
    /// opened (v1 `snoozedOpen`, persisted).
    pub snoozed_open: std::collections::BTreeSet<String>,
    /// A live list has landed, so the fold sets may
    /// sync from the cards; before that they hold
    /// the loaded prefs untouched (seeded cards
    /// must never overwrite them).
    pub folds_live: bool,
    /// The reader's project order (v1 nav
    /// `projectOrder`): ids in sidebar order;
    /// projects it does not mention follow
    /// alphabetically (v1 `orderProjects`).
    pub project_order: Vec<String>,
    /// Sidebar prefs loaded live; seeded/test
    /// state neither reads nor writes the file.
    pub prefs_loaded: bool,
    /// Last prefs JSON written (poll dedupe);
    /// moves only on a successful write.
    pub prefs_saved: String,
    /// Prefs JSON whose last write failed, so the
    /// failure is named once while later polls
    /// keep retrying it.
    pub prefs_save_failed: String,
    pub menu: Menu,
    pub search_open: bool,
    pub query: TextEdit,
    /// Last-used projects, most recent first (v1
    /// `recentProjects`, persisted in sidebar prefs):
    /// logical-project keys, capped, free chat never
    /// recorded. Opening a thread or sending in one
    /// records; agent activity never does.
    pub recent_projects: Vec<String>,
    /// New-chat headline project picker open (v1
    /// draft `projectPicker`).
    pub draft_picker_open: bool,
    /// Picker search field.
    pub draft_picker_query: TextEdit,
    /// Arrow-picked picker entry, remembered against
    /// the query it was picked under; typing again
    /// re-highlights the first match (v1).
    pub draft_picker_highlight: Option<recent::Entry>,
    pub draft_picker_highlight_query: String,
    pub create: Option<Create>,
    /// Several folders picked: choose Main (v1 NewProject).
    pub new_project: Option<NewProject>,
    /// Extra folders awaiting review/Save after create.
    pub folders_review: Option<FoldersReview>,
    /// The clone sheet (v1 `CloneProject` dialog).
    pub clone_sheet: Option<CloneSheet>,
    /// The group checklist sheet, over the create dialog.
    pub sheet: Option<Sheet>,
    /// Queued repository `projects.add` requests; poll
    /// drains them to the daemon client when one exists.
    /// Group scan/add send directly from the sheet (v1
    /// throws "Not connected" instead of queueing).
    pub pending_adds: Vec<AddRequest>,
    /// Last failed add, painted under the section header
    /// until the next create attempt.
    pub add_error: Option<String>,
}

impl Ui {
    /// Whether row `idx` wears the reveal outline now
    /// (v1 `revealedId === row.thread.id`).
    pub fn reveal_outlined(&self, idx: usize) -> bool {
        self.reveal_outline
            .is_some_and(|(at, until)| at == idx && crate::thread_cue::now_ms() < until)
    }

    pub fn filtering(&self) -> bool {
        self.filter != Filter::All || self.agent.is_some() || self.tag.is_some() || self.attention
    }

    /// v1 `isFiltering` (the bell is separate there): the
    /// three filter dimensions, for summary/empty copy.
    pub fn dimensions(&self) -> bool {
        self.filter != Filter::All || self.agent.is_some() || self.tag.is_some()
    }

    /// Header summary while filtering (v1 `filterSummary`):
    /// "Pinned", "Codex", "urgent", "Pinned Codex · urgent".
    pub fn summary(&self) -> Option<String> {
        if !self.dimensions() {
            return None;
        }
        let threads = match self.filter {
            Filter::All => None,
            Filter::Pinned => Some("Pinned"),
            Filter::Working => Some("Working"),
        };
        let head = [threads, self.agent.as_deref().map(provider_label)]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        let parts = [(!head.is_empty()).then_some(head), self.tag.clone()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        Some(parts.join(" \u{b7} "))
    }

    /// Empty-list copy (v1 `filterEmptyText`); the bell
    /// alone keeps its caught-up line at the call site.
    pub fn empty_text(&self) -> String {
        let agent = self
            .agent
            .as_deref()
            .map(|kind| format!("{} ", provider_label(kind)))
            .unwrap_or_default();
        if let Some(tag) = &self.tag {
            return format!("No {agent}threads tagged {tag}");
        }
        match self.filter {
            Filter::Pinned => format!("No pinned {agent}threads"),
            Filter::Working => format!("No {agent}threads are working"),
            Filter::All => format!("No {agent}threads"),
        }
    }

    /// v1 Clear filters (`DEFAULT_FILTER`): all three
    /// dimensions reset; the bell is not a dimension.
    pub fn clear_filters(&mut self) {
        self.filter = Filter::All;
        self.agent = None;
        self.tag = None;
    }
}

/// v1 filter semantics (`threadMatchesFilter`):
/// Pinned keeps pinned threads; Working keeps
/// running and awaiting-approval ones plus any
/// thread with background activity (working or
/// monitoring), whatever its status word.
pub fn thread_visible(status: Status, filter: Filter, activity: Option<ActivityState>) -> bool {
    match filter {
        Filter::All => true,
        Filter::Pinned => status == Status::Pinned,
        Filter::Working => {
            matches!(status, Status::Running | Status::Pending) || activity.is_some()
        }
    }
}

/// Whether a project header is the active one (v1
/// `buildRows` at 4dcaca7): no thread selected and
/// the open draft targets this project. The active
/// header paints the stronger tint (ink 0.09 over
/// the 0.04 card tint, hover included) and its
/// press toggles the fold; every other header's
/// press starts a new thread in the project (v1
/// `ProjectHeader` onClick). An id-less seeded card
/// is never active: the draft carries no project.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn project_header_active(
    new_chat: bool,
    draft_project: Option<&str>,
    project_id: &str,
) -> bool {
    new_chat && !project_id.is_empty() && draft_project == Some(project_id)
}

/// What a project header press does (v1
/// `ProjectHeader` onClick at 4dcaca7): while the
/// inline rename is open the press is the field's,
/// not the header's; the active project's header
/// toggles its fold; an inactive project's header
/// starts a new thread in it. Folding an inactive
/// project is the chevron's own press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectHeaderPress {
    Toggle,
    NewThread,
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn project_header_press(active: bool, renaming: bool) -> Option<ProjectHeaderPress> {
    if renaming {
        None
    } else if active {
        Some(ProjectHeaderPress::Toggle)
    } else {
        Some(ProjectHeaderPress::NewThread)
    }
}

/// Group header badge words (v1 `repoBadge` in
/// `packages/koko-client/src/groups.ts` at 4dcaca7):
/// "3 repos", singular at one.
pub fn repo_badge_label(members: usize) -> String {
    if members == 1 {
        "1 repo".to_owned()
    } else {
        format!("{members} repos")
    }
}

/// Accessible name of a group project header (v1
/// `groupRowLabel` at 4dcaca7): "acme, group of 3
/// repositories". A plain project's header speaks
/// its name alone.
pub fn group_row_label(name: &str, members: usize) -> String {
    if members == 1 {
        format!("{name}, group of 1 repository")
    } else {
        format!("{name}, group of {members} repositories")
    }
}

/// The group badge after the project name (v1
/// `groups/RepoBadge.tsx` at 4dcaca7): an 18px
/// capsule, ink 0.06 (0.08 emphasized — the active
/// header; v1 also lifts it on hover, which the
/// Rune header does not track), 11/500 secondary
/// words that never truncate (the name does), and
/// a 6px warning dot ahead of the count while a
/// member is missing on disk. The hover card
/// naming the folder and members stays owed.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameters; an enum would only rename them"
)]
pub fn repo_badge(members: usize, member_missing: bool, emphasized: bool, t: Tokens) -> El {
    let mut badge = row()
        .key("project-repo-badge")
        .h(18.0)
        .items_center()
        .gap(4.0)
        .pl(6.0)
        .pr(6.0)
        .radius(9.0)
        .fill(t.wash(if emphasized { 0.08 } else { 0.06 }));
    if member_missing {
        badge = badge.child(el().size(6.0, 6.0).radius(3.0).fill(amber_text(t)));
    }
    badge.child(label(&repo_badge_label(members), 11.0, 500.0, t.dim(0.58)))
}

/// v1 `orderProjects`: projects in the reader's
/// order; ones the order does not mention yet
/// (added since the last reorder) follow it
/// alphabetically. Stable, so equal names keep
/// daemon order.
pub fn sort_projects(projects: &mut [crate::Project], order: &[String]) {
    let rank = |id: &str| order.iter().position(|kept| kept == id);
    projects.sort_by(|a, b| match (rank(&a.id), rank(&b.id)) {
        (Some(ra), Some(rb)) => ra.cmp(&rb),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
    });
}

/// v1 `moveProject`: move `id` to `target` among
/// the `visible` projects, returning the new full
/// order. Hidden projects keep their places
/// relative to one another.
pub fn move_project_order(
    order: &[String],
    visible: &[String],
    id: &str,
    target: usize,
) -> Vec<String> {
    let others: Vec<&String> = visible.iter().filter(|kept| *kept != id).collect();
    let index = target.min(others.len());
    let mut next: Vec<String> = order.iter().filter(|kept| *kept != id).cloned().collect();
    if let Some(before) = others.get(index) {
        let at = next
            .iter()
            .position(|kept| kept == *before)
            .unwrap_or(next.len());
        next.insert(at, id.to_owned());
    } else {
        let at = others
            .last()
            .and_then(|after| next.iter().position(|kept| kept == *after))
            .map_or(next.len(), |at| at + 1);
        next.insert(at, id.to_owned());
    }
    next
}

/// Sidebar prefs file (`sidebar-prefs.json`
/// beside `space-prefs.json`, own KokoRune root):
/// v1 persists `projectOrder` + `filter` +
/// `activityCollapsed` in its shell persist; the
/// key spellings are ours, the behaviour v1's.
fn prefs_path() -> Option<std::path::PathBuf> {
    crate::bundle::data_dir()
        .parent()
        .map(|root| root.join("sidebar-prefs.json"))
}

/// The prefs document for the current order +
/// filter (v1 nav `projectOrder`/`filter`).
pub fn prefs_json(ui: &Ui) -> serde_json::Value {
    serde_json::json!({
        "project-order": ui.project_order,
        // v1 `recentProjects`: last-used logical
        // projects, most recent first.
        "recentProjects": ui.recent_projects,
        "filter": {
            "threads": match ui.filter {
                Filter::All => "all",
                Filter::Pinned => "pinned",
                Filter::Working => "working",
            },
            "agent": ui.agent,
            "tag": ui.tag,
        },
        "hide-empty": ui.hide_empty,
        "group-by-worktree": ui.group_by_worktree,
        "worktree-folded": ui
            .worktree_folded
            .iter()
            .map(|key| (key.clone(), serde_json::json!(true)))
            .collect::<serde_json::Map<String, serde_json::Value>>(),
        // v1 `rememberedActivitySections`: every folded
        // section but Settled, which is never remembered.
        "activity-collapsed": ui
            .activity_collapsed
            .iter()
            .filter(|section| **section != "settled")
            .map(|section| ((*section).to_owned(), serde_json::json!(true)))
            .collect::<serde_json::Map<String, serde_json::Value>>(),
        // v1 nav prefs (`live.ts` Prefs): `collapsed`
        // (Recents under the free-chat id), `olderOpen`
        // and `snoozedOpen` survive a relaunch;
        // `sidebarShowAll` is session-only there and
        // stays out here too.
        "collapsed": true_map(
            ui.collapsed_projects
                .iter()
                .map(String::as_str)
                .chain(ui.recents_collapsed.then_some(crate::daemon::FREE_CHAT_PROJECT_ID)),
        ),
        "older-open": true_map(ui.older_open.iter().map(String::as_str)),
        "snoozed-open": true_map(ui.snoozed_open.iter().map(String::as_str)),
        // v1 prefs `unread`: this device's
        // finished-unseen marks (`automaticUnread`).
        "unread": true_map(ui.automatic_unread.iter().map(String::as_str)),
        // v1 prefs `mentionReminders` +
        // `attentionDismissals`, same document: an
        // unsettled `@you` and a waved-off claim both
        // survive a relaunch. Dismissal keys sort so
        // the poll dedupe string is stable.
        "mentionReminders": ui
            .mentions
            .iter()
            .map(crate::attention::reminder_json)
            .collect::<Vec<_>>(),
        // v1 prefs `snoozeWokeSeen`, same document.
        // BTreeMap keys sort, so the dedupe string is
        // stable like `attentionDismissals`.
        "snoozeWokeSeen": ui
            .snooze_woke_seen
            .iter()
            .map(|(id, woke)| (id.clone(), serde_json::json!(woke)))
            .collect::<serde_json::Map<String, serde_json::Value>>(),
        // v1 prefs `settled`: manual marks survive a
        // relaunch (the old-daemon fallback); BTreeMap
        // keys sort for the dedupe string.
        "settled": ui
            .settled_marks
            .iter()
            .map(|(id, mark)| {
                (
                    id.clone(),
                    serde_json::json!({ "seq": mark.seq, "at": mark.at }),
                )
            })
            .collect::<serde_json::Map<String, serde_json::Value>>(),
        "attentionDismissals": ui
            .dismissals
            .iter()
            .collect::<std::collections::BTreeMap<_, _>>()
            .into_iter()
            .map(|(id, seq)| (id.clone(), serde_json::json!(seq)))
            .collect::<serde_json::Map<String, serde_json::Value>>(),
    })
}

/// A `{id: true}` prefs map (v1 fold records).
fn true_map<'a>(ids: impl Iterator<Item = &'a str>) -> serde_json::Map<String, serde_json::Value> {
    ids.map(|id| (id.to_owned(), serde_json::json!(true)))
        .collect()
}

/// The `true` keys of a `{id: true}` prefs map;
/// blanks and non-true values drop, an absent or
/// non-object entry reads as no record.
fn true_keys(value: &serde_json::Value, key: &str) -> Option<std::collections::BTreeSet<String>> {
    value
        .get(key)
        .and_then(serde_json::Value::as_object)
        .map(|map| {
            map.iter()
                .filter(|(id, kept)| !id.trim().is_empty() && kept.as_bool() == Some(true))
                .map(|(id, _)| id.clone())
                .collect()
        })
}

/// Adopt a prefs document: order ids are strings,
/// deduped, blanks dropped; the filter reads
/// back only when every field is valid (v1
/// `readSidebarFilter`, a missing tag reads as
/// no tag).
pub fn prefs_parse(ui: &mut Ui, value: &serde_json::Value) {
    if let Some(ids) = value
        .get("project-order")
        .and_then(serde_json::Value::as_array)
    {
        let mut order: Vec<String> = Vec::new();
        for id in ids.iter().filter_map(serde_json::Value::as_str) {
            let id = id.trim();
            if !id.is_empty() && !order.iter().any(|kept| kept == id) {
                order.push(id.to_owned());
            }
        }
        ui.project_order = order;
    }
    if let Some(recent) = value.get("recentProjects") {
        ui.recent_projects = recent::parse(recent);
    }
    if let Some(filter) = value.get("filter")
        && let Some(threads) = filter.get("threads").and_then(serde_json::Value::as_str)
        && let Some(parsed) = match threads {
            "all" => Some(Filter::All),
            "pinned" => Some(Filter::Pinned),
            "working" => Some(Filter::Working),
            _ => None,
        }
        && filter
            .get("agent")
            .is_some_and(|agent| agent.is_null() || agent.is_string())
        && filter
            .get("tag")
            .is_none_or(|tag| tag.is_null() || tag.is_string())
    {
        ui.filter = parsed;
        ui.agent = filter
            .get("agent")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        ui.tag = filter
            .get("tag")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
    }
    if let Some(hide) = value.get("hide-empty").and_then(serde_json::Value::as_bool) {
        ui.hide_empty = hide;
    }
    // v1 `groupByWorktree: prefs.groupByWorktree === true`,
    // folded map adopted as recorded (only `true` folds).
    if let Some(group) = value
        .get("group-by-worktree")
        .and_then(serde_json::Value::as_bool)
    {
        ui.group_by_worktree = group;
    }
    if let Some(folded) = value
        .get("worktree-folded")
        .and_then(serde_json::Value::as_object)
    {
        ui.worktree_folded = folded
            .iter()
            .filter(|(_, kept)| kept.as_bool() == Some(true))
            .map(|(key, _)| key.clone())
            .collect();
    }
    // v1 `activityCollapsed` through
    // `rememberedActivitySections`: known sections
    // only, only `true` folds, and Settled is dropped
    // so it always starts closed.
    if let Some(collapsed) = value
        .get("activity-collapsed")
        .and_then(serde_json::Value::as_object)
    {
        ui.activity_collapsed = collapsed
            .iter()
            .filter(|(_, kept)| kept.as_bool() == Some(true))
            .filter_map(|(key, _)| match key.as_str() {
                "pinned" => Some("pinned"),
                "active" => Some("active"),
                "working" => Some("working"),
                "snoozed" => Some("snoozed"),
                _ => None,
            })
            .collect();
        ui.activity_settled_open = false;
    }
    // v1 `collapsed`/`olderOpen`/`snoozedOpen` read
    // back as recorded; the free-chat id in
    // `collapsed` is the Recents fold.
    if let Some(mut collapsed) = true_keys(value, "collapsed") {
        ui.recents_collapsed = collapsed.remove(crate::daemon::FREE_CHAT_PROJECT_ID);
        ui.collapsed_projects = collapsed;
    }
    if let Some(open) = true_keys(value, "older-open") {
        ui.older_open = open;
    }
    if let Some(open) = true_keys(value, "snoozed-open") {
        ui.snoozed_open = open;
    }
    if let Some(unread) = true_keys(value, "unread") {
        ui.automatic_unread = unread;
    }
    // v1 `mentionReminders: parseMentionReminders(...)`,
    // `attentionDismissals: prefs.attentionDismissals
    // ?? {}`; dismissal values must be event
    // sequences, blank ids and junk drop.
    if let Some(reminders) = value.get("mentionReminders") {
        ui.mentions = crate::attention::parse_reminders(reminders);
    }
    // v1 `snoozeWokeSeen: prefs.snoozeWokeSeen ?? {}`;
    // blank ids and non-string markers drop.
    if let Some(seen) = value
        .get("snoozeWokeSeen")
        .and_then(serde_json::Value::as_object)
    {
        ui.snooze_woke_seen = seen
            .iter()
            .filter(|(id, _)| !id.trim().is_empty())
            .filter_map(|(id, woke)| {
                woke.as_str()
                    .filter(|woke| !woke.trim().is_empty())
                    .map(|woke| (id.clone(), woke.to_owned()))
            })
            .collect();
    }
    if let Some(dismissals) = value
        .get("attentionDismissals")
        .and_then(serde_json::Value::as_object)
    {
        ui.dismissals = dismissals
            .iter()
            .filter(|(id, _)| !id.trim().is_empty())
            .filter_map(|(id, seq)| seq.as_i64().map(|seq| (id.clone(), seq)))
            .collect();
    }
    // v1 `settled: prefs.settled ?? {}`; a mark needs
    // both numbers, blank ids and junk drop.
    if let Some(marks) = value.get("settled").and_then(serde_json::Value::as_object) {
        ui.settled_marks = marks
            .iter()
            .filter(|(id, _)| !id.trim().is_empty())
            .filter_map(|(id, mark)| {
                let seq = mark.get("seq").and_then(serde_json::Value::as_i64)?;
                let at = mark.get("at").and_then(serde_json::Value::as_i64)?;
                Some((id.clone(), SettledMark { seq, at }))
            })
            .collect();
    }
}

impl Ui {
    /// Record one card's fold flags into the
    /// persisted sets. Only the named project
    /// moves: a project missing from an incomplete
    /// list keeps its recorded folds (v1 prefs
    /// entries outlive the list that omitted them),
    /// while unfolding a present card clears it.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn record_project_folds(&mut self, id: &str, collapsed: bool, older: bool, snoozed: bool) {
        for (set, on) in [
            (&mut self.collapsed_projects, collapsed),
            (&mut self.older_open, older),
            (&mut self.snoozed_open, snoozed),
        ] {
            if on {
                set.insert(id.to_owned());
            } else {
                set.remove(id);
            }
        }
    }

    /// Record one present row's unread flag into
    /// the persisted set (see `automatic_unread`).
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn record_unread(&mut self, id: &str, unread: bool) {
        if id.is_empty() {
            return;
        }
        if unread {
            self.automatic_unread.insert(id.to_owned());
        } else {
            self.automatic_unread.remove(id);
        }
    }

    /// Settled threads of one project still on the
    /// daemon (v1 `omitted[projectId] ?? 0`).
    pub fn omitted_count(&self, project_id: &str) -> u64 {
        self.omitted
            .iter()
            .find(|(id, _)| id == project_id)
            .map_or(0, |(_, count)| *count)
    }

    /// One thread's live signals (v1 nav `activity` /
    /// `pending` reads); an unlisted id reads none.
    pub fn signals(&self, id: &str) -> Signals {
        if id.is_empty() {
            return Signals::default();
        }
        Signals {
            activity: self.activity.get(id).copied(),
            pending: self.pending.get(id).copied(),
        }
    }

    /// Replace the live signals from one list read
    /// (v1 `activityMaps` + `withRemote`): the local
    /// daemon's summaries first, other machines'
    /// filling only ids the local read did not name,
    /// so a remote thread sharing a local id never
    /// shows the local thread's state or vice versa.
    pub fn set_signals(&mut self, local: &[(String, Signals)], remote: &[(String, Signals)]) {
        self.activity.clear();
        self.pending.clear();
        for (id, signals) in local.iter().chain(remote) {
            if id.is_empty() {
                continue;
            }
            if let Some(state) = signals.activity {
                self.activity.entry(id.clone()).or_insert(state);
            }
            if let Some(pending) = signals.pending {
                self.pending.entry(id.clone()).or_insert(pending);
            }
        }
    }

    /// This row's manual mark as the row model reads
    /// it (see [`Mark`]).
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn settled_mark(&self, th: &crate::Thread, mentioned: bool) -> Mark {
        match self.settled_marks.get(&th.id) {
            Some(mark) => Mark {
                present: true,
                at: (mark.seq == th.last_seq && !th.unread && !mentioned && !self.attention)
                    .then_some(mark.at),
            },
            None => Mark::default(),
        }
    }

    /// Record the reader settling `id` by hand at
    /// its current `last_seq` (v1 `setThreadSettled`
    /// mark; see [`SettledMark`] for when it clears).
    pub fn record_settled_mark(&mut self, id: &str, seq: i64) {
        if id.is_empty() {
            return;
        }
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |span| {
                i64::try_from(span.as_millis()).unwrap_or(i64::MAX)
            });
        self.settled_marks
            .insert(id.to_owned(), SettledMark { seq, at });
    }

    /// Adopt persisted order/filter at live
    /// startup; seeded scenes never load it.
    pub fn load_prefs(&mut self) {
        self.prefs_loaded = true;
        if let Some(path) = prefs_path()
            && let Ok(text) = std::fs::read_to_string(&path)
            && let Ok(value) = serde_json::from_str::<serde_json::Value>(&text)
        {
            prefs_parse(self, &value);
        }
        self.prefs_saved = prefs_json(self).to_string();
    }

    /// Persist order/filter when they changed
    /// since the last write; a failed write is
    /// named once per change, never faked stuck,
    /// and retried on later polls — the saved
    /// marker moves only on success.
    pub fn persist_prefs(&mut self) -> Option<String> {
        if !self.prefs_loaded {
            return None;
        }
        let path = prefs_path()?;
        self.persist_prefs_to(&path)
    }

    fn persist_prefs_to(&mut self, path: &std::path::Path) -> Option<String> {
        let json = prefs_json(self).to_string();
        if json == self.prefs_saved {
            return None;
        }
        // Temp file + rename, like drafts/quotes:
        // a crash mid-write keeps the old prefs
        // instead of a torn document that loads as
        // defaults and loses the order/filter.
        let write = || -> std::io::Result<()> {
            if let Some(root) = path.parent() {
                std::fs::create_dir_all(root)?;
            }
            let tmp = path.with_extension("json.tmp");
            std::fs::write(&tmp, &json)?;
            std::fs::rename(&tmp, path)
        };
        match write() {
            Ok(()) => {
                self.prefs_saved = json;
                self.prefs_save_failed.clear();
                None
            }
            Err(reason) => {
                if self.prefs_save_failed == json {
                    None
                } else {
                    self.prefs_save_failed = json;
                    Some(format!("Sidebar order not saved: {reason}"))
                }
            }
        }
    }
}

/// Pinned truth: the wire field, or the seeded row's
/// status word.
fn is_pinned(th: &crate::Thread) -> bool {
    th.pinned || th.status == Status::Pinned
}

/// A row paints under the status filter and, when the
/// bell is on, only while it needs attention (v1
/// `buildRows` `shown` set: both narrow together).
pub fn shown(th: &crate::Thread, ui: &Ui) -> bool {
    let signals = ui.signals(&th.id);
    (thread_visible(th.status, ui.filter, signals.activity)
        || (ui.filter == Filter::Pinned && is_pinned(th)))
        && ui
            .agent
            .as_deref()
            .is_none_or(|kind| th.provider_kind == kind)
        && ui
            .tag
            .as_deref()
            .is_none_or(|tag| th.tags.iter().any(|kept| kept.eq_ignore_ascii_case(tag)))
        && (!ui.attention
            || crate::attention_rank(
                th,
                crate::daemon::now_unix(),
                ui.dismissals.get(&th.id).copied(),
                signals.child_waiting(),
            )
            .is_some()
            // v1 `buildRows`: the bell's shown set also
            // carries every group holding an unseen
            // personal mention, claim or not.
            || ui.mentions.iter().any(|kept| kept.group_id == th.id))
}

/// Newest unseen-mention stamp per group thread (v1
/// `newestMentionAtByGroup`); `None` = no mention.
pub fn newest_mention<'a>(ui: &'a Ui, thread_id: &str) -> Option<&'a str> {
    ui.mentions
        .iter()
        .filter(|kept| kept.group_id == thread_id)
        .map(|kept| kept.at.as_str())
        .max()
}

/// A project card paints when it has a visible thread, or
/// (unfiltered, hide-empty off) even when empty. The Archived
/// row keeps Alpha visible under filters it matches nothing in
/// only when unfiltered — v1 hides filtered-out groups.
pub fn project_visible(p: &crate::Project, ui: &Ui) -> bool {
    let any = p.threads.iter().any(|th| shown(th, ui));
    if any {
        return true;
    }
    // Threads the bounded list left on the daemon
    // count as something to show (v1
    // `hasVisibleContent`), even under hide-empty.
    !ui.filtering() && (ui.omitted_count(&p.id) > 0 || (!ui.hide_empty && p.threads.is_empty()))
}

/// One worktree's cluster inside its project (v1
/// `WorktreeCluster`, a29d4c6 `sidebar/worktreeGroups.ts`):
/// row indices in list order, `count` top-level threads
/// (children ride with their parent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeCluster {
    /// The worktree folder, or for a thread whose
    /// worktree path wasn't recorded, its own folder.
    pub key: String,
    /// The branch, else the folder's name. Never blank.
    pub label: String,
    pub rows: Vec<usize>,
    pub count: usize,
}

/// Where a thread belongs (v1 `worktreeOf`): `None` for
/// the main checkout. `path` is `Some` whenever a
/// worktree is recorded, even empty — then `cwd` is the
/// key. The label is the branch, else the folder name.
pub fn worktree_place(
    branch: Option<&str>,
    path: Option<&str>,
    cwd: &str,
) -> Option<(String, String)> {
    let path = path?;
    let key = if path.is_empty() { cwd } else { path };
    if key.is_empty() {
        return None;
    }
    let label = match branch {
        Some(branch) if !branch.is_empty() => branch.to_owned(),
        _ => {
            let name = derive_name(key);
            if name.is_empty() {
                key.to_owned()
            } else {
                name
            }
        }
    };
    Some((key.to_owned(), label))
}

/// Split rows into the main checkout's and one cluster
/// per worktree, in the order each first appears (v1
/// `worktreeClusters`). A child row (`depth > 0`) follows
/// the top-level thread above it. `None` when no row has
/// a worktree, so the plain list is left untouched.
pub fn worktree_clusters(
    places: &[Option<(String, String)>],
    depths: &[usize],
) -> Option<(Vec<usize>, Vec<WorktreeCluster>)> {
    let mut main: Vec<usize> = Vec::new();
    let mut clusters: Vec<WorktreeCluster> = Vec::new();
    let mut current: Option<usize> = None;
    for (row, place) in places.iter().enumerate() {
        if depths.get(row).copied().unwrap_or(0) == 0 {
            current = match place {
                Some((key, label)) => {
                    let at = clusters.iter().position(|kept| &kept.key == key);
                    let at = match at {
                        Some(at) => at,
                        None => {
                            clusters.push(WorktreeCluster {
                                key: key.clone(),
                                label: label.clone(),
                                rows: Vec::new(),
                                count: 0,
                            });
                            clusters.len() - 1
                        }
                    };
                    clusters[at].count += 1;
                    Some(at)
                }
                None => None,
            };
        }
        match current {
            Some(at) => clusters[at].rows.push(row),
            None => main.push(row),
        }
    }
    (!clusters.is_empty()).then_some((main, clusters))
}

/// The key a cluster's folded state is kept under, per
/// project (v1 `worktreeFoldKey`).
pub fn worktree_fold_key(project_id: &str, cluster: &str) -> String {
    format!("{project_id}:{cluster}")
}

impl Ui {
    /// Fold or unfold one worktree cluster (v1
    /// `toggleWorktreeFold`); persisted with the prefs.
    pub fn toggle_worktree_fold(&mut self, project_id: &str, cluster: &str) {
        let key = worktree_fold_key(project_id, cluster);
        if !self.worktree_folded.remove(&key) {
            self.worktree_folded.insert(key);
        }
    }

    /// A cluster paints open unless folded. The caller
    /// keeps the open chat's cluster open regardless, so
    /// selecting or revealing a thread never lands on a
    /// hidden row (v1 `buildRows`).
    pub fn worktree_open(&self, project_id: &str, cluster: &str) -> bool {
        !self
            .worktree_folded
            .contains(&worktree_fold_key(project_id, cluster))
    }
}

/// Top-level rows a project (or Recents) paints
/// before its Show-more row (v1
/// `MAX_PROJECT_THREADS`, sidebar/model.ts).
pub const MAX_PROJECT_THREADS: usize = 8;

/// The plain-list cap (v1 `buildRows`): the first
/// [`MAX_PROJECT_THREADS`] top-level rows paint, a
/// child row rides with the top-level row above it
/// (cut with it), and the rest wait behind Show
/// more. `show_all` (the reader opened it, or a
/// filter/bell lists every match) paints all.
/// Returns kept row positions and the hidden
/// top-level count for the Show-more label.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn capped_rows(top_level: &[bool], show_all: bool) -> (Vec<usize>, usize) {
    let top = top_level.iter().filter(|&&top| top).count();
    if show_all || top <= MAX_PROJECT_THREADS {
        return ((0..top_level.len()).collect(), 0);
    }
    let mut kept = Vec::new();
    let mut counted = 0;
    let mut cutting = false;
    for (row, &is_top) in top_level.iter().enumerate() {
        if is_top {
            cutting = counted >= MAX_PROJECT_THREADS;
            if !cutting {
                counted += 1;
            }
        }
        if !cutting {
            kept.push(row);
        }
    }
    (kept, top - MAX_PROJECT_THREADS)
}

/// One project's Show-more arithmetic (v1
/// `buildRows`): the threads the bounded list left
/// out are the oldest settled ones, so with a
/// Settled group they load from there
/// (`left_in_settled`, the group's own Show-more
/// row) and the plain list's row counts only the
/// rest (`left_here`). Returns both plus the plain
/// row to paint: its count and whether it reads
/// Show less (opened, with nothing left on the
/// daemon). Opened with rows still on the daemon,
/// the row offers those next instead of Show less.
/// Plain-list only; a filter/bell paints no row.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn more_counts(
    top_rows: usize,
    show_all: bool,
    omitted: u64,
    settled_len: usize,
) -> (u64, u64, Option<(u64, bool)>) {
    let left_in_settled = if settled_len > 0 { omitted } else { 0 };
    let left_here = omitted - left_in_settled;
    let row = if top_rows > MAX_PROJECT_THREADS || left_here > 0 {
        let count = if show_all && left_here > 0 {
            left_here
        } else {
            (top_rows.saturating_sub(MAX_PROJECT_THREADS) as u64) + left_here
        };
        Some((count, show_all && left_here == 0))
    } else {
        None
    };
    (left_here, left_in_settled, row)
}

/// The Show-more/less row (v1 `MoreRow`): ghost
/// small button at the row inset. One paint for
/// the plain list, the Settled group, and the
/// Activity Settled section; the press differs.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn more_row(
    key: String,
    text: String,
    selected: bool,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(text.clone())
        .a11y_selected(selected)
        .h(28.0)
        .mx(6.0)
        .items_center()
        .pl(4.0)
        .on_press(on_press)
        .child(
            row()
                .h(24.0)
                .items_center()
                .px(10.0)
                .radius(7.0)
                .hover(t.wash(0.05))
                .child(label(&text, 13.0, 500.0, t.text)),
        )
}

/// Whether a thread leaves the plain list for its
/// project's Snoozed disclosure (v1 `buildRows`):
/// snoozed and not awaiting approval, with no
/// waiting request of its own or a delegated
/// agent's, and only on the plain list — a filter
/// or the bell lists every match flat. The
/// coordinator never groups.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn snoozed_grouped(
    snoozed: bool,
    awaiting_approval: bool,
    filtering: bool,
    coordinator: bool,
    waiting: bool,
) -> bool {
    snoozed && !awaiting_approval && !filtering && !coordinator && !waiting
}

/// Whether a settled thread leaves the plain list for
/// the Settled group (v1 `inOlder` at 4dcaca7, shared
/// by `buildRows` and `activityRows`): daemon
/// `older_at` alone never groups a row that still asks
/// for the reader — pinned, never-auto-settle, an
/// unseen personal mention, a running/awaiting thread,
/// an unread idle thread (`attentionKind` done), or a
/// failure inside its four-hour claim (undismissed,
/// readable `updated_at`) all stay in the main list,
/// and the coordinator is exempt from the `older_at`
/// leg entirely. A snoozed row claims no attention
/// until it wakes, so its done/failed claim does not
/// hold it out (Snoozed grouping still wins where it
/// applies). Any waiting request (own or a delegated
/// agent's) holds the row out too (v1 `inOlder`
/// `signals.pending`). `dismissed` is the `last_seq` the reader waved
/// the thread off at; `now` is unix seconds.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn settled_grouped(
    th: &crate::Thread,
    mentioned: bool,
    dismissed: Option<i64>,
    now: i64,
    waiting: bool,
) -> bool {
    if waiting
        || !th.settled
        || th.coordinator()
        || is_pinned(th)
        || th.keep_out_of_older
        || mentioned
    {
        return false;
    }
    match th.status {
        Status::Idle => th.snoozed || !th.unread,
        Status::Failed => {
            th.snoozed
                || dismissed.is_some_and(|at| th.last_seq <= at)
                || crate::rest::rfc3339_secs(&th.updated_at).is_some_and(|at| now >= at + 4 * 3600)
        }
        Status::Pinned | Status::Pending | Status::Running => false,
    }
}

/// Snoozed order (v1 `compareSnoozed`): soonest
/// wake first, indefinite (or no deadline) last,
/// then most recently updated. Deadlines are wire
/// ISO stamps, so text order is time order.
pub fn snoozed_order(rows: &[(bool, Option<&str>, &str)]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by(|&a, &b| {
        let (a_indef, a_until, a_updated) = rows[a];
        let (b_indef, b_until, b_updated) = rows[b];
        let a_wake = match a_until {
            Some(until) if !a_indef => (0, until),
            _ => (1, ""),
        };
        let b_wake = match b_until {
            Some(until) if !b_indef => (0, until),
            _ => (1, ""),
        };
        a_wake.cmp(&b_wake).then_with(|| b_updated.cmp(a_updated))
    });
    order
}

/// v1 `menuDescription` (`nav/overlay.tsx` fa16153): a
/// described menu row's second line, whitespace collapsed
/// to one line and capped at 120 chars (119 + ellipsis,
/// trailing space trimmed) so the row cannot outgrow the
/// menu. Blank stays blank (the row paints undescribed).
pub fn menu_description(description: &str) -> String {
    let line = description.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= 120 {
        return line;
    }
    let head: String = line.chars().take(119).collect();
    format!("{}\u{2026}", head.trim_end())
}

/// v1 `providerLabel` (`sidebar/model.ts`).
pub fn provider_label(kind: &str) -> &str {
    match kind {
        "claude-code" => "Claude Code",
        "codex" => "Codex",
        "opencode" => "OpenCode",
        "pi" => "pi",
        "omp" => "Oh My Pi",
        "cursor" => "Cursor",
        "grok-build" => "Grok Build",
        "muse" => "Muse Code",
        other => other,
    }
}

/// Agents to filter by (v1 `threadAgents`): kinds that
/// have threads, plus the chosen one, label-sorted.
/// Seed rows carry no kind and never list.
pub fn thread_agents<'a>(
    kinds: impl Iterator<Item = &'a str>,
    chosen: Option<&'a str>,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for kind in kinds.chain(chosen) {
        if !kind.is_empty() && !out.iter().any(|kept| kept == kind) {
            out.push(kind.to_owned());
        }
    }
    out.sort_by(|a, b| provider_label(a).cmp(provider_label(b)));
    out
}

/// Every tag in use (v1 `allThreadTags`): first spelling
/// wins, sorted for the filter menu.
pub fn all_tags<'a>(tags: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for tag in tags {
        if !out.iter().any(|kept| kept.eq_ignore_ascii_case(tag)) {
            out.push(tag.to_owned());
        }
    }
    out.sort_by_key(|tag| tag.to_lowercase());
    out
}

/// Folder basename as the default project name (v1 daemon
/// derives it the same way when `name` is omitted).
pub fn derive_name(path: &str) -> String {
    path.trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// Members in the daemon's order: `.` first, then by path;
/// duplicates dropped (v1 `orderMemberPaths`).
pub fn order_members(paths: &[String]) -> Vec<String> {
    let mut ordered: Vec<String> = Vec::new();
    for path in paths {
        if !ordered.contains(path) {
            ordered.push(path.clone());
        }
    }
    ordered.sort_by(|a, b| match (a == ".", b == ".") {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.cmp(b),
    });
    ordered
}

/// Why the selection can't be a group yet (v1
/// `memberSelectionError`; `.` counts as a member).
pub fn selection_error(selected: &[String]) -> Option<String> {
    match order_members(selected).len() {
        0 => Some("Select at least 2 repositories.".to_owned()),
        1 => Some("Select 1 more repository.".to_owned()),
        _ => None,
    }
}

/// The helper line above the sheet buttons (v1
/// `memberSelectionHelper`).
pub fn selection_helper(selected: &[String]) -> String {
    if let Some(error) = selection_error(selected) {
        return error;
    }
    let count = order_members(selected).len();
    if selected.iter().any(|path| path == ".") {
        format!(
            "{count} repositories, including the group folder. \
             Koko leaves the other repositories\u{2019} folders out of its snapshots."
        )
    } else {
        format!("{count} repositories. Each keeps its own branches, commits and pull requests.")
    }
}

/// Sends one scan/add request straight to the daemon client
/// (the sheet's calls, like v1's `client.call`); the settle
/// returns as `daemon::Event::ProjectAdded`. No client or a
/// stopped one is a named error, never a silent queue.
fn send(s: &mut State, request: &AddRequest) -> Result<(), String> {
    let Some(client) = &s.client else {
        return Err("Not connected to kokod.".to_owned());
    };
    if client
        .commands
        .send(crate::daemon::Command::AddProject(Box::new(
            request.clone(),
        )))
        .is_err()
    {
        s.client = None;
        s.conn = crate::daemon::Conn::Unavailable {
            reason: "daemon client stopped".to_owned(),
        };
        return Err("daemon client stopped".to_owned());
    }
    Ok(())
}

/// Commits the create dialog. Repository: appends the empty
/// project card and queues the daemon-shaped request for
/// poll. Group: opens the checklist sheet and scans the
/// folder. Empty path is a no-op (the button paints
/// disabled in that state).
pub fn submit_create(s: &mut State) {
    let Some(create) = &s.projects_ui.create else {
        return;
    };
    let path = create.path.text.trim().to_owned();
    if path.is_empty() {
        return;
    }
    let typed = create.name.text.trim().to_owned();
    let name = if typed.is_empty() {
        derive_name(&path)
    } else {
        typed
    };
    if name.is_empty() {
        return;
    }
    let group = create.group;
    s.projects_ui.add_error = None;
    s.projects_ui.create = None;
    if group {
        let mut sheet = Sheet {
            path: path.clone(),
            name: TextEdit::new(name.clone()),
            scan: None,
            selected: Vec::new(),
            loading: true,
            error: None,
            busy: false,
        };
        let request = AddRequest {
            path,
            name,
            group: true,
            space_id: None,
            members: Vec::new(),
            scan: true,
            extra_folders: Vec::new(),
        };
        if let Err(reason) = send(s, &request) {
            sheet.loading = false;
            sheet.error = Some(format!("Couldn\u{2019}t look for repositories: {reason}"));
        }
        s.projects_ui.sheet = Some(sheet);
        return;
    }
    s.projects.push(crate::Project {
        // Optimistic card; settle_add adopts the daemon id.
        id: String::new(),
        name: name.clone(),
        path: path.clone(),
        threads: Vec::new(),
        archived: false,
        collapsed: false,
        settled_open: false,
        snoozed_open: false,
        show_all: false,
        group,
        is_git: false,
        members: 0,
        member_missing: false,
        checkout_machines: Some(Vec::new()),
        space_id: s.rest.active_space.clone(),
        remotes: Vec::new(),
        logical_key: String::new(),
    });
    s.projects_ui.pending_adds.push(AddRequest {
        path,
        name,
        group,
        space_id: s.rest.active_space.clone(),
        members: Vec::new(),
        scan: false,
        extra_folders: Vec::new(),
    });
    s.projects_ui.view = View::Projects;
    s.projects_ui.hide_empty = false;
    // Unmentioned in the reader's order: the new
    // card paints alphabetically after the ordered
    // ones at once (v1 `orderProjects`), not at
    // the vec's end until the next list refresh.
    crate::rest::resort_projects(s);
}

/// System panel answered for Repository: one folder adds
/// straight away (v1 `addProjectToCurrentSpace`), several
/// open the NewProject sheet to choose Main, none (cancel)
/// changes nothing. Duplicates from the panel collapse.
pub fn picked_repository_folders(s: &mut State, paths: Vec<String>) {
    let mut unique: Vec<String> = Vec::new();
    for path in paths {
        let path = path.trim().to_owned();
        if !path.is_empty() && !unique.contains(&path) {
            unique.push(path);
        }
    }
    match unique.len() {
        0 => {}
        1 => add_repository(s, unique.remove(0), Vec::new()),
        _ => {
            s.projects_ui.menu = Menu::None;
            s.projects_ui.new_project = Some(NewProject {
                main: unique[0].clone(),
                paths: unique,
                busy: false,
                error: None,
            });
        }
    }
}

/// Whether the daemon answers `projects.roots.*` (v1
/// `supportsProjectRoots`, feature `projects.roots.v1`).
pub fn roots_supported(s: &State) -> bool {
    s.features
        .local_features
        .iter()
        .any(|f| f == "projects.roots.v1")
}

/// Sends one clone call straight to the daemon client
/// (v1 `client.call`); the settle returns as
/// `daemon::Event::ProjectClone`. No client is a named
/// error in the sheet, never a silent queue.
fn send_clone(s: &mut State, call: CloneCall) {
    let action = call.action();
    let sent = s.client.as_ref().is_some_and(|client| {
        client
            .commands
            .send(crate::daemon::Command::Clone(Box::new(call.clone())))
            .is_ok()
    });
    if let Some(sheet) = &mut s.projects_ui.clone_sheet {
        if sent {
            sheet.in_flight = true;
            sheet.error = None;
        } else {
            sheet.busy = false;
            sheet.error = Some(format!("Couldn\u{2019}t {action}: Not connected to kokod."));
        }
    }
    if !sent && s.client.is_some() {
        s.client = None;
        s.conn = crate::daemon::Conn::Unavailable {
            reason: "daemon client stopped".to_owned(),
        };
    }
}

/// Add-menu "Clone from address…": opens the sheet and
/// reads the clones already running (v1 mount `load()`).
pub fn open_clone(s: &mut State) {
    s.projects_ui.menu = Menu::None;
    s.projects_ui.clone_sheet = Some(CloneSheet::default());
    send_clone(s, CloneCall::List);
}

/// Clone button / Enter in the address field (v1 `start`):
/// inert while busy or the address does not look like one.
pub fn submit_clone(s: &mut State) {
    let Some(sheet) = &s.projects_ui.clone_sheet else {
        return;
    };
    if sheet.busy || !looks_like_repository_address(&sheet.url.text) {
        return;
    }
    let call = CloneCall::Start {
        url: sheet.url.text.trim().to_owned(),
        folder: {
            let folder = sheet.folder.text.trim();
            (!folder.is_empty()).then(|| folder.to_owned())
        },
        shallow: sheet.shallow,
        space_id: s.rest.active_space.clone(),
    };
    if let Some(sheet) = &mut s.projects_ui.clone_sheet {
        sheet.busy = true;
    }
    send_clone(s, call);
}

/// Cancel / Dismiss / Try again / Shallow clone on a clone
/// card (v1 `call` / `retry`).
pub fn clone_card_action(s: &mut State, call: CloneCall) {
    send_clone(s, call);
}

/// Folds a settled clone call: the re-read list replaces
/// the cards, a refused mutation names itself, and a
/// landed start clears the address/folder fields (v1).
/// A sheet closed meanwhile drops the settle — the clone
/// itself keeps running daemon-side.
pub fn settle_clone(s: &mut State, call: &CloneCall, result: Result<CloneOutcome, String>) {
    let Some(sheet) = &mut s.projects_ui.clone_sheet else {
        return;
    };
    sheet.busy = false;
    sheet.in_flight = false;
    match result {
        Ok(outcome) => {
            sheet.clones = outcome.clones;
            sheet.error = outcome
                .error
                .map(|reason| format!("Couldn\u{2019}t {}: {reason}", call.action()));
            if matches!(call, CloneCall::Start { .. }) && sheet.error.is_none() {
                sheet.url = TextEdit::default();
                sheet.folder = TextEdit::default();
            }
        }
        Err(reason) => {
            sheet.error = Some(format!("Couldn\u{2019}t {}: {reason}", call.action()));
        }
    }
}

/// v1 `CLONE_POLL_MS`: while the sheet shows a running
/// clone, re-read the list once a second. Returns whether
/// polling should keep the frame clock awake.
pub fn clone_tick(s: &mut State, now: f64) -> bool {
    let Some(sheet) = &s.projects_ui.clone_sheet else {
        return false;
    };
    if !sheet.any_cloning() {
        return false;
    }
    if !sheet.in_flight && now - sheet.last_poll >= 1.0 {
        if let Some(sheet) = &mut s.projects_ui.clone_sheet {
            sheet.last_poll = now;
        }
        send_clone(s, CloneCall::List);
    }
    true
}

/// NewProject Create: adds Main; the rest ride the request
/// and open the folders review when the add settles.
pub fn submit_new_project(s: &mut State) {
    let Some(sheet) = &s.projects_ui.new_project else {
        return;
    };
    if sheet.busy || !roots_supported(s) {
        return;
    }
    let main = sheet.main.clone();
    let rest: Vec<String> = sheet
        .paths
        .iter()
        .filter(|path| *path != &main)
        .cloned()
        .collect();
    s.projects_ui.new_project = None;
    add_repository(s, main, rest);
}

/// Optimistic card + queued `projects.add` for one folder.
fn add_repository(s: &mut State, path: String, extra_folders: Vec<String>) {
    let name = derive_name(&path);
    if name.is_empty() {
        return;
    }
    s.projects_ui.add_error = None;
    s.projects_ui.menu = Menu::None;
    s.projects.push(crate::Project {
        id: String::new(),
        name: name.clone(),
        path: path.clone(),
        threads: Vec::new(),
        archived: false,
        collapsed: false,
        settled_open: false,
        snoozed_open: false,
        show_all: false,
        group: false,
        is_git: false,
        members: 0,
        member_missing: false,
        checkout_machines: Some(Vec::new()),
        space_id: s.rest.active_space.clone(),
        remotes: Vec::new(),
        logical_key: String::new(),
    });
    s.projects_ui.pending_adds.push(AddRequest {
        path,
        name,
        group: false,
        space_id: s.rest.active_space.clone(),
        members: Vec::new(),
        scan: false,
        extra_folders,
    });
    s.projects_ui.view = View::Projects;
    s.projects_ui.hide_empty = false;
    // Unmentioned in the reader's order: the new
    // card paints alphabetically after the ordered
    // ones at once (v1 `orderProjects`), not at
    // the vec's end until the next list refresh.
    crate::rest::resort_projects(s);
}

/// System panel answered for Group (or sheet Change…):
/// opens/rescans the checklist sheet for that folder. A
/// name the user edited in the sheet survives Change….
pub fn picked_group_folder(s: &mut State, path: String) {
    let path = path.trim().to_owned();
    if path.is_empty() {
        return;
    }
    let kept_name = s.projects_ui.sheet.take().and_then(|sheet| {
        let typed = sheet.name.text.trim().to_owned();
        (!typed.is_empty() && typed != derive_name(&sheet.path)).then_some(typed)
    });
    s.projects_ui.create = Some(Create {
        group: true,
        path: TextEdit::new(path),
        name: TextEdit::new(kept_name.unwrap_or_default()),
    });
    submit_create(s);
}

/// Panel could not show: fall back to the typed-path dialog
/// with the failure named, never a silent dead click.
pub fn folder_panel_failed(s: &mut State, create: Create, reason: &str) {
    s.projects_ui.menu = Menu::None;
    s.projects_ui.create = Some(create);
    s.projects_ui.add_error = Some(format!("Folder picker failed: {reason}"));
}

/// Folders review Save: `projects.roots.apply` with the
/// whole extra list at revision 0 (a just-created project);
/// access read-only, the daemon default for plain folders
/// (v1 candidate access needs preview, owed with the full
/// editor). Busy until the settle; failure keeps the draft.
pub fn submit_folders_review(s: &mut State) {
    let Some(review) = &s.projects_ui.folders_review else {
        return;
    };
    if review.busy {
        return;
    }
    if review.extras.is_empty() {
        s.projects_ui.folders_review = None;
        return;
    }
    let command = crate::daemon::Command::ApplyRoots {
        project_id: review.project_id.clone(),
        paths: review.extras.clone(),
    };
    let sent = s
        .client
        .as_ref()
        .is_some_and(|client| client.commands.send(command).is_ok());
    if let Some(review) = &mut s.projects_ui.folders_review {
        if sent {
            review.busy = true;
            review.error = None;
        } else {
            review.error = Some("Not connected to kokod.".to_owned());
        }
    }
}

/// Folds a settled `projects.roots.apply`.
pub fn settle_roots(s: &mut State, result: Result<(), String>) {
    match result {
        Ok(()) => s.projects_ui.folders_review = None,
        Err(reason) => {
            if let Some(review) = &mut s.projects_ui.folders_review {
                review.busy = false;
                review.error = Some(format!("Couldn\u{2019}t save the folders: {reason}"));
            }
        }
    }
}

/// Ticks or unticks one candidate row (v1 `toggled`):
/// submodules never tick, the selection keeps daemon order,
/// and any sheet error clears.
pub fn toggle_candidate(s: &mut State, path: &str) {
    let Some(sheet) = &mut s.projects_ui.sheet else {
        return;
    };
    let selectable = sheet.scan.as_ref().is_some_and(|scan| {
        scan.candidates
            .iter()
            .any(|c| c.path == path && c.selectable())
    });
    if !selectable || sheet.busy {
        return;
    }
    if sheet.selected.iter().any(|p| p == path) {
        sheet.selected.retain(|p| p != path);
    } else {
        sheet.selected.push(path.to_owned());
        sheet.selected = order_members(&sheet.selected);
    }
    sheet.error = None;
}

/// "Add group": appends the optimistic card and sends
/// `projects.add { kind: "group", members }`; the sheet
/// stays busy until the settle (v1 `submit`).
pub fn submit_sheet(s: &mut State) {
    let Some(sheet) = &s.projects_ui.sheet else {
        return;
    };
    if !sheet.can_add() {
        return;
    }
    let request = AddRequest {
        path: sheet
            .scan
            .as_ref()
            .map_or_else(|| sheet.path.clone(), |scan| scan.path.clone()),
        name: sheet.name.text.trim().to_owned(),
        group: true,
        space_id: s.rest.active_space.clone(),
        members: order_members(&sheet.selected),
        scan: false,
        extra_folders: Vec::new(),
    };
    s.projects_ui.add_error = None;
    s.projects.push(crate::Project {
        // Optimistic card; settle_add adopts the daemon id.
        id: String::new(),
        name: request.name.clone(),
        path: request.path.clone(),
        threads: Vec::new(),
        archived: false,
        collapsed: false,
        settled_open: false,
        snoozed_open: false,
        show_all: false,
        group: true,
        is_git: false,
        // The picked members badge the optimistic
        // card until the lists refresh owns it.
        members: request.members.len(),
        member_missing: false,
        checkout_machines: Some(Vec::new()),
        space_id: s.rest.active_space.clone(),
        remotes: Vec::new(),
        logical_key: String::new(),
    });
    s.projects_ui.view = View::Projects;
    s.projects_ui.hide_empty = false;
    if let Some(sheet) = &mut s.projects_ui.sheet {
        sheet.busy = true;
        sheet.error = None;
    }
    if let Err(reason) = send(s, &request) {
        settle_add(s, &request, Err(reason));
    }
}

/// Folds a settled scan/add. Scan: the sheet takes the
/// candidates (and the default name, unless edited) or
/// names the failure. Add: success adopts the daemon id
/// into the optimistic card (the lists refresh then owns
/// it) and closes the sheet; failure removes that card and
/// names the error — a project the daemon refused never
/// lingers as if added.
pub fn settle_add(s: &mut State, request: &AddRequest, result: Result<Outcome, String>) {
    if request.scan {
        if let Some(sheet) = &mut s.projects_ui.sheet
            && sheet.path == request.path
        {
            sheet.loading = false;
            match result {
                Ok(Outcome::Scanned(scan)) => {
                    // The scan's default name lands unless the
                    // user already typed their own (v1
                    // `nameEdited`).
                    let untouched = sheet.name.text.trim() == derive_name(&request.path)
                        || sheet.name.text.trim().is_empty();
                    if untouched && !scan.name.is_empty() {
                        sheet.name = TextEdit::new(scan.name.clone());
                    }
                    sheet.path = scan.path.clone();
                    sheet.scan = Some(*scan);
                    sheet.error = None;
                }
                Ok(Outcome::Added(_)) => {}
                Err(reason) => {
                    sheet.error = Some(format!("Couldn\u{2019}t look for repositories: {reason}"));
                }
            }
        }
        return;
    }
    match result {
        Ok(Outcome::Added(id)) => {
            if let Some(p) = s.projects.iter_mut().find(|p| {
                p.id.is_empty()
                    && p.name == request.name
                    && p.group == request.group
                    && (request.path.is_empty() || p.path == request.path)
            }) {
                p.id.clone_from(&id);
            }
            s.projects_ui.add_error = None;
            if request.group {
                s.projects_ui.sheet = None;
            }
            if !request.extra_folders.is_empty() {
                s.projects_ui.folders_review = Some(FoldersReview {
                    project_id: id,
                    main_path: request.path.clone(),
                    extras: request.extra_folders.clone(),
                    busy: false,
                    error: None,
                });
            }
        }
        Ok(Outcome::Scanned(_)) => {}
        Err(reason) => {
            s.projects.retain(|p| {
                !(p.id.is_empty() && p.name == request.name && p.group == request.group)
            });
            if request.group
                && let Some(sheet) = &mut s.projects_ui.sheet
            {
                sheet.busy = false;
                sheet.error = Some(format!("Couldn\u{2019}t create the group: {reason}"));
            } else {
                s.projects_ui.add_error = Some(format!("Add project failed: {reason}"));
            }
        }
    }
}

/// v1 `TagChips` (#307): one quiet chip, then "+N" for
/// the rest, so a tagged row never breaks its line and
/// the title truncates instead. Pressing the chip
/// filters the sidebar to that tag; pressing it again
/// clears the filter (v1 mouse-down toggle; Rune's
/// nested press keeps the row from also opening).
pub fn tag_chips(idx: usize, th: &crate::Thread, s: &State, t: Tokens) -> Option<El> {
    let (first, rest) = th.tags.split_first()?;
    let active = s.projects_ui.tag.as_deref() == Some(first.as_str());
    let tag = first.clone();
    let chip = |text: &str, key: String| {
        row()
            .key(key)
            .h(16.0)
            .px(6.0)
            .max_w(80.0)
            .items_center()
            .radius(999.0)
            .child(label(text, 11.0, 500.0, t.dim(0.72)).truncate())
    };
    let mut chips = row().items_center().gap(4.0).child(
        chip(first, format!("tag-chip-{idx}"))
            .role("button")
            .label(format!("Filter by tag {first}"))
            .fill(t.wash(if active { 0.16 } else { 0.07 }))
            .hover(t.wash(0.14))
            .on_press(move |s: &mut State| {
                s.projects_ui.tag = if s.projects_ui.tag.as_deref() == Some(tag.as_str()) {
                    None
                } else {
                    Some(tag.clone())
                };
            }),
    );
    if !rest.is_empty() {
        chips = chips.child(
            chip(&format!("+{}", rest.len()), format!("tag-more-{idx}"))
                .label(format!("{} more tags: {}", rest.len(), rest.join(", ")))
                .fill(t.wash(0.07)),
        );
    }
    Some(chips)
}

/// Activity row: 46px two-line form (fc51519): title +
/// relative timestamp on the top line, project name on
/// the bottom line with the unsent-draft pencil and
/// worktree fork at the bottom-right under the
/// timestamp, each with its tooltip. Projects rows keep
/// the markers on the top line instead. A connected
/// remote machine names itself on the bottom line
/// (server glyph + name, v1 rows.tsx activity form;
/// the Projects form wears the glyph badge instead),
/// and an offline machine's cached row dims whole.
///
/// Second hover action on a thread row (v1 rows.tsx
/// reveal at 4dcaca7, both views: snoozed wakes,
/// else settle/reopen where the row model stamps
/// `settle` — settled reopens, idle/failed settles —
/// else Archive in Projects and nothing in
/// Activity, where running/pending rows get no
/// second action).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoverSecond {
    Wake,
    Settle,
    Reopen,
    Archive,
    None,
}

/// Which list a thread row paints in (v1 rows.tsx
/// Activity vs Projects forms; Recents stamps its
/// settle action off the raw `older_at` instead).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowForm {
    Activity,
    Projects,
    Recents,
}

#[cfg(test)]
pub fn hover_second(th: &crate::Thread, form: RowForm) -> HoverSecond {
    hover_second_busy(
        th,
        form,
        false,
        false,
        None,
        false,
        Mark::default(),
        Signals::default(),
    )
}

/// Whether the row model stamps `settle: 'reopen'`
/// (v1 at 4dcaca7): the same stamp that dims the row
/// (`rows.tsx` `dim = settle === 'reopen'`) and
/// labels its hover/menu action Reopen. It is not
/// the raw `older_at` bool except in Recents:
/// Projects reopens a row grouped into Settled
/// (`buildRows` `settleOf` over `olderIds`; a filter
/// or the bell lists flat with no Older group, and a
/// Snoozed-group row carries no stamp) or one
/// carrying a manual mark, whose presence reopens
/// even flat (`settleOf` reads `nav.settled`
/// presence, no seq check); Activity only a
/// Settled-section row (`activityRows`, where a live
/// mark groups the row). A settled-but-exempt row
/// with no mark — pinned, never-auto-settle,
/// mentioned, unread, a fresh failure, the
/// coordinator — therefore reads Settle and paints
/// undimmed in the main list.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
#[expect(
    clippy::too_many_arguments,
    reason = "v1 row-model inputs; a struct would only rename them"
)]
pub fn reopen_stamp(
    th: &crate::Thread,
    form: RowForm,
    busy: bool,
    mentioned: bool,
    dismissed: Option<i64>,
    flat: bool,
    mark: Mark,
    signals: Signals,
) -> bool {
    match form {
        RowForm::Projects => {
            (flat || !th.snoozed)
                && (mark.present
                    || (!flat
                        && settled_grouped(
                            th,
                            mentioned,
                            dismissed,
                            crate::daemon::now_unix(),
                            signals.waiting(),
                        )))
        }
        RowForm::Activity => {
            activity_section(th, mentioned, busy, dismissed, mark, signals)
                == ActivitySection::Settled
        }
        RowForm::Recents => th.settled || mark.present,
    }
}

/// `hover_second` with v1 `canSettle` (`activityRows`
/// and `buildRows` `settleOf`/`busy` at 4dcaca7): a
/// root whose direct delegated child is still working
/// offers no Settle in any view — Activity leaves the
/// pin alone, Projects/Recents fall through to Archive
/// as v1 `rows.tsx` does when no settle stamp rides
/// the row. Snoozed (Wake) wins first, then the
/// reopen stamp above. The coordinator likewise
/// carries no settle stamp in Projects (`settleOf`
/// returns undefined before the reopen check, so even
/// a settled coordinator falls through to Archive);
/// Activity's `canSettle` has no coordinator check
/// but does refuse a mentioned row, where Projects
/// `settleOf` does not. A waiting request or
/// background activity refuses Settle in every view
/// (v1 `canSettle` `!pending && !activity`), falling
/// through to Archive outside Activity.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
#[expect(
    clippy::too_many_arguments,
    reason = "v1 row-model inputs; a struct would only rename them"
)]
pub fn hover_second_busy(
    th: &crate::Thread,
    form: RowForm,
    busy: bool,
    mentioned: bool,
    dismissed: Option<i64>,
    flat: bool,
    mark: Mark,
    signals: Signals,
) -> HoverSecond {
    if th.snoozed {
        HoverSecond::Wake
    } else if form == RowForm::Projects && th.coordinator() {
        HoverSecond::Archive
    } else if reopen_stamp(th, form, busy, mentioned, dismissed, flat, mark, signals) {
        HoverSecond::Reopen
    } else if busy
        || signals.waiting()
        || signals.activity.is_some()
        || matches!(th.status, Status::Running | Status::Pending)
    {
        match form {
            RowForm::Activity => HoverSecond::None,
            RowForm::Projects | RowForm::Recents => HoverSecond::Archive,
        }
    } else if form == RowForm::Activity && mentioned {
        HoverSecond::None
    } else {
        HoverSecond::Settle
    }
}

/// Activity trailing reserve (v1 fcd3d08 rows.tsx
/// `trailingPad`): 40px for the time, right inset and
/// title gap, plus 20 for the optional glyph, never
/// less than the hover actions' own width
/// (`actionInset`: right 2 + 24px buttons + gap 4).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn activity_trailing_reserve(has_glyph_or_pinned: bool, second_action: bool) -> f32 {
    let actions: f32 = 2.0 + if second_action { 48.0 } else { 24.0 } + 4.0;
    actions.max(if has_glyph_or_pinned { 60.0 } else { 40.0 })
}

fn hover_button(
    key: String,
    glyph: &'static rune::Icon,
    words: &'static str,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    el().key(key)
        .role("button")
        .label(words)
        .help(words)
        .size(24.0, 24.0)
        .radius(6.0)
        .center()
        .hover(t.wash(0.075))
        .on_press(on_press)
        .child(icon(glyph, 15.0).color(t.dim(0.72)))
}

/// The row-stamp inputs the hover cluster reads
/// (v1 `buildRows`/`activityRows` busy, mention,
/// dismissal and flat-list state at 4dcaca7).
pub struct HoverStamp {
    pub busy: bool,
    pub mentioned: bool,
    pub dismissed: Option<i64>,
    pub flat: bool,
    pub mark: Mark,
    pub signals: Signals,
}

/// Hover reveal cluster (v1 `Reveal` in `TRAILING`):
/// pin/unpin, then the `hover_second` action, each
/// a 24px button with a 15px glyph. Presses ride the
/// same rest actions as the context menu.
pub fn hover_actions(
    idx: usize,
    th: &crate::Thread,
    form: RowForm,
    stamp: HoverStamp,
    t: Tokens,
) -> El {
    let id = if th.id.is_empty() {
        idx.to_string()
    } else {
        th.id.clone()
    };
    let mut cluster = row().items_center().child(hover_button(
        format!("pin-{id}"),
        if is_pinned(th) { &PIN_FILLED } else { &PIN },
        if is_pinned(th) { "Unpin" } else { "Pin" },
        t,
        move |s: &mut State| crate::rest::toggle_pin_at(s, idx),
    ));
    cluster = match hover_second_busy(
        th,
        form,
        stamp.busy,
        stamp.mentioned,
        stamp.dismissed,
        stamp.flat,
        stamp.mark,
        stamp.signals,
    ) {
        HoverSecond::Wake => cluster.child(hover_button(
            format!("wake-{id}"),
            &crate::rest::ALARM,
            "Wake",
            t,
            move |s: &mut State| crate::rest::wake_at(s, idx),
        )),
        HoverSecond::Settle => cluster.child(hover_button(
            format!("settle-{id}"),
            &crate::rest::CHECK_CIRCLE,
            "Settle thread",
            t,
            move |s: &mut State| crate::rest::settle_at_to(s, idx, crate::rest::Settlement::Settle),
        )),
        HoverSecond::Reopen => cluster.child(hover_button(
            format!("reopen-{id}"),
            &crate::rest::UNDO,
            "Reopen thread",
            t,
            move |s: &mut State| crate::rest::settle_at_to(s, idx, crate::rest::Settlement::Reopen),
        )),
        HoverSecond::Archive => {
            let thread_id = th.id.clone();
            cluster.child(hover_button(
                format!("archive-{id}"),
                &ARCHIVE,
                "Archive",
                t,
                move |s: &mut State| crate::rest::confirm_archive(s, idx, &thread_id),
            ))
        }
        HoverSecond::None => cluster,
    };
    cluster
}

/// Resting status glyph on a thread row (v1
/// `StatusGlyph` at 4dcaca7): pending (a waiting
/// delegated agent paints it too, v1 passes the
/// badge's status), working (status or background
/// activity), failed, monitoring, unread, then the
/// pin of a pinned thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusGlyph {
    Pending,
    Working,
    Failed,
    Monitoring,
    Unread,
    Pinned,
}

pub fn status_glyph(th: &crate::Thread, signals: Signals) -> Option<StatusGlyph> {
    if th.status == Status::Pending || signals.child_waiting() {
        Some(StatusGlyph::Pending)
    } else if th.status == Status::Running || signals.activity == Some(ActivityState::Working) {
        Some(StatusGlyph::Working)
    } else if th.problem.is_some() || th.status == Status::Failed {
        // Damaged paints the failed octagon even when
        // the status word is archived/pinned (main
        // thread_row, v1 9f61367).
        Some(StatusGlyph::Failed)
    } else if signals.activity == Some(ActivityState::Monitoring) {
        Some(StatusGlyph::Monitoring)
    } else if th.unread {
        Some(StatusGlyph::Unread)
    } else if is_pinned(th) {
        Some(StatusGlyph::Pinned)
    } else {
        None
    }
}

/// v1 `CollapsedStatus`: the one glyph a folded
/// project header keeps — awaiting-approval (own
/// status or a waiting delegated agent) first, then
/// working, else the first background activity in
/// list order (monitoring). `None` paints nothing.
pub fn collapsed_glyph(rows: &[(Status, Signals)]) -> Option<StatusGlyph> {
    let mut signal = None;
    for (status, signals) in rows {
        if *status == Status::Pending || signals.child_waiting() {
            return Some(StatusGlyph::Pending);
        }
        if *status == Status::Running || signals.activity == Some(ActivityState::Working) {
            signal = Some(StatusGlyph::Working);
        } else if signal.is_none() && signals.activity == Some(ActivityState::Monitoring) {
            signal = Some(StatusGlyph::Monitoring);
        }
    }
    signal
}

/// The glyph itself, 15px box, same artwork/ink as
/// the Projects rows so both views agree. Words
/// ride the tooltip (v1: never icon-only).
/// v1 `amberText` (rows.tsx): amber-600, dark
/// amber-300 at 0.9 — the Pending word's ink.
fn amber_text(t: Tokens) -> Color {
    if t.dark {
        hue(0x00FF_D230).alpha(0.9)
    } else {
        hue(0x00E1_7100)
    }
}

/// Words for a thread row's status glyph (v1
/// `sidebar/statusLabel.ts` `threadStatusLabel` at
/// 4dcaca7, riding the glyph's tooltip/accessible
/// name in `rows.tsx` `StatusGlyph`): the pending
/// badge says which wait it is ("Needs input", or
/// "Pending" while the daemon names no kind) and
/// wins outright; then pending, working, damage
/// ("Damaged", not the generic failure), failed,
/// monitoring, unread, pinned. An idle read thread
/// has no status to name. (Rune `Status` carries no
/// archived word, so v1's archived label has no row
/// here.)
pub fn status_glyph_words(th: &crate::Thread, signals: Signals) -> Option<&'static str> {
    if let Some(badge) = signals.badge(th) {
        return Some(badge);
    }
    if th.status == Status::Pending {
        Some("Pending approval")
    } else if th.status == Status::Running || signals.activity == Some(ActivityState::Working) {
        Some("Working")
    } else if let Some(problem) = th.problem {
        Some(problem.label())
    } else if th.status == Status::Failed {
        Some("Failed")
    } else if signals.activity == Some(ActivityState::Monitoring) {
        Some("Monitoring")
    } else if th.unread {
        Some("Unread")
    } else if is_pinned(th) {
        Some("Pinned")
    } else {
        None
    }
}

pub fn status_glyph_el(glyph: StatusGlyph, t: Tokens) -> El {
    let words = match glyph {
        StatusGlyph::Pending => "Pending approval",
        StatusGlyph::Working => "Working",
        StatusGlyph::Failed => "Failed",
        StatusGlyph::Monitoring => "Monitoring",
        StatusGlyph::Unread => "Unread",
        StatusGlyph::Pinned => "Pinned",
    };
    status_glyph_el_words(glyph, words, t)
}

/// The glyph with its row's own words (v1
/// `threadStatusLabel`): a waiting question reads
/// "Needs input", a damaged thread "Damaged",
/// where the bare glyph kind would say "Pending
/// approval" / "Failed".
fn status_glyph_el_words(glyph: StatusGlyph, words: &str, t: Tokens) -> El {
    let amber = amber_text(t);
    let art = match glyph {
        StatusGlyph::Pending => icon(&HOURGLASS, 13.0).color(amber),
        StatusGlyph::Working => working_mark_el(working_mark(false), t),
        StatusGlyph::Failed => icon(&ALERT, 13.0).color(t.red),
        StatusGlyph::Monitoring => icon(&RADAR, 13.0).color(t.muted(0.75)),
        StatusGlyph::Unread => {
            icon(&MAIL, 13.0).color(hue(if t.dark { 0x00E0_F9AA } else { 0x0052_6D28 }))
        }
        StatusGlyph::Pinned => icon(&PIN_FILLED, 12.0).color(t.dim(0.20)),
    };
    el().key("status-glyph")
        .label(words)
        .help(words)
        .size(15.0, 15.0)
        .center()
        .child(art)
}

/// Which working mark a surface paints (v1 fcd3d08):
/// the bar wave is limited to subagent hover previews
/// (`subagents/Hover.tsx` `HoverWave`); every other
/// working glyph is the ring sparkle (`WorkingGlyph`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkingMark {
    Ring,
    Wave,
}

/// Gate: wave only inside a subagent preview.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn working_mark(subagent_preview: bool) -> WorkingMark {
    if subagent_preview {
        WorkingMark::Wave
    } else {
        WorkingMark::Ring
    }
}

/// The gated mark itself. Wave: five 2px bars, heights
/// 5/10/14/9/5, gap 1, radius 1, accent ink (v1
/// `HoverWave`); ring: 14px sparkle-in-ring.
pub fn working_mark_el(mark: WorkingMark, t: Tokens) -> El {
    match mark {
        WorkingMark::Ring => {
            icon(&WORKING_RING, 14.0).color(hue(if t.dark { 0x006A_A7F4 } else { 0x0027_6ED2 }))
        }
        WorkingMark::Wave => {
            let mut wave = row()
                .key("subagent-wave")
                .size(14.0, 14.0)
                .items_center()
                .gap(1.0);
            for height in [5.0, 10.0, 14.0, 9.0, 5.0] {
                wave = wave.child(el().size(2.0, height).radius(1.0).fill(t.accent()));
            }
            wave
        }
    }
}

/// Activity row painted title (v1 `ThreadRow` at
/// 4dcaca7, shared by both views): a coordinator
/// paints as "Coordinator", never its thread title
/// (the spoken label and rename field keep the real
/// title); any other row paints its title, or
/// "Untitled" while it has none.
pub fn activity_row_title(th: &crate::Thread) -> &str {
    if th.coordinator() {
        "Coordinator"
    } else if th.title.is_empty() {
        "Untitled"
    } else {
        &th.title
    }
}

/// Activity second-line project mark (v1
/// `ProjectMark` with `open={false}` at 4dcaca7):
/// a group project wears the layers mark, any
/// other project (free chat included) the closed
/// folder, 16px at ink 0.95 in a 16px slot before
/// the subtitle, dimmed to 0.55 opacity with the
/// row. The favicon plate v1 fetches per project
/// has no local read yet; the folder stands in.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn activity_project_mark(group: bool) -> &'static rune::Icon {
    if group { &LAYERS } else { &FOLDER }
}

/// Ink of the Activity project name (v1 `ThreadRow`
/// second line at 4dcaca7): at rest (no cue) it is
/// the secondary ink, settled ink while dimmed;
/// only the hover reveal that swaps a cue line for
/// the project line paints it at ink 0.88, brighter
/// than the cue it replaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityProjectInk {
    Secondary,
    Revealed,
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn activity_project_ink(has_cue: bool) -> ActivityProjectInk {
    if has_cue {
        ActivityProjectInk::Revealed
    } else {
        ActivityProjectInk::Secondary
    }
}

/// Activity row spoken label (v1 `ThreadRow`
/// aria-label at 4dcaca7): title (project + remote
/// machine only when a machine names itself), then
/// compare, recap, snoozed wake, mention count, and
/// the pending next-turn pick, comma-joined.
#[expect(
    clippy::too_many_arguments,
    reason = "v1 aria-label parts; a struct would only rename them"
)]
pub fn activity_row_label(
    title: &str,
    project: &str,
    machine: Option<&str>,
    compare: Option<&str>,
    recap: Option<&str>,
    snoozed_wake: Option<&str>,
    mentions: usize,
    next_turn: Option<&str>,
) -> String {
    let title = if title.is_empty() { "Untitled" } else { title };
    let mut parts = vec![match machine {
        Some(name) => format!("{title}, {project}, remote machine: {name}"),
        None => title.to_owned(),
    }];
    if let Some(compare) = compare {
        parts.push(compare.to_owned());
    }
    if let Some(recap) = recap {
        parts.push(recap.to_owned());
    }
    if let Some(wake) = snoozed_wake {
        parts.push(format!("Snoozed {wake}"));
    }
    if mentions > 0 {
        parts.push(format!(
            "{mentions} mention{} of you",
            if mentions == 1 { "" } else { "s" }
        ));
    }
    if let Some(next_turn) = next_turn {
        parts.push(next_turn.to_owned());
    }
    parts.join(", ")
}

/// A child nested under its parent (main
/// `nested_child`): the parent named, local
/// subagent/delegated children (v1 nav `children`,
/// loaded per parent) and delegated remote children
/// (r59) alike.
pub fn is_nested_child(th: &crate::Thread) -> bool {
    th.parent_thread_id.is_some()
}

/// A child still working or waiting on its root
/// (v1 `isChildWorking`: phases working/waiting,
/// which Rune's row status spells Running/Pending,
/// or a working phase word whose thread status
/// lags it — subagent `pending`/`running`/
/// `waiting`/`stopping`, delegation `running`).
pub fn child_working(th: &crate::Thread) -> bool {
    matches!(th.status, Status::Running | Status::Pending)
        || matches!(
            th.child_status.as_str(),
            "pending" | "running" | "waiting" | "stopping"
        )
}

/// A finished child's result (v1 `ChildRow`
/// `phase` at 4dcaca7): done wears the check,
/// failed the octagon, stopped the filled square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChildResult {
    Done,
    Failed,
    Stopped,
}

/// The result a nested child paints, `None` while
/// it works (v1 `rowPhase` + `!working`): the
/// phase word decides — `completed` done, `failed`
/// failed, `stopped`/`interrupted`/`cancelled`
/// stopped. No word (seed/plain rows, older
/// daemons) keeps the thread-status fallback:
/// failed or damaged reads failed, else done.
pub fn child_result(th: &crate::Thread) -> Option<ChildResult> {
    if child_working(th) {
        return None;
    }
    Some(match th.child_status.as_str() {
        "completed" => ChildResult::Done,
        "failed" => ChildResult::Failed,
        "stopped" | "interrupted" | "cancelled" => ChildResult::Stopped,
        _ if th.status == Status::Failed || th.problem.is_some() => ChildResult::Failed,
        _ => ChildResult::Done,
    })
}

/// Whether a dismissed child stays off the list (v1
/// `dismissedChildren` at 4dcaca7): the child being
/// viewed stays listed even if dismissed earlier,
/// and a child that works again comes back — a
/// dismissal ends its last run, not the child.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn child_dismissed(
    th: &crate::Thread,
    dismissed: &std::collections::BTreeSet<String>,
    selected: bool,
) -> bool {
    !selected && !child_working(th) && dismissed.contains(&th.id)
}

/// Whether a child row may leave by hand (v1
/// `ChildRow` `canLeave`): not while it works, not
/// while it is being viewed, and not while it still
/// has nested children of its own to anchor.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn can_dismiss_child(th: &crate::Thread, selected: bool, child_count: usize) -> bool {
    !child_working(th) && !selected && child_count == 0
}

/// How long a settled child keeps its row (v1
/// `SUBAGENT_SIDEBAR_RECENT_MS` at 4dcaca7): one
/// that settled longer ago was not seen finishing
/// and its row never appears.
pub const CHILD_RECENT_MS: i64 = 1500;

/// A child's settle instant in epoch ms (v1
/// `timeOf(childClock(thread).completedAt)`), the
/// fractional part included so the recent window
/// keeps its ms edge. `None` while it works, and
/// for seed/plain rows and older daemons.
fn child_completed_ms(th: &crate::Thread) -> Option<i64> {
    let secs = crate::features::parse_iso_unix(&th.child_completed_at)?;
    let digits: String = th
        .child_completed_at
        .get(19..)
        .and_then(|tail| tail.strip_prefix('.'))
        .map_or_else(String::new, |frac| {
            frac.chars()
                .take_while(char::is_ascii_digit)
                .take(3)
                .collect()
        });
    let millis: i64 = format!("{digits:0<3}").parse().unwrap_or(0);
    Some(secs * 1000 + millis)
}

/// Whether one nested child lists on its own (v1
/// `visibleSubagentThreads` keep set at 4dcaca7):
/// working, being viewed, or settled within
/// [`CHILD_RECENT_MS`]; dismissed and archived
/// rows stay gone. A row with no readable settle
/// stamp keeps listing — v1 drops a child with no
/// clock record, but Rune cannot tell that from a
/// seed/plain row or an older daemon, and hiding
/// those would blank seeded scenes.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn child_visible(
    th: &crate::Thread,
    dismissed: &std::collections::BTreeSet<String>,
    selected: bool,
    now_ms: i64,
) -> bool {
    !th.archived
        && !child_dismissed(th, dismissed, selected)
        && (child_working(th)
            || selected
            || child_completed_ms(th).is_none_or(|at| now_ms - at < CHILD_RECENT_MS))
}

/// The nested children a list paints (v1
/// `visibleSubagentThreads` at 4dcaca7): the
/// [`child_visible`] rows, plus every ancestor
/// child of a kept row (unless dismissed), so a
/// kept grandchild never jumps to the top level
/// when its parent settled long ago.
/// The wall clock in the i64 ms the child window
/// compares against (`thread_cue::now_ms` is u64).
fn now_ms_i64() -> i64 {
    i64::try_from(crate::thread_cue::now_ms()).unwrap_or(i64::MAX)
}

fn visible_children<'a>(
    rows: &[(usize, &'a crate::Thread)],
    dismissed: &std::collections::BTreeSet<String>,
    selected: Option<usize>,
    now_ms: i64,
) -> Vec<(usize, &'a crate::Thread)> {
    let mut keep: std::collections::HashSet<&str> = rows
        .iter()
        .filter(|(idx, th)| {
            is_nested_child(th) && child_visible(th, dismissed, selected == Some(*idx), now_ms)
        })
        .map(|(_, th)| th.id.as_str())
        .collect();
    let kept: Vec<&crate::Thread> = rows
        .iter()
        .filter(|(_, th)| keep.contains(th.id.as_str()))
        .map(|(_, th)| *th)
        .collect();
    for th in kept {
        let mut parent_id = th.parent_thread_id.as_deref();
        let mut seen: std::collections::HashSet<&str> =
            std::collections::HashSet::from([th.id.as_str()]);
        while let Some(id) = parent_id {
            if !seen.insert(id) {
                break;
            }
            let Some((idx, parent)) = rows.iter().find(|(_, row)| row.id == id) else {
                break;
            };
            if !is_nested_child(parent) {
                break;
            }
            if !child_dismissed(parent, dismissed, selected == Some(*idx)) {
                keep.insert(parent.id.as_str());
            }
            parent_id = parent.parent_thread_id.as_deref();
        }
    }
    rows.iter()
        .copied()
        .filter(|(_, th)| is_nested_child(th) && keep.contains(th.id.as_str()))
        .collect()
}

/// A nested child's pending badge (v1 `ChildRow`
/// `pendingBadge` at 4dcaca7): an awaiting-approval
/// child names its own wait beside the title, a
/// child whose delegated agent waits names that
/// wait. A waiting child is working (`rowPhase`
/// waiting), so it also paints no result glyph:
/// the check is for done.
pub fn child_pending_badge(th: &crate::Thread, signals: Signals) -> Option<&'static str> {
    signals.badge(th)
}

/// Whether a nested child wears its machine's glyph
/// badge (v1 `ChildRow` at 4dcaca7:
/// `machineGlyph = machineName && machineId ?
/// glyphOfMachine(machineId) : undefined`, painted
/// after the title/pending badge): a connected
/// remote machine only — local, offline-cached and
/// unknown-machine children paint none, and a
/// lone-machine network shows no glyph at all
/// (v1 `showMachineGlyph`, as on root rows). The
/// badge itself is the root rows' shared
/// `machine_badge` paint.
pub fn child_machine_badge_visible(s: &State, th: &crate::Thread) -> bool {
    let Some(machine_id) = th.machine_id.as_deref() else {
        return false;
    };
    crate::merged::show_machine_glyph(s.rest.machines.len(), machine_id, s.local_machine())
        && crate::remote_machine_name(s, th).is_some()
}

/// Whether a settled row/header paints dim (v1
/// `rows.tsx` at 4dcaca7: `ThreadRow`/`ChildRow`
/// `dim = settle === 'reopen' && !selected &&
/// !hover && !focused`, `ActivityHeader`
/// `dim = section === 'settled' && !hover &&
/// !focused`): selection and hover undim, so the
/// row under the pointer reads at full ink while
/// its settled neighbours stay quiet. Keyboard
/// focus has no local signal yet; the dimmed mark
/// slot also drops to 0.6 opacity at the call sites.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn settled_dim(settled: bool, selected: bool, hovered: bool) -> bool {
    settled && !selected && !hovered
}

/// The root a nested child attaches under (v1
/// `activityRows` descendants): walk `parent_thread_id`
/// through other children, at most 16 hops; a chain
/// that never leaves the child set (cycle, or deeper
/// than the cap) attaches nowhere and is never
/// promoted to a section row of its own.
pub fn child_root_id(
    child: &crate::Thread,
    children: &[(usize, &crate::Thread)],
) -> Option<String> {
    let mut root = child.parent_thread_id.clone()?;
    for _ in 0..16 {
        let Some((_, parent)) = children.iter().find(|(_, th)| th.id == root) else {
            return Some(root);
        };
        root = parent.parent_thread_id.clone()?;
    }
    if children.iter().any(|(_, th)| th.id == root) {
        None
    } else {
        Some(root)
    }
}

/// One nested row under an Activity root (v1
/// `nestedThreadRows` item): depth below the root,
/// its direct child count, and whether its own
/// branch is open. The root itself rides as depth 0.
/// `last` and `rails` are the tree-connector facts
/// (v1 `flatTree`): no later sibling at this depth,
/// and a bit per outer level whose stem runs on
/// past this row. `busy` is v1 `buildRows`
/// `busyRoots`/`busy`: a direct child of this row
/// is still working, so the row offers no Settle
/// (a working grandchild marks its own parent,
/// not this row).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NestedRow {
    pub idx: usize,
    pub depth: usize,
    pub child_count: usize,
    pub open: bool,
    pub last: bool,
    pub rails: u32,
    pub busy: bool,
}

/// A root's nested branch (v1 `activityRows` +
/// `nestedThreadRows([thread, ...kids], expanded,
/// selected, () => true)` at 4dcaca7): the root row
/// facts plus the visible descendants in tree order.
/// A folded branch hides its descendants (never
/// promoted); a branch the reader never touched is
/// open. Siblings paint in launch order, never list
/// order: v1 sorts the visible children by start
/// stamp (`visibleSubagentThreads`, and
/// `descendantsOf` for Recents) before nesting, ties
/// by id, so a row never moves when its state
/// changes. Cycles attach nowhere reachable, and a
/// repeated id paints once.
pub fn activity_children(
    root_idx: usize,
    root_id: &str,
    children: &[(usize, &crate::Thread)],
    expanded: &std::collections::HashMap<String, bool>,
) -> (NestedRow, Vec<NestedRow>) {
    fn direct<'a>(
        parent_id: &str,
        children: &[(usize, &'a crate::Thread)],
    ) -> Vec<(usize, &'a crate::Thread)> {
        let mut siblings: Vec<(usize, &'a crate::Thread)> = children
            .iter()
            .filter(|(_, th)| th.parent_thread_id.as_deref() == Some(parent_id))
            .copied()
            .collect();
        // Launch order (v1 `childStartedAt` stamp,
        // id tiebreak); an absent stamp reads as the
        // epoch, as v1 `timeOf(null)` does.
        siblings.sort_by(|a, b| {
            a.1.child_started_at
                .cmp(&b.1.child_started_at)
                .then_with(|| a.1.id.cmp(&b.1.id))
        });
        siblings
    }
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    fn walk(
        parent_id: &str,
        depth: usize,
        visible: bool,
        children: &[(usize, &crate::Thread)],
        expanded: &std::collections::HashMap<String, bool>,
        visited: &mut std::collections::HashSet<String>,
        rows: &mut Vec<NestedRow>,
    ) {
        for (idx, th) in direct(parent_id, children) {
            if !visited.insert(th.id.clone()) {
                continue;
            }
            let open = expanded.get(&th.id).copied().unwrap_or(true);
            if visible {
                rows.push(NestedRow {
                    idx,
                    depth,
                    child_count: direct(&th.id, children).len(),
                    open,
                    last: true,
                    rails: 0,
                    busy: direct(&th.id, children)
                        .iter()
                        .any(|(_, kid)| child_working(kid)),
                });
            }
            walk(
                &th.id,
                depth + 1,
                visible && open,
                children,
                expanded,
                visited,
                rows,
            );
        }
    }
    let open = expanded.get(root_id).copied().unwrap_or(true);
    let root = NestedRow {
        idx: root_idx,
        depth: 0,
        child_count: direct(root_id, children).len(),
        open,
        last: true,
        rails: 0,
        busy: direct(root_id, children)
            .iter()
            .any(|(_, th)| child_working(th)),
    };
    let mut rows = Vec::new();
    if root.child_count > 0 {
        walk(
            root_id,
            1,
            open,
            children,
            expanded,
            &mut std::collections::HashSet::new(),
            &mut rows,
        );
    }
    // Connector facts over the painted rows (v1
    // `flatTree` on the whole sidebar list; a depth-0
    // row closes every level, so one root's group
    // reads the same alone): scan from the bottom,
    // remembering which depths still have a row to
    // come before a shallower row closes them.
    let mut seen: Vec<bool> = Vec::new();
    for row in rows.iter_mut().rev() {
        row.last = !seen.get(row.depth).copied().unwrap_or(false);
        row.rails = (0..row.depth.saturating_sub(1).min(32))
            .filter(|level| seen.get(level + 1).copied().unwrap_or(false))
            .fold(0u32, |bits, level| bits | (1u32 << level));
        if seen.len() <= row.depth {
            seen.resize(row.depth + 1, false);
        }
        seen[row.depth] = true;
        seen.truncate(row.depth + 1);
    }
    (root, rows)
}

/// The painted rows of one Projects-view list (v1
/// `buildRows` + `nestedThreadRows` at 4dcaca7): roots
/// in list order, each followed depth-first by its
/// nested children, a folded branch hiding its
/// subtree and a dismissed child leaving whole (the
/// same store Activity reads). A child whose parent
/// is not in this list paints as an orphan child row
/// at depth 0, never promoted to a thread row; a
/// child under a dismissed or folded ancestor stays
/// hidden with it. Connector facts ride each row:
/// a depth-0 row closes every level, so each root's
/// group reads the same alone as in the whole list.
pub fn project_nested_rows(
    rows: &[(usize, &crate::Thread)],
    expanded: &std::collections::HashMap<String, bool>,
    dismissed: &std::collections::BTreeSet<String>,
    selected: Option<usize>,
) -> Vec<NestedRow> {
    let children = visible_children(rows, dismissed, selected, now_ms_i64());
    let mut painted = Vec::new();
    for &(idx, th) in rows {
        let orphan = is_nested_child(th)
            && !rows
                .iter()
                .any(|(_, parent)| Some(parent.id.as_str()) == th.parent_thread_id.as_deref());
        if is_nested_child(th) && !orphan {
            continue;
        }
        if orphan && !children.iter().any(|(child_idx, _)| *child_idx == idx) {
            continue;
        }
        if th.id.is_empty() {
            painted.push(NestedRow {
                idx,
                depth: 0,
                child_count: 0,
                open: true,
                last: true,
                rails: 0,
                busy: false,
            });
            continue;
        }
        let (root, descendants) = activity_children(idx, &th.id, &children, expanded);
        painted.push(root);
        painted.extend(descendants);
    }
    painted
}

/// The painted rows of the Recents list (v1
/// `buildRows` free-chat branch at 4dcaca7): shown
/// roots sorted most-recent-first (v1
/// `byRecentLiveDesktop`, whose persisted half is
/// `updated_at` descending, ties keeping list
/// order) and capped at [`MAX_PROJECT_THREADS`]
/// before nesting, each followed depth-first by its
/// nested descendants. Unlike a project list, a
/// child whose root is not among those capped
/// roots paints nowhere (v1 keeps only
/// `descendantsOf` the capped roots and drops a
/// depth-0 child), and a child rides under a
/// shown root even when the filter/bell does not
/// show the child itself (v1 children come from
/// `nav.children`, outside the shown set). A
/// folded branch hides its subtree, a dismissed
/// child leaves whole, and an untouched branch
/// is open (v1 `defaultOpen: () => true`).
/// `shown` is the filter/bell verdict per row;
/// roots the reader cannot see never paint.
pub fn recents_nested_rows(
    rows: &[(usize, &crate::Thread, bool)],
    expanded: &std::collections::HashMap<String, bool>,
    dismissed: &std::collections::BTreeSet<String>,
    selected: Option<usize>,
) -> Vec<NestedRow> {
    let flat: Vec<(usize, &crate::Thread)> = rows.iter().map(|&(idx, th, _)| (idx, th)).collect();
    let children = visible_children(&flat, dismissed, selected, now_ms_i64());
    // v1 sorts the shown roots by
    // `byRecentLiveDesktop` before the cap, so the
    // cap keeps the newest, not the first listed.
    // The live run anchor that can raise a running
    // thread above its persisted time is not
    // tracked locally yet; this is the persisted
    // half (`updated_at` descending, stable).
    let mut roots: Vec<(usize, &crate::Thread)> = rows
        .iter()
        .filter(|(_, th, shown)| *shown && !is_nested_child(th))
        .map(|&(idx, th, _)| (idx, th))
        .collect();
    roots.sort_by(|a, b| b.1.updated_at.cmp(&a.1.updated_at));
    roots.truncate(MAX_PROJECT_THREADS);
    let mut painted = Vec::new();
    for (idx, th) in roots {
        if th.id.is_empty() {
            painted.push(NestedRow {
                idx,
                depth: 0,
                child_count: 0,
                open: true,
                last: true,
                rails: 0,
                busy: false,
            });
            continue;
        }
        let (root, descendants) = activity_children(idx, &th.id, &children, expanded);
        painted.push(root);
        painted.extend(descendants);
    }
    painted
}

/// One painted tree-connector piece (v1
/// `tree/geometry.ts` `Segment`): a hairline box in
/// the row's coordinates. `border` is the CSS-order
/// side widths; the elbow carries left + bottom
/// with a rounded bottom-left corner, every other
/// piece one side of a 2px box (v1 `hairline`, so
/// the 0.5 line snaps to one device pixel).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreeSegment {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub border: [f32; 4],
    pub elbow: bool,
}

/// The connector pieces of one Activity row (v1
/// `rows.tsx` `rowTree` + `treeSegments` at
/// 4dcaca7): outer stems that run on past the row,
/// the branch to the parent's stem (tee, toggle
/// break, or the last child's elbow), and the stem
/// leaving below an open branch. A parent at level
/// L hangs its children from the stem under its
/// mark (`16 + 20 * L` in row coordinates, the
/// child indent's mark centre); each tick stops
/// 3px short of the child's mark glyph. `anchor`
/// is the mark's centre line and `height` the row
/// plus the 2px gap under it, so continuing stems
/// stay one hairline into the next row. Motion
/// (draw-in) is not ported; pieces paint at rest.
pub fn tree_segments(nested: &NestedRow, anchor: f32, height: f32) -> Vec<TreeSegment> {
    const HAIRLINE: f32 = 0.5;
    const ELBOW: f32 = 6.0;
    #[expect(
        clippy::cast_precision_loss,
        reason = "level is capped at 3 before the cast"
    )]
    let stem = |level: usize| 16.0 + 20.0 * level.min(3) as f32;
    let level = nested.depth.min(3);
    let mut out = Vec::new();
    let vertical = |x: f32, top: f32, bottom: f32| TreeSegment {
        left: x - HAIRLINE,
        top,
        width: 2.0,
        height: (bottom - top).max(0.0),
        border: [0.0, 0.0, 0.0, HAIRLINE],
        elbow: false,
    };
    for outer in 0..level.saturating_sub(1) {
        if nested.rails & (1u32 << outer) != 0 {
            out.push(vertical(stem(outer), 0.0, height));
        }
    }
    if nested.depth > 0 {
        let x = stem(level - 1);
        let tick_end = stem(level) - 6.0 - 3.0;
        let knee = anchor - ELBOW;
        out.push(vertical(x, 0.0, knee));
        if nested.child_count > 0 {
            // The chevron sits on the junction: the
            // stem breaks around it, the tick runs on
            // from its far side.
            if !nested.last {
                out.push(vertical(x, anchor + ELBOW, height));
            }
            out.push(TreeSegment {
                left: x + ELBOW,
                top: anchor - HAIRLINE,
                width: (tick_end - x - ELBOW).max(0.0),
                height: 2.0,
                border: [HAIRLINE, 0.0, 0.0, 0.0],
                elbow: false,
            });
        } else if nested.last {
            out.push(TreeSegment {
                left: x - HAIRLINE,
                top: knee,
                width: ELBOW.max(tick_end - x + HAIRLINE),
                height: ELBOW,
                border: [0.0, 0.0, HAIRLINE, HAIRLINE],
                elbow: true,
            });
        } else {
            out.push(vertical(x, knee, height));
            out.push(TreeSegment {
                left: x,
                top: anchor - HAIRLINE,
                width: (tick_end - x).max(0.0),
                height: 2.0,
                border: [HAIRLINE, 0.0, 0.0, 0.0],
                elbow: false,
            });
        }
    }
    if nested.open && nested.child_count > 0 {
        out.push(vertical(stem(level), anchor + 6.0 + 3.0, height));
    }
    out
}

/// Paint a row's connectors over its fill (v1
/// `TreeLines`, colour `treeLine`: ink 0.22 light /
/// 0.2 dark; the contrast-theme 0.42 has no Tokens
/// flag yet). Passive: no role, no press.
pub fn tree_lines(
    idx: usize,
    nested: &NestedRow,
    anchor: f32,
    height: f32,
    shift: f32,
    t: Tokens,
) -> Vec<El> {
    let color = t.dim(if t.dark { 0.2 } else { 0.22 });
    tree_segments(nested, anchor, height)
        .into_iter()
        .enumerate()
        .map(|(at, seg)| {
            let piece = el()
                .key(format!("tree-{idx}-{at}"))
                .size(seg.width, seg.height)
                .border_sides(seg.border, color)
                .absolute(seg.left + shift, seg.top);
            if seg.elbow {
                piece.corners([0.0, 0.0, 0.0, 6.0])
            } else {
                piece
            }
        })
        .collect()
}

/// The expand control for a row's nested children
/// (v1 `ChildToggle`): a chevron on the mark slot,
/// down when open. Pressing records the reader's
/// choice in `children_expanded` and selects
/// nothing.
pub fn child_toggle(id: &str, nested: &NestedRow, words: String, t: Tokens) -> El {
    let id = id.to_owned();
    let open = nested.open;
    el().key(format!("children-{id}"))
        .role("button")
        .label(words)
        .a11y_selected(open)
        .size(16.0, 24.0)
        .radius(6.0)
        .center()
        .hover(t.wash(0.075))
        .on_press(move |s: &mut State| {
            s.projects_ui.children_expanded.insert(id.clone(), !open);
        })
        .child(icon(if open { &CHEV_D } else { &CHEV_R }, 14.0).color(t.dim(0.85)))
}

/// The row's provider mark (v1 `ProviderMark
/// kind={thread.provider.kind} size={12}`): the real
/// brand mark per kind; Claude and seed rows (no kind
/// recorded) keep the soft asterisk the refs paint.
fn provider_mark_el(th: &crate::Thread, size: f32, t: Tokens) -> El {
    match th.provider_kind.as_str() {
        "" | "claude-code" | "claudeAgent" => icon(&MARK, size).color(crate::CLAUDE),
        kind => crate::settings::provider_mark(kind, size, t),
    }
}

/// One nested child under its Activity root (v1
/// `ChildRow` at 4dcaca7): 28px, indented
/// `8 + 20 * depth` (depth capped at 3, v1
/// `MAX_DEPTH`), provider mark, title a step quieter
/// than the parent (ink 0.82, settled ink in the
/// Settled section), result glyph at the right while
/// it is not working — failed octagon, stopped
/// square, else the check. A child with children
/// of its own wears the expand chevron in the
/// indent before its mark (v1
/// `ChildToggle` on the parent stem). A waiting child
/// names the wait with the amber pending badge beside
/// its title and paints no result glyph (v1
/// `pendingBadge` + working phase). No pin/settle
/// reveal: v1's child reveal is Dismiss alone, shown
/// on hover only while the row may leave
/// ([`can_dismiss_child`]), swapping the result
/// glyph for the archive-x button at the trailing
/// inset (right 2); pressing records the dismissal
/// and the row leaves the list. A settled row
/// leaves on its own once it is no longer recent
/// ([`child_visible`]); the 600ms hold + Leave
/// collapse animation before that is not ported.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn child_row(
    idx: usize,
    th: &crate::Thread,
    settled_section: bool,
    nested: &NestedRow,
    shift: f32,
    s: &State,
    t: Tokens,
) -> El {
    let selected = idx == s.selected && !s.new_chat;
    let title = if th.title.is_empty() {
        if th.subagent { "Subagent" } else { "Agent" }
    } else {
        &th.title
    };
    // v1 `ChildRow` dim: settled section only, and
    // hover undims like selection (`settled_dim`).
    let dim = settled_dim(
        settled_section,
        selected,
        s.projects_ui.hover_thread == Some(idx),
    );
    let ink = if dim {
        t.dim(if t.dark { 0.57 } else { 0.64 })
    } else if selected {
        t.text
    } else {
        t.dim(0.82)
    };
    // v1 `rowIndent(level) = 8 + level * 20`; the
    // toggle slot (16 + the 4 gap) comes out of the
    // indent so the mark never moves.
    #[expect(
        clippy::cast_precision_loss,
        reason = "depth is capped at 3 before the cast"
    )]
    let indent = shift + 8.0 + 20.0 * nested.depth.min(3) as f32;
    // v1 `reveal = hover && canLeave && !leaving`.
    let reveal = s.projects_ui.hover_thread == Some(idx)
        && can_dismiss_child(th, selected, nested.child_count);
    let mut row_ = row()
        .key(format!("thread-{idx}"))
        .opacity(if th.machine_offline { 0.5 } else { 1.0 })
        .role("button")
        .label(
            match child_pending_badge(th, s.projects_ui.signals(&th.id)) {
                Some(badge) => format!("{title}, {badge}"),
                None => title.to_owned(),
            },
        )
        .a11y_selected(selected)
        .h(28.0)
        .w_full()
        .items_center()
        .gap(4.0)
        .pl(if nested.child_count > 0 {
            indent - 20.0
        } else {
            indent
        })
        // v1 TRAILING sits at right 2; the resting
        // result glyph keeps its wider inset.
        .pr(if reveal { 2.0 } else { 8.0 })
        .radius(8.0)
        .fill(if selected {
            t.wash(0.037)
        } else {
            Color::TRANSPARENT
        })
        // v1 revealed row ring (see Ui::reveal_outline).
        .border(
            if s.projects_ui.reveal_outlined(idx) {
                1.0
            } else {
                0.0
            },
            t.accent(),
        )
        .hover(t.wash(0.037))
        .press_fill(t.wash(0.06))
        .on_press(move |s: &mut State| s.select_thread(idx))
        .on_hover_change(move |s: &mut State, hovered: bool, _tx: &mut rune::Tx| {
            if hovered {
                s.projects_ui.hover_thread = Some(idx);
            } else if s.projects_ui.hover_thread == Some(idx) {
                s.projects_ui.hover_thread = None;
            }
        });
    if nested.child_count > 0 {
        let kind = if th.subagent { "subagent" } else { "agent" };
        row_ = row_.child(child_toggle(
            &th.id,
            nested,
            format!(
                "{} {} nested {kind}{}",
                if nested.open { "Collapse" } else { "Expand" },
                nested.child_count,
                if nested.child_count == 1 { "" } else { "s" }
            ),
            t,
        ));
    }
    row_ = row_
        .child(
            // v1 dimmed mark slot: opacity 0.6.
            el().size(16.0, 16.0)
                .opacity(if dim { 0.6 } else { 1.0 })
                .center()
                .child(provider_mark_el(th, 12.0, t)),
        )
        .child(label(title, 14.0, 400.0, ink).grow(1.0).shrink().truncate());
    // v1: one trailing label, never squeezed out by a
    // long title — the title truncates first (10px
    // 500 amber, shrink 0).
    if let Some(badge) = child_pending_badge(th, s.projects_ui.signals(&th.id)) {
        row_ = row_.child(label(badge, 10.0, 500.0, amber_text(t)).truncate());
    }
    // v1: a child another machine runs wears that
    // machine's glyph after the title (and pending
    // badge), before the trailing result/Dismiss.
    if child_machine_badge_visible(s, th)
        && let Some(badge) = crate::machine_badge(s, th, t)
    {
        row_ = row_.child(badge);
    }
    if reveal {
        // v1 `dismissChild`: record once, select
        // nothing; the row leaves on the next paint.
        let id = th.id.clone();
        row_ = row_.child(hover_button(
            format!("dismiss-{id}"),
            &DISMISS_CHILD,
            "Dismiss",
            t,
            move |s: &mut State| {
                s.projects_ui.dismissed_children.insert(id.clone());
            },
        ));
    } else if let Some(result) = child_result(th) {
        // No glyph while it works or waits: its
        // presence says so, and the parent shows the
        // loader (v1 `!working`). A stopped child
        // wears the filled square, never the check.
        row_ = row_.child(el().size(15.0, 15.0).center().child(match result {
            ChildResult::Failed => icon(&ALERT, 12.0).color(t.red),
            ChildResult::Stopped => icon(&CHILD_STOP, 10.0).color(t.muted(0.5)),
            ChildResult::Done => icon(&CHECK, 12.0).color(t.muted(0.55)),
        }));
    }
    // Tree connectors over the fill (v1 `TreeLines`
    // after the row body): anchor is the mark centre
    // of the 28px row, height runs through the gap.
    for piece in tree_lines(idx, nested, 14.0, 30.0, shift, t) {
        row_ = row_.child(piece);
    }
    row_
}

/// A nested child in the Projects view (v1
/// `ChildRow` there too): the same row Activity
/// paints, shifted 8px so its mark hangs one indent
/// right of the project card's thread-row mark
/// (card-relative root mark centre 24, child 44,
/// stem 24), where Activity's list pad already
/// accounts for the difference.
pub fn project_child_row(
    idx: usize,
    th: &crate::Thread,
    nested: &NestedRow,
    s: &State,
    t: Tokens,
) -> El {
    child_row(idx, th, false, nested, 8.0, s, t)
}

/// A nested child in the Recents list (v1
/// `ChildRow` there too): the same row, shifted
/// 2px inside the list's 6px wrapper so its mark
/// hangs one indent right of the Recents root
/// mark (root centre 24, child 44, stem 24),
/// where the project card's deeper root mark
/// takes the 8px shift above.
pub fn recents_child_row(
    idx: usize,
    th: &crate::Thread,
    nested: &NestedRow,
    s: &State,
    t: Tokens,
) -> El {
    child_row(idx, th, false, nested, 2.0, s, t)
}

#[expect(
    clippy::fn_params_excessive_bools,
    clippy::too_many_arguments,
    reason = "v1-shaped row facts; a struct would only rename them"
)]
fn activity_row(
    idx: usize,
    th: &crate::Thread,
    project: &str,
    project_group: bool,
    busy: bool,
    nested: &NestedRow,
    s: &State,
    t: Tokens,
) -> El {
    let selected = idx == s.selected && !s.new_chat;
    let mentioned = newest_mention(&s.projects_ui, &th.id).is_some();
    let dismissed = s.projects_ui.dismissals.get(&th.id).copied();
    // v1 settled dim (`settle === 'reopen'`): title +
    // secondary ink drop to `settledInk` (0.64 light /
    // 0.57 dark) at rest; selection, hover and rename
    // undim, and a settled-but-exempt Active row never
    // dims.
    let mark = s.projects_ui.settled_mark(th, mentioned);
    let signals = s.projects_ui.signals(&th.id);
    let dim = settled_dim(
        reopen_stamp(
            th,
            RowForm::Activity,
            busy,
            mentioned,
            dismissed,
            false,
            mark,
            signals,
        ),
        selected,
        s.projects_ui.hover_thread == Some(idx),
    ) && s.rest.rename_thread != Some(idx);
    let settled_ink = t.dim(if t.dark { 0.57 } else { 0.64 });
    let when = crate::rest::relative_when(&th.updated_at, now_secs());
    let machine_name = crate::remote_machine_name(s, th);
    // Micro-token cue (v1 `rowAttentionCue` +
    // `activitySubtitleMode`): narrow sidebar, so Line 2
    // is the cue at rest and cross-reveals the project
    // line on hover.
    let cue = crate::thread_cue::cue_for_thread(th, signals, now_secs());
    let mentions = crate::thread_cue::mention_count(s, th);
    let hovered = s.projects_ui.hover_thread == Some(idx);
    let renaming = s.rest.rename_thread == Some(idx);
    let mode =
        crate::thread_cue::activity_subtitle_mode(cue.is_some(), hovered && !renaming, false);
    let secondary = if dim { settled_ink } else { t.dim(0.52) };
    let peek_eligible = crate::thread_cue::should_show_peek(crate::thread_cue::PeekFacts {
        title: if th.title.is_empty() {
            "Untitled"
        } else {
            &th.title
        },
        swapped: cue.is_some(),
        has_full_status: cue.is_some() || th.problem.is_some(),
        has_worktree: th.worktree_branch.is_some(),
        has_machine: machine_name.is_some(),
        has_draft: th.has_draft(crate::live_draft(s, idx)),
        tag_count: th.tags.len(),
        has_compare: th.compare_label.is_some(),
        mention_count: mentions,
    });
    let bottom = if mode == crate::thread_cue::SubtitleMode::Cue
        && let Some(cue) = &cue
    {
        let mut line = row().items_center().gap(4.0).child(
            label(
                &cue.text,
                12.0,
                if cue.tone == crate::thread_cue::CueTone::Warning {
                    500.0
                } else {
                    400.0
                },
                crate::thread_cue::cue_ink(cue.tone, t, secondary),
            )
            .key(format!("thread-cue-{idx}"))
            .label(cue.full.clone())
            .grow(1.0)
            .shrink()
            .truncate(),
        );
        if mentions > 0 {
            line = line.child(crate::thread_cue::mention_hint(idx, mentions, t));
        }
        if cue.kind != crate::thread_cue::CueKind::Recap
            && let Some(chips) = tag_chips(idx, th, s, t)
        {
            line = line.child(chips);
        }
        if th.has_draft(crate::live_draft(s, idx)) {
            line = line.child(crate::draft_marker(crate::MarkerSide::Right, t));
        }
        if let Some(branch) = &th.worktree_branch {
            line = line.child(crate::worktree_marker(branch, crate::MarkerSide::Right, t));
        }
        line
    } else {
        let mut line = row().items_center().gap(4.0).child(
            label(
                project,
                12.0,
                400.0,
                match activity_project_ink(cue.is_some()) {
                    ActivityProjectInk::Revealed => t.dim(0.88),
                    ActivityProjectInk::Secondary => secondary,
                },
            )
            .grow(1.0)
            .shrink()
            .truncate(),
        );
        if let Some(chips) = tag_chips(idx, th, s, t) {
            line = line.child(chips);
        }
        if mentions > 0 {
            line = line.child(crate::thread_cue::mention_hint(idx, mentions, t));
        }
        line
    };
    // v1 second line opens with the project mark
    // (16px slot, opacity 0.55 while dimmed), then
    // the subtitle at the usual 4px gap; the name
    // sits one mark right of the title, not under it.
    let mut bottom = row()
        .items_center()
        .gap(4.0)
        .child(
            el().size(16.0, 16.0)
                .opacity(if dim { 0.55 } else { 1.0 })
                .center()
                .child(
                    icon(activity_project_mark(project_group), 16.0).color(if t.dark {
                        t.dim(0.95)
                    } else {
                        t.text
                    }),
                ),
        )
        .child(bottom.grow(1.0).shrink());
    if mode != crate::thread_cue::SubtitleMode::Cue
        && let Some(name) = &machine_name
    {
        // v1: h18, gap 4, max-width 80, server 14 +
        // name 12/500 secondary truncated, tooltip and
        // label "Remote machine: {name}" on the right.
        let words = format!("Remote machine: {name}");
        bottom = bottom.child(
            row()
                .key(format!("machine-{}", th.id))
                .label(words.clone())
                .help(words)
                .help_side(rune::Side::Right)
                .h(18.0)
                .max_w(80.0)
                .shrink()
                .items_center()
                .gap(4.0)
                .child(icon(&crate::onboarding::SERVER, 14.0).color(t.dim(0.52)))
                .child(label(name, 12.0, 500.0, t.dim(0.52)).shrink().truncate()),
        );
    }
    if mode != crate::thread_cue::SubtitleMode::Cue && th.has_draft(crate::live_draft(s, idx)) {
        bottom = bottom.child(crate::draft_marker(crate::MarkerSide::Right, t));
    }
    if mode != crate::thread_cue::SubtitleMode::Cue
        && let Some(branch) = &th.worktree_branch
    {
        bottom = bottom.child(crate::worktree_marker(branch, crate::MarkerSide::Right, t));
    }
    let mut top = row().items_center().gap(4.0).child(if renaming {
        // Inline rename on the title line (v1 same row
        // component in both views; double-click entry).
        rune::text_input(&s.rest.rename_input, crate::font(14.0, 400.0))
            .single_line()
            .key("thread-rename-input")
            .label("Thread name")
            .color(t.text)
            .placeholder("Thread name", t.dim(0.4))
            .on_edit(|s: &mut State| &mut s.rest.rename_input)
            .on_submit(|s: &mut State, _: &mut rune::Tx| crate::rest::commit_rename(s))
            .grow(1.0)
            .shrink()
            .min_w(0.0)
    } else if th.coordinator() {
        // v1 coordinator title: "Coordinator" at ink
        // 0.8 at rest (full text selected/hovered,
        // settled ink dimmed), provider mark after it
        // below; no grow, so the mark hugs the word.
        label(
            activity_row_title(th),
            14.0,
            400.0,
            if dim {
                settled_ink
            } else if selected || hovered {
                t.text
            } else {
                t.dim(0.8)
            },
        )
        .shrink()
        .truncate()
    } else {
        label(
            activity_row_title(th),
            14.0,
            400.0,
            if dim {
                settled_ink
            } else if selected || !t.dark {
                t.text
            } else {
                t.dim(0.95)
            },
        )
        .grow(1.0)
        .shrink()
        .truncate()
    });
    if th.coordinator() && !renaming {
        // v1: the provider mark rides after the
        // "Coordinator" word (its slot holds the
        // network mark instead); the spacer keeps the
        // trailing reserve at the row's right edge.
        top = top
            .child(provider_mark_el(th, 12.0, t))
            .child(el().grow(1.0));
    }
    // Hover swaps the resting time + status glyph
    // for the reveal cluster (v1: both paint only
    // when not revealed, gap 5, glyph box 15). Both
    // sit in the fixed trailing reserve (v1 fcd3d08
    // `trailingPad`) so the title truncates clear of
    // the time and hovering never squeezes it; the
    // row's own pr(8) is part of the reserve.
    let reserve = activity_trailing_reserve(
        status_glyph(th, signals).is_some() || is_pinned(th),
        hover_second_busy(
            th,
            RowForm::Activity,
            busy,
            mentioned,
            dismissed,
            false,
            mark,
            signals,
        ) != HoverSecond::None,
    ) - 8.0;
    let trailing = if hovered && !renaming {
        hover_actions(
            idx,
            th,
            RowForm::Activity,
            HoverStamp {
                busy,
                mentioned,
                dismissed,
                flat: false,
                mark,
                signals,
            },
            t,
        )
    } else {
        let mut resting = row().items_center().gap(5.0);
        if !when.is_empty() {
            resting = resting.child(label(
                &when,
                12.0,
                400.0,
                if dim { settled_ink } else { t.dim(0.52) },
            ));
        }
        if let Some(glyph) = status_glyph(th, signals) {
            // The glyph's words name this row's wait
            // or damage (v1 `threadStatusLabel`), not
            // just the glyph kind.
            resting = resting.child(match status_glyph_words(th, signals) {
                Some(words) => status_glyph_el_words(glyph, words, t),
                None => status_glyph_el(glyph, t),
            });
        }
        resting
    };
    top = top.child(
        row()
            .key(format!("activity-trailing-{idx}"))
            .w(reserve)
            .items_center()
            .justify_end()
            .child(trailing),
    );
    let mut row_ = row()
        .key(format!("thread-{idx}"))
        // An offline machine's cached rows dim whole
        // (v1 rows.tsx `remote.offline` opacity 0.5).
        .opacity(if th.machine_offline { 0.5 } else { 1.0 })
        .role("button")
        .label(activity_row_label(
            &th.title,
            project,
            machine_name.as_deref(),
            th.compare_label.as_deref(),
            cue.as_ref()
                .filter(|cue| cue.kind == crate::thread_cue::CueKind::Recap)
                .map(|cue| cue.full.as_str()),
            th.snoozed
                .then(|| crate::rest::wake_label(crate::rest::WakeUntil::of(th), now_secs()))
                .as_deref(),
            mentions,
            th.next_turn_label.as_deref(),
        ))
        .a11y_selected(selected)
        .h(46.0)
        .w_full()
        .items_center()
        .gap(4.0)
        .pl(10.0)
        .pr(8.0)
        .radius(8.0)
        .fill(if selected {
            t.wash(0.037)
        } else {
            Color::TRANSPARENT
        })
        // v1 revealed row ring (see Ui::reveal_outline).
        .border(
            if s.projects_ui.reveal_outlined(idx) {
                1.0
            } else {
                0.0
            },
            t.accent(),
        )
        .hover(t.wash(0.037))
        .press_fill(t.wash(0.06))
        .on_press(move |s: &mut State| {
            // Double-click begins inline rename (v1
            // rows.tsx `clickCount === 2`).
            let (rename, last) = crate::thread_cue::press_is_double(
                s.projects_ui.last_row_press,
                idx,
                crate::thread_cue::now_ms(),
            );
            s.projects_ui.last_row_press = last;
            if rename {
                crate::rest::start_rename_at(s, idx);
            } else {
                s.select_thread(idx);
            }
        })
        .on_hover_change({
            let project = project.to_owned();
            move |s: &mut State, hovered: bool, tx: &mut rune::Tx| {
                if hovered {
                    s.projects_ui.hover_thread = Some(idx);
                } else {
                    if s.projects_ui.hover_thread == Some(idx) {
                        s.projects_ui.hover_thread = None;
                    }
                    // Leaving the row breaks the
                    // double-press chain (v1 `clickCount`
                    // resets on a click elsewhere).
                    if s.projects_ui
                        .last_row_press
                        .is_some_and(|(at, _)| at == idx)
                    {
                        s.projects_ui.last_row_press = None;
                    }
                }
                if crate::thread_cue::peek_hover(
                    s,
                    idx,
                    Some(project.clone()),
                    peek_eligible,
                    hovered,
                    crate::thread_cue::now_ms(),
                ) {
                    tx.request_poll();
                }
            }
        })
        .on_pointer_move_local(
            move |s: &mut State, e: rune::PointerEvent, _tx: &mut rune::Tx| {
                crate::thread_cue::peek_anchor(s, idx, e);
            },
        )
        .on_secondary_press_local(
            move |s: &mut State, e: rune::PointerEvent, _tx: &mut rune::Tx| {
                crate::rest::open_thread_menu(s, idx, e.window_x, e.window_y);
            },
        )
        // v1 `showToggle`: a root with nested children
        // swaps its mark for the disclosure on hover.
        .child(if nested.child_count > 0 && hovered && !renaming {
            child_toggle(
                &th.id,
                nested,
                format!(
                    "{} {} nested {} of {}",
                    if nested.open { "Collapse" } else { "Expand" },
                    nested.child_count,
                    if nested.child_count == 1 {
                        "thread"
                    } else {
                        "threads"
                    },
                    if th.title.is_empty() {
                        "Untitled"
                    } else {
                        &th.title
                    }
                ),
                t,
            )
        } else {
            // v1 dimmed mark slot: opacity 0.6 (the
            // toggle swap above only paints on hover,
            // where dim is already off). A coordinator
            // wears the network mark here (v1
            // `CoordinatorMark`, 14px ink 0.76); its
            // provider mark rides after the title.
            el().size(16.0, 16.0)
                .opacity(if dim { 0.6 } else { 1.0 })
                .center()
                .child(if th.coordinator() {
                    icon(&ANTENNA, 14.0).color(t.dim(0.76))
                } else {
                    provider_mark_el(th, 12.0, t)
                })
        })
        .child(col().grow(1.0).shrink().child(top).child(bottom));
    // The stem below an open branch (v1 `TreeLines`
    // on the nested root): anchor is the mark centre
    // of the 46px row, height runs through the gap
    // into the first child. No children, no pieces.
    for piece in tree_lines(idx, nested, 23.0, 48.0, 0.0, t) {
        row_ = row_.child(piece);
    }
    row_
}

fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| i64::try_from(elapsed.as_secs()).unwrap_or(0))
}

/// One Activity section (v1 `ActivitySection`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivitySection {
    Pinned,
    Active,
    Working,
    Snoozed,
    Settled,
}

/// Which section a thread lands in (v1 `activityRows`
/// precedence at 4dcaca7): a snoozed row leaves for
/// Snoozed unless blocked on approval or holding an
/// unseen personal mention — a mention wakes it the
/// same way, no fold may bury it — then pinned, then
/// blocked-active, then working, then settled.
/// `busy` is v1's working-descendant signal: a failed
/// root with a working child is blocked-active, any
/// other root with one is Working (even settled);
/// snoozed and pinned still win, as in v1. Settled is
/// a live manual mark (v1 `manual`, see [`Mark`] —
/// it groups even a coordinator or never-auto-settle
/// row the reader settled by hand, whom the
/// `inOlder` leg exempts) or that leg
/// (`settled_grouped`). A waiting request blocks
/// (Active, and no Snoozed fold), background
/// activity works (Working; a failed root with
/// activity is blocked-active, as with `busy`).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1 model port; bool fields mirror v1"
)]
pub fn activity_section(
    th: &crate::Thread,
    mentioned: bool,
    busy: bool,
    dismissed: Option<i64>,
    mark: Mark,
    signals: Signals,
) -> ActivitySection {
    if th.snoozed && th.status != Status::Pending && !signals.waiting() && !mentioned {
        ActivitySection::Snoozed
    } else if is_pinned(th) {
        ActivitySection::Pinned
    } else if th.status == Status::Pending
        || signals.waiting()
        || (th.status == Status::Failed && (busy || signals.activity.is_some()))
    {
        ActivitySection::Active
    } else if th.status == Status::Running || busy || signals.activity.is_some() {
        ActivitySection::Working
    } else if mark.at.is_some()
        || settled_grouped(
            th,
            mentioned,
            dismissed,
            crate::daemon::now_unix(),
            signals.waiting(),
        )
    {
        ActivitySection::Settled
    } else {
        ActivitySection::Active
    }
}

/// Activity Settled order while the section is open
/// (v1 `activityRows`: `settledAt` descending — the
/// manual mark's `at`, else `older_at`, both unix ms
/// here — so the most recently settled thread leads;
/// shut, the section keeps list order and only
/// counts). Stable: equal stamps keep their list
/// order, a missing stamp (`i64::MIN`) reads as the
/// oldest. Returns row indices into `stamps`.
pub fn settled_by_stamp(stamps: &[i64]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..stamps.len()).collect();
    order.sort_by(|&a, &b| stamps[b].cmp(&stamps[a]));
    order
}

/// Activity grouping: Pinned / Active / Working /
/// Snoozed / Settled, section headers with counts.
pub fn activity_list<'a>(s: &'a State, t: Tokens) -> El {
    let mut list = col().key("activity-list").w_full().px(6.0);
    let mut idx = 0;
    let mut pinned: Vec<(usize, &crate::Thread, &str, bool)> = Vec::new();
    let mut active: Vec<(usize, &crate::Thread, &str, bool)> = Vec::new();
    let mut working: Vec<(usize, &crate::Thread, &str, bool)> = Vec::new();
    let mut snoozed: Vec<(usize, &crate::Thread, &str, bool)> = Vec::new();
    let mut settled: Vec<(usize, &crate::Thread, &str, bool)> = Vec::new();
    // Nested children attach to their root's section
    // and paint under it (v1 `activityRows` descendants):
    // they never count in a section header and are
    // never promoted when their root is filtered out.
    // Collected first: a working descendant also moves
    // its root's section (`busy`), so roots classify
    // only once every child is known.
    let mut children: Vec<(usize, &crate::Thread)> = Vec::new();
    // Dismissed children leave the list whole (v1
    // `visibleSubagentThreads` over `dismissedChildren`):
    // no row, no toggle count, no busy signal — unless
    // viewed or working again, when they return.
    for p in &s.projects {
        for th in &p.threads {
            if s.project_in_space(p) && s.thread_on_machine(th) && is_nested_child(th) {
                children.push((idx, th));
            }
            idx += 1;
        }
    }
    for th in &s.recents {
        if s.thread_on_machine(th) && is_nested_child(th) {
            children.push((idx, th));
        }
        idx += 1;
    }
    let children = visible_children(
        &children,
        &s.projects_ui.dismissed_children,
        (!s.new_chat).then_some(s.selected),
        now_ms_i64(),
    );
    let busy_roots: Vec<String> = children
        .iter()
        .filter(|(_, th)| child_working(th))
        .filter_map(|(_, th)| child_root_id(th, &children))
        .collect();
    let mut push = |idx: usize, th: &'a crate::Thread, project: &'a str, group: bool| {
        let mentioned = newest_mention(&s.projects_ui, &th.id).is_some();
        let busy = !th.id.is_empty() && busy_roots.iter().any(|root| root == &th.id);
        match activity_section(
            th,
            mentioned,
            busy,
            s.projects_ui.dismissals.get(&th.id).copied(),
            s.projects_ui.settled_mark(th, mentioned),
            s.projects_ui.signals(&th.id),
        ) {
            ActivitySection::Pinned => pinned.push((idx, th, project, group)),
            ActivitySection::Active => active.push((idx, th, project, group)),
            ActivitySection::Working => working.push((idx, th, project, group)),
            ActivitySection::Snoozed => snoozed.push((idx, th, project, group)),
            ActivitySection::Settled => settled.push((idx, th, project, group)),
        }
    };
    idx = 0;
    for p in &s.projects {
        for th in &p.threads {
            if s.project_in_space(p)
                && s.thread_on_machine(th)
                && !is_nested_child(th)
                && shown(th, &s.projects_ui)
            {
                // v1 `activityProjectName`: the thread's
                // own project name when it differs from
                // the listed project's.
                // The mark follows the named project:
                // a merged row's own project when it is
                // listed, else the listed project's.
                let group = th
                    .own_project_id
                    .as_deref()
                    .and_then(|id| s.projects.iter().find(|own| own.id == id))
                    .map_or(p.group, |own| own.group);
                push(
                    idx,
                    th,
                    th.own_project_name.as_deref().unwrap_or(&p.name),
                    group,
                );
            }
            idx += 1;
        }
    }
    for th in &s.recents {
        if s.thread_on_machine(th) && !is_nested_child(th) && shown(th, &s.projects_ui) {
            push(idx, th, "Free chat", false);
        }
        idx += 1;
    }
    // v1 `compareSnoozed`: soonest wake first,
    // indefinite last, then most recent.
    snoozed.sort_by(|a, b| {
        let wake = |th: &crate::Thread| {
            if th.snoozed_indefinitely {
                i64::MAX
            } else {
                th.snoozed_until
                    .as_deref()
                    .and_then(crate::rest::rfc3339_secs)
                    .unwrap_or(i64::MAX)
            }
        };
        wake(a.1)
            .cmp(&wake(b.1))
            .then_with(|| b.1.updated_at.cmp(&a.1.updated_at))
    });
    // v1: unseen mentions lead Active, newest mention
    // first; the rest keep their order (stable sort on
    // the ISO stamp, v1 `localeCompare`).
    active.sort_by(|a, b| {
        newest_mention(&s.projects_ui, &b.1.id)
            .unwrap_or("")
            .cmp(newest_mention(&s.projects_ui, &a.1.id).unwrap_or(""))
    });
    // v1 `activityRows`: an open Settled section lists
    // most-recently-settled first (`settledAt` desc);
    // shut it keeps list order behind its count.
    if s.projects_ui.activity_settled_open {
        let stamps: Vec<i64> = settled
            .iter()
            .map(|(_, th, _, _)| {
                let mentioned = newest_mention(&s.projects_ui, &th.id).is_some();
                s.projects_ui
                    .settled_mark(th, mentioned)
                    .at
                    .unwrap_or_else(|| {
                        crate::rest::rfc3339_secs(&th.older_at)
                            .map_or(i64::MIN, |secs| secs.saturating_mul(1000))
                    })
            })
            .collect();
        settled = settled_by_stamp(&stamps)
            .into_iter()
            .map(|at| settled[at])
            .collect();
    }
    // Settled rows still on the daemon (v1
    // `activityRows` omitted rows): one Show-more
    // per project naming it, counted into Settled,
    // plain list only — a filter/bell lists matches
    // and pages nothing.
    let omitted_rows: Vec<(String, String, u64)> = if s.projects_ui.filtering() {
        Vec::new()
    } else {
        s.projects_ui
            .omitted
            .iter()
            .filter(|(_, count)| *count > 0)
            .filter_map(|(id, count)| {
                let name = if id == crate::daemon::FREE_CHAT_PROJECT_ID {
                    Some("Free chat".to_owned())
                } else {
                    s.projects
                        .iter()
                        .find(|p| &p.id == id && s.project_in_space(p))
                        .map(|p| p.name.clone())
                }?;
                Some((id.clone(), name, *count))
            })
            .collect()
    };
    let omitted_total: u64 = omitted_rows.iter().map(|(_, _, count)| count).sum();
    let mut first = true;
    for (key, name, rows) in [
        ("activity-pinned", "Pinned", pinned),
        ("activity-active", "Active", active),
        ("activity-working", "Working", working),
        ("activity-snoozed", "Snoozed", snoozed),
        ("activity-settled", "Settled", settled),
    ] {
        let count = rows.len() as u64
            + if key == "activity-settled" {
                omitted_total
            } else {
                0
            };
        if count == 0 {
            continue;
        }
        // v1 ActivityHeader: a card header (28px, tint
        // 0.04, settled dim 0.02 at rest), chevron +
        // 600 label + count; press folds the section.
        // Settled starts closed, the rest open.
        let section = &key["activity-".len()..];
        let open = if section == "settled" {
            s.projects_ui.activity_settled_open
        } else {
            !s.projects_ui.activity_collapsed.contains(section)
        };
        // v1 ActivityHeader dims Settled open or shut;
        // hover undims chevron/label/count (fill
        // already lifts via `.hover` below).
        let dim = settled_dim(
            section == "settled",
            false,
            s.projects_ui.hover_activity_section == Some(section),
        );
        let ink = if dim {
            t.dim(if t.dark { 0.57 } else { 0.64 })
        } else {
            t.text
        };
        list = list.child(
            row()
                .key(key.to_owned())
                .role("button")
                .label(format!(
                    "{} {name}, {}",
                    if open { "Collapse" } else { "Expand" },
                    count
                ))
                .a11y_selected(open)
                .h(28.0)
                .mt(if first { 0.0 } else { 12.0 })
                .items_center()
                .gap(4.0)
                .pl(7.0)
                .pr(10.0)
                .corners(if open {
                    [8.0, 8.0, 0.0, 0.0]
                } else {
                    [8.0, 8.0, 8.0, 8.0]
                })
                .fill(t.wash(if dim { 0.02 } else { 0.04 }))
                .hover(t.wash(0.075))
                // v1 `cardHeader` (rows.tsx at
                // 4dcaca7): left/right/top always 1;
                // only the bottom drops while open
                // (CSS order top/right/bottom/left).
                .border_sides([1.0, 1.0, if open { 0.0 } else { 1.0 }, 1.0], t.wash(0.12))
                .on_press(move |s: &mut State| {
                    if section == "settled" {
                        s.projects_ui.activity_settled_open = !s.projects_ui.activity_settled_open;
                    } else if !s.projects_ui.activity_collapsed.remove(section) {
                        s.projects_ui.activity_collapsed.insert(section);
                    }
                })
                .on_hover_change(move |s: &mut State, hovered: bool, _tx: &mut rune::Tx| {
                    if hovered {
                        s.projects_ui.hover_activity_section = Some(section);
                    } else if s.projects_ui.hover_activity_section == Some(section) {
                        s.projects_ui.hover_activity_section = None;
                    }
                })
                .child(el().size(16.0, 16.0).center().child(
                    icon(if open { &CHEV_D } else { &CHEV_R }, 14.0).color(if dim {
                        ink
                    } else {
                        t.dim(0.52)
                    }),
                ))
                .child(label(name, 14.0, 600.0, ink).grow(1.0).shrink().truncate())
                .child(label(
                    &count.to_string(),
                    12.0,
                    400.0,
                    if dim { ink } else { t.dim(0.52) },
                )),
        );
        first = false;
        if !open {
            continue;
        }
        for (at, th, project, group) in rows {
            let busy = !th.id.is_empty() && busy_roots.iter().any(|root| root == &th.id);
            // Tree order + folds (v1 `nestedThreadRows`):
            // descendants paint depth-first under their
            // parent, a folded branch hides its subtree.
            let (nested, descendants) = if th.id.is_empty() {
                (
                    NestedRow {
                        idx: at,
                        depth: 0,
                        child_count: 0,
                        open: true,
                        last: true,
                        rails: 0,
                        busy: false,
                    },
                    Vec::new(),
                )
            } else {
                activity_children(at, &th.id, &children, &s.projects_ui.children_expanded)
            };
            list = list
                .child(activity_row(at, th, project, group, busy, &nested, s, t))
                .child(el().h(2.0).key(format!("activity-gap-{at}")));
            for row in &descendants {
                let child = children
                    .iter()
                    .find(|(child_at, _)| *child_at == row.idx)
                    .map(|(_, child)| *child);
                if let Some(child) = child {
                    list = list
                        .child(child_row(
                            row.idx,
                            child,
                            section == "settled",
                            row,
                            0.0,
                            s,
                            t,
                        ))
                        .child(el().h(2.0).key(format!("activity-gap-{}", row.idx)));
                }
            }
        }
        if section == "settled" {
            for (project_id, project_name, left) in &omitted_rows {
                let project_id = project_id.clone();
                list = list.child(more_row(
                    format!("activity-older-more-{project_id}"),
                    format!("Show {left} more \u{00b7} {project_name}"),
                    false,
                    t,
                    move |s: &mut State| crate::load_more_threads(s, &project_id),
                ));
            }
        }
    }
    if let Some(empty) = empty_message(s, t) {
        list = list.child(empty);
    }
    list.child(el().h(6.0).key("activity-end"))
}

type EmptyAction = Option<(&'static str, fn(&mut State))>;

/// Empty-list copy + whether the row offers v1
/// MessageRow's "Show all threads" (`clearFilter`,
/// which resets only the three dimensions, never the
/// bell). Activity (v1 `buildRows` activity branch):
/// the filter copy bare, the bell's caught-up line,
/// else "No activity yet". Projects: `__filtered`
/// gains its period and, while free chats still show,
/// " in projects"; the bell alone is `__caught-up`
/// with no button either way.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1 model port; bool fields mirror v1"
)]
pub fn empty_copy(ui: &Ui, free_chats_showing: bool) -> (String, bool) {
    if ui.dimensions() {
        if ui.view == View::Activity {
            (ui.empty_text(), true)
        } else {
            (
                format!(
                    "{}{}.",
                    ui.empty_text(),
                    if free_chats_showing {
                        " in projects"
                    } else {
                        ""
                    }
                ),
                true,
            )
        }
    } else if ui.attention {
        (
            "You're all caught up. No threads need attention.".to_owned(),
            false,
        )
    } else {
        ("No activity yet".to_owned(), false)
    }
}

/// v1 MessageRow empty states under the Projects header.
pub fn empty_message(s: &State, t: Tokens) -> Option<El> {
    let ui = &s.projects_ui;
    let visible_project = s
        .projects
        .iter()
        .any(|p| project_visible(p, ui) && s.project_on_machine(p) && s.project_in_space(p));
    let visible_recent = s
        .recents
        .iter()
        .any(|th| !is_nested_child(th) && shown(th, ui) && s.thread_on_machine(th));
    if ui.view == View::Activity {
        // v1: no Activity rows at all paints the message
        // row, projects or not.
        let any_thread = visible_recent
            || s.projects.iter().any(|p| {
                s.project_in_space(p)
                    && p.threads
                        .iter()
                        .any(|th| !is_nested_child(th) && shown(th, ui) && s.thread_on_machine(th))
            });
        if any_thread {
            return None;
        }
        let (text, clear) = empty_copy(ui, false);
        return Some(message_row(
            &text,
            clear.then_some((
                "Show all threads",
                (|s: &mut State| s.projects_ui.clear_filters()) as fn(&mut State),
            )),
            t,
        ));
    }
    // Empty space (v1 `empty-space` row): the active space
    // holds no project at all. Title, the drag hint when
    // another space exists, and Add project (which lands
    // in this space). Projects view only; Activity keeps
    // its message rows.
    if ui.view == View::Projects
        && s.rest.active_space.is_some()
        && !s
            .projects
            .iter()
            .any(|p| p.id != crate::daemon::FREE_CHAT_PROJECT_ID && s.project_in_space(p))
    {
        let block = col()
            .key("empty-space")
            .items_start()
            .gap(10.0)
            .px(16.0)
            .py(8.0)
            .child(
                col()
                    .gap(2.0)
                    .child(label("No projects yet", 13.0, 500.0, t.text))
                    .child(if s.rest.spaces.len() >= 2 {
                        label(
                            "Drag a project onto this space in the rail to move it.",
                            12.0,
                            400.0,
                            t.dim(0.62),
                        )
                        .wrap()
                    } else {
                        el().h(0.0)
                    }),
            )
            .child(
                row()
                    .key("empty-space-add")
                    .role("button")
                    .label("Add project")
                    .h(26.0)
                    .px(8.0)
                    .items_center()
                    .radius(7.0)
                    .fill(t.wash(0.06))
                    .hover(t.wash(0.09))
                    .on_press(|s: &mut State| {
                        s.projects_ui.menu = Menu::Add;
                    })
                    .child(label("Add project", 13.0, 500.0, t.text)),
            );
        return Some(block);
    }
    // v1 `__filtered` paints above Recents when the
    // filter empties the projects but free chats show.
    if ui.dimensions() && !visible_project && visible_recent {
        let (text, _) = empty_copy(ui, true);
        return Some(message_row(
            &text,
            Some((
                "Show all threads",
                (|s: &mut State| s.projects_ui.clear_filters()) as fn(&mut State),
            )),
            t,
        ));
    }
    if visible_project || visible_recent {
        return None;
    }
    let (text, action): (String, EmptyAction) =
        if s.active_machine().is_some() && !s.projects.is_empty() && !ui.filtering() {
            // Machine filter hid every project (none has a
            // checkout there yet); clearing it is the way back.
            (
                "No projects on this machine".to_owned(),
                Some((
                    "All machines",
                    (|s: &mut State| s.settings.machine_filter = None) as fn(&mut State),
                )),
            )
        } else if ui.filtering() {
            // v1 `__filtered` / `__caught-up`: the button
            // clears the dimensions only; the bell alone
            // offers none.
            let (text, clear) = empty_copy(ui, false);
            (
                text,
                clear.then_some((
                    "Show all threads",
                    (|s: &mut State| s.projects_ui.clear_filters()) as fn(&mut State),
                )),
            )
        } else if ui.hide_empty && !s.projects.is_empty() {
            (
                "No projects with threads here. Empty projects are hidden.".to_owned(),
                Some((
                    "Show empty projects",
                    (|s: &mut State| s.projects_ui.hide_empty = false) as fn(&mut State),
                )),
            )
        } else {
            (
                "No projects yet. Add a folder to see its threads here.".to_owned(),
                None,
            )
        };
    Some(message_row(&text, action, t))
}

/// v1 `MessageRow`: the sentence and its optional
/// ghost action, baseline-wrapped in the column.
fn message_row(text: &str, action: EmptyAction, t: Tokens) -> El {
    let mut row_ = row()
        .key("projects-empty")
        .items_center()
        .gap(6.0)
        .px(14.0)
        .py(8.0)
        // v1 MessageRow: muted 0.6 with an action, else
        // 0.48; 14/21, wraps inside the column.
        .child(
            label(
                text,
                14.0,
                400.0,
                t.muted(if action.is_some() { 0.6 } else { 0.48 }),
            )
            .font(crate::font(14.0, 400.0).lh(21.0))
            .shrink()
            .wrap(),
        );
    if let Some((name, run)) = action {
        row_ = row_.child(
            row()
                .key("projects-empty-action")
                .role("button")
                .label(name.to_owned())
                .h(26.0)
                .px(8.0)
                .items_center()
                .radius(7.0)
                .hover(t.wash(0.05))
                .on_press(run)
                .child(label(name, 13.5, 500.0, t.text)),
        );
    }
    row_
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_settled_orders_by_settled_stamp() {
        // v1 `activityRows` open Settled: settledAt
        // descending, equal/missing stamps stable last.
        assert_eq!(
            settled_by_stamp(&[100, 300, i64::MIN, 300, 200]),
            [1, 3, 4, 0, 2]
        );
        assert_eq!(settled_by_stamp(&[]), Vec::<usize>::new());
    }

    #[test]
    fn settled_grouping_matches_v1_in_older() {
        // v1 `inOlder` at 4dcaca7: `older_at` groups
        // only a read idle (or claim-expired/dismissed
        // failed) row; every reader-asking state stays
        // in the plain list / Activity Active.
        let mut s = State::default();
        let now = crate::rest::rfc3339_secs("2026-12-31T12:00:00Z").unwrap();
        let th = &mut s.projects[0].threads[0];
        th.status = Status::Idle;
        th.pinned = false;
        th.snoozed = false;
        th.unread = false;
        th.keep_out_of_older = false;
        th.coordinator_project_id = None;
        th.settled = false;
        assert!(!settled_grouped(th, false, None, now, false));
        th.settled = true;
        assert!(settled_grouped(th, false, None, now, false));
        assert!(!settled_grouped(th, true, None, now, false), "mention");
        th.unread = true;
        assert!(!settled_grouped(th, false, None, now, false), "unread");
        th.snoozed = true;
        assert!(
            settled_grouped(th, false, None, now, false),
            "snoozed claim"
        );
        th.snoozed = false;
        th.unread = false;
        th.pinned = true;
        assert!(!settled_grouped(th, false, None, now, false), "pinned");
        th.pinned = false;
        th.keep_out_of_older = true;
        assert!(
            !settled_grouped(th, false, None, now, false),
            "never auto-settle"
        );
        th.keep_out_of_older = false;
        th.coordinator_project_id = Some("p1".to_owned());
        assert!(!settled_grouped(th, false, None, now, false), "coordinator");
        th.coordinator_project_id = None;
        for status in [Status::Running, Status::Pending] {
            th.status = status;
            assert!(!settled_grouped(th, false, None, now, false), "{status:?}");
        }
        // Failed: fresh claim holds it out, expiry at
        // four hours or a covering dismissal groups it,
        // newer events than the dismissal revive it.
        th.status = Status::Failed;
        th.updated_at = "2026-12-31T09:00:00Z".to_owned();
        th.last_seq = 5;
        assert!(
            !settled_grouped(th, false, None, now, false),
            "fresh failure"
        );
        assert!(settled_grouped(th, false, Some(5), now, false), "dismissed");
        assert!(
            !settled_grouped(th, false, Some(4), now, false),
            "newer events"
        );
        th.updated_at = "2026-12-31T08:00:00Z".to_owned();
        assert!(
            settled_grouped(th, false, None, now, false),
            "claim expired"
        );
        th.updated_at = "junk".to_owned();
        assert!(
            !settled_grouped(th, false, None, now, false),
            "unreadable stamp"
        );
        // Activity reads the same leg: a mentioned or
        // coordinator settled row is Active, not Settled.
        th.status = Status::Idle;
        assert_eq!(
            activity_section(th, true, false, None, Mark::default(), Signals::default()),
            ActivitySection::Active
        );
        th.coordinator_project_id = Some("p1".to_owned());
        assert_eq!(
            activity_section(th, false, false, None, Mark::default(), Signals::default()),
            ActivitySection::Active
        );
    }

    #[test]
    fn manual_settled_mark_matches_v1() {
        // v1 `nav.settled` at 4dcaca7: a live mark
        // (seq-matched, read, unmentioned, no attention
        // filter) groups the row Settled in Activity
        // even where `inOlder` exempts it
        // (never-auto-settle, coordinator), and its
        // mere presence stamps Reopen in Projects
        // (even flat) and Recents; a stale/unread/
        // mentioned/filtered mark groups nothing in
        // Activity but still stamps Projects. The mark
        // survives a relaunch in prefs `settled`.
        let mut s = State::default();
        let th = &mut s.projects[0].threads[0];
        th.id = "t-mark".to_owned();
        th.status = Status::Idle;
        th.pinned = false;
        th.snoozed = false;
        th.unread = false;
        th.settled = false;
        th.keep_out_of_older = true;
        th.last_seq = 7;
        let th = &s.projects[0].threads[0];
        let mut ui = Ui::default();
        ui.settled_marks
            .insert("t-mark".to_owned(), SettledMark { seq: 7, at: 123 });
        let mark = ui.settled_mark(th, false);
        assert_eq!(
            mark,
            Mark {
                present: true,
                at: Some(123)
            }
        );
        assert_eq!(
            activity_section(th, false, false, None, mark, Signals::default()),
            ActivitySection::Settled,
            "never-auto-settle settles by hand in Activity"
        );
        assert!(reopen_stamp(
            th,
            RowForm::Projects,
            false,
            false,
            None,
            true,
            mark,
            Signals::default()
        ));
        assert!(reopen_stamp(
            th,
            RowForm::Recents,
            false,
            false,
            None,
            false,
            mark,
            Signals::default()
        ));
        // Mentioned or attention-filtered: not live.
        assert_eq!(ui.settled_mark(th, true).at, None);
        ui.attention = true;
        assert_eq!(ui.settled_mark(th, false).at, None);
        ui.attention = false;
        // Stale seq: presence still stamps Projects,
        // Activity groups nothing.
        ui.settled_marks
            .insert("t-mark".to_owned(), SettledMark { seq: 6, at: 123 });
        let stale = ui.settled_mark(th, false);
        assert_eq!(stale.at, None);
        assert_eq!(
            activity_section(th, false, false, None, stale, Signals::default()),
            ActivitySection::Active
        );
        assert!(reopen_stamp(
            th,
            RowForm::Projects,
            false,
            false,
            None,
            false,
            stale,
            Signals::default()
        ));
        // Prefs round-trip; junk marks drop.
        let doc = prefs_json(&ui);
        assert_eq!(doc["settled"]["t-mark"]["seq"], 6);
        assert_eq!(doc["settled"]["t-mark"]["at"], 123);
        let mut back = Ui::default();
        prefs_parse(&mut back, &doc);
        assert_eq!(back.settled_marks, ui.settled_marks);
        let mut bad = Ui::default();
        prefs_parse(
            &mut bad,
            &serde_json::json!({ "settled": {
                "t1": { "seq": 1 },
                "": { "seq": 1, "at": 2 },
                "t2": { "seq": "1", "at": 2 },
                "t3": { "seq": 1, "at": 2 },
            } }),
        );
        assert_eq!(bad.settled_marks.len(), 1);
        assert!(bad.settled_marks.contains_key("t3"));
    }

    #[test]
    fn activity_trailing_reserve_matches_v1_fcd3d08() {
        // Time alone 40, time + glyph 60; two hover
        // actions (54) never shrink either reserve.
        assert_eq!(activity_trailing_reserve(false, false), 40.0);
        assert_eq!(activity_trailing_reserve(false, true), 54.0);
        assert_eq!(activity_trailing_reserve(true, false), 60.0);
        assert_eq!(activity_trailing_reserve(true, true), 60.0);
    }

    #[test]
    fn menu_description_matches_v1_cap() {
        // v1 menuDescription: collapse, blank, 120 cap.
        assert_eq!(menu_description("  one\n two\tthree "), "one two three");
        assert_eq!(menu_description("   "), "");
        let exact = "a".repeat(120);
        assert_eq!(menu_description(&exact), exact);
        let over = format!("{} b", "a".repeat(119));
        assert_eq!(
            menu_description(&over),
            format!("{}\u{2026}", "a".repeat(119))
        );
        assert_eq!(menu_description(&"a".repeat(121)).chars().count(), 120);
    }

    #[test]
    fn hover_second_matches_v1_reveal() {
        let mut s = State::default();
        let th = &mut s.projects[0].threads[0];
        th.status = Status::Idle;
        th.snoozed = false;
        th.settled = false;
        th.pinned = false;
        // Both views settle/reopen (v1 reveal); only
        // running/pending split Archive vs nothing.
        assert_eq!(hover_second(th, RowForm::Projects), HoverSecond::Settle);
        assert_eq!(hover_second(th, RowForm::Activity), HoverSecond::Settle);
        th.settled = true;
        assert_eq!(hover_second(th, RowForm::Activity), HoverSecond::Reopen);
        assert_eq!(hover_second(th, RowForm::Projects), HoverSecond::Reopen);
        th.settled = false;
        th.status = Status::Running;
        assert_eq!(hover_second(th, RowForm::Activity), HoverSecond::None);
        assert_eq!(hover_second(th, RowForm::Projects), HoverSecond::Archive);
        th.status = Status::Pending;
        assert_eq!(hover_second(th, RowForm::Activity), HoverSecond::None);
        assert_eq!(hover_second(th, RowForm::Projects), HoverSecond::Archive);
        th.snoozed = true;
        assert_eq!(hover_second(th, RowForm::Activity), HoverSecond::Wake);
        assert_eq!(hover_second(th, RowForm::Projects), HoverSecond::Wake);
        // Coordinator: no settle stamp in Projects
        // (v1 `settleOf`), settled or not, so hover
        // falls through to Archive; snoozed still
        // wakes. Activity has no coordinator check in
        // `canSettle`, but the coordinator is exempt
        // from the `inOlder` leg, so even settled it
        // sits in Active and stamps Settle, not Reopen.
        th.coordinator_project_id = Some("p1".to_owned());
        assert_eq!(hover_second(th, RowForm::Projects), HoverSecond::Wake);
        th.snoozed = false;
        th.status = Status::Idle;
        assert_eq!(hover_second(th, RowForm::Projects), HoverSecond::Archive);
        assert_eq!(hover_second(th, RowForm::Activity), HoverSecond::Settle);
        th.settled = true;
        assert_eq!(hover_second(th, RowForm::Projects), HoverSecond::Archive);
        assert_eq!(hover_second(th, RowForm::Activity), HoverSecond::Settle);
        // Settled but exempt from grouping (v1 stamp is
        // `settle`, row undimmed): never-auto-settle,
        // unread and pinned rows settle again in both
        // views; a mentioned row settles in Projects
        // but Activity's `canSettle` refuses it; a
        // filter/bell flat list never reopens. Recents
        // alone stamps off the raw `older_at`.
        th.coordinator_project_id = None;
        th.keep_out_of_older = true;
        assert_eq!(hover_second(th, RowForm::Projects), HoverSecond::Settle);
        assert_eq!(hover_second(th, RowForm::Activity), HoverSecond::Settle);
        assert_eq!(hover_second(th, RowForm::Recents), HoverSecond::Reopen);
        assert!(!reopen_stamp(
            th,
            RowForm::Projects,
            false,
            false,
            None,
            false,
            Mark::default(),
            Signals::default()
        ));
        th.keep_out_of_older = false;
        th.unread = true;
        assert_eq!(hover_second(th, RowForm::Projects), HoverSecond::Settle);
        th.unread = false;
        th.pinned = true;
        assert_eq!(hover_second(th, RowForm::Projects), HoverSecond::Settle);
        assert_eq!(hover_second(th, RowForm::Activity), HoverSecond::Settle);
        th.pinned = false;
        assert_eq!(
            hover_second_busy(
                th,
                RowForm::Projects,
                false,
                true,
                None,
                false,
                Mark::default(),
                Signals::default()
            ),
            HoverSecond::Settle,
            "mentioned settles in Projects"
        );
        assert_eq!(
            hover_second_busy(
                th,
                RowForm::Activity,
                false,
                true,
                None,
                false,
                Mark::default(),
                Signals::default()
            ),
            HoverSecond::None,
            "mentioned refused in Activity"
        );
        assert_eq!(
            hover_second_busy(
                th,
                RowForm::Projects,
                false,
                false,
                None,
                true,
                Mark::default(),
                Signals::default()
            ),
            HoverSecond::Settle,
            "flat filter list"
        );
        assert!(reopen_stamp(
            th,
            RowForm::Projects,
            false,
            false,
            None,
            false,
            Mark::default(),
            Signals::default()
        ));
        assert!(reopen_stamp(
            th,
            RowForm::Activity,
            false,
            false,
            None,
            false,
            Mark::default(),
            Signals::default()
        ));
    }

    #[test]
    fn status_glyph_precedence_matches_v1() {
        // v1 StatusGlyph: pending > working > failed
        // > unread > pinned; idle read paints none.
        let mut s = State::default();
        let th = &mut s.projects[0].threads[0];
        th.status = Status::Idle;
        th.pinned = false;
        th.unread = false;
        assert_eq!(status_glyph(th, Signals::default()), None);
        th.pinned = true;
        assert_eq!(
            status_glyph(th, Signals::default()),
            Some(StatusGlyph::Pinned)
        );
        th.unread = true;
        assert_eq!(
            status_glyph(th, Signals::default()),
            Some(StatusGlyph::Unread)
        );
        th.status = Status::Failed;
        assert_eq!(
            status_glyph(th, Signals::default()),
            Some(StatusGlyph::Failed)
        );
        th.status = Status::Running;
        assert_eq!(
            status_glyph(th, Signals::default()),
            Some(StatusGlyph::Working)
        );
        th.status = Status::Pending;
        assert_eq!(
            status_glyph(th, Signals::default()),
            Some(StatusGlyph::Pending)
        );
    }

    #[test]
    fn status_glyph_words_name_the_wait_and_the_damage() {
        // v1 `threadStatusLabel` (statusLabel.ts at
        // 4dcaca7): the pending badge wins, damage
        // names itself, idle read stays silent.
        let mut s = State::default();
        let th = &mut s.projects[0].threads[0];
        th.status = Status::Idle;
        th.pinned = false;
        th.unread = false;
        th.problem = None;
        assert_eq!(status_glyph_words(th, Signals::default()), None);
        let child_question = Signals {
            activity: None,
            pending: Some(Pending {
                own: None,
                child: Some(PendingKind::Question),
            }),
        };
        assert_eq!(status_glyph_words(th, child_question), Some("Needs input"));
        th.status = Status::Pending;
        assert_eq!(
            status_glyph_words(th, Signals::default()),
            Some("Pending"),
            "no kind named yet"
        );
        th.status = Status::Failed;
        th.problem = Some(crate::daemon::ThreadProblem::StoredEventUnreadable);
        assert_eq!(status_glyph_words(th, Signals::default()), Some("Damaged"));
        th.problem = None;
        assert_eq!(status_glyph_words(th, Signals::default()), Some("Failed"));
    }

    #[test]
    fn live_signals_match_v1_activity_and_pending() {
        // v1 nav `activity`/`pending` at 4dcaca7:
        // background activity works and passes the
        // Working filter; a waiting request blocks,
        // holds the row out of Snoozed/Settled, and
        // refuses Settle; badge/glyph/collapsed words
        // follow `pendingBadge`/`StatusGlyph`.
        let mut s = State::default();
        let th = &mut s.projects[0].threads[0];
        th.id = "t-live".to_owned();
        th.status = Status::Idle;
        th.pinned = false;
        th.unread = false;
        th.settled = true;
        th.coordinator_project_id = None;
        th.keep_out_of_older = false;
        let th = &s.projects[0].threads[0];
        let monitoring = Signals {
            activity: Some(ActivityState::Monitoring),
            pending: None,
        };
        let working = Signals {
            activity: Some(ActivityState::Working),
            pending: None,
        };
        let child_waiting = Signals {
            activity: None,
            pending: Some(Pending {
                own: None,
                child: Some(PendingKind::Question),
            }),
        };
        let section =
            |signals: Signals| activity_section(th, false, false, None, Mark::default(), signals);
        assert_eq!(section(Signals::default()), ActivitySection::Settled);
        assert_eq!(section(monitoring), ActivitySection::Working);
        assert_eq!(section(child_waiting), ActivitySection::Active);
        assert!(thread_visible(
            Status::Idle,
            Filter::Working,
            monitoring.activity
        ));
        assert!(!thread_visible(Status::Idle, Filter::Working, None));
        // Waiting holds grouping out; activity alone
        // does not (v1 `inOlder` reads pending only).
        assert!(!settled_grouped(th, false, None, 0, true));
        assert!(settled_grouped(th, false, None, 0, false));
        assert!(!snoozed_grouped(true, false, false, false, true));
        // Settle refused while active/waiting. In
        // Projects a settled row with activity still
        // groups (v1 `inOlder` reads no activity), so
        // it reopens; a waiting row is held out and
        // falls through to Archive. Activity: nothing.
        for (signals, projects_hover) in [
            (monitoring, HoverSecond::Reopen),
            (working, HoverSecond::Reopen),
            (child_waiting, HoverSecond::Archive),
        ] {
            assert_eq!(
                hover_second_busy(
                    th,
                    RowForm::Projects,
                    false,
                    false,
                    None,
                    false,
                    Mark::default(),
                    signals
                ),
                projects_hover
            );
            assert_eq!(
                hover_second_busy(
                    th,
                    RowForm::Activity,
                    false,
                    false,
                    None,
                    false,
                    Mark::default(),
                    signals
                ),
                HoverSecond::None
            );
        }
        // Glyph + badge precedence.
        assert_eq!(status_glyph(th, monitoring), Some(StatusGlyph::Monitoring));
        assert_eq!(status_glyph(th, working), Some(StatusGlyph::Working));
        assert_eq!(status_glyph(th, child_waiting), Some(StatusGlyph::Pending));
        assert_eq!(child_waiting.badge(th), Some("Needs input"));
        let own_waiting = Signals {
            activity: None,
            pending: Some(Pending {
                own: Some(PendingKind::Approval),
                child: Some(PendingKind::Question),
            }),
        };
        assert_eq!(
            own_waiting.badge(th),
            Some("Needs input"),
            "child leg off-status"
        );
        let mut pending_th = th.clone();
        pending_th.status = Status::Pending;
        assert_eq!(own_waiting.badge(&pending_th), Some("Pending approval"));
        assert_eq!(Signals::default().badge(&pending_th), Some("Pending"));
        // Collapsed header: pending > working >
        // monitoring, first activity otherwise.
        assert_eq!(
            collapsed_glyph(&[(Status::Idle, monitoring), (Status::Idle, working)]),
            Some(StatusGlyph::Working)
        );
        assert_eq!(
            collapsed_glyph(&[
                (Status::Running, Signals::default()),
                (Status::Idle, child_waiting)
            ]),
            Some(StatusGlyph::Pending)
        );
        assert_eq!(collapsed_glyph(&[(Status::Idle, Signals::default())]), None);
        // Merge: local id wins, remote fills the rest.
        let mut ui = Ui::default();
        ui.set_signals(
            &[("t-live".to_owned(), monitoring)],
            &[
                ("t-live".to_owned(), working),
                ("t-remote".to_owned(), working),
            ],
        );
        assert_eq!(ui.signals("t-live"), monitoring);
        assert_eq!(ui.signals("t-remote"), working);
        assert_eq!(ui.signals(""), Signals::default());
    }

    #[test]
    fn wave_is_limited_to_subagent_previews() {
        // v1 fcd3d08: HoverWave only in the subagent
        // hover preview; sidebar/other working glyphs
        // are the ring sparkle.
        assert_eq!(working_mark(true), WorkingMark::Wave);
        assert_eq!(working_mark(false), WorkingMark::Ring);
    }

    #[test]
    fn nested_children_attach_to_root_not_sections() {
        // v1 activityRows: children nest under their root
        // in the root's section, uncounted, and are never
        // promoted when the root is filtered out; a
        // named parent nests, local or machine-tagged.
        let mut s = State::default();
        let root = &mut s.projects[0].threads[0];
        root.id = "root-1".to_owned();
        let child = &mut s.projects[0].threads[1];
        child.id = "child-1".to_owned();
        child.parent_thread_id = Some("root-1".to_owned());
        assert!(is_nested_child(&s.projects[0].threads[1]));
        s.projects[0].threads[1].machine_id = Some("vps".to_owned());
        assert!(is_nested_child(&s.projects[0].threads[1]));
        assert!(!is_nested_child(&s.projects[0].threads[0]));
        // Own project name wins over the listed project's
        // (v1 activityProjectName).
        s.projects[0].threads[0].own_project_name = Some("Subfolder".to_owned());
        assert_eq!(
            s.projects[0].threads[0]
                .own_project_name
                .as_deref()
                .unwrap_or(&s.projects[0].name),
            "Subfolder"
        );
    }

    #[test]
    fn working_descendant_moves_root_and_grandchild_attaches() {
        // v1 activityRows descendants/busy at 4dcaca7:
        // a grandchild attaches to the root through its
        // parent child, a working descendant puts an
        // idle/settled root in Working and a failed root
        // in blocked Active, snoozed/pinned still win,
        // and a busy root offers no Settle.
        let mut s = State::default();
        let root = &mut s.projects[0].threads[0];
        root.id = "root-1".to_owned();
        root.status = Status::Idle;
        root.pinned = false;
        root.snoozed = false;
        root.settled = false;
        let child = &mut s.projects[0].threads[1];
        child.id = "child-1".to_owned();
        child.parent_thread_id = Some("root-1".to_owned());
        child.machine_id = Some("vps".to_owned());
        child.status = Status::Idle;
        let grandchild = &mut s.projects[0].threads[2];
        grandchild.id = "grand-1".to_owned();
        grandchild.parent_thread_id = Some("child-1".to_owned());
        grandchild.machine_id = Some("vps".to_owned());
        grandchild.status = Status::Running;
        let children: Vec<(usize, &crate::Thread)> = s.projects[0]
            .threads
            .iter()
            .enumerate()
            .filter(|(_, th)| is_nested_child(th))
            .collect();
        assert_eq!(
            child_root_id(&s.projects[0].threads[2], &children).as_deref(),
            Some("root-1")
        );
        assert!(child_working(&s.projects[0].threads[2]));
        assert!(!child_working(&s.projects[0].threads[1]));
        let root = &s.projects[0].threads[0];
        assert_eq!(
            activity_section(root, false, true, None, Mark::default(), Signals::default()),
            ActivitySection::Working
        );
        assert_eq!(
            hover_second_busy(
                root,
                RowForm::Activity,
                true,
                false,
                None,
                false,
                Mark::default(),
                Signals::default()
            ),
            HoverSecond::None
        );
        // Projects/Recents: no settle stamp while a
        // direct child works, so hover falls through
        // to Archive (v1 `buildRows` + `rows.tsx`).
        assert_eq!(
            hover_second_busy(
                root,
                RowForm::Projects,
                true,
                false,
                None,
                false,
                Mark::default(),
                Signals::default()
            ),
            HoverSecond::Archive
        );
        let root = &mut s.projects[0].threads[0];
        root.status = Status::Failed;
        assert_eq!(
            activity_section(
                &s.projects[0].threads[0],
                false,
                true,
                None,
                Mark::default(),
                Signals::default()
            ),
            ActivitySection::Active
        );
        s.projects[0].threads[0].settled = true;
        s.projects[0].threads[0].status = Status::Idle;
        assert_eq!(
            activity_section(
                &s.projects[0].threads[0],
                false,
                true,
                None,
                Mark::default(),
                Signals::default()
            ),
            ActivitySection::Working
        );
        s.projects[0].threads[0].snoozed = true;
        assert_eq!(
            activity_section(
                &s.projects[0].threads[0],
                false,
                true,
                None,
                Mark::default(),
                Signals::default()
            ),
            ActivitySection::Snoozed
        );
        // A parent cycle attaches nowhere, never promoted.
        s.projects[0].threads[1].parent_thread_id = Some("grand-1".to_owned());
        let children: Vec<(usize, &crate::Thread)> = s.projects[0]
            .threads
            .iter()
            .enumerate()
            .filter(|(_, th)| is_nested_child(th))
            .collect();
        assert_eq!(child_root_id(&s.projects[0].threads[2], &children), None);
    }

    #[test]
    fn busy_marks_direct_parent_only() {
        // v1 `buildRows` at 4dcaca7: `busyRoots`/`busy`
        // collect the working child's `parent_thread_id`
        // only, so a working grandchild blocks its own
        // parent's Settle, not the root's; the root
        // blocks once its direct child works.
        let mut s = State::default();
        let extra = s.projects[0].threads[1].clone();
        s.projects[0].threads.push(extra);
        s.projects[0].threads[0].id = "root-1".to_owned();
        for (at, id, parent, status) in [
            (1, "child-1", "root-1", Status::Idle),
            (2, "grand-1", "child-1", Status::Running),
        ] {
            let th = &mut s.projects[0].threads[at];
            th.id = id.to_owned();
            th.parent_thread_id = Some(parent.to_owned());
            th.machine_id = Some("vps".to_owned());
            th.status = status;
        }
        let expanded = std::collections::HashMap::new();
        let children: Vec<(usize, &crate::Thread)> = s.projects[0]
            .threads
            .iter()
            .enumerate()
            .filter(|(_, th)| is_nested_child(th))
            .collect();
        let (root, rows) = activity_children(0, "root-1", &children, &expanded);
        assert!(!root.busy, "grandchild alone does not busy the root");
        assert!(rows[0].busy, "the working child's parent is busy");
        drop(children);
        s.projects[0].threads[1].status = Status::Pending;
        let children: Vec<(usize, &crate::Thread)> = s.projects[0]
            .threads
            .iter()
            .enumerate()
            .filter(|(_, th)| is_nested_child(th))
            .collect();
        let (root, _) = activity_children(0, "root-1", &children, &expanded);
        assert!(root.busy, "a working direct child busies the root");
    }

    #[test]
    fn nested_rows_fold_by_branch_and_keep_depth() {
        // v1 nestedThreadRows + sidebarExpanded at
        // 4dcaca7: descendants paint depth-first at
        // their true depth, branches start open in
        // Activity, folding a branch hides only its
        // subtree, folding the root hides every
        // descendant, and a parent cycle paints
        // nothing under an unrelated root.
        let mut s = State::default();
        let extra = s.projects[0].threads[1].clone();
        s.projects[0].threads.push(extra);
        s.projects[0].threads[0].id = "root-1".to_owned();
        for (at, id, parent) in [
            (1, "child-1", "root-1"),
            (2, "grand-1", "child-1"),
            (3, "child-2", "root-1"),
        ] {
            let th = &mut s.projects[0].threads[at];
            th.id = id.to_owned();
            th.parent_thread_id = Some(parent.to_owned());
            th.machine_id = Some("vps".to_owned());
        }
        let children: Vec<(usize, &crate::Thread)> = s.projects[0]
            .threads
            .iter()
            .enumerate()
            .filter(|(_, th)| is_nested_child(th))
            .collect();
        let expanded = std::collections::HashMap::new();
        let (root, rows) = activity_children(0, "root-1", &children, &expanded);
        assert_eq!(
            root,
            NestedRow {
                idx: 0,
                depth: 0,
                child_count: 2,
                open: true,
                last: true,
                rails: 0,
                busy: false
            }
        );
        // Connector facts (v1 `flatTree`): child-1 has
        // a later sibling, grand-1 ends child-1's stem
        // while the root's stem runs on past it to
        // child-2, and child-2 ends the root's stem.
        assert_eq!(
            rows,
            vec![
                NestedRow {
                    idx: 1,
                    depth: 1,
                    child_count: 1,
                    open: true,
                    last: false,
                    rails: 0,
                    busy: false
                },
                NestedRow {
                    idx: 2,
                    depth: 2,
                    child_count: 0,
                    open: true,
                    last: true,
                    rails: 1,
                    busy: false
                },
                NestedRow {
                    idx: 3,
                    depth: 1,
                    child_count: 0,
                    open: true,
                    last: true,
                    rails: 0,
                    busy: false
                },
            ]
        );
        let folded = std::collections::HashMap::from([("child-1".to_owned(), false)]);
        let (_, rows) = activity_children(0, "root-1", &children, &folded);
        assert_eq!(rows.iter().map(|row| row.idx).collect::<Vec<_>>(), [1, 3]);
        assert!(!rows[0].open);
        let folded = std::collections::HashMap::from([("root-1".to_owned(), false)]);
        let (root, rows) = activity_children(0, "root-1", &children, &folded);
        assert!(!root.open);
        assert!(rows.is_empty());
        let (root, rows) = activity_children(0, "elsewhere", &children, &expanded);
        assert_eq!(root.child_count, 0);
        assert!(rows.is_empty());
    }

    #[test]
    fn nested_siblings_paint_in_launch_order() {
        // v1 `visibleSubagentThreads`/`descendantsOf`
        // at 4dcaca7: siblings sort by child start
        // stamp, ties by id, whatever the list order;
        // a grandchild still rides under its parent.
        let mut s = State::default();
        let extra = s.projects[0].threads[1].clone();
        while s.projects[0].threads.len() < 5 {
            s.projects[0].threads.push(extra.clone());
        }
        s.projects[0].threads[0].id = "root-1".to_owned();
        // List order is newest first; kid-b and kid-a
        // share a stamp, so id breaks their tie.
        for (at, id, parent, stamp) in [
            (1, "kid-c", "root-1", "2026-01-03T00:00:00Z"),
            (2, "kid-b", "root-1", "2026-01-01T00:00:00Z"),
            (3, "kid-a", "root-1", "2026-01-01T00:00:00Z"),
            (4, "grand-1", "kid-c", "2026-01-04T00:00:00Z"),
        ] {
            let th = &mut s.projects[0].threads[at];
            th.id = id.to_owned();
            th.parent_thread_id = Some(parent.to_owned());
            th.machine_id = Some("vps".to_owned());
            th.child_started_at = stamp.to_owned();
        }
        let children: Vec<(usize, &crate::Thread)> = s.projects[0]
            .threads
            .iter()
            .enumerate()
            .filter(|(_, th)| is_nested_child(th))
            .collect();
        let expanded = std::collections::HashMap::new();
        let (_, rows) = activity_children(0, "root-1", &children, &expanded);
        assert_eq!(
            rows.iter()
                .map(|row| (row.idx, row.depth))
                .collect::<Vec<_>>(),
            [(3, 1), (2, 1), (1, 1), (4, 2)],
            "launch order, id tiebreak, grandchild under kid-c"
        );
        assert!(rows[3].last && !rows[0].last);
    }

    #[test]
    fn project_rows_nest_children_under_roots() {
        // v1 `buildRows` + `nestedThreadRows` at
        // 4dcaca7: a Projects list paints roots in
        // order with their children depth-first
        // under them (stored order between roots
        // does not strand a child), a folded root
        // hides its subtree, a dismissed child
        // leaves, and a child whose parent is not
        // in the list paints as an orphan at
        // depth 0.
        let mut s = State::default();
        let extra = s.projects[0].threads[1].clone();
        s.projects[0].threads.push(extra.clone());
        s.projects[0].threads.push(extra.clone());
        s.projects[0].threads.push(extra);
        s.projects[0].threads[0].id = "root-1".to_owned();
        for (at, id, parent) in [
            (1, "child-1", "root-1"),
            (2, "child-2", "root-1"),
            (3, "orphan-1", "elsewhere"),
            (4, "root-2", ""),
        ] {
            let th = &mut s.projects[0].threads[at];
            th.id = id.to_owned();
            if parent.is_empty() {
                th.parent_thread_id = None;
                th.machine_id = None;
            } else {
                th.parent_thread_id = Some(parent.to_owned());
                th.machine_id = Some("vps".to_owned());
            }
        }
        // Child stored before its root still nests.
        let rows: Vec<(usize, &crate::Thread)> = [1, 0, 2, 3, 4]
            .iter()
            .map(|&i| (i, &s.projects[0].threads[i]))
            .collect();
        let expanded = std::collections::HashMap::new();
        let dismissed = std::collections::BTreeSet::new();
        let painted = project_nested_rows(&rows, &expanded, &dismissed, None);
        assert_eq!(
            painted
                .iter()
                .map(|row| (row.idx, row.depth, row.child_count, row.last))
                .collect::<Vec<_>>(),
            [
                (0, 0, 2, true),
                (1, 1, 0, false),
                (2, 1, 0, true),
                (3, 0, 0, true),
                (4, 0, 0, true),
            ]
        );
        let folded = std::collections::HashMap::from([("root-1".to_owned(), false)]);
        let painted = project_nested_rows(&rows, &folded, &dismissed, None);
        assert_eq!(
            painted.iter().map(|row| row.idx).collect::<Vec<_>>(),
            [0, 3, 4]
        );
        assert!(!painted[0].open);
        let dismissed = std::collections::BTreeSet::from(["child-1".to_owned()]);
        let painted = project_nested_rows(&rows, &expanded, &dismissed, None);
        assert_eq!(
            painted.iter().map(|row| row.idx).collect::<Vec<_>>(),
            [0, 2, 3, 4]
        );
        assert_eq!(painted[0].child_count, 1);
        // The viewed dismissed child stays listed.
        let painted = project_nested_rows(&rows, &expanded, &dismissed, Some(1));
        assert_eq!(
            painted.iter().map(|row| row.idx).collect::<Vec<_>>(),
            [0, 1, 2, 3, 4]
        );
    }

    #[test]
    fn recents_rows_nest_only_under_capped_shown_roots() {
        // v1 `buildRows` free-chat branch at
        // 4dcaca7: roots cap at MAX_PROJECT_THREADS
        // before nesting, children paint only as
        // descendants of those roots (an orphan and
        // a capped-out root's child paint nowhere),
        // a child rides under a shown root even
        // when the filter does not show it, and a
        // folded or dismissed branch leaves whole.
        let mut s = State::default();
        let extra = s.projects[0].threads[1].clone();
        while s.projects[0].threads.len() < 14 {
            s.projects[0].threads.push(extra.clone());
        }
        // 0 root-1, 1 its child (unshown), 2 orphan,
        // 3..=10 roots 2..=9 (the 9th root caps
        // out), 11 child of the capped-out root,
        // 12 grandchild under 1, 13 unshown root.
        for (at, th) in s.projects[0].threads.iter_mut().take(14).enumerate() {
            th.id = format!("t{at}");
            th.parent_thread_id = None;
            th.machine_id = None;
            // List order is recency order here, so
            // the sort below changes nothing yet.
            th.updated_at = format!("2026-01-{:02}T00:00:00Z", 28 - at);
        }
        for (at, parent) in [(1, "t0"), (2, "elsewhere"), (11, "t10"), (12, "t1")] {
            let th = &mut s.projects[0].threads[at];
            th.parent_thread_id = Some(parent.to_owned());
            th.machine_id = Some("vps".to_owned());
        }
        let rows: Vec<(usize, &crate::Thread, bool)> = (0..14)
            .map(|i| (i, &s.projects[0].threads[i], i != 1 && i != 13))
            .collect();
        let expanded = std::collections::HashMap::new();
        let dismissed = std::collections::BTreeSet::new();
        let painted = recents_nested_rows(&rows, &expanded, &dismissed, None);
        assert_eq!(
            painted
                .iter()
                .map(|row| (row.idx, row.depth, row.child_count))
                .collect::<Vec<_>>(),
            [
                (0, 0, 1),
                (1, 1, 1),
                (12, 2, 0),
                (3, 0, 0),
                (4, 0, 0),
                (5, 0, 0),
                (6, 0, 0),
                (7, 0, 0),
                (8, 0, 0),
                (9, 0, 0),
            ]
        );
        let folded = std::collections::HashMap::from([("t0".to_owned(), false)]);
        let painted = recents_nested_rows(&rows, &folded, &dismissed, None);
        assert_eq!(painted[0].idx, 0);
        assert!(!painted[0].open);
        assert_eq!(painted[1].idx, 3, "folded root hides its subtree");
        let dismissed = std::collections::BTreeSet::from(["t1".to_owned()]);
        let painted = recents_nested_rows(&rows, &expanded, &dismissed, None);
        assert_eq!(painted[0].child_count, 0);
        assert_eq!(painted[1].idx, 3, "dismissed child leaves whole");
        // v1 sorts roots by `byRecentLiveDesktop`
        // before the cap: making the capped-out 9th
        // root the newest paints it (and its child)
        // first and caps the previously-last root.
        s.projects[0].threads[10].updated_at = "2026-02-01T00:00:00Z".to_owned();
        let rows: Vec<(usize, &crate::Thread, bool)> = (0..14)
            .map(|i| (i, &s.projects[0].threads[i], i != 1 && i != 13))
            .collect();
        let painted =
            recents_nested_rows(&rows, &expanded, &std::collections::BTreeSet::new(), None);
        assert_eq!(
            painted.iter().map(|row| row.idx).collect::<Vec<_>>(),
            [10, 11, 0, 1, 12, 3, 4, 5, 6, 7, 8],
            "newest root first, its child under it, oldest shown root capped"
        );
    }

    #[test]
    fn tree_connectors_match_v1_geometry() {
        // v1 `rowTree` + `treeSegments` at 4dcaca7,
        // in Rune row coordinates (anchor 14, height
        // 30 through the gap for a child row).
        let row = |depth, child_count, open, last, rails| NestedRow {
            idx: 0,
            depth,
            child_count,
            open,
            last,
            rails,
            busy: false,
        };
        let piece = |left, top, width, height, border, elbow| TreeSegment {
            left,
            top,
            width,
            height,
            border,
            elbow,
        };
        let stem = [0.0, 0.0, 0.0, 0.5];
        let tick = [0.5, 0.0, 0.0, 0.0];
        // Last depth-1 child: stem to the knee, then
        // the rounded elbow ticking to its mark.
        assert_eq!(
            tree_segments(&row(1, 0, true, true, 0), 14.0, 30.0),
            vec![
                piece(15.5, 0.0, 2.0, 8.0, stem, false),
                piece(15.5, 8.0, 11.5, 6.0, [0.0, 0.0, 0.5, 0.5], true),
            ]
        );
        // Open depth-1 parent with a later sibling:
        // stem breaks around the chevron, tick runs
        // from its far side, and its own stem leaves
        // below the mark through the gap.
        assert_eq!(
            tree_segments(&row(1, 1, true, false, 0), 14.0, 30.0),
            vec![
                piece(15.5, 0.0, 2.0, 8.0, stem, false),
                piece(15.5, 20.0, 2.0, 10.0, stem, false),
                piece(22.0, 13.5, 5.0, 2.0, tick, false),
                piece(35.5, 23.0, 2.0, 7.0, stem, false),
            ]
        );
        // Depth-2 last child under a continuing root
        // stem: the outer rail runs the full height
        // beside its own elbow.
        assert_eq!(
            tree_segments(&row(2, 0, true, true, 1), 14.0, 30.0),
            vec![
                piece(15.5, 0.0, 2.0, 30.0, stem, false),
                piece(35.5, 0.0, 2.0, 8.0, stem, false),
                piece(35.5, 8.0, 11.5, 6.0, [0.0, 0.0, 0.5, 0.5], true),
            ]
        );
        // Folded root and childless root paint
        // nothing; an open root leaves only its stem.
        assert!(tree_segments(&row(0, 2, false, true, 0), 23.0, 48.0).is_empty());
        assert!(tree_segments(&row(0, 0, true, true, 0), 23.0, 48.0).is_empty());
        assert_eq!(
            tree_segments(&row(0, 2, true, true, 0), 23.0, 48.0),
            vec![piece(15.5, 32.0, 2.0, 16.0, stem, false)]
        );
    }

    #[test]
    fn dismissed_child_leaves_until_viewed_or_working() {
        // v1 `ChildRow` canLeave + `dismissedChildren`
        // at 4dcaca7: Dismiss is offered only to a
        // finished, unviewed, childless row; once
        // dismissed it stays gone until it is viewed
        // or works again.
        let mut s = State::default();
        let th = &mut s.projects[0].threads[0];
        th.id = "child-1".to_owned();
        th.status = Status::Idle;
        let th = &s.projects[0].threads[0];
        assert!(can_dismiss_child(th, false, 0));
        assert!(!can_dismiss_child(th, true, 0), "viewed row stays");
        assert!(!can_dismiss_child(th, false, 1), "parent row anchors");
        let dismissed = std::collections::BTreeSet::from(["child-1".to_owned()]);
        assert!(child_dismissed(th, &dismissed, false));
        assert!(!child_dismissed(th, &dismissed, true), "viewed returns");
        assert!(!child_dismissed(
            th,
            &std::collections::BTreeSet::new(),
            false
        ));
        for status in [Status::Running, Status::Pending] {
            let mut th = th.clone();
            th.status = status;
            assert!(!can_dismiss_child(&th, false, 0), "working row stays");
            assert!(
                !child_dismissed(&th, &dismissed, false),
                "working again returns"
            );
        }
        // v1 `pendingBadge` on the child row: only the
        // waiting child names its wait; a running or
        // finished one carries no badge (and the
        // waiting one paints no done check, since
        // `child_working` gates the result glyph).
        assert_eq!(child_pending_badge(th, Signals::default()), None, "idle");
        for (status, badge) in [
            (Status::Pending, Some("Pending")),
            (Status::Running, None),
            (Status::Failed, None),
        ] {
            let mut th = th.clone();
            th.status = status;
            assert_eq!(
                child_pending_badge(&th, Signals::default()),
                badge,
                "{status:?}"
            );
        }
    }

    #[test]
    fn settled_child_leaves_after_the_recent_window() {
        // v1 `visibleSubagentThreads` at 4dcaca7: a
        // settled child lists only while recent
        // (<1500ms), working, or viewed; an ancestor
        // of a kept row stays so the kept row never
        // jumps to the top level.
        let s = State::default();
        let mut th = s.projects[0].threads[0].clone();
        th.id = "child-1".to_owned();
        th.parent_thread_id = Some("root-1".to_owned());
        th.status = Status::Idle;
        th.child_completed_at = "2026-11-02T09:05:00.250Z".to_owned();
        let settled =
            crate::features::parse_iso_unix("2026-11-02T09:05:00Z").expect("stamp") * 1000 + 250;
        let none = std::collections::BTreeSet::new();
        assert!(child_visible(&th, &none, false, settled + 1499), "recent");
        assert!(
            !child_visible(&th, &none, false, settled + 1500),
            "window ends"
        );
        assert!(
            child_visible(&th, &none, true, settled + 60_000),
            "viewed stays"
        );
        let mut working = th.clone();
        working.status = Status::Running;
        assert!(
            child_visible(&working, &none, false, settled + 60_000),
            "working stays"
        );
        let mut archived = th.clone();
        archived.archived = true;
        assert!(
            !child_visible(&archived, &none, false, settled),
            "archived gone"
        );
        let mut unstamped = th.clone();
        unstamped.child_completed_at.clear();
        assert!(
            child_visible(&unstamped, &none, false, settled + 60_000),
            "no stamp keeps listing (seed/plain fallback)"
        );
        // Ancestor keep: the parent settled long ago,
        // its working grandchild keeps it listed; a
        // dismissed parent still leaves whole.
        let mut parent = th.clone();
        parent.id = "parent-1".to_owned();
        let mut grand = working;
        grand.id = "grand-1".to_owned();
        grand.parent_thread_id = Some("parent-1".to_owned());
        let rows = [(0, &parent), (1, &grand)];
        let kept = visible_children(&rows, &none, None, settled + 60_000);
        assert_eq!(
            kept.iter().map(|(idx, _)| *idx).collect::<Vec<_>>(),
            [0, 1],
            "ancestor of a kept row stays"
        );
        let dismissed = std::collections::BTreeSet::from(["parent-1".to_owned()]);
        let kept = visible_children(&rows, &dismissed, None, settled + 60_000);
        assert_eq!(
            kept.iter().map(|(idx, _)| *idx).collect::<Vec<_>>(),
            [1],
            "dismissed ancestor leaves"
        );
        // An old settled orphan paints nowhere in a
        // Projects list (real now is past its stamp).
        let painted =
            project_nested_rows(&[(0, &th)], &std::collections::HashMap::new(), &none, None);
        assert!(painted.is_empty(), "old settled orphan hidden");
    }

    #[test]
    fn settled_dim_undims_on_selection_and_hover() {
        // v1 rows.tsx dim at 4dcaca7 (ThreadRow,
        // ChildRow, ActivityHeader): settled paints
        // dim at rest only; selection or hover undims,
        // and an unsettled row never dims.
        assert!(settled_dim(true, false, false), "at rest");
        assert!(!settled_dim(true, true, false), "selected");
        assert!(!settled_dim(true, false, true), "hovered");
        assert!(!settled_dim(true, true, true), "both");
        assert!(!settled_dim(false, false, false), "unsettled");
        assert!(!settled_dim(false, true, true), "unsettled, lit");
    }

    #[test]
    fn activity_coordinator_paints_coordinator_not_its_title() {
        // v1 ThreadRow at 4dcaca7: the coordinator
        // paints "Coordinator" in both views; other
        // rows paint their title, "Untitled" if none.
        let s = State::default();
        let mut th = s.projects[0].threads[0].clone();
        th.title = "Plan the release".to_owned();
        th.coordinator_project_id = None;
        assert_eq!(activity_row_title(&th), "Plan the release");
        th.title.clear();
        assert_eq!(activity_row_title(&th), "Untitled");
        th.title = "Plan the release".to_owned();
        th.coordinator_project_id = Some("p1".to_owned());
        assert_eq!(activity_row_title(&th), "Coordinator");
    }

    #[test]
    fn activity_project_line_mark_and_ink_match_v1() {
        // v1 `ProjectMark open={false}`: group wears
        // layers, plain/free-chat the closed folder.
        assert!(std::ptr::eq(activity_project_mark(true), &LAYERS));
        assert!(std::ptr::eq(activity_project_mark(false), &FOLDER));
        // Project name: secondary at rest, ink 0.88
        // only on the cue hover reveal.
        assert_eq!(activity_project_ink(false), ActivityProjectInk::Secondary);
        assert_eq!(activity_project_ink(true), ActivityProjectInk::Revealed);
    }

    #[test]
    fn child_result_glyph_matches_v1_phase() {
        // v1 `rowPhase` at 4dcaca7: the phase word
        // decides the trailing glyph; a stopped
        // child never wears the done check.
        let s = State::default();
        let mut th = s.projects[0].threads[0].clone();
        th.status = Status::Idle;
        th.problem = None;
        for (word, want) in [
            ("completed", Some(ChildResult::Done)),
            ("failed", Some(ChildResult::Failed)),
            ("stopped", Some(ChildResult::Stopped)),
            ("interrupted", Some(ChildResult::Stopped)),
            ("cancelled", Some(ChildResult::Stopped)),
            ("pending", None),
            ("running", None),
            ("waiting", None),
            ("stopping", None),
            // No word: the thread-status fallback.
            ("", Some(ChildResult::Done)),
        ] {
            th.child_status = word.to_owned();
            assert_eq!(child_result(&th), want, "{word}");
            assert_eq!(child_working(&th), want.is_none(), "{word} working");
        }
        th.child_status.clear();
        th.status = Status::Failed;
        assert_eq!(child_result(&th), Some(ChildResult::Failed), "fallback");
        // A running thread paints none whatever its
        // last phase word says (v1 `!working`).
        th.status = Status::Running;
        th.child_status = "completed".to_owned();
        assert_eq!(child_result(&th), None, "running");
    }

    #[test]
    fn child_machine_badge_only_for_connected_remote() {
        // v1 ChildRow at 4dcaca7: the machine glyph
        // paints only when the child's machine is a
        // connected remote in a multi-machine network.
        let machine = |id: &str, local: bool, online: bool| crate::rest::Machine {
            id: id.to_owned(),
            name: id.to_owned(),
            detail: String::new(),
            status: String::new(),
            online,
            local,
            paused: false,
            version: None,
            update: None,
            update_progress: false,
            online_ratio_7d: None,
            ssh_route: None,
        };
        let mut s = State::default();
        s.rest.machines = vec![
            machine("m-self", true, true),
            machine("m-studio", false, true),
            machine("m-off", false, false),
        ];
        let mut th = s.projects[0].threads[0].clone();
        th.parent_thread_id = Some("root".to_owned());
        assert!(!child_machine_badge_visible(&s, &th), "no machine");
        th.machine_id = Some("m-studio".to_owned());
        assert!(child_machine_badge_visible(&s, &th), "connected remote");
        th.machine_id = Some("m-self".to_owned());
        assert!(!child_machine_badge_visible(&s, &th), "local");
        th.machine_id = Some("m-off".to_owned());
        assert!(!child_machine_badge_visible(&s, &th), "offline");
        th.machine_id = Some("m-gone".to_owned());
        assert!(!child_machine_badge_visible(&s, &th), "unknown");
        th.machine_id = Some("m-studio".to_owned());
        th.machine_offline = true;
        assert!(!child_machine_badge_visible(&s, &th), "cached offline row");
        th.machine_offline = false;
        s.rest.machines.truncate(1);
        s.rest.machines.push(machine("m-studio", false, true));
        assert!(child_machine_badge_visible(&s, &th), "two machines");
        s.rest.machines.remove(0);
        assert!(!child_machine_badge_visible(&s, &th), "lone machine");
    }

    #[test]
    fn activity_fold_prefs_remember_all_but_settled() {
        // v1 nav `activityCollapsed` persists through
        // `rememberedActivitySections`: folded sections
        // survive a relaunch, Settled never does.
        let mut ui = Ui {
            activity_settled_open: true,
            ..Ui::default()
        };
        ui.activity_collapsed.insert("pinned");
        ui.activity_collapsed.insert("snoozed");
        let doc = prefs_json(&ui);
        assert_eq!(doc["activity-collapsed"]["pinned"], true);
        assert_eq!(doc["activity-collapsed"]["snoozed"], true);
        assert!(doc["activity-collapsed"].get("settled").is_none());
        let mut back = Ui {
            activity_settled_open: true,
            ..Ui::default()
        };
        prefs_parse(&mut back, &doc);
        assert_eq!(
            back.activity_collapsed.iter().copied().collect::<Vec<_>>(),
            ["pinned", "snoozed"]
        );
        assert!(!back.activity_settled_open, "settled starts closed");
        // Junk reads back as open: unknown sections,
        // non-true values, and a hand-written settled
        // entry all drop.
        let mut bad = Ui::default();
        prefs_parse(
            &mut bad,
            &serde_json::json!({
                "activity-collapsed": {
                    "active": false,
                    "working": "yes",
                    "settled": true,
                    "bogus": true,
                },
            }),
        );
        assert!(bad.activity_collapsed.is_empty());
        assert!(!bad.activity_settled_open);
    }

    #[test]
    fn project_header_press_splits_active_from_inactive() {
        // v1 buildRows active: draft open, no thread
        // selected, draft targets this project.
        assert!(project_header_active(true, Some("p1"), "p1"));
        assert!(!project_header_active(true, Some("p2"), "p1"));
        assert!(!project_header_active(true, None, "p1"));
        assert!(!project_header_active(false, Some("p1"), "p1"));
        assert!(!project_header_active(true, Some(""), ""));
        // v1 ProjectHeader onClick: active toggles,
        // inactive starts a new thread, rename owns
        // the press either way.
        assert_eq!(
            project_header_press(true, false),
            Some(ProjectHeaderPress::Toggle)
        );
        assert_eq!(
            project_header_press(false, false),
            Some(ProjectHeaderPress::NewThread)
        );
        assert_eq!(project_header_press(true, true), None);
        assert_eq!(project_header_press(false, true), None);
    }

    #[test]
    fn group_badge_and_row_label_name_the_members() {
        // v1 groups.ts `repoBadge` / `groupRowLabel`
        // at 4dcaca7: badge counts repos, the header's
        // spoken name counts repositories, both
        // singular at one.
        assert_eq!(repo_badge_label(3), "3 repos");
        assert_eq!(repo_badge_label(1), "1 repo");
        assert_eq!(repo_badge_label(0), "0 repos");
        assert_eq!(
            group_row_label("acme-platform", 3),
            "acme-platform, group of 3 repositories"
        );
        assert_eq!(
            group_row_label("acme-platform", 1),
            "acme-platform, group of 1 repository"
        );
    }

    #[test]
    fn project_fold_prefs_survive_relaunch() {
        // v1 nav prefs persist `collapsed` (Recents
        // under the free-chat id), `olderOpen` and
        // `snoozedOpen`; show-all is session-only.
        let mut ui = Ui {
            recents_collapsed: true,
            ..Ui::default()
        };
        ui.record_project_folds("p1", true, true, false);
        ui.record_project_folds("p2", false, false, true);
        // A project absent from a later list keeps
        // its record; unfolding a present one clears.
        ui.record_project_folds("p2", false, false, false);
        ui.record_project_folds("gone", true, false, false);
        let doc = prefs_json(&ui);
        assert_eq!(doc["collapsed"]["p1"], true);
        assert_eq!(doc["collapsed"]["gone"], true);
        assert_eq!(doc["collapsed"][crate::daemon::FREE_CHAT_PROJECT_ID], true);
        assert_eq!(doc["older-open"]["p1"], true);
        assert!(
            doc["snoozed-open"]
                .as_object()
                .is_some_and(|m| m.is_empty())
        );
        let mut back = Ui::default();
        prefs_parse(&mut back, &doc);
        assert!(back.recents_collapsed);
        assert_eq!(
            back.collapsed_projects
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["gone", "p1"]
        );
        assert_eq!(
            back.older_open
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["p1"]
        );
        assert!(back.snoozed_open.is_empty());
        // Junk drops: non-true values and blank ids.
        let mut bad = Ui::default();
        prefs_parse(
            &mut bad,
            &serde_json::json!({
                "collapsed": { "p1": false, "": true, "p2": "yes" },
                "older-open": ["p1"],
                "snoozed-open": { "p3": true },
            }),
        );
        assert!(bad.collapsed_projects.is_empty() && !bad.recents_collapsed);
        assert!(bad.older_open.is_empty());
        assert_eq!(
            bad.snoozed_open
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["p3"]
        );
    }

    #[test]
    fn unread_prefs_survive_relaunch() {
        // v1 prefs `unread` (`automaticUnread`): a
        // finished-unseen mark survives a relaunch; a
        // present row read clears it, an absent
        // thread keeps it, junk drops.
        let mut ui = Ui::default();
        ui.record_unread("t1", true);
        ui.record_unread("gone", true);
        ui.record_unread("", true);
        ui.record_unread("t1", false);
        ui.record_unread("t2", true);
        let doc = prefs_json(&ui);
        assert_eq!(doc["unread"]["t2"], true);
        assert_eq!(doc["unread"]["gone"], true);
        assert!(doc["unread"].get("t1").is_none());
        let mut back = Ui::default();
        prefs_parse(&mut back, &doc);
        assert_eq!(
            back.automatic_unread
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["gone", "t2"]
        );
        let mut bad = Ui::default();
        prefs_parse(
            &mut bad,
            &serde_json::json!({ "unread": { "t1": false, "": true, "t2": "yes" } }),
        );
        assert!(bad.automatic_unread.is_empty());
    }

    #[test]
    fn attention_prefs_survive_relaunch() {
        // v1 prefs `mentionReminders` +
        // `attentionDismissals`: an unsettled `@you`
        // and a waved-off claim survive a relaunch;
        // junk drops, settling clears the record.
        let mut ui = Ui::default();
        ui.dismissals.insert("t-failed".to_owned(), 5);
        ui.snooze_woke_seen
            .insert("t-woke".to_owned(), "2026-12-31T09:00:00Z".to_owned());
        ui.mentions.push(crate::attention::MentionReminder {
            id: "g:m".to_owned(),
            group_id: "g".to_owned(),
            message_id: "m".to_owned(),
            turn_id: "t".to_owned(),
            seq: 7,
            role: "user".to_owned(),
            preview: "@you ping".to_owned(),
            at: "2026-12-31T00:00:00Z".to_owned(),
        });
        let doc = prefs_json(&ui);
        assert_eq!(doc["attentionDismissals"]["t-failed"], 5);
        assert_eq!(doc["snoozeWokeSeen"]["t-woke"], "2026-12-31T09:00:00Z");
        assert_eq!(doc["mentionReminders"][0]["turn_id"], "t");
        assert_eq!(doc["mentionReminders"][0]["role"], "user");
        let mut back = Ui::default();
        prefs_parse(&mut back, &doc);
        assert_eq!(back.dismissals.get("t-failed"), Some(&5));
        assert_eq!(back.snooze_woke_seen, ui.snooze_woke_seen);
        assert_eq!(back.mentions, ui.mentions);
        crate::attention::settle_reminder(&mut back.mentions, "g:m");
        assert!(
            prefs_json(&back)["mentionReminders"]
                .as_array()
                .is_some_and(Vec::is_empty)
        );
        let mut bad = Ui::default();
        prefs_parse(
            &mut bad,
            &serde_json::json!({
                "attentionDismissals": { "t1": "5", "": 3, "t2": 4 },
                "snoozeWokeSeen": { "t1": 5, "": "x", "t2": "2026-12-31T09:00:00Z" },
                "mentionReminders": [{ "id": "x" }],
            }),
        );
        assert_eq!(bad.dismissals.len(), 1);
        assert_eq!(bad.dismissals.get("t2"), Some(&4));
        assert_eq!(bad.snooze_woke_seen.len(), 1);
        assert!(bad.snooze_woke_seen.contains_key("t2"));
        assert!(bad.mentions.is_empty());
    }

    #[test]
    fn order_and_move_match_v1_sidebar_organize() {
        // v1 sidebarOrganize.test cases, verbatim.
        let card = |id: &str, name: &str| crate::Project {
            id: id.to_owned(),
            name: name.to_owned(),
            path: String::new(),
            threads: Vec::new(),
            archived: false,
            collapsed: false,
            settled_open: false,
            snoozed_open: false,
            show_all: false,
            group: false,
            is_git: false,
            members: 0,
            member_missing: false,
            checkout_machines: Some(Vec::new()),
            space_id: None,
            remotes: Vec::new(),
            logical_key: String::new(),
        };
        let mut projects = vec![
            card("w", "website"),
            card("k", "koko"),
            card("m", "mobile"),
            card("a", "api"),
        ];
        sort_projects(&mut projects, &[]);
        assert_eq!(
            projects.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
            ["a", "k", "m", "w"]
        );
        sort_projects(&mut projects, &["m".into(), "w".into(), "removed".into()]);
        assert_eq!(
            projects.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
            ["m", "w", "a", "k"]
        );
        let ids = |list: &[&str]| list.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>();
        let order = ids(&["a", "b", "c", "d"]);
        assert_eq!(
            move_project_order(&order, &order, "d", 0),
            ids(&["d", "a", "b", "c"])
        );
        assert_eq!(
            move_project_order(&order, &order, "a", 3),
            ids(&["b", "c", "d", "a"])
        );
        assert_eq!(move_project_order(&order, &order, "b", 1), order);
        let order = ids(&["a", "hidden1", "b", "hidden2", "c"]);
        let visible = ids(&["a", "b", "c"]);
        assert_eq!(
            move_project_order(&order, &visible, "c", 0),
            ids(&["c", "a", "hidden1", "b", "hidden2"])
        );
        assert_eq!(
            move_project_order(&order, &visible, "a", 2),
            ids(&["hidden1", "b", "hidden2", "c", "a"])
        );
        assert_eq!(
            move_project_order(&order, &visible, "a", 1),
            ids(&["hidden1", "b", "hidden2", "a", "c"])
        );
    }

    #[test]
    fn working_filter_and_prefs_match_v1() {
        // v1 threadMatchesFilter: awaiting-approval
        // is working; failed/idle are not.
        assert!(thread_visible(Status::Running, Filter::Working, None));
        assert!(thread_visible(Status::Pending, Filter::Working, None));
        assert!(!thread_visible(Status::Failed, Filter::Working, None));
        assert!(!thread_visible(Status::Idle, Filter::Working, None));
        // Prefs round-trip; invalid filter fields
        // read back as no filter (readSidebarFilter),
        // a missing tag reads as no tag.
        let mut ui = Ui {
            filter: Filter::Pinned,
            agent: Some("codex".to_owned()),
            tag: Some("urgent".to_owned()),
            hide_empty: true,
            project_order: vec!["b".into(), "a".into()],
            ..Ui::default()
        };
        let doc = prefs_json(&ui);
        let mut back = Ui::default();
        prefs_parse(&mut back, &doc);
        assert_eq!(back.filter, Filter::Pinned);
        assert_eq!(back.agent.as_deref(), Some("codex"));
        assert_eq!(back.tag.as_deref(), Some("urgent"));
        assert!(back.hide_empty);
        assert_eq!(back.project_order, ["b", "a"]);
        let mut bad = Ui::default();
        prefs_parse(
            &mut bad,
            &serde_json::json!({
                "project-order": ["x", "x", " ", 4],
                "filter": { "threads": "all", "agent": null, "tag": 4 },
            }),
        );
        assert_eq!(bad.project_order, ["x"]);
        assert_eq!(bad.filter, Filter::All);
        assert!(bad.tag.is_none());
        let mut legacy = Ui::default();
        prefs_parse(
            &mut legacy,
            &serde_json::json!({ "filter": { "threads": "pinned", "agent": "codex" } }),
        );
        assert_eq!(legacy.filter, Filter::Pinned);
        assert!(legacy.tag.is_none());
        ui.filter = Filter::All;
        assert_eq!(prefs_json(&ui)["filter"]["threads"], "all");
    }

    #[test]
    fn prefs_write_retries_after_failure_and_lands_atomically() {
        // A failed prefs write is named once, does
        // not move the saved marker, and retries on
        // the next poll; the landing write is
        // temp+rename, leaving no torn document or
        // stray temp behind.
        let dir =
            std::env::temp_dir().join(format!("koko-rune-sidebar-prefs-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(&dir).expect("temp dir");
        // Parent path is a file: create_dir_all and
        // the write both fail until it moves.
        let blocker = dir.join("blocker");
        std::fs::write(&blocker, "x").expect("blocker");
        let path = blocker.join("sidebar-prefs.json");
        let mut ui = Ui {
            prefs_loaded: true,
            project_order: vec!["b".into(), "a".into()],
            ..Ui::default()
        };
        let notice = ui.persist_prefs_to(&path);
        assert!(notice.is_some(), "first failure named");
        assert!(ui.prefs_saved.is_empty(), "marker unmoved on failure");
        assert!(ui.persist_prefs_to(&path).is_none(), "retry stays quiet");
        std::fs::remove_file(&blocker).expect("unblock");
        assert!(ui.persist_prefs_to(&path).is_none(), "retry lands");
        assert_eq!(ui.prefs_saved, prefs_json(&ui).to_string());
        let text = std::fs::read_to_string(&path).expect("prefs on disk");
        let mut back = Ui::default();
        prefs_parse(
            &mut back,
            &serde_json::from_str::<serde_json::Value>(&text).expect("whole document"),
        );
        assert_eq!(back.project_order, ["b", "a"]);
        assert!(
            !path.with_extension("json.tmp").exists(),
            "no temp left behind"
        );
        drop(std::fs::remove_dir_all(&dir));
    }

    #[test]
    fn derive_name_takes_folder_basename() {
        assert_eq!(derive_name("/home/grope/koko-rune"), "koko-rune");
        assert_eq!(derive_name("/home/grope/koko-rune/"), "koko-rune");
        assert_eq!(derive_name(r"C:\dev\koko"), "koko");
        assert_eq!(derive_name(r"C:\w\acme\"), "acme");
        assert_eq!(derive_name("  "), "");
    }

    #[test]
    fn filter_and_hide_empty_visibility() {
        let mut s = State::default();
        assert!(
            s.projects
                .iter()
                .all(|p| project_visible(p, &s.projects_ui))
        );
        s.projects_ui.filter = Filter::Pinned;
        assert!(
            project_visible(&s.projects[0], &s.projects_ui),
            "Alpha has the pin"
        );
        assert!(!project_visible(&s.projects[1], &s.projects_ui));
        s.projects_ui.filter = Filter::Working;
        assert!(
            s.projects
                .iter()
                .all(|p| !project_visible(p, &s.projects_ui))
        );
        s.projects_ui.filter = Filter::All;
        s.projects.push(crate::Project {
            id: String::new(),
            name: "Empty".to_owned(),
            path: String::new(),
            threads: Vec::new(),
            archived: false,
            collapsed: false,
            settled_open: false,
            snoozed_open: false,
            show_all: false,
            group: false,
            is_git: false,
            members: 0,
            member_missing: false,
            checkout_machines: Some(Vec::new()),
            space_id: None,
            remotes: Vec::new(),
            logical_key: String::new(),
        });
        let empty = s.projects.last().expect("pushed");
        assert!(project_visible(empty, &s.projects_ui));
        s.projects_ui.hide_empty = true;
        assert!(!project_visible(empty, &s.projects_ui));
        // Rows still on the daemon count as content
        // under hide-empty (v1 `hasVisibleContent`);
        // a filter still hides the card.
        s.projects_ui.omitted = vec![(String::new(), 7)];
        assert!(project_visible(empty, &s.projects_ui));
        s.projects_ui.filter = Filter::Pinned;
        assert!(!project_visible(empty, &s.projects_ui));
    }

    #[test]
    fn more_counts_match_v1_build_rows() {
        // No Settled group: omitted rows count into
        // the plain row, past the 8-row cap.
        assert_eq!(more_counts(3, false, 40, 0), (40, 0, Some((40, false))));
        assert_eq!(more_counts(10, false, 40, 0), (40, 0, Some((42, false))));
        assert_eq!(more_counts(10, false, 0, 0), (0, 0, Some((2, false))));
        assert_eq!(more_counts(8, false, 0, 0), (0, 0, None));
        // Opened with rows still on the daemon: the
        // row offers those next, not Show less.
        assert_eq!(more_counts(10, true, 40, 0), (40, 0, Some((40, false))));
        // Opened, nothing left: Show less.
        assert_eq!(more_counts(10, true, 0, 0), (0, 0, Some((2, true))));
        // A Settled group holds the omitted rows:
        // the plain row counts only its own cap.
        assert_eq!(more_counts(3, false, 40, 5), (0, 40, None));
        assert_eq!(more_counts(10, false, 40, 5), (0, 40, Some((2, false))));
        assert_eq!(more_counts(10, true, 40, 5), (0, 40, Some((2, true))));
    }

    #[test]
    fn agent_and_tag_dimensions_narrow_and_summarize() {
        let mut s = State::default();
        s.projects[0].threads[0].provider_kind = "codex".to_owned();
        s.projects[0].threads[0].tags = vec!["Urgent".to_owned()];
        s.projects[1].threads[0].provider_kind = "claude-code".to_owned();
        // Agent alone: only Alpha paints; summary/empty copy
        // are v1 filterSummary/filterEmptyText.
        s.projects_ui.agent = Some("codex".to_owned());
        assert!(s.projects_ui.filtering() && s.projects_ui.dimensions());
        assert!(project_visible(&s.projects[0], &s.projects_ui));
        assert!(!project_visible(&s.projects[1], &s.projects_ui));
        assert_eq!(s.projects_ui.summary().as_deref(), Some("Codex"));
        assert_eq!(s.projects_ui.empty_text(), "No Codex threads");
        // Tag matches case-insensitively and composes.
        s.projects_ui.tag = Some("urgent".to_owned());
        s.projects_ui.filter = Filter::Pinned;
        assert_eq!(
            s.projects_ui.summary().as_deref(),
            Some("Pinned Codex \u{b7} urgent")
        );
        assert_eq!(s.projects_ui.empty_text(), "No Codex threads tagged urgent");
        s.projects_ui.agent = Some("claude-code".to_owned());
        assert!(!project_visible(&s.projects[0], &s.projects_ui));
        // Clear resets all three dimensions, not the bell.
        s.projects_ui.attention = true;
        s.projects_ui.clear_filters();
        assert!(!s.projects_ui.dimensions());
        assert!(s.projects_ui.summary().is_none());
        assert!(s.projects_ui.attention);
        // Menu lists: label-sorted agents (+chosen), tags
        // first-spelling sorted; seed kinds never list.
        assert_eq!(
            thread_agents(
                ["codex", "", "claude-code", "codex"].into_iter(),
                Some("pi")
            ),
            vec!["claude-code", "codex", "pi"]
        );
        assert_eq!(
            all_tags(["Urgent", "urgent", "beta"].into_iter()),
            vec!["beta", "Urgent"]
        );
        assert_eq!(provider_label("omp"), "Oh My Pi");
        assert_eq!(provider_label("custom"), "custom");
    }

    #[test]
    fn group_by_worktree_clusters_match_v1() {
        // v1 worktreeGroups.test.ts (a29d4c6): no worktree
        // threads leaves the list untouched.
        let place =
            |branch: Option<&str>, path: Option<&str>, cwd: &str| worktree_place(branch, path, cwd);
        assert_eq!(
            worktree_clusters(
                &[place(None, None, "/repo"), place(None, None, "/repo")],
                &[0, 0]
            ),
            None
        );
        // Two worktrees cluster in first-appearance order,
        // main stays with the project, a child rides with
        // the top-level thread above it, an empty branch
        // labels by folder.
        let places = [
            place(Some("koko/one"), Some("/w/one"), "/w/one"),
            place(None, None, "/repo"),
            place(None, None, "/repo"),
            place(Some(""), Some("/w/two"), "/w/two"),
            place(Some("koko/one"), Some("/w/one"), "/w/one"),
        ];
        let (main, clusters) = worktree_clusters(&places, &[0, 1, 0, 0, 0]).expect("clusters");
        assert_eq!(main, [2]);
        assert_eq!(clusters.len(), 2);
        assert_eq!(
            (
                clusters[0].label.as_str(),
                clusters[0].count,
                &clusters[0].rows
            ),
            ("koko/one", 2, &vec![0, 1, 4])
        );
        assert_eq!(
            (
                clusters[1].label.as_str(),
                clusters[1].count,
                &clusters[1].rows
            ),
            ("two", 1, &vec![3])
        );
        // No recorded path groups by its own folder, never
        // a blank label; no worktree is the main checkout.
        assert_eq!(
            place(Some(""), Some(""), "/w/three/"),
            Some(("/w/three/".to_owned(), "three".to_owned()))
        );
        assert_eq!(place(None, None, "/repo"), None);
        assert_eq!(place(Some(""), Some(""), ""), None);
        // Fold state: per project+cluster, prefs
        // round-trip (v1 nav `groupByWorktree`/
        // `worktreeFolded`); the open chat's cluster
        // staying open is the render call site's rule.
        let mut ui = Ui {
            group_by_worktree: true,
            ..Ui::default()
        };
        assert!(ui.worktree_open("p", "/w/one"));
        ui.toggle_worktree_fold("p", "/w/one");
        assert!(!ui.worktree_open("p", "/w/one"));
        assert!(ui.worktree_open("q", "/w/one"), "per project");
        let mut back = Ui::default();
        prefs_parse(&mut back, &prefs_json(&ui));
        assert!(back.group_by_worktree);
        assert!(!back.worktree_open("p", "/w/one"));
        ui.toggle_worktree_fold("p", "/w/one");
        assert!(ui.worktree_open("p", "/w/one"));
        // Only `true` folds read back.
        let mut bad = Ui::default();
        prefs_parse(
            &mut bad,
            &serde_json::json!({
                "group-by-worktree": "yes",
                "worktree-folded": { "p:/w/one": false, "p:/w/two": true },
            }),
        );
        assert!(!bad.group_by_worktree);
        assert!(bad.worktree_open("p", "/w/one"));
        assert!(!bad.worktree_open("p", "/w/two"));
    }

    #[test]
    fn plain_list_cap_and_snoozed_group_match_v1() {
        // Cap: 8 top-level rows paint, the 9th and its
        // child wait behind Show more; show-all and a
        // short list paint everything.
        let mut rows = vec![true; 9];
        rows.push(false);
        rows.push(true);
        let (kept, hidden) = capped_rows(&rows, false);
        assert_eq!(kept, (0..8).collect::<Vec<_>>());
        assert_eq!(hidden, 2);
        assert_eq!(capped_rows(&rows, true).1, 0);
        assert_eq!(capped_rows(&[true, false], false), (vec![0, 1], 0));
        // Snoozed leaves only the plain list, never
        // while awaiting approval (v1 buildRows).
        assert!(snoozed_grouped(true, false, false, false, false));
        assert!(!snoozed_grouped(true, true, false, false, false));
        assert!(!snoozed_grouped(true, false, true, false, false));
        assert!(!snoozed_grouped(false, false, false, false, false));
        // The coordinator never groups, snoozed or not.
        assert!(!snoozed_grouped(true, false, false, true, false));
        // Soonest wake first, indefinite last, then
        // most recent (v1 compareSnoozed).
        let order = snoozed_order(&[
            (true, None, "2027-01-03"),
            (false, Some("2027-01-02T09:00:00Z"), "2027-01-01"),
            (false, Some("2027-01-01T09:00:00Z"), "2027-01-01"),
            (false, Some("2027-01-02T09:00:00Z"), "2027-01-02"),
        ]);
        assert_eq!(order, [2, 3, 1, 0]);
    }

    #[test]
    fn bell_attention_filter_narrows_both_views() {
        let mut s = State::default();
        // Seed: expired failure only, nothing claims.
        s.projects_ui.attention = true;
        assert!(s.projects_ui.filtering());
        assert!(
            s.projects
                .iter()
                .all(|p| !project_visible(p, &s.projects_ui)),
            "caught up"
        );
        // A pending row claims; its project paints, the
        // status filter still narrows on top.
        s.projects[1].threads[1].status = Status::Pending;
        assert!(project_visible(&s.projects[1], &s.projects_ui));
        assert!(!project_visible(&s.projects[0], &s.projects_ui));
        s.projects_ui.filter = Filter::Pinned;
        assert!(!project_visible(&s.projects[1], &s.projects_ui));
        s.projects_ui.filter = Filter::All;
        s.projects_ui.attention = false;
        assert!(!s.projects_ui.filtering());
        assert!(project_visible(&s.projects[0], &s.projects_ui));
    }

    #[test]
    fn mention_wakes_snoozed_and_shows_under_bell() {
        // v1 activityRows/buildRows at 4dcaca7: an unseen
        // personal mention keeps its group out of Snoozed
        // and inside the bell's shown set.
        let mut s = State::default();
        let th = &mut s.projects[0].threads[0];
        th.id = "group-1".to_owned();
        th.status = Status::Idle;
        th.pinned = false;
        th.snoozed = true;
        assert_eq!(
            activity_section(
                &s.projects[0].threads[0],
                false,
                false,
                None,
                Mark::default(),
                Signals::default()
            ),
            ActivitySection::Snoozed
        );
        assert_eq!(
            activity_section(
                &s.projects[0].threads[0],
                true,
                false,
                None,
                Mark::default(),
                Signals::default()
            ),
            ActivitySection::Active
        );
        // Blocked still wins over the mention wake order:
        // pinned next, then pending-active, then working.
        s.projects[0].threads[0].pinned = true;
        assert_eq!(
            activity_section(
                &s.projects[0].threads[0],
                true,
                false,
                None,
                Mark::default(),
                Signals::default()
            ),
            ActivitySection::Pinned
        );
        s.projects[0].threads[0].pinned = false;
        s.projects[0].threads[0].status = Status::Pending;
        assert_eq!(
            activity_section(
                &s.projects[0].threads[0],
                false,
                false,
                None,
                Mark::default(),
                Signals::default()
            ),
            ActivitySection::Active
        );
        s.projects[0].threads[0].status = Status::Idle;
        s.projects_ui.attention = true;
        assert!(!shown(&s.projects[0].threads[0], &s.projects_ui));
        s.projects_ui
            .mentions
            .push(crate::attention::MentionReminder {
                id: "group-1:m1".to_owned(),
                group_id: "group-1".to_owned(),
                message_id: "m1".to_owned(),
                turn_id: "t1".to_owned(),
                seq: 1,
                role: "user".to_owned(),
                preview: "@you".to_owned(),
                at: "2026-12-31T00:00:00Z".to_owned(),
            });
        assert!(shown(&s.projects[0].threads[0], &s.projects_ui));
        assert_eq!(
            newest_mention(&s.projects_ui, "group-1"),
            Some("2026-12-31T00:00:00Z")
        );
        assert_eq!(newest_mention(&s.projects_ui, "other"), None);
    }

    #[test]
    fn empty_copy_matches_v1_message_rows() {
        // Activity: bare filter copy + clear, caught-up
        // and no-activity without a button.
        let mut ui = Ui {
            view: View::Activity,
            filter: Filter::Pinned,
            ..Ui::default()
        };
        assert_eq!(
            empty_copy(&ui, false),
            ("No pinned threads".to_owned(), true)
        );
        ui.filter = Filter::All;
        ui.attention = true;
        assert_eq!(
            empty_copy(&ui, false),
            (
                "You're all caught up. No threads need attention.".to_owned(),
                false
            )
        );
        ui.attention = false;
        assert_eq!(
            empty_copy(&ui, false),
            ("No activity yet".to_owned(), false)
        );
        // Projects: period, " in projects" while free
        // chats show; the bell alone offers no button.
        ui.view = View::Projects;
        ui.filter = Filter::Working;
        assert_eq!(
            empty_copy(&ui, true),
            ("No threads are working in projects.".to_owned(), true)
        );
        assert_eq!(
            empty_copy(&ui, false),
            ("No threads are working.".to_owned(), true)
        );
        ui.filter = Filter::All;
        ui.attention = true;
        assert!(!empty_copy(&ui, false).1);
    }

    #[test]
    fn activity_row_label_matches_v1_aria() {
        // v1 ThreadRow aria-label order at 4dcaca7.
        assert_eq!(
            activity_row_label(
                "Fix it",
                "koko",
                Some("vps"),
                Some("Compare 1 of 3"),
                Some("Done: shipped"),
                Some("until tomorrow 9:00 AM"),
                2,
                Some("Next: Codex"),
            ),
            "Fix it, koko, remote machine: vps, Compare 1 of 3, \
             Done: shipped, Snoozed until tomorrow 9:00 AM, \
             2 mentions of you, Next: Codex"
        );
        // No machine: project stays unspoken; empty
        // title is Untitled; one mention singular.
        assert_eq!(
            activity_row_label("", "koko", None, None, None, None, 1, None),
            "Untitled, 1 mention of you"
        );
        assert_eq!(
            activity_row_label("Fix it", "koko", None, None, None, None, 0, None),
            "Fix it"
        );
    }

    #[test]
    fn submit_create_appends_and_records_daemon_shape() {
        let mut s = State::default();
        s.projects_ui.create = Some(Create {
            group: false,
            path: TextEdit::new("/home/grope/repos/"),
            name: TextEdit::default(),
        });
        submit_create(&mut s);
        assert_eq!(s.projects.len(), 4);
        assert_eq!(s.projects[3].name, "repos");
        assert!(!s.projects[3].group);
        assert_eq!(
            s.projects_ui.pending_adds,
            vec![AddRequest {
                path: "/home/grope/repos/".to_owned(),
                name: "repos".to_owned(),
                group: false,
                space_id: None,
                members: Vec::new(),
                scan: false,
                extra_folders: Vec::new(),
            }]
        );
        assert!(s.projects_ui.create.is_none());
        // Settle success adopts the daemon id.
        let req = s.projects_ui.pending_adds[0].clone();
        settle_add(&mut s, &req, Ok(Outcome::Added("p-repos".to_owned())));
        assert_eq!(s.projects[3].id, "p-repos");
        assert!(s.projects_ui.add_error.is_none());
        // Settle failure removes the optimistic card, named.
        s.projects_ui.create = Some(Create {
            group: false,
            path: TextEdit::new("/nope/missing"),
            name: TextEdit::default(),
        });
        submit_create(&mut s);
        assert_eq!(s.projects.len(), 5);
        let req = s.projects_ui.pending_adds[1].clone();
        settle_add(&mut s, &req, Err("path does not exist".to_owned()));
        assert_eq!(s.projects.len(), 4);
        assert_eq!(
            s.projects_ui.add_error.as_deref(),
            Some("Add project failed: path does not exist")
        );
        // Empty path never creates.
        s.projects_ui.create = Some(Create::default());
        submit_create(&mut s);
        assert_eq!(s.projects.len(), 4);
    }

    #[test]
    fn add_lands_in_active_space() {
        let mut s = State::default();
        s.rest.active_space = Some("sp-work".to_owned());
        s.projects_ui.create = Some(Create {
            group: false,
            path: TextEdit::new("/home/grope/repos"),
            name: TextEdit::default(),
        });
        submit_create(&mut s);
        // Optimistic card is in the active space (visible
        // under the filter) and the wire request carries it
        // (v1 `addProjectToCurrentSpace`).
        assert_eq!(s.projects[3].space_id.as_deref(), Some("sp-work"));
        assert!(s.project_in_space(&s.projects[3]));
        assert_eq!(
            s.projects_ui.pending_adds[0].space_id.as_deref(),
            Some("sp-work")
        );
    }

    #[test]
    fn member_order_and_selection_copy_match_v1() {
        assert_eq!(
            order_members(&["web".into(), ".".into(), "api".into(), "web".into()]),
            [".", "api", "web"]
        );
        assert_eq!(
            selection_error(&[]).as_deref(),
            Some("Select at least 2 repositories.")
        );
        assert_eq!(
            selection_error(&["api".into()]).as_deref(),
            Some("Select 1 more repository.")
        );
        assert_eq!(
            selection_helper(&["api".into(), "web".into()]),
            "2 repositories. Each keeps its own branches, commits and pull requests."
        );
        assert!(selection_helper(&[".".into(), "api".into()]).contains("including the group"));
    }

    fn candidate(path: &str, submodule_of: Option<&str>) -> Candidate {
        Candidate {
            path: path.to_owned(),
            name: derive_name(path),
            branch: Some("main".to_owned()),
            detached: false,
            submodule_of: submodule_of.map(str::to_owned),
            added: false,
        }
    }

    /// Frame test, fake daemon handle: group create sends
    /// the scan, the settle paints the checklist, ticking
    /// two rows enables Add group, submit appends the
    /// optimistic card and sends kind=group members, the
    /// error settle removes the card naming the failure in
    /// the sheet, and a retry settle adopts the id and
    /// closes the sheet.
    #[test]
    fn group_sheet_scan_pick_add_and_error_settle_frames() {
        use rune::{Env, Runtime};
        use std::sync::mpsc::channel;

        let (events_tx, events_rx) = channel();
        let (commands_tx, commands_rx) = channel();
        let state = State {
            client: Some(crate::daemon::Handle {
                events: events_rx,
                commands: commands_tx,
            }),
            ..State::default()
        };
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut rt = Runtime::new(state, crate::view, (1280.0, 820.0), env);
        let mut tick = 0.0;
        let mut click = |rt: &mut Runtime<State>, key: &str| {
            tick += 0.5;
            let (x, y) = rt.find(key).expect("click target present");
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(tick);
        };
        rt.frame(0.0);
        click(&mut rt, "add-project");
        click(&mut rt, "add-group");
        assert!(rt.file_dialog().is_some(), "folder panel opened");
        assert!(!rt.file_dialog_multiple(), "one parent folder");
        rt.resolve_file_dialog(Some("/home/grope/acme".into()))
            .expect("panel answer lands");
        rt.frame(50.0);
        // Sheet opens scanning; the scan request went out.
        assert!(rt.find("group-sheet").is_some());
        assert!(rt.find("group-checklist-loading").is_some());
        let sent = commands_rx.try_recv().expect("scan command sent");
        let crate::daemon::Command::AddProject(scan_req) = sent else {
            unreachable!("expected AddProject scan command");
        };
        assert!(scan_req.scan && scan_req.group);
        assert_eq!(scan_req.path, "/home/grope/acme");
        // Scan settle: candidates paint, nothing ticked,
        // submodule row present but never ticks.
        settle_add(
            &mut rt.state,
            &scan_req,
            Ok(Outcome::Scanned(Box::new(Scan {
                path: "/home/grope/acme".to_owned(),
                name: "acme".to_owned(),
                candidates: vec![
                    candidate(".", None),
                    candidate("api", None),
                    candidate("api/vendor", Some("api")),
                    candidate("web", None),
                ],
                existing_project_id: None,
            }))),
        );
        // Direct settle mutation doesn't mark the view
        // dirty; a no-op press on the disabled Add group
        // rebuilds the frame with the candidates.
        click(&mut rt, "group-add");
        assert!(rt.find("group-candidate-api").is_some());
        assert!(rt.find("group-candidate-web").is_some());
        click(&mut rt, "group-candidate-api/vendor");
        assert!(
            rt.state
                .projects_ui
                .sheet
                .as_ref()
                .is_some_and(|sh| sh.selected.is_empty())
        );
        // One tick: still can't add. Two ticks: can.
        click(&mut rt, "group-candidate-web");
        assert!(
            !rt.state
                .projects_ui
                .sheet
                .as_ref()
                .is_some_and(Sheet::can_add)
        );
        click(&mut rt, "group-candidate-api");
        assert!(
            rt.state
                .projects_ui
                .sheet
                .as_ref()
                .is_some_and(Sheet::can_add)
        );
        assert_eq!(
            rt.state
                .projects_ui
                .sheet
                .as_ref()
                .map(|sh| sh.selected.clone()),
            Some(vec!["api".to_owned(), "web".to_owned()]),
            "daemon member order"
        );
        // Add: optimistic group card + kind=group request.
        click(&mut rt, "group-add");
        assert_eq!(rt.state.projects.len(), 4);
        assert_eq!(rt.state.projects[3].name, "acme");
        assert!(rt.state.projects[3].group);
        assert!(
            rt.state
                .projects_ui
                .sheet
                .as_ref()
                .is_some_and(|sh| sh.busy)
        );
        let sent = commands_rx.try_recv().expect("add command sent");
        let crate::daemon::Command::AddProject(add_req) = sent else {
            unreachable!("expected AddProject add command");
        };
        assert!(!add_req.scan && add_req.group);
        assert_eq!(add_req.members, ["api", "web"]);
        // Error settle: card removed, failure named in sheet.
        settle_add(
            &mut rt.state,
            &add_req,
            Err("api is not a git repository".to_owned()),
        );
        assert_eq!(rt.state.projects.len(), 3);
        let sheet = rt.state.projects_ui.sheet.as_ref().expect("sheet stays");
        assert!(!sheet.busy);
        assert_eq!(
            sheet.error.as_deref(),
            Some("Couldn\u{2019}t create the group: api is not a git repository")
        );
        // Retry settle success: id adopted, sheet closes.
        click(&mut rt, "group-add");
        let sent = commands_rx.try_recv().expect("retry command sent");
        let crate::daemon::Command::AddProject(retry_req) = sent else {
            unreachable!("expected AddProject retry command");
        };
        settle_add(
            &mut rt.state,
            &retry_req,
            Ok(Outcome::Added("p-acme".to_owned())),
        );
        assert_eq!(rt.state.projects.len(), 4);
        assert_eq!(rt.state.projects[3].id, "p-acme");
        assert!(rt.state.projects_ui.sheet.is_none());
        drop(events_tx);
    }

    /// Several folders picked: sheet asks Main, Create adds
    /// Main with the rest riding the request, the settle
    /// opens the folders review, Save sends roots.apply,
    /// and its settle closes the review. Unsupported daemon
    /// keeps Create inert (v1 helper copy paints instead).
    #[test]
    fn multi_folder_pick_choose_main_review_and_save() {
        let mut s = State::default();
        picked_repository_folders(
            &mut s,
            vec![
                "/home/grope/api".to_owned(),
                "/home/grope/docs".to_owned(),
                "/home/grope/api".to_owned(),
            ],
        );
        let sheet = s.projects_ui.new_project.as_ref().expect("sheet opens");
        assert_eq!(sheet.paths.len(), 2, "panel duplicates collapse");
        assert_eq!(sheet.main, "/home/grope/api");
        submit_new_project(&mut s);
        assert!(s.projects_ui.new_project.is_some(), "unsupported: inert");
        s.features.local_features = vec!["projects.roots.v1".to_owned()];
        if let Some(sheet) = &mut s.projects_ui.new_project {
            sheet.main = "/home/grope/docs".to_owned();
        }
        submit_new_project(&mut s);
        assert!(s.projects_ui.new_project.is_none());
        assert_eq!(s.projects.len(), 4);
        assert_eq!(
            s.projects[2].name, "docs",
            "Main names the project, unmentioned alphabetical"
        );
        let req = s.projects_ui.pending_adds[0].clone();
        assert_eq!(req.extra_folders, ["/home/grope/api"]);
        settle_add(&mut s, &req, Ok(Outcome::Added("p-docs".to_owned())));
        let review = s.projects_ui.folders_review.as_ref().expect("review opens");
        assert_eq!(review.project_id, "p-docs");
        assert_eq!(review.extras, ["/home/grope/api"]);
        // Save without a client names it, draft stays.
        submit_folders_review(&mut s);
        let review = s.projects_ui.folders_review.as_ref().expect("draft stays");
        assert!(!review.busy);
        assert_eq!(review.error.as_deref(), Some("Not connected to kokod."));
        settle_roots(&mut s, Err("folder is gone".to_owned()));
        assert!(s.projects_ui.folders_review.as_ref().is_some_and(
            |r| r.error.as_deref() == Some("Couldn\u{2019}t save the folders: folder is gone")
        ));
        settle_roots(&mut s, Ok(()));
        assert!(s.projects_ui.folders_review.is_none());
        // One folder adds straight away; cancel is a no-op.
        picked_repository_folders(&mut s, vec!["/home/grope/solo".to_owned()]);
        assert_eq!(s.projects.len(), 5);
        picked_repository_folders(&mut s, Vec::new());
        assert_eq!(s.projects.len(), 5);
    }

    /// Scan failure settles named in the sheet; no client
    /// names the disconnect instead of queueing silently.
    #[test]
    fn group_scan_error_settles_named() {
        let mut s = State::default();
        s.projects_ui.create = Some(Create {
            group: true,
            path: TextEdit::new("/home/grope/acme"),
            name: TextEdit::default(),
        });
        submit_create(&mut s);
        let sheet = s.projects_ui.sheet.as_ref().expect("sheet opens");
        assert!(!sheet.loading);
        assert_eq!(
            sheet.error.as_deref(),
            Some("Couldn\u{2019}t look for repositories: Not connected to kokod.")
        );
        assert_eq!(s.projects.len(), 3, "no optimistic card before members");
    }

    /// v1 `looksLikeRepositoryAddress` cases.
    #[test]
    fn repository_address_check_matches_v1() {
        for good in [
            "https://github.com/org/repo",
            "http://example.com/repo.git",
            "ssh://git@example.com/org/repo",
            "git://example.com/repo",
            "file:///home/grope/repo",
            "git@github.com:org/repo.git",
            "/home/grope/repo",
            r"C:\repos\api",
            "  https://github.com/org/repo  ",
        ] {
            assert!(looks_like_repository_address(good), "{good}");
        }
        for bad in [
            "",
            "   ",
            "github.com/org/repo",
            "org/repo",
            "-https://github.com/org/repo",
            "https://github.com/org/repo extra",
            "ext::sh -c evil",
            "git@github.com",
            "@github.com:org/repo",
        ] {
            assert!(!looks_like_repository_address(bad), "{bad}");
        }
    }

    /// v1 `cloneStatusLine` / `cloneProgressLabel` wording.
    #[test]
    fn clone_status_lines_match_v1() {
        let row = |status, progress, problem: Option<&str>| CloneRow {
            id: "c1".to_owned(),
            name: "delta-api".to_owned(),
            path: "/home/grope/delta-api".to_owned(),
            shallow: false,
            status,
            progress,
            problem: problem.map(str::to_owned),
        };
        assert_eq!(
            clone_status_line(&row(CloneStatus::Cloning, None, None)),
            "Adding\u{2026}"
        );
        assert_eq!(
            clone_status_line(&row(
                CloneStatus::Cloning,
                Some(CloneProgress {
                    phase: "fetching".to_owned(),
                    percent: 42,
                    bytes_done: Some(18_400_000),
                    bytes_per_sec: Some(2_300_000),
                }),
                None,
            )),
            "Cloning 42% \u{b7} 18 MB \u{b7} 2.2 MB/s"
        );
        assert_eq!(
            clone_status_line(&row(
                CloneStatus::Cloning,
                Some(CloneProgress {
                    phase: "checking-out".to_owned(),
                    percent: 90,
                    bytes_done: None,
                    bytes_per_sec: None,
                }),
                None,
            )),
            "Checking out 90%"
        );
        assert_eq!(
            clone_status_line(&row(CloneStatus::Done, None, None)),
            "Added delta-api"
        );
        assert_eq!(
            clone_status_line(&row(CloneStatus::Failed, None, Some("No such repository."))),
            "No such repository."
        );
        assert_eq!(
            clone_status_line(&row(CloneStatus::Failed, None, None)),
            "The clone failed."
        );
    }

    /// Frame test, fake daemon handle: the clone menu row
    /// paints only with `projects.clone.v1`, opening reads
    /// the list, Clone sends start with folder/shallow/
    /// space, the settle clears the fields and paints the
    /// running card, the 1s tick re-reads, a refused retry
    /// names itself over the re-read list.
    #[test]
    fn clone_sheet_menu_start_poll_and_refusal_frames() {
        use rune::{Env, Runtime};
        use std::sync::mpsc::channel;

        let (events_tx, events_rx) = channel();
        let (commands_tx, commands_rx) = channel();
        let mut state = State {
            client: Some(crate::daemon::Handle {
                events: events_rx,
                commands: commands_tx,
            }),
            ..State::default()
        };
        state.rest.active_space = Some("sp-work".to_owned());
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut rt = Runtime::new(state, crate::view, (1280.0, 820.0), env);
        let mut tick = 0.0;
        let mut click = |rt: &mut Runtime<State>, key: &str| {
            tick += 0.5;
            let (x, y) = rt.find(key).expect("click target present");
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(tick);
        };
        rt.frame(0.0);
        click(&mut rt, "add-project");
        assert!(rt.find("add-clone").is_none(), "hidden without the feature");
        rt.state.features.local_features = vec!["projects.clone.v1".to_owned()];
        click(&mut rt, "add-project");
        click(&mut rt, "add-project");
        assert!(rt.find("add-clone").is_some(), "shown with the feature");
        click(&mut rt, "add-clone");
        assert!(rt.find("clone-project").is_some(), "sheet opens");
        let sent = commands_rx.try_recv().expect("list command sent");
        assert!(matches!(
            sent,
            crate::daemon::Command::Clone(call) if *call == CloneCall::List
        ));
        settle_clone(
            &mut rt.state,
            &CloneCall::List,
            Ok(CloneOutcome {
                clones: Vec::new(),
                error: None,
            }),
        );
        // Invalid address: Clone inert, nothing sent.
        if let Some(sheet) = &mut rt.state.projects_ui.clone_sheet {
            sheet.url = TextEdit::new("not an address");
        }
        submit_clone(&mut rt.state);
        assert!(commands_rx.try_recv().is_err());
        if let Some(sheet) = &mut rt.state.projects_ui.clone_sheet {
            sheet.url = TextEdit::new("https://github.com/acme/delta-api");
            sheet.folder = TextEdit::new("/home/grope/work/delta");
            sheet.shallow = true;
        }
        submit_clone(&mut rt.state);
        let sent = commands_rx.try_recv().expect("start command sent");
        let crate::daemon::Command::Clone(start) = sent else {
            unreachable!("expected Clone command");
        };
        assert_eq!(
            *start,
            CloneCall::Start {
                url: "https://github.com/acme/delta-api".to_owned(),
                folder: Some("/home/grope/work/delta".to_owned()),
                shallow: true,
                space_id: Some("sp-work".to_owned()),
            }
        );
        let running = CloneRow {
            id: "c1".to_owned(),
            name: "delta".to_owned(),
            path: "/home/grope/work/delta".to_owned(),
            shallow: true,
            status: CloneStatus::Cloning,
            progress: None,
            problem: None,
        };
        settle_clone(
            &mut rt.state,
            &start,
            Ok(CloneOutcome {
                clones: vec![running.clone()],
                error: None,
            }),
        );
        let sheet = rt.state.projects_ui.clone_sheet.as_ref().expect("sheet");
        assert!(sheet.url.text.is_empty(), "landed start clears fields");
        assert!(!sheet.busy && sheet.any_cloning());
        click(&mut rt, "clone-shallow");
        assert!(rt.find("clone-c1").is_some(), "running card paints");
        assert!(rt.find("clone-cancel-c1").is_some());
        // 1s poll re-reads while cloning, not before.
        assert!(clone_tick(&mut rt.state, 10.0));
        let sent = commands_rx.try_recv().expect("poll list sent");
        assert!(matches!(
            sent,
            crate::daemon::Command::Clone(call) if *call == CloneCall::List
        ));
        settle_clone(
            &mut rt.state,
            &CloneCall::List,
            Ok(CloneOutcome {
                clones: vec![CloneRow {
                    status: CloneStatus::Failed,
                    problem: Some("Network unreachable.".to_owned()),
                    ..running
                }],
                error: None,
            }),
        );
        assert!(!clone_tick(&mut rt.state, 20.0), "no poll once settled");
        // Retry keeps the clone's shallow pick; a refusal
        // names itself and the re-read list still lands.
        clone_card_action(
            &mut rt.state,
            CloneCall::Retry {
                clone_id: "c1".to_owned(),
                shallow: true,
            },
        );
        let sent = commands_rx.try_recv().expect("retry command sent");
        let crate::daemon::Command::Clone(retry) = sent else {
            unreachable!("expected Clone command");
        };
        settle_clone(
            &mut rt.state,
            &retry,
            Ok(CloneOutcome {
                clones: Vec::new(),
                error: Some("folder is not empty".to_owned()),
            }),
        );
        let sheet = rt.state.projects_ui.clone_sheet.as_ref().expect("sheet");
        assert_eq!(
            sheet.error.as_deref(),
            Some("Couldn\u{2019}t try the clone again: folder is not empty")
        );
        drop(events_tx);
    }
}
