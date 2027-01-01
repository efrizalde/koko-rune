//! Spoken results (v1 `9f61367` accessibility delta,
//! `docs/v1-9f61367-delta.md` slice 10): the exact sentence
//! a screen reader hears per surface, ported 1:1 from
//! v1's `*Spoken.ts` pure functions for the surfaces
//! koko-rune has — pickers, settings search, dock panes,
//! dialogs. The palette line already lives wired in
//! `rest.rs` (`palette_spoken` + `palette-announcer`).
//!
//! Live-region seam: Rune has one, contrary to the delta
//! doc's guess. `El::role("status")` maps to a polite live
//! region and `El::live_region(LiveRegion::Polite)` states
//! it explicitly (rune-el a11y roles catalog: `status` =
//! `LiveRegion::Polite`, `alert` = assertive); the
//! `accessibility` feature is in rune's defaults, so the
//! OS accessibility tree is live in the shipped build.
//! The palette announcer already rides it, and settings
//! search is wired here (`settings-announcer`), the
//! notes pane announcer in `dock.rs` (v1 `a29d4c6`
//! notesPaneSpoken + fixPopoverSpoken send store), the
//! artifacts pane announcer in `dock.rs`
//! (`artifacts-announcer`, r87), and
//! the Pals announcers below (v1 `a29d4c6`: AvatarPicker,
//! CreatePal, DeletePal, CreateGroup/DeleteGroup,
//! DescribePal). The rest
//! land tested and unwired: each surface adds the same
//! zero-size status element when its state is threaded
//! to the render, and the copy cannot drift meanwhile.
//! Silence is a value: empty string means the rows, a
//! spinner status, or an alert already speaks, exactly
//! as v1 decided per surface.

/// Trim, then end the line as a sentence (v1 `sentence`
/// helpers and the inline `/[.!?]$/` checks).
/// The zero-size polite live region every announcer
/// rides (v1 role status, aria-live polite, 1x1
/// invisible; zero-size here so panel geometry is the
/// refs' exactly, palette/settings precedent).
pub(crate) fn announcer(key: &str, line: String) -> rune::El {
    rune::el()
        .key(key.to_owned())
        .role("status")
        .live_region(rune::LiveRegion::Polite)
        .label(line)
        .size(0.0, 0.0)
        // Out of flow (v1 position absolute): a zero-size
        // child in a gapped row/col would still add its
        // gap and shift the refs' geometry.
        .absolute(0.0, 0.0)
}

fn sentence(line: &str) -> String {
    let trimmed = line.trim();
    if trimmed.ends_with(['.', '!', '?']) {
        trimmed.to_owned()
    } else {
        format!("{trimmed}.")
    }
}

/// Pick a line by priority, silence when none, sentence
/// punctuation ensured (v1 dialogs' shared tail).
fn spoken_line(line: &str) -> String {
    if line.is_empty() {
        String::new()
    } else {
        sentence(line)
    }
}

// ---- Pickers ------------------------------------------------

/// v1 `composer/modelPickerSpoken.ts`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ModelPicker<'a> {
    pub query: &'a str,
    pub favorites: bool,
    pub loading: bool,
    pub count: usize,
    pub total: usize,
    pub shown: usize,
    pub custom: bool,
    pub empty_text: &'a str,
}

pub(crate) fn model_picker_spoken(input: ModelPicker<'_>) -> String {
    if input.query.trim().is_empty() {
        return String::new();
    }
    if input.loading {
        return "Loading models.".to_owned();
    }
    if input.count == 0 && !input.custom {
        return input.empty_text.to_owned();
    }
    let noun = if input.favorites { "favorite" } else { "model" };
    let count = if input.count == 1 {
        format!("1 {noun}.")
    } else {
        format!("{} {noun}s.", input.count)
    };
    let capped = if !input.favorites && input.shown < input.total {
        format!(
            "Showing {} of {}. Add a word to narrow the list.",
            input.shown, input.total
        )
    } else {
        count
    };
    if input.custom {
        format!("{capped} Custom model ID available.")
    } else {
        capped
    }
}

/// v1 `kit/branchSpoken.ts` (composer tray + diff base).
#[derive(Debug, Clone, Copy)]
pub(crate) struct BranchSearch<'a> {
    pub query: &'a str,
    pub matches: usize,
    pub start: usize,
    pub shown: usize,
    pub empty_text: &'a str,
}

pub(crate) fn branch_spoken(input: BranchSearch<'_>) -> String {
    let query = input.query.trim();
    if query.is_empty() {
        return String::new();
    }
    if input.matches == 0 {
        return input.empty_text.to_owned();
    }
    let count = if input.matches == 1 {
        format!("1 branch matches \u{201c}{query}\u{201d}.")
    } else {
        format!("{} branches match \u{201c}{query}\u{201d}.", input.matches)
    };
    if input.shown < input.matches {
        format!(
            "{count} Showing {} to {}.",
            input.start + 1,
            input.start + input.shown
        )
    } else {
        count
    }
}

/// v1 `environment/branchChoicesSpoken.ts`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BranchChoices<'a> {
    pub query: &'a str,
    pub matches: usize,
    pub loaded: bool,
    pub failed: bool,
    pub can_create: bool,
}

pub(crate) fn branch_choices_spoken(input: BranchChoices<'_>) -> String {
    let query = input.query.trim();
    if query.is_empty() || input.failed {
        return String::new();
    }
    if !input.loaded {
        return "Loading branches.".to_owned();
    }
    let create = if input.can_create {
        format!(" You can create \u{201c}{query}\u{201d}.")
    } else {
        String::new()
    };
    if input.matches == 0 {
        return format!("No branches match \u{201c}{query}\u{201d}.{create}");
    }
    let count = if input.matches == 1 {
        format!("1 branch matches \u{201c}{query}\u{201d}.")
    } else {
        format!("{} branches match \u{201c}{query}\u{201d}.", input.matches)
    };
    format!("{count}{create}")
}

/// v1 `settings/selectSpoken.ts`.
pub(crate) fn select_spoken(query: &str, matches: usize) -> String {
    let q = query.trim();
    if q.is_empty() {
        return String::new();
    }
    if matches == 0 {
        return format!("No options match \u{201c}{q}\u{201d}.");
    }
    if matches == 1 {
        format!("1 option matches \u{201c}{q}\u{201d}.")
    } else {
        format!("{matches} options match \u{201c}{q}\u{201d}.")
    }
}

/// Theme variant on screen (v1 `'dark' | 'light'`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ThemeVariant {
    Dark,
    Light,
}

/// v1 `settings/themePickerSpoken.ts`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ThemePicker<'a> {
    pub category: &'a str,
    pub variant: ThemeVariant,
    pub count: usize,
    pub empty_text: &'a str,
}

pub(crate) fn theme_picker_spoken(input: ThemePicker<'_>) -> String {
    if input.category == "all" {
        return String::new();
    }
    if input.count == 0 {
        return input.empty_text.to_owned();
    }
    let variant = match input.variant {
        ThemeVariant::Dark => "dark",
        ThemeVariant::Light => "light",
    };
    if input.count == 1 {
        format!("1 {variant} theme.")
    } else {
        format!("{} {variant} themes.", input.count)
    }
}

// ---- Settings search ----------------------------------------

/// v1 `settings/settingsSpoken.ts`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SettingsSearch<'a> {
    pub query: &'a str,
    pub results: usize,
    pub empty_text: &'a str,
}

pub(crate) fn settings_spoken(state: SettingsSearch<'_>) -> String {
    if state.query.trim().is_empty() {
        return String::new();
    }
    if state.results == 0 {
        return state.empty_text.to_owned();
    }
    if state.results == 1 {
        "1 result.".to_owned()
    } else {
        format!("{} results.", state.results)
    }
}

// ---- Dock panes ---------------------------------------------

/// Shared empty-state copy (v1 `dock/activitySpoken.ts`).
pub(crate) const NO_BACKGROUND_WORK: &str = "No background work";
pub(crate) const NO_BACKGROUND_WORK_DETAIL: &str =
    "Agents and processes started by this thread appear here.";

/// v1 `dock/activitySpoken.ts`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ActivityPane {
    pub loaded: bool,
    pub failed: bool,
    pub active: usize,
    pub recent: usize,
}

pub(crate) fn activity_spoken(input: ActivityPane) -> String {
    if !input.loaded {
        return "Loading background work.".to_owned();
    }
    let total = input.active + input.recent;
    if total == 0 {
        return if input.failed {
            String::new()
        } else {
            format!("{NO_BACKGROUND_WORK}. {NO_BACKGROUND_WORK_DETAIL}")
        };
    }
    let mut parts = Vec::new();
    if input.active > 0 {
        parts.push(format!("{} active", input.active));
    }
    if input.recent > 0 {
        parts.push(format!("{} recent", input.recent));
    }
    let noun = if total == 1 { "task" } else { "tasks" };
    format!("{total} background {noun}. {}.", parts.join(", "))
}

/// Shared empty/offline copy (v1 `dock/agentsSpoken.ts`).
pub(crate) const AGENTS_OFFLINE_TITLE: &str = "Machine offline";
pub(crate) const AGENTS_OFFLINE_BODY: &str = "Reconnect to see related threads.";
pub(crate) const AGENTS_EMPTY_TITLE: &str = "No related threads yet";
pub(crate) const AGENTS_EMPTY_BODY: &str = "Fork this thread or ask the agent to delegate work.";

/// v1 `AgentsSpokenState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AgentsState {
    Offline,
    Loading,
    Failed,
    Empty,
    Ready,
}

/// Related-thread counts by kind (v1 `agentsSpoken`).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct AgentsCounts {
    pub ancestors: usize,
    pub branches: usize,
    pub compare: usize,
    pub agents: usize,
    pub workflow_tasks: usize,
}

pub(crate) fn agents_spoken(state: AgentsState, counts: AgentsCounts) -> String {
    match state {
        AgentsState::Offline => {
            return format!("{AGENTS_OFFLINE_TITLE}. {AGENTS_OFFLINE_BODY}");
        }
        AgentsState::Loading => return "Loading related threads.".to_owned(),
        AgentsState::Failed => return String::new(),
        AgentsState::Empty => {
            return format!("{AGENTS_EMPTY_TITLE}. {AGENTS_EMPTY_BODY}");
        }
        AgentsState::Ready => {}
    }
    let kinds = [
        (counts.ancestors, "ancestor", "ancestors"),
        (counts.branches, "branch", "branches"),
        (counts.compare, "compare thread", "compare threads"),
        (counts.agents, "agent", "agents"),
        (counts.workflow_tasks, "workflow task", "workflow tasks"),
    ];
    let parts: Vec<String> = kinds
        .iter()
        .filter(|(count, _, _)| *count > 0)
        .map(|(count, one, many)| format!("{count} {}", if *count == 1 { one } else { many }))
        .collect();
    if parts.is_empty() {
        format!("{AGENTS_EMPTY_TITLE}. {AGENTS_EMPTY_BODY}")
    } else {
        format!("Related threads ready. {}.", parts.join(", "))
    }
}

/// v1 `dock/artifactsSpoken.ts`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ArtifactsPane<'a> {
    pub loaded: bool,
    pub loading: bool,
    pub shown: usize,
    pub earlier: bool,
    pub failed: bool,
    pub empty_text: &'a str,
}

pub(crate) fn artifacts_spoken(input: ArtifactsPane<'_>) -> String {
    if !input.loaded {
        return String::new();
    }
    if input.loading {
        return if input.shown > 0 {
            "Loading artifacts.".to_owned()
        } else {
            String::new()
        };
    }
    if input.shown == 0 {
        return if input.failed {
            String::new()
        } else {
            input.empty_text.to_owned()
        };
    }
    let noun = if input.shown == 1 {
        "artifact"
    } else {
        "artifacts"
    };
    let count = format!("{} {noun} shown.", input.shown);
    if input.earlier {
        format!("{count} Earlier artifacts are available.")
    } else {
        count
    }
}

/// v1 `dock/diffFilesSpoken.ts` (Changes file filters).
#[derive(Debug, Clone, Copy)]
pub(crate) struct DiffFiles<'a> {
    pub ready: bool,
    pub shown: usize,
    pub total: usize,
    pub repository: Option<&'a str>,
    pub path_filtering: bool,
}

pub(crate) fn diff_files_spoken(input: DiffFiles<'_>) -> String {
    if !input.ready || (input.repository.is_none() && !input.path_filtering) {
        return String::new();
    }
    // v1 `repository.split('/').pop()`: last path segment.
    let repo = input.repository.map_or(String::new(), |repository| {
        let name = repository.rsplit('/').next().unwrap_or(repository);
        format!(" in {name}")
    });
    format!("{} of {} files shown{repo}.", input.shown, input.total)
}

/// v1 `dock/linkedItemsSpoken.ts`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LinkedItems<'a> {
    pub query: &'a str,
    pub noun: &'a str,
    pub results: usize,
    pub loaded: bool,
    pub failed: bool,
    pub more: bool,
    pub empty_text: &'a str,
}

pub(crate) fn linked_items_spoken(state: LinkedItems<'_>) -> String {
    if state.query.trim().is_empty() || !state.loaded || state.failed {
        return String::new();
    }
    if state.results == 0 {
        return state.empty_text.to_owned();
    }
    let singular = if state.noun == "issues" {
        "issue"
    } else {
        "pull request"
    };
    let count = format!(
        "{} {}.",
        state.results,
        if state.results == 1 {
            singular
        } else {
            state.noun
        }
    );
    if state.more {
        format!("{count} More available.")
    } else {
        count
    }
}

/// Map section counts (v1 `MapCounts`).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct MapCounts {
    pub layout: usize,
    pub commands: usize,
    pub busy: usize,
    pub removed: usize,
}

/// v1 `dock/mapSpoken.ts`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct MapPane<'a> {
    pub loading: bool,
    pub counts: Option<MapCounts>,
    pub empty_text: &'a str,
}

pub(crate) fn map_spoken(input: MapPane<'_>) -> String {
    let Some(counts) = input.counts else {
        return String::new();
    };
    if input.loading {
        return "Rebuilding map.".to_owned();
    }
    let mut parts = Vec::new();
    if counts.layout > 0 {
        let noun = if counts.layout == 1 { "area" } else { "areas" };
        parts.push(format!("{} layout {noun}", counts.layout));
    }
    if counts.commands > 0 {
        let noun = if counts.commands == 1 {
            "command"
        } else {
            "commands"
        };
        parts.push(format!("{} {noun}", counts.commands));
    }
    if counts.busy > 0 {
        let noun = if counts.busy == 1 { "area" } else { "areas" };
        parts.push(format!("{} busy {noun}", counts.busy));
    }
    if counts.removed > 0 {
        parts.push(format!("{} removed or renamed", counts.removed));
    }
    if parts.is_empty() {
        input.empty_text.to_owned()
    } else {
        format!("Project map ready. {}.", parts.join(", "))
    }
}

/// v1 `dock/projectPaneSpoken.ts`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ProjectPane {
    pub loaded: bool,
    pub failed: bool,
    pub brief: bool,
    pub setup: bool,
    pub memory: usize,
}

pub(crate) fn project_pane_spoken(input: ProjectPane) -> String {
    if !input.loaded {
        return if input.failed {
            String::new()
        } else {
            "Loading project notes.".to_owned()
        };
    }
    let notes = if input.memory == 1 {
        "1 memory note".to_owned()
    } else {
        format!("{} memory notes", input.memory)
    };
    format!(
        "Project notes ready. {}, {}, {notes}.",
        if input.brief {
            "Brief saved"
        } else {
            "No brief"
        },
        if input.setup {
            "setup note saved"
        } else {
            "no setup note"
        },
    )
}

/// Shared empty line (v1 `dock/reviewSpoken.ts`).
pub(crate) const NO_LINKED_PULL_REQUEST: &str = "No pull request is linked to this branch.";

/// Linked pull request (v1 `reviewSpoken`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct LinkedPull<'a> {
    pub number: u64,
    pub title: &'a str,
}

/// v1 `dock/reviewSpoken.ts`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ReviewPane<'a> {
    pub loaded: bool,
    pub failed: bool,
    pub linked: Option<LinkedPull<'a>>,
}

pub(crate) fn review_spoken(input: ReviewPane<'_>) -> String {
    if !input.loaded || input.failed {
        return String::new();
    }
    let Some(linked) = input.linked else {
        return NO_LINKED_PULL_REQUEST.to_owned();
    };
    let title = linked.title.trim();
    if title.is_empty() {
        format!("Pull request {} linked.", linked.number)
    } else {
        format!("Pull request {} linked. {title}", linked.number)
    }
}

/// Shared empty-state copy (v1 `dock/tasksPaneSpoken.ts`).
pub(crate) const TASKS_EMPTY_TITLE: &str = "No open tasks";
pub(crate) const TASKS_EMPTY_BODY: &str = "Tasks for this project appear here.";

/// v1 `dock/tasksPaneSpoken.ts`; sections are
/// `(label, count)` in on-screen order.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TasksPane<'a> {
    pub loaded: bool,
    pub failed: bool,
    pub total: usize,
    pub shown: usize,
    pub sections: &'a [(&'a str, usize)],
}

pub(crate) fn tasks_pane_spoken(input: TasksPane<'_>) -> String {
    if !input.loaded {
        return String::new();
    }
    if input.failed && input.total == 0 {
        return String::new();
    }
    if input.total == 0 {
        return format!("{TASKS_EMPTY_TITLE}. {TASKS_EMPTY_BODY}");
    }
    let open = if input.shown < input.total {
        format!("{} of {} open tasks shown", input.shown, input.total)
    } else if input.total == 1 {
        "1 open task".to_owned()
    } else {
        format!("{} open tasks", input.total)
    };
    let sections: Vec<String> = input
        .sections
        .iter()
        .filter(|(_, count)| *count > 0)
        .map(|(label, count)| format!("{count} {label}"))
        .collect();
    if sections.is_empty() {
        format!("Tasks ready. {open}.")
    } else {
        format!("Tasks ready. {open}. {}.", sections.join(", "))
    }
}

// ---- Dialogs ------------------------------------------------

/// v1 `dialogs/addSecretSpoken.ts`. The secret value
/// itself never speaks.
#[derive(Debug, Clone, Copy)]
pub(crate) struct AddSecret<'a> {
    pub error: &'a str,
    pub busy: bool,
    pub saving_name: &'a str,
    pub invalid_name: bool,
    pub message: Option<&'a str>,
}

pub(crate) fn add_secret_spoken(input: AddSecret<'_>) -> String {
    let line = if !input.error.trim().is_empty() {
        input.error.trim().to_owned()
    } else if input.busy {
        format!("Saving {}.", input.saving_name)
    } else if input.invalid_name {
        "Use capital letters, digits and underscores, and do not start with a digit.".to_owned()
    } else {
        input.message.unwrap_or("").trim().to_owned()
    };
    spoken_line(&line)
}

/// v1 `ExportThreadState`.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ExportThread<'a> {
    Preparing,
    Failed,
    Ready {
        file_name: &'a str,
        summary: &'a str,
    },
    Saving {
        file_name: &'a str,
    },
}

/// v1 `dialogs/exportThreadSpoken.ts`.
pub(crate) fn export_thread_spoken(input: ExportThread<'_>) -> String {
    match input {
        ExportThread::Failed => String::new(),
        ExportThread::Preparing => "Preparing export.".to_owned(),
        ExportThread::Saving { file_name } => format!("Saving {file_name}."),
        ExportThread::Ready { file_name, summary } => {
            format!("Export ready. {file_name}. {summary}.")
        }
    }
}

/// One folder listing (v1 folders browser / project
/// picker `listing`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct FolderListing<'a> {
    pub path: &'a str,
    pub count: usize,
    pub has_more: bool,
}

/// Shared visible wording (v1 `foldersBrowserSpoken.ts`).
pub(crate) const FOLDERS_BROWSER_EMPTY: &str = "No folders here.";
pub(crate) const FOLDERS_BROWSER_TRUNCATED: &str =
    "Showing the first 1,000 folders. Type a path to go further.";

/// v1 `dialogs/foldersBrowserSpoken.ts`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FoldersBrowser<'a> {
    pub loading: bool,
    pub failed: bool,
    pub listing: Option<FolderListing<'a>>,
}

pub(crate) fn folders_browser_spoken(input: FoldersBrowser<'_>) -> String {
    if input.failed {
        return String::new();
    }
    let Some(listing) = input.listing else {
        return String::new();
    };
    if input.loading {
        return "Loading folders.".to_owned();
    }
    let line = if listing.count == 0 {
        format!("{FOLDERS_BROWSER_EMPTY} In {}.", listing.path)
    } else {
        let noun = if listing.count == 1 {
            "folder"
        } else {
            "folders"
        };
        format!("{} {noun} in {}.", listing.count, listing.path)
    };
    if listing.has_more {
        format!("{line} {FOLDERS_BROWSER_TRUNCATED}")
    } else {
        line
    }
}

/// v1 `dialogs/foldersSpoken.ts`. A running action speaks
/// as pinned at press, word for word.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Folders<'a> {
    pub action: Option<&'a str>,
    pub blocker: Option<&'a str>,
}

pub(crate) fn folders_spoken(input: Folders<'_>) -> String {
    if let Some(action) = input.action.filter(|action| !action.is_empty()) {
        return action.to_owned();
    }
    match input.blocker.map(str::trim) {
        Some(blocker) if !blocker.is_empty() => sentence(blocker),
        _ => String::new(),
    }
}

/// v1 `GoalAction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GoalAction {
    Save,
    Pause,
    Resume,
    Clear,
}

/// v1 `dialogs/goalSpoken.ts`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Goal<'a> {
    pub error: &'a str,
    pub action: Option<GoalAction>,
    pub over: bool,
    pub loading: bool,
}

pub(crate) fn goal_spoken(input: Goal<'_>) -> String {
    let line = if !input.error.trim().is_empty() {
        input.error.trim().to_owned()
    } else {
        match input.action {
            Some(GoalAction::Save) => "Saving the goal.".to_owned(),
            Some(GoalAction::Pause) => "Pausing the goal.".to_owned(),
            Some(GoalAction::Resume) => "Resuming the goal.".to_owned(),
            Some(GoalAction::Clear) => "Clearing the goal.".to_owned(),
            None if input.over => "Goal is too long. Shorten it to save.".to_owned(),
            None if input.loading => "Loading the goal.".to_owned(),
            None => String::new(),
        }
    };
    spoken_line(&line)
}

/// v1 `dialogs/groupProjectSpoken.ts`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct GroupProject<'a> {
    pub busy_name: &'a str,
    pub error: &'a str,
    pub add_error: &'a str,
    pub scanning: &'a str,
    pub settled: &'a str,
}

pub(crate) fn group_project_spoken(input: GroupProject<'_>) -> String {
    let line = if !input.busy_name.trim().is_empty() {
        format!("Adding {}", input.busy_name.trim())
    } else if !input.error.trim().is_empty() {
        input.error.trim().to_owned()
    } else if !input.add_error.trim().is_empty() {
        input.add_error.trim().to_owned()
    } else if !input.scanning.trim().is_empty() {
        input.scanning.trim().to_owned()
    } else {
        input.settled.trim().to_owned()
    };
    // v1 strips one trailing ellipsis before sentencing.
    let clean = line.strip_suffix('\u{2026}').unwrap_or(&line);
    spoken_line(clean)
}

/// v1 `dialogs/newProjectSpoken.ts`.
pub(crate) fn new_project_spoken(creating: Option<&str>) -> String {
    match creating.filter(|name| !name.is_empty()) {
        Some(name) => format!("Creating the {name} project."),
        None => String::new(),
    }
}

/// Shared visible wording (v1 `projectPickerSpoken.ts`).
pub(crate) const PROJECT_PICKER_EMPTY: &str =
    "No subfolders. Add this folder as a project, or enter another path.";
pub(crate) const PROJECT_PICKER_TRUNCATED: &str =
    "Showing the first 1,000 folders. Enter a path to open another folder.";

/// v1 `dialogs/projectPickerSpoken.ts`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ProjectPicker<'a> {
    pub busy: bool,
    pub failed: bool,
    pub listing: Option<FolderListing<'a>>,
}

pub(crate) fn project_picker_spoken(input: ProjectPicker<'_>) -> String {
    if input.busy || input.failed {
        return String::new();
    }
    let Some(listing) = input.listing else {
        return String::new();
    };
    let line = if listing.count == 0 {
        PROJECT_PICKER_EMPTY.to_owned()
    } else {
        let noun = if listing.count == 1 {
            "subfolder"
        } else {
            "subfolders"
        };
        format!("{} {noun} in {}.", listing.count, listing.path)
    };
    if listing.has_more {
        format!("{line} {PROJECT_PICKER_TRUNCATED}")
    } else {
        line
    }
}

/// v1 `ReportProblemAction`.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ReportProblem<'a> {
    Staged { name: &'a str, count: usize },
    Removed { name: &'a str, count: usize },
    Diagnostics { count: usize },
    DiagnosticsAdded,
}

/// v1 `dialogs/reportProblemSpoken.ts`.
pub(crate) fn report_problem_spoken(action: Option<ReportProblem<'_>>) -> String {
    match action {
        None => String::new(),
        Some(ReportProblem::DiagnosticsAdded) => {
            "Unrecognized provider events added to the report.".to_owned()
        }
        Some(ReportProblem::Diagnostics { count: 1 }) => {
            "1 unrecognized provider event can be added to the report.".to_owned()
        }
        Some(ReportProblem::Diagnostics { count }) => {
            format!("{count} unrecognized provider events can be added to the report.")
        }
        Some(ReportProblem::Staged { name, count }) => {
            format!("{name} staged. {}", staged_line(count))
        }
        Some(ReportProblem::Removed { name, count }) => {
            format!("{name} removed. {}", staged_line(count))
        }
    }
}

fn staged_line(count: usize) -> String {
    match count {
        0 => "No screenshots staged.".to_owned(),
        1 => "1 screenshot staged.".to_owned(),
        _ => format!("{count} screenshots staged."),
    }
}

/// v1 `RepositoriesAction`.
#[derive(Debug, Clone, Copy)]
pub(crate) enum RepositoriesAction<'a> {
    Retrying,
    Creating,
    Cancelling { name: &'a str },
    Dismissing { name: &'a str },
    Adding { count: usize },
}

/// v1 `dialogs/repositoriesSpoken.ts` (dialog).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Repositories<'a> {
    pub error: &'a str,
    pub action: Option<RepositoriesAction<'a>>,
    pub removed_line: &'a str,
    pub broken_line: &'a str,
}

pub(crate) fn repositories_spoken(state: Repositories<'_>) -> String {
    if !state.error.trim().is_empty() {
        return sentence(state.error);
    }
    match state.action {
        Some(RepositoriesAction::Retrying) => {
            return "Trying again to add the repositories.".to_owned();
        }
        Some(RepositoriesAction::Cancelling { name }) => {
            return format!("Cancelling the clone of {name}.");
        }
        Some(RepositoriesAction::Dismissing { name }) => {
            return format!("Dismissing the failure for {name}.");
        }
        Some(RepositoriesAction::Creating) => {
            return "Creating the instruction files.".to_owned();
        }
        Some(RepositoriesAction::Adding { count: 1 }) => {
            return "Adding 1 repository.".to_owned();
        }
        Some(RepositoriesAction::Adding { count }) => {
            return format!("Adding {count} repositories.");
        }
        None => {}
    }
    if !state.removed_line.is_empty() {
        return sentence(state.removed_line);
    }
    if !state.broken_line.is_empty() {
        return sentence(state.broken_line);
    }
    String::new()
}

/// v1 `addRepositoriesSpoken` (add sheet).
#[derive(Debug, Clone, Copy)]
pub(crate) struct AddRepositories<'a> {
    pub error: &'a str,
    pub action: Option<RepositoriesAction<'a>>,
    pub loading: bool,
    pub settled_line: &'a str,
}

pub(crate) fn add_repositories_spoken(state: AddRepositories<'_>) -> String {
    if !state.error.trim().is_empty() || state.action.is_some() {
        return repositories_spoken(Repositories {
            error: state.error,
            action: state.action,
            removed_line: "",
            broken_line: "",
        });
    }
    if state.loading {
        return "Looking for repositories.".to_owned();
    }
    if state.settled_line.is_empty() {
        String::new()
    } else {
        sentence(state.settled_line)
    }
}

/// v1 `SnoozeAction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SnoozeAction {
    Snooze,
    Wake,
}

/// v1 `dialogs/snoozeSpoken.ts`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Snooze<'a> {
    pub error: &'a str,
    pub action: Option<SnoozeAction>,
}

pub(crate) fn snooze_spoken(input: Snooze<'_>) -> String {
    let line = if !input.error.trim().is_empty() {
        input.error.trim().to_owned()
    } else {
        match input.action {
            Some(SnoozeAction::Snooze) => "Snoozing the thread.".to_owned(),
            Some(SnoozeAction::Wake) => "Waking the thread.".to_owned(),
            None => String::new(),
        }
    };
    spoken_line(&line)
}

/// v1 `WorktreeCleanupInspection`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct WorktreeInspection<'a> {
    pub exists: bool,
    pub clean: bool,
    pub merged: bool,
    pub blockers: &'a [&'a str],
    pub ignored_files: usize,
}

/// v1 `dialogs/worktreeCleanupSpoken.ts`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct WorktreeCleanup<'a> {
    pub busy: bool,
    pub failed: bool,
    pub inspection: Option<WorktreeInspection<'a>>,
}

pub(crate) fn worktree_cleanup_spoken(input: WorktreeCleanup<'_>) -> String {
    if input.busy {
        return "Removing the worktree.".to_owned();
    }
    if input.failed {
        return String::new();
    }
    let Some(inspection) = input.inspection else {
        return String::new();
    };
    if !inspection.exists {
        return "Worktree removed. The folder is removed. Your conversation and source recovery ref remain available."
            .to_owned();
    }
    let mut lines = vec![
        if inspection.clean {
            "Source is clean.".to_owned()
        } else {
            "Source has changes.".to_owned()
        },
        if inspection.merged {
            "The branch is merged into the project checkout.".to_owned()
        } else {
            "The branch has commits that are not merged into the project checkout.".to_owned()
        },
    ];
    // v1 blockers also end on an ellipsis without a period.
    lines.extend(inspection.blockers.iter().map(|blocker| {
        let trimmed = blocker.trim();
        if trimmed.ends_with(['.', '!', '?', '\u{2026}']) {
            trimmed.to_owned()
        } else {
            format!("{trimmed}.")
        }
    }));
    if inspection.ignored_files > 0 {
        lines.push(format!(
            "{} ignored files remain. Move deliverables or remove build output before continuing.",
            inspection.ignored_files
        ));
    }
    lines.join(" ")
}

// ---- Notes dock pane (v1 a29d4c6 notesPaneSpoken.ts) ----

/// One spoken notes section: every note in it, and the
/// rows the dock shows after its caps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NotesPaneSection<'a> {
    pub label: &'a str,
    pub count: usize,
    pub shown: usize,
}

/// One notes category before the shown-row cap is applied.
#[derive(Debug, Clone, Copy)]
pub(crate) struct NotesPaneGroup<'a> {
    pub key: &'a str,
    pub label: &'a str,
    pub count: usize,
}

/// Spoken sections from every note, shown rows from the
/// capped list. A category entirely past the cap still
/// names its count with zero shown. Uncategorized notes
/// alone keep the Recent label (v1 `notesPaneSpokenSections`).
pub(crate) fn notes_pane_spoken_sections<'a>(
    pinned: (usize, usize),
    all: &[NotesPaneGroup<'a>],
    shown: &[(&str, usize)],
) -> Vec<NotesPaneSection<'a>> {
    let recent_only = all.len() == 1 && all.first().is_some_and(|group| group.key == "other");
    let mut sections = vec![NotesPaneSection {
        label: "Pinned",
        count: pinned.0,
        shown: pinned.1,
    }];
    sections.extend(all.iter().map(|group| {
        NotesPaneSection {
            label: if recent_only { "Recent" } else { group.label },
            count: group.count,
            shown: shown
                .iter()
                .find(|(key, _)| *key == group.key)
                .map_or(0, |(_, count)| *count),
        }
    }));
    sections
}

/// Refill identity for one settled line: thread identity
/// (machine plus thread in v1; thread ids are unique per
/// machine only) joined to the line, so switching threads
/// re-announces even when scope and counts match.
pub(crate) fn notes_pane_spoken_key(thread_identity: &str, spoken: &str) -> String {
    format!("{thread_identity}\0{spoken}")
}

/// Notes pane spoken inputs (v1 `notesPaneSpoken` args).
#[derive(Debug, Clone, Copy)]
pub(crate) struct NotesPane<'a> {
    pub loaded: bool,
    pub failed: bool,
    pub scope: &'a str,
    pub sections: &'a [NotesPaneSection<'a>],
}

/// Spoken summary for the Notes dock pane: loading stays
/// silent beside the Working row, a failed load with no
/// rows beside its alert; settled rows speak counts by
/// section.
pub(crate) fn notes_pane_spoken(input: NotesPane<'_>) -> String {
    let NotesPane {
        loaded,
        failed,
        scope,
        sections,
    } = input;
    if !loaded {
        return String::new();
    }
    let total: usize = sections.iter().map(|section| section.count).sum();
    if total == 0 {
        return if failed {
            String::new()
        } else {
            format!("No other notes for {scope}.")
        };
    }
    let shown: usize = sections.iter().map(|section| section.shown).sum();
    let parts: Vec<String> = sections
        .iter()
        .filter(|section| section.count > 0)
        .map(|section| format!("{} {}", section.label, section.count))
        .collect();
    let capped = if shown < total {
        format!(" Showing {shown} of {total}.")
    } else {
        String::new()
    };
    let noun = if total == 1 { "note" } else { "notes" };
    format!(
        "{total} other {noun} for {scope}.{capped} {}.",
        parts.join(", ")
    )
}

// ---- Fix with agent popover (v1 a29d4c6 fixPopoverSpoken.ts) ----

/// Fix popover spoken inputs (v1 `fixPopoverSpoken` state).
#[derive(Debug, Clone, Copy)]
pub(crate) struct FixPopover<'a> {
    pub sending: Option<&'a str>,
    pub error: Option<&'a str>,
    pub blocked: bool,
}

/// What a screen reader hears from the Fix popover:
/// failure wins word for word, then the pinned sending
/// line, then the blocked line; idle stays silent.
pub(crate) fn fix_popover_spoken(input: FixPopover<'_>) -> String {
    let line = input.error.or(input.sending).unwrap_or(if input.blocked {
        "That conversation is busy. Choose another or wait for it to finish."
    } else {
        ""
    });
    spoken_line(line)
}

/// Send identity keyed by canonical repository, run, and
/// job, so member repositories with the same run/job ids
/// stay independent (v1 JSON tuple, kept verbatim).
pub(crate) fn fix_popover_send_identity(repo: &str, run_id: u64, job_id: u64) -> String {
    serde_json::json!([repo, run_id, job_id]).to_string()
}

/// In-flight Fix send state (v1 `FixPopoverSendState`).
/// A send outlives the popover that started it: switching
/// job/run/project unmounts it, switching back remounts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct FixPopoverSend {
    pub busy: bool,
    pub sending: Option<String>,
    pub error: Option<String>,
    pub choice: Option<String>,
    pub owner: Option<String>,
    /// Mounted popover instances, mount order (v1 Set).
    pub mounted: Vec<String>,
    pub completed_thread_id: Option<String>,
    pub apply_to: Option<String>,
    pub error_speaker: Option<String>,
}

/// The send store, keyed by identity (v1 module map;
/// held by the caller here, no global). Listeners are
/// the render loop's job in this shell.
#[derive(Debug, Default)]
pub(crate) struct FixPopoverSends {
    sends: std::collections::HashMap<String, FixPopoverSend>,
}

impl FixPopoverSends {
    pub(crate) fn get(&self, identity: &str) -> FixPopoverSend {
        self.sends.get(identity).cloned().unwrap_or_default()
    }

    pub(crate) fn mount(&mut self, identity: &str, instance: &str) {
        let state = self.sends.entry(identity.to_owned()).or_default();
        if !state.mounted.iter().any(|mounted| mounted == instance) {
            state.mounted.push(instance.to_owned());
        }
    }

    pub(crate) fn unmount(&mut self, identity: &str, instance: &str) {
        let Some(state) = self.sends.get_mut(identity) else {
            return;
        };
        if !state.mounted.iter().any(|mounted| mounted == instance) {
            return;
        }
        state.mounted.retain(|mounted| mounted != instance);
        let remaining = state.mounted.first().cloned();
        // Ownership follows a popover still mounted, or the
        // remaining one could show a failure it can never
        // speak / a success it can never claim.
        if state.apply_to.as_deref() == Some(instance) {
            state.apply_to = remaining.clone();
        }
        if state.error_speaker.as_deref() == Some(instance) {
            state.error_speaker = remaining;
        }
        // A pending send survives with nobody mounted; a
        // settled failure or unclaimed success is dropped
        // once the last popover that could show it leaves.
        if state.mounted.is_empty() && !state.busy {
            self.sends.remove(identity);
        }
    }

    pub(crate) fn begin(
        &mut self,
        identity: &str,
        instance: &str,
        sending: &str,
        choice: &str,
    ) -> bool {
        let state = self.sends.entry(identity.to_owned()).or_default();
        if state.busy {
            return false;
        }
        state.busy = true;
        state.sending = Some(sending.to_owned());
        state.error = None;
        state.choice = Some(choice.to_owned());
        state.owner = Some(instance.to_owned());
        state.completed_thread_id = None;
        state.apply_to = None;
        state.error_speaker = None;
        true
    }

    pub(crate) fn settle(&mut self, identity: &str, thread_id: &str) {
        let Some(state) = self.sends.get_mut(identity) else {
            return;
        };
        if !state.busy {
            return;
        }
        if state.mounted.is_empty() {
            // Settled while nobody is looking: no yank.
            self.sends.remove(identity);
            return;
        }
        let apply_to = match &state.owner {
            Some(owner) if state.mounted.contains(owner) => Some(owner.clone()),
            _ => state.mounted.first().cloned(),
        };
        state.busy = false;
        state.sending = None;
        state.completed_thread_id = Some(thread_id.to_owned());
        state.apply_to = apply_to;
    }

    pub(crate) fn fail(&mut self, identity: &str, error: &str) {
        let Some(state) = self.sends.get_mut(identity) else {
            return;
        };
        if !state.busy {
            return;
        }
        let speaker = match &state.owner {
            Some(owner) if state.mounted.contains(owner) => Some(owner.clone()),
            _ => state.mounted.first().cloned(),
        };
        state.busy = false;
        state.sending = None;
        state.error = Some(error.to_owned());
        state.owner = None;
        state.error_speaker = speaker;
    }

    /// Only the popover mounted when the send settled may
    /// claim the success, and only once.
    pub(crate) fn claim(&mut self, identity: &str, instance: &str) -> Option<String> {
        let state = self.sends.get_mut(identity)?;
        if state.completed_thread_id.is_none() || state.apply_to.as_deref() != Some(instance) {
            return None;
        }
        let claimed = state.completed_thread_id.take();
        let mounted = std::mem::take(&mut state.mounted);
        *state = FixPopoverSend {
            mounted,
            ..FixPopoverSend::default()
        };
        claimed
    }

    /// A failure that settled while away gets its speaker
    /// on return, so the announcer transitions to it.
    pub(crate) fn claim_error_speaker(&mut self, identity: &str, instance: &str) {
        let Some(state) = self.sends.get_mut(identity) else {
            return;
        };
        if state.error.is_none() || !state.mounted.iter().any(|mounted| mounted == instance) {
            return;
        }
        if let Some(speaker) = &state.error_speaker
            && state.mounted.contains(speaker)
        {
            return;
        }
        state.error_speaker = Some(instance.to_owned());
    }

    pub(crate) fn clear_error(&mut self, identity: &str) {
        if let Some(state) = self.sends.get_mut(identity)
            && state.error.is_some()
            && !state.busy
        {
            state.error = None;
            state.error_speaker = None;
        }
    }
}

// ---- Pals (v1 a29d4c6) -------------------------------------

/// v1 `pals/avatarPickerSpoken.ts` identity: a result
/// belongs to the avatar identity epoch that started the
/// read, so an external change cannot leave a stale line
/// behind, even when the shown identity returns to its
/// starting value (A to B to A stays stale).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AvatarPickerIdentity {
    pub value: String,
    pub epoch: u64,
}

pub(crate) fn advance_avatar_picker_identity(
    current: AvatarPickerIdentity,
    value: &str,
) -> AvatarPickerIdentity {
    if current.value == value {
        current
    } else {
        AvatarPickerIdentity {
            value: value.to_owned(),
            epoch: current.epoch + 1,
        }
    }
}

/// v1 `avatarPickerIdentityKey`: `JSON.stringify([epoch,
/// value])`, verbatim.
pub(crate) fn avatar_picker_identity_key(identity: &AvatarPickerIdentity) -> String {
    serde_json::to_string(&(identity.epoch, &identity.value))
        .unwrap_or_else(|_| format!("[{},\"\"]", identity.epoch))
}

/// v1 `AvatarPickerResult`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AvatarPickerResult {
    pub error: Option<AvatarPickerError>,
    pub picked: Option<AvatarPickerPicked>,
}

/// The failure half of v1 `AvatarPickerResult`, pinned
/// to the identity key that started the read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AvatarPickerError {
    pub message: String,
    pub identity: String,
}

/// The picked half of v1 `AvatarPickerResult`, pinned
/// to the preview it produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AvatarPickerPicked {
    pub name: String,
    pub preview: String,
}

/// What of a result is still current (v1
/// `avatarPickerCurrentResult` return).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AvatarPickerCurrent {
    pub error: String,
    pub picked_name: Option<String>,
}

pub(crate) fn avatar_picker_current_result(
    result: &AvatarPickerResult,
    identity: &str,
    image: Option<&str>,
) -> AvatarPickerCurrent {
    AvatarPickerCurrent {
        error: match &result.error {
            Some(error) if error.identity == identity => error.message.clone(),
            _ => String::new(),
        },
        picked_name: match &result.picked {
            Some(picked) if image == Some(picked.preview.as_str()) => Some(picked.name.clone()),
            _ => None,
        },
    }
}

/// v1 `avatarPickerSpoken` input.
#[derive(Debug, Clone, Copy)]
pub(crate) struct AvatarPicker<'a> {
    pub busy: bool,
    pub error: &'a str,
    pub picked_name: Option<&'a str>,
}

pub(crate) fn avatar_picker_spoken(state: AvatarPicker<'_>) -> String {
    if !state.error.is_empty() {
        return state.error.to_owned();
    }
    if state.busy {
        return "Reading avatar image.".to_owned();
    }
    if let Some(name) = state.picked_name.filter(|name| !name.is_empty()) {
        return format!("Avatar image ready: {name}.");
    }
    String::new()
}

/// v1 `pals/createPalSpoken.ts` problems, by field.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct CreatePalProblems<'a> {
    pub name: Option<&'a str>,
    pub description: Option<&'a str>,
    pub soul: Option<&'a str>,
}

/// v1 `createPalSpoken` input. `creating_name` is the
/// name pinned at press, so editing mid-flight cannot
/// rename the action.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CreatePalSpoken<'a> {
    pub creating_name: Option<&'a str>,
    pub attempted: bool,
    pub model_missing: bool,
    pub problems: CreatePalProblems<'a>,
    pub error: &'a str,
}

pub(crate) fn create_pal_spoken(input: CreatePalSpoken<'_>) -> String {
    if let Some(creating) = input.creating_name {
        let name = creating.trim();
        return if name.is_empty() {
            "Creating the Pal.".to_owned()
        } else {
            format!("Creating {name}.")
        };
    }
    if input.attempted {
        // Blockers in form order; the over-limit lines
        // stay stable without their character counts,
        // so typing past a limit cannot re-announce on
        // every keystroke (v1).
        let mut blockers: Vec<&str> = Vec::new();
        if input.model_missing {
            blockers.push("Choose a model for this Pal before creating it");
        }
        if let Some(name) = input.problems.name {
            blockers.push(if name == "Add a name" {
                "Add a name"
            } else {
                "Name is too long"
            });
        }
        if input.problems.description.is_some() {
            blockers.push("Introduction is too long");
        }
        if input.problems.soul.is_some() {
            blockers.push("Personality is too long");
        }
        if !blockers.is_empty() {
            return format!("{}.", blockers.join(". "));
        }
    }
    let error = input.error.trim();
    if error.is_empty() {
        String::new()
    } else {
        sentence(error)
    }
}

/// v1 `pals/deletePalSpoken.ts`: deleting speaks with
/// the name pinned at press; success and failure speak
/// once through the toast announcer, so idle and after
/// the result stay quiet.
pub(crate) fn delete_pal_spoken(deleting_name: Option<&str>) -> String {
    match deleting_name.filter(|name| !name.is_empty()) {
        Some(name) => format!("Deleting {name}."),
        None => String::new(),
    }
}

/// v1 `pals/groupDialogsSpoken.ts` `createGroupSpoken`
/// input; `creating` is the group name pinned at press.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CreateGroupSpoken<'a> {
    pub creating: Option<&'a str>,
    pub error: &'a str,
    pub problems: &'a [&'a str],
}

/// v1 group dialogs' `sentence`: punctuation ensured,
/// no trim (unlike the dialogs' shared helper above).
fn group_sentence(line: &str) -> String {
    if line.ends_with(['.', '!', '?']) {
        line.to_owned()
    } else {
        format!("{line}.")
    }
}

pub(crate) fn create_group_spoken(input: CreateGroupSpoken<'_>) -> String {
    if let Some(creating) = input.creating.filter(|name| !name.is_empty()) {
        return format!("Creating the {creating} group.");
    }
    if !input.error.is_empty() {
        return group_sentence(input.error);
    }
    input
        .problems
        .iter()
        .map(|problem| group_sentence(problem))
        .collect::<Vec<_>>()
        .join(" ")
}

/// v1 `deleteGroupSpoken`: deleting by pinned name,
/// idle silent for the toast result.
pub(crate) fn delete_group_spoken(deleting: Option<&str>) -> String {
    match deleting.filter(|name| !name.is_empty()) {
        Some(name) => format!("Deleting {name}."),
        None => String::new(),
    }
}

/// v1 `pals/learning/describePalSpoken.ts` input.
#[derive(Debug, Clone, Copy)]
pub(crate) struct DescribePal<'a> {
    pub busy: bool,
    pub draft_name: Option<&'a str>,
    pub error: &'a str,
    pub applied: bool,
}

pub(crate) fn describe_pal_spoken(state: DescribePal<'_>) -> String {
    if !state.error.is_empty() {
        return state.error.to_owned();
    }
    if state.busy {
        return "Writing a draft.".to_owned();
    }
    if state.applied {
        return "Draft applied. Change anything below.".to_owned();
    }
    if let Some(name) = state.draft_name.filter(|name| !name.is_empty()) {
        return format!("Draft ready: {name}.");
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Cases ported 1:1 from each v1 `*Spoken.test.ts`
    // at 9f61367; expected strings are v1's verbatim.

    #[test]
    fn model_picker_mirrors_v1_cases() {
        let base = ModelPicker {
            query: "warm",
            favorites: false,
            loading: false,
            count: 3,
            total: 3,
            shown: 3,
            custom: false,
            empty_text: "No models match \u{201c}warm\u{201d}",
        };
        assert_eq!(model_picker_spoken(ModelPicker { query: "", ..base }), "");
        assert_eq!(
            model_picker_spoken(ModelPicker {
                query: "  ",
                loading: true,
                count: 0,
                total: 0,
                shown: 0,
                ..base
            }),
            ""
        );
        assert_eq!(
            model_picker_spoken(ModelPicker {
                count: 1,
                total: 1,
                shown: 1,
                ..base
            }),
            "1 model."
        );
        assert_eq!(model_picker_spoken(base), "3 models.");
        assert_eq!(
            model_picker_spoken(ModelPicker {
                favorites: true,
                count: 1,
                total: 1,
                shown: 1,
                ..base
            }),
            "1 favorite."
        );
        assert_eq!(
            model_picker_spoken(ModelPicker {
                favorites: true,
                ..base
            }),
            "3 favorites."
        );
        assert_eq!(
            model_picker_spoken(ModelPicker {
                loading: true,
                count: 0,
                total: 0,
                shown: 0,
                ..base
            }),
            "Loading models."
        );
        assert_eq!(
            model_picker_spoken(ModelPicker {
                count: 150,
                total: 220,
                shown: 150,
                ..base
            }),
            "Showing 150 of 220. Add a word to narrow the list."
        );
        assert_eq!(
            model_picker_spoken(ModelPicker {
                count: 0,
                total: 0,
                shown: 0,
                ..base
            }),
            base.empty_text
        );
        assert_eq!(
            model_picker_spoken(ModelPicker {
                favorites: true,
                count: 0,
                total: 0,
                shown: 0,
                empty_text: "No favorites match \u{201c}warm\u{201d}",
                ..base
            }),
            "No favorites match \u{201c}warm\u{201d}"
        );
        assert_eq!(
            model_picker_spoken(ModelPicker {
                count: 0,
                total: 0,
                shown: 0,
                custom: true,
                ..base
            }),
            "0 models. Custom model ID available."
        );
        assert_eq!(
            model_picker_spoken(ModelPicker {
                custom: true,
                ..base
            }),
            "3 models. Custom model ID available."
        );
    }

    #[test]
    fn branch_pickers_mirror_v1_cases() {
        let empty_text = "No branches match \u{201c}zzz\u{201d}";
        let branch = |query, matches, start, shown| {
            branch_spoken(BranchSearch {
                query,
                matches,
                start,
                shown,
                empty_text,
            })
        };
        assert_eq!(branch("", 40, 0, 32), "");
        assert_eq!(branch("  ", 40, 32, 8), "");
        assert_eq!(
            branch(" fix ", 1, 0, 1),
            "1 branch matches \u{201c}fix\u{201d}."
        );
        assert_eq!(
            branch("fix", 3, 0, 3),
            "3 branches match \u{201c}fix\u{201d}."
        );
        assert_eq!(
            branch("feat", 70, 32, 32),
            "70 branches match \u{201c}feat\u{201d}. Showing 33 to 64."
        );
        assert_eq!(
            branch("feat", 70, 64, 6),
            "70 branches match \u{201c}feat\u{201d}. Showing 65 to 70."
        );
        assert_eq!(branch("zzz", 0, 0, 0), empty_text);

        let choices = |query, matches, loaded, failed, can_create| {
            branch_choices_spoken(BranchChoices {
                query,
                matches,
                loaded,
                failed,
                can_create,
            })
        };
        assert_eq!(choices("", 4, true, false, false), "");
        assert_eq!(choices("  ", 4, true, false, false), "");
        assert_eq!(choices("fix", 0, true, true, false), "");
        assert_eq!(choices("fix", 0, false, false, false), "Loading branches.");
        assert_eq!(
            choices(" fix ", 1, true, false, false),
            "1 branch matches \u{201c}fix\u{201d}."
        );
        assert_eq!(
            choices("fix", 3, true, false, false),
            "3 branches match \u{201c}fix\u{201d}."
        );
        assert_eq!(
            choices("new-thing", 0, true, false, true),
            "No branches match \u{201c}new-thing\u{201d}. You can create \u{201c}new-thing\u{201d}."
        );
        assert_eq!(
            choices("fix", 2, true, false, true),
            "2 branches match \u{201c}fix\u{201d}. You can create \u{201c}fix\u{201d}."
        );
        assert_eq!(
            choices("-x", 0, true, false, false),
            "No branches match \u{201c}-x\u{201d}."
        );
    }

    #[test]
    fn select_theme_settings_mirror_v1_cases() {
        assert_eq!(select_spoken("", 24), "");
        assert_eq!(select_spoken("   ", 24), "");
        assert_eq!(
            select_spoken(" quiet ", 1),
            "1 option matches \u{201c}quiet\u{201d}."
        );
        assert_eq!(
            select_spoken("quiet", 3),
            "3 options match \u{201c}quiet\u{201d}."
        );
        assert_eq!(
            select_spoken("quiet", 0),
            "No options match \u{201c}quiet\u{201d}."
        );

        let empty = "No custom themes for this mode yet. Create one or import a theme file.";
        let theme = |category, variant, count| {
            theme_picker_spoken(ThemePicker {
                category,
                variant,
                count,
                empty_text: empty,
            })
        };
        assert_eq!(theme("all", ThemeVariant::Dark, 40), "");
        assert_eq!(theme("editor", ThemeVariant::Dark, 12), "12 dark themes.");
        assert_eq!(theme("custom", ThemeVariant::Light, 1), "1 light theme.");
        assert_eq!(theme("custom", ThemeVariant::Dark, 0), empty);

        let empty = "No settings match \u{201c}zzzz\u{201d}.";
        let settings = |query, results| {
            settings_spoken(SettingsSearch {
                query,
                results,
                empty_text: empty,
            })
        };
        assert_eq!(settings("theme", 1), "1 result.");
        assert_eq!(settings("theme", 12), "12 results.");
        assert_eq!(settings("zzzz", 0), empty);
        assert_eq!(settings("", 0), "");
        assert_eq!(settings("  ", 12), "");
    }

    #[test]
    fn dock_activity_agents_artifacts_mirror_v1_cases() {
        let activity = |loaded, failed, active, recent| {
            activity_spoken(ActivityPane {
                loaded,
                failed,
                active,
                recent,
            })
        };
        assert_eq!(activity(false, false, 0, 0), "Loading background work.");
        assert_eq!(activity(false, false, 2, 1), "Loading background work.");
        assert_eq!(activity(true, true, 0, 0), "");
        assert_eq!(
            activity(true, false, 0, 0),
            format!("{NO_BACKGROUND_WORK}. {NO_BACKGROUND_WORK_DETAIL}")
        );
        assert_eq!(activity(true, false, 1, 0), "1 background task. 1 active.");
        assert_eq!(activity(true, false, 0, 2), "2 background tasks. 2 recent.");
        assert_eq!(
            activity(true, false, 2, 3),
            "5 background tasks. 2 active, 3 recent."
        );
        assert_eq!(
            activity(true, true, 1, 1),
            "2 background tasks. 1 active, 1 recent."
        );

        let none = AgentsCounts::default();
        assert_eq!(
            agents_spoken(AgentsState::Offline, none),
            "Machine offline. Reconnect to see related threads."
        );
        assert_eq!(
            agents_spoken(AgentsState::Loading, none),
            "Loading related threads."
        );
        assert_eq!(agents_spoken(AgentsState::Failed, none), "");
        assert_eq!(
            agents_spoken(AgentsState::Empty, none),
            "No related threads yet. Fork this thread or ask the agent to delegate work."
        );
        assert_eq!(
            agents_spoken(
                AgentsState::Ready,
                AgentsCounts {
                    ancestors: 1,
                    branches: 2,
                    compare: 1,
                    agents: 3,
                    workflow_tasks: 0,
                },
            ),
            "Related threads ready. 1 ancestor, 2 branches, 1 compare thread, 3 agents."
        );
        assert_eq!(
            agents_spoken(AgentsState::Ready, AgentsCounts { agents: 1, ..none },),
            "Related threads ready. 1 agent."
        );
        assert_eq!(
            agents_spoken(
                AgentsState::Ready,
                AgentsCounts {
                    workflow_tasks: 2,
                    ..none
                },
            ),
            "Related threads ready. 2 workflow tasks."
        );
        assert_eq!(
            agents_spoken(AgentsState::Ready, none),
            "No related threads yet. Fork this thread or ask the agent to delegate work."
        );

        let empty = "Preview a local file or check whether Claude has a publishing tool available.";
        let artifacts = |loaded, loading, shown, earlier, failed| {
            artifacts_spoken(ArtifactsPane {
                loaded,
                loading,
                shown,
                earlier,
                failed,
                empty_text: empty,
            })
        };
        assert_eq!(artifacts(false, true, 0, false, false), "");
        assert_eq!(artifacts(false, false, 0, false, false), "");
        assert_eq!(artifacts(true, true, 0, false, false), "");
        assert_eq!(artifacts(true, true, 3, true, false), "Loading artifacts.");
        assert_eq!(artifacts(true, false, 0, false, true), "");
        assert_eq!(artifacts(true, false, 0, false, false), empty);
        assert_eq!(artifacts(true, false, 1, false, false), "1 artifact shown.");
        assert_eq!(
            artifacts(true, false, 3, true, false),
            "3 artifacts shown. Earlier artifacts are available."
        );
        assert_eq!(artifacts(true, false, 3, false, true), "3 artifacts shown.");
    }

    #[test]
    fn dock_diff_linked_map_mirror_v1_cases() {
        let diff = |ready, shown, total, repository, path_filtering| {
            diff_files_spoken(DiffFiles {
                ready,
                shown,
                total,
                repository,
                path_filtering,
            })
        };
        assert_eq!(diff(true, 12, 12, None, false), "");
        assert_eq!(diff(false, 0, 0, Some("api"), false), "");
        assert_eq!(
            diff(true, 3, 12, Some("api"), false),
            "3 of 12 files shown in api."
        );
        assert_eq!(diff(true, 2, 12, None, true), "2 of 12 files shown.");
        assert_eq!(
            diff(true, 0, 12, Some("apps/web"), true),
            "0 of 12 files shown in web."
        );

        let base = LinkedItems {
            query: "fix",
            noun: "pull requests",
            results: 3,
            loaded: true,
            failed: false,
            more: false,
            empty_text: "No matching pull requests",
        };
        assert_eq!(linked_items_spoken(base), "3 pull requests.");
        assert_eq!(
            linked_items_spoken(LinkedItems { results: 1, ..base }),
            "1 pull request."
        );
        assert_eq!(
            linked_items_spoken(LinkedItems {
                noun: "issues",
                results: 1,
                empty_text: "No matching issues",
                ..base
            }),
            "1 issue."
        );
        assert_eq!(
            linked_items_spoken(LinkedItems {
                noun: "issues",
                results: 2,
                empty_text: "No matching issues",
                ..base
            }),
            "2 issues."
        );
        assert_eq!(
            linked_items_spoken(LinkedItems {
                noun: "issues",
                more: true,
                empty_text: "No matching issues",
                ..base
            }),
            "3 issues. More available."
        );
        assert_eq!(
            linked_items_spoken(LinkedItems { results: 0, ..base }),
            base.empty_text
        );
        assert_eq!(linked_items_spoken(LinkedItems { query: "", ..base }), "");
        assert_eq!(
            linked_items_spoken(LinkedItems {
                query: "  ",
                ..base
            }),
            ""
        );
        assert_eq!(
            linked_items_spoken(LinkedItems {
                loaded: false,
                ..base
            }),
            ""
        );
        assert_eq!(
            linked_items_spoken(LinkedItems {
                failed: true,
                ..base
            }),
            ""
        );

        let empty = "No map yet. The map appears once the project has a repository to read.";
        let map = |loading, counts| {
            map_spoken(MapPane {
                loading,
                counts,
                empty_text: empty,
            })
        };
        assert_eq!(map(true, None), "");
        assert_eq!(map(false, None), "");
        assert_eq!(
            map(
                true,
                Some(MapCounts {
                    layout: 3,
                    commands: 1,
                    busy: 0,
                    removed: 0,
                }),
            ),
            "Rebuilding map."
        );
        assert_eq!(
            map(
                false,
                Some(MapCounts {
                    layout: 12,
                    commands: 4,
                    busy: 3,
                    removed: 2,
                }),
            ),
            "Project map ready. 12 layout areas, 4 commands, 3 busy areas, 2 removed or renamed."
        );
        assert_eq!(
            map(
                false,
                Some(MapCounts {
                    layout: 1,
                    commands: 1,
                    busy: 1,
                    removed: 0,
                }),
            ),
            "Project map ready. 1 layout area, 1 command, 1 busy area."
        );
        assert_eq!(map(false, Some(MapCounts::default())), empty);
    }

    #[test]
    fn dock_project_review_tasks_mirror_v1_cases() {
        let project = |loaded, failed, brief, setup, memory| {
            project_pane_spoken(ProjectPane {
                loaded,
                failed,
                brief,
                setup,
                memory,
            })
        };
        assert_eq!(
            project(false, false, false, false, 0),
            "Loading project notes."
        );
        assert_eq!(project(false, true, false, false, 0), "");
        assert_eq!(
            project(true, false, true, true, 3),
            "Project notes ready. Brief saved, setup note saved, 3 memory notes."
        );
        assert_eq!(
            project(true, false, true, false, 1),
            "Project notes ready. Brief saved, no setup note, 1 memory note."
        );
        assert_eq!(
            project(true, false, false, false, 0),
            "Project notes ready. No brief, no setup note, 0 memory notes."
        );
        assert_eq!(
            project(true, true, true, true, 2),
            "Project notes ready. Brief saved, setup note saved, 2 memory notes."
        );

        let review = |loaded, failed, linked| {
            review_spoken(ReviewPane {
                loaded,
                failed,
                linked,
            })
        };
        let linked = Some(LinkedPull {
            number: 12,
            title: "Fix the parser",
        });
        assert_eq!(review(false, false, None), "");
        assert_eq!(review(false, false, linked), "");
        assert_eq!(review(true, true, None), "");
        assert_eq!(review(true, false, None), NO_LINKED_PULL_REQUEST);
        assert_eq!(
            review(true, false, linked),
            "Pull request 12 linked. Fix the parser"
        );
        assert_eq!(
            review(
                true,
                false,
                Some(LinkedPull {
                    number: 12,
                    title: "  ",
                }),
            ),
            "Pull request 12 linked."
        );

        let none = TasksPane {
            loaded: true,
            failed: false,
            total: 0,
            shown: 0,
            sections: &[],
        };
        assert_eq!(
            tasks_pane_spoken(TasksPane {
                loaded: false,
                ..none
            }),
            ""
        );
        assert_eq!(
            tasks_pane_spoken(TasksPane {
                failed: true,
                ..none
            }),
            ""
        );
        assert_eq!(
            tasks_pane_spoken(none),
            "No open tasks. Tasks for this project appear here."
        );
        assert_eq!(
            tasks_pane_spoken(TasksPane {
                total: 3,
                shown: 3,
                sections: &[("Running", 1), ("To do", 2)],
                ..none
            }),
            "Tasks ready. 3 open tasks. 1 Running, 2 To do."
        );
        assert_eq!(
            tasks_pane_spoken(TasksPane {
                total: 1,
                shown: 1,
                sections: &[("Inbox", 1)],
                ..none
            }),
            "Tasks ready. 1 open task. 1 Inbox."
        );
        let capped = TasksPane {
            total: 63,
            shown: 50,
            sections: &[("Running", 4), ("To do", 59)],
            ..none
        };
        assert_eq!(
            tasks_pane_spoken(capped),
            "Tasks ready. 50 of 63 open tasks shown. 4 Running, 59 To do."
        );
        assert_eq!(
            tasks_pane_spoken(TasksPane {
                failed: true,
                ..capped
            }),
            "Tasks ready. 50 of 63 open tasks shown. 4 Running, 59 To do."
        );
    }
}

#[cfg(test)]
mod dialog_tests {
    use super::*;

    #[test]
    fn add_secret_export_mirror_v1_cases() {
        let idle = AddSecret {
            error: "",
            busy: false,
            saving_name: "",
            invalid_name: false,
            message: None,
        };
        assert_eq!(add_secret_spoken(idle), "");
        assert_eq!(
            add_secret_spoken(AddSecret {
                message: Some("Saves to .env, which Git ignores."),
                ..idle
            }),
            "Saves to .env, which Git ignores."
        );
        assert_eq!(
            add_secret_spoken(AddSecret {
                message: Some("Git tracks .env, so it can't hold a key. Choose another file",),
                ..idle
            }),
            "Git tracks .env, so it can't hold a key. Choose another file."
        );
        assert_eq!(
            add_secret_spoken(AddSecret {
                invalid_name: true,
                message: Some("Saves to .env, which Git ignores."),
                ..idle
            }),
            "Use capital letters, digits and underscores, and do not start with a digit."
        );
        assert_eq!(
            add_secret_spoken(AddSecret {
                busy: true,
                saving_name: "STRIPE_SECRET_KEY",
                message: Some(".env already has OTHER. Saving replaces it."),
                ..idle
            }),
            "Saving STRIPE_SECRET_KEY."
        );
        assert_eq!(
            add_secret_spoken(AddSecret {
                error: "Could not save the secret",
                busy: true,
                saving_name: "STRIPE_SECRET_KEY",
                ..idle
            }),
            "Could not save the secret."
        );

        assert_eq!(
            export_thread_spoken(ExportThread::Preparing),
            "Preparing export."
        );
        assert_eq!(export_thread_spoken(ExportThread::Failed), "");
        assert_eq!(
            export_thread_spoken(ExportThread::Ready {
                file_name: "thread.zip",
                summary: "3 transcript entries \u{b7} 1.2 MB",
            }),
            "Export ready. thread.zip. 3 transcript entries \u{b7} 1.2 MB."
        );
        assert_eq!(
            export_thread_spoken(ExportThread::Saving {
                file_name: "thread.zip",
            }),
            "Saving thread.zip."
        );
    }

    #[test]
    fn folders_dialogs_mirror_v1_cases() {
        let browser = |loading, failed, listing| {
            folders_browser_spoken(FoldersBrowser {
                loading,
                failed,
                listing,
            })
        };
        let listing = |path, count, has_more| {
            Some(FolderListing {
                path,
                count,
                has_more,
            })
        };
        assert_eq!(browser(true, false, None), "");
        assert_eq!(
            browser(true, false, listing("/old", 3, false)),
            "Loading folders."
        );
        assert_eq!(
            browser(false, false, listing("/home/me", 1, false)),
            "1 folder in /home/me."
        );
        assert_eq!(
            browser(false, false, listing("/home/me", 12, false)),
            "12 folders in /home/me."
        );
        assert_eq!(
            browser(false, false, listing("/empty", 0, false)),
            "No folders here. In /empty."
        );
        assert_eq!(
            browser(false, false, listing("/", 1000, true)),
            "1000 folders in /. Showing the first 1,000 folders. Type a path to go further."
        );
        assert_eq!(browser(false, true, listing("/old", 3, false)), "");

        let folders = |action, blocker| folders_spoken(Folders { action, blocker });
        assert_eq!(folders(None, None), "");
        assert_eq!(
            folders(Some("Checking the picked folders."), None),
            "Checking the picked folders."
        );
        assert_eq!(
            folders(
                Some("Saving the folders."),
                Some("Remove the folder that can\u{2019}t be added."),
            ),
            "Saving the folders."
        );
        assert_eq!(
            folders(None, Some("Give each folder a different name.")),
            "Give each folder a different name."
        );
        assert_eq!(
            folders(None, Some("Give each folder a different name")),
            "Give each folder a different name."
        );
        assert_eq!(folders(None, Some("  ")), "");

        let picker = |busy, failed, listing| {
            project_picker_spoken(ProjectPicker {
                busy,
                failed,
                listing,
            })
        };
        assert_eq!(picker(true, false, None), "");
        assert_eq!(picker(true, false, listing("/old", 3, false)), "");
        assert_eq!(
            picker(false, false, listing("/home/me", 1, false)),
            "1 subfolder in /home/me."
        );
        assert_eq!(
            picker(false, false, listing("/home/me", 12, false)),
            "12 subfolders in /home/me."
        );
        assert_eq!(
            picker(false, false, listing("/empty", 0, false)),
            "No subfolders. Add this folder as a project, or enter another path."
        );
        assert_eq!(
            picker(false, false, listing("/", 1000, true)),
            "1000 subfolders in /. Showing the first 1,000 folders. Enter a path to open another folder."
        );
        assert_eq!(picker(false, true, listing("/old", 3, false)), "");
        assert_eq!(picker(false, true, None), "");
    }

    #[test]
    fn goal_group_new_project_mirror_v1_cases() {
        let idle = Goal {
            error: "",
            action: None,
            over: false,
            loading: false,
        };
        assert_eq!(goal_spoken(idle), "");
        assert_eq!(
            goal_spoken(Goal {
                loading: true,
                ..idle
            }),
            "Loading the goal."
        );
        assert_eq!(
            goal_spoken(Goal { over: true, ..idle }),
            "Goal is too long. Shorten it to save."
        );
        assert_eq!(
            goal_spoken(Goal {
                action: Some(GoalAction::Save),
                over: true,
                ..idle
            }),
            "Saving the goal."
        );
        assert_eq!(
            goal_spoken(Goal {
                action: Some(GoalAction::Pause),
                ..idle
            }),
            "Pausing the goal."
        );
        assert_eq!(
            goal_spoken(Goal {
                action: Some(GoalAction::Resume),
                ..idle
            }),
            "Resuming the goal."
        );
        assert_eq!(
            goal_spoken(Goal {
                action: Some(GoalAction::Clear),
                ..idle
            }),
            "Clearing the goal."
        );
        assert_eq!(
            goal_spoken(Goal {
                error: "Could not save the goal",
                action: Some(GoalAction::Save),
                ..idle
            }),
            "Could not save the goal."
        );
        assert_eq!(
            goal_spoken(Goal {
                error: "Could not load the goal.",
                loading: true,
                ..idle
            }),
            "Could not load the goal."
        );

        let idle = GroupProject {
            busy_name: "",
            error: "",
            add_error: "",
            scanning: "",
            settled: "",
        };
        assert_eq!(group_project_spoken(idle), "");
        assert_eq!(
            group_project_spoken(GroupProject {
                scanning: "Looking for git repositories in work\u{2026}",
                ..idle
            }),
            "Looking for git repositories in work."
        );
        assert_eq!(
            group_project_spoken(GroupProject {
                settled: "2 repositories. Each keeps its own branches.",
                ..idle
            }),
            "2 repositories. Each keeps its own branches."
        );
        assert_eq!(
            group_project_spoken(GroupProject {
                add_error: "That folder is outside work",
                settled: "Pick at least one repository.",
                ..idle
            }),
            "That folder is outside work."
        );
        assert_eq!(
            group_project_spoken(GroupProject {
                error: "Could not create the group.",
                add_error: "That folder is outside work.",
                ..idle
            }),
            "Could not create the group."
        );
        assert_eq!(
            group_project_spoken(GroupProject {
                busy_name: "work",
                error: "old",
                ..idle
            }),
            "Adding work."
        );

        assert_eq!(new_project_spoken(None), "");
        assert_eq!(
            new_project_spoken(Some("koko")),
            "Creating the koko project."
        );
    }

    #[test]
    fn report_repositories_snooze_mirror_v1_cases() {
        assert_eq!(report_problem_spoken(None), "");
        assert_eq!(
            report_problem_spoken(Some(ReportProblem::Staged {
                name: "screenshot-1",
                count: 1,
            })),
            "screenshot-1 staged. 1 screenshot staged."
        );
        assert_eq!(
            report_problem_spoken(Some(ReportProblem::Staged {
                name: "screenshot-2",
                count: 2,
            })),
            "screenshot-2 staged. 2 screenshots staged."
        );
        assert_eq!(
            report_problem_spoken(Some(ReportProblem::Removed {
                name: "screenshot-2",
                count: 1,
            })),
            "screenshot-2 removed. 1 screenshot staged."
        );
        assert_eq!(
            report_problem_spoken(Some(ReportProblem::Removed {
                name: "screenshot-1",
                count: 0,
            })),
            "screenshot-1 removed. No screenshots staged."
        );
        assert_eq!(
            report_problem_spoken(Some(ReportProblem::Diagnostics { count: 1 })),
            "1 unrecognized provider event can be added to the report."
        );
        assert_eq!(
            report_problem_spoken(Some(ReportProblem::Diagnostics { count: 3 })),
            "3 unrecognized provider events can be added to the report."
        );
        assert_eq!(
            report_problem_spoken(Some(ReportProblem::DiagnosticsAdded)),
            "Unrecognized provider events added to the report."
        );

        let idle = Repositories {
            error: "",
            action: None,
            removed_line: "",
            broken_line: "",
        };
        assert_eq!(repositories_spoken(idle), "");
        assert_eq!(
            repositories_spoken(Repositories {
                broken_line: "api is missing from group",
                ..idle
            }),
            "api is missing from group."
        );
        assert_eq!(
            repositories_spoken(Repositories {
                removed_line: "Removed api",
                broken_line: "web is missing",
                ..idle
            }),
            "Removed api."
        );
        assert_eq!(
            repositories_spoken(Repositories {
                action: Some(RepositoriesAction::Retrying),
                ..idle
            }),
            "Trying again to add the repositories."
        );
        assert_eq!(
            repositories_spoken(Repositories {
                action: Some(RepositoriesAction::Cancelling { name: "api" }),
                ..idle
            }),
            "Cancelling the clone of api."
        );
        assert_eq!(
            repositories_spoken(Repositories {
                action: Some(RepositoriesAction::Dismissing { name: "api" }),
                ..idle
            }),
            "Dismissing the failure for api."
        );
        assert_eq!(
            repositories_spoken(Repositories {
                action: Some(RepositoriesAction::Creating),
                ..idle
            }),
            "Creating the instruction files."
        );
        assert_eq!(
            repositories_spoken(Repositories {
                error: "Could not update the repositories",
                action: Some(RepositoriesAction::Creating),
                ..idle
            }),
            "Could not update the repositories."
        );

        let add = |error, action, loading, settled_line| {
            add_repositories_spoken(AddRepositories {
                error,
                action,
                loading,
                settled_line,
            })
        };
        assert_eq!(add("", None, true, ""), "Looking for repositories.");
        assert_eq!(
            add("", None, false, "3 repositories found"),
            "3 repositories found."
        );
        assert_eq!(
            add(
                "",
                Some(RepositoriesAction::Adding { count: 1 }),
                false,
                "3 repositories found",
            ),
            "Adding 1 repository."
        );
        assert_eq!(
            add("", Some(RepositoriesAction::Adding { count: 2 }), false, ""),
            "Adding 2 repositories."
        );
        assert_eq!(
            add(
                "Could not save the repositories",
                None,
                false,
                "3 repositories found",
            ),
            "Could not save the repositories."
        );

        let idle = Snooze {
            error: "",
            action: None,
        };
        assert_eq!(snooze_spoken(idle), "");
        assert_eq!(
            snooze_spoken(Snooze {
                action: Some(SnoozeAction::Snooze),
                ..idle
            }),
            "Snoozing the thread."
        );
        assert_eq!(
            snooze_spoken(Snooze {
                action: Some(SnoozeAction::Wake),
                ..idle
            }),
            "Waking the thread."
        );
        assert_eq!(
            snooze_spoken(Snooze {
                error: "That time could not be read",
                ..idle
            }),
            "That time could not be read."
        );
        assert_eq!(
            snooze_spoken(Snooze {
                error: "That time could not be read. Try \u{201c}45m\u{201d}.",
                action: Some(SnoozeAction::Snooze),
            }),
            "That time could not be read. Try \u{201c}45m\u{201d}."
        );
    }

    #[test]
    fn worktree_cleanup_mirrors_v1_cases() {
        let settled = WorktreeInspection {
            exists: true,
            clean: true,
            merged: true,
            blockers: &[],
            ignored_files: 0,
        };
        let cleanup = |busy, failed, inspection| {
            worktree_cleanup_spoken(WorktreeCleanup {
                busy,
                failed,
                inspection,
            })
        };
        assert_eq!(cleanup(false, false, None), "");
        assert_eq!(cleanup(false, true, Some(settled)), "");
        assert_eq!(
            cleanup(true, false, Some(settled)),
            "Removing the worktree."
        );
        assert_eq!(
            cleanup(false, false, Some(settled)),
            "Source is clean. The branch is merged into the project checkout."
        );
        assert_eq!(
            cleanup(
                false,
                false,
                Some(WorktreeInspection {
                    clean: false,
                    merged: false,
                    blockers: &["Another thread is using this worktree"],
                    ignored_files: 3,
                    ..settled
                }),
            ),
            "Source has changes. The branch has commits that are not merged into the project checkout. Another thread is using this worktree. 3 ignored files remain. Move deliverables or remove build output before continuing."
        );
        assert_eq!(
            cleanup(
                false,
                false,
                Some(WorktreeInspection {
                    exists: false,
                    ..settled
                }),
            ),
            "Worktree removed. The folder is removed. Your conversation and source recovery ref remain available."
        );
    }

    // v1 a29d4c6 notesPaneSpoken.test.ts, verbatim cases.
    #[test]
    fn notes_pane_spoken_mirrors_v1_cases() {
        let section = |label, count, shown| NotesPaneSection {
            label,
            count,
            shown,
        };
        macro_rules! spoken {
            ($loaded:expr, $failed:expr, $scope:expr, $sections:expr $(,)?) => {
                notes_pane_spoken(NotesPane {
                    loaded: $loaded,
                    failed: $failed,
                    scope: $scope,
                    sections: $sections,
                })
            };
        }
        assert_eq!(spoken!(false, false, "Koko", &[]), "");
        assert_eq!(
            spoken!(false, false, "Koko", &[section("Recent", 2, 2)]),
            ""
        );
        assert_eq!(spoken!(true, true, "Koko", &[section("Pinned", 0, 0)]), "");
        assert_eq!(
            spoken!(true, false, "Global", &[]),
            "No other notes for Global."
        );
        assert_eq!(
            spoken!(true, false, "Koko", &[section("Recent", 1, 1)]),
            "1 other note for Koko. Recent 1."
        );
        assert_eq!(
            spoken!(
                true,
                false,
                "Koko",
                &[
                    section("Pinned", 2, 2),
                    section("Decisions", 3, 3),
                    section("Recent", 0, 0),
                ],
            ),
            "5 other notes for Koko. Pinned 2, Decisions 3."
        );
        assert_eq!(
            spoken!(
                true,
                false,
                "Koko",
                &[section("Pinned", 10, 8), section("Recent", 52, 42)],
            ),
            "62 other notes for Koko. Showing 50 of 62. Pinned 10, Recent 52."
        );
        assert_eq!(
            spoken!(true, true, "Koko", &[section("Recent", 2, 2)]),
            "2 other notes for Koko. Recent 2."
        );
        // A category entirely past the cap still names its
        // count in the true total.
        let group = |key, label, count| NotesPaneGroup { key, label, count };
        let sections = notes_pane_spoken_sections(
            (0, 0),
            &[
                group("decision", "Decisions", 5),
                group("other", "Other", 55),
            ],
            &[("other", 50)],
        );
        assert_eq!(
            sections,
            vec![
                section("Pinned", 0, 0),
                section("Decisions", 5, 0),
                section("Other", 55, 50),
            ]
        );
        assert_eq!(
            spoken!(true, false, "Koko", &sections),
            "60 other notes for Koko. Showing 50 of 60. Decisions 5, Other 55."
        );
        // Uncategorized alone keeps Recent; pinned whole
        // past its cap.
        let sections =
            notes_pane_spoken_sections((10, 8), &[group("other", "Other", 52)], &[("other", 42)]);
        assert_eq!(
            spoken!(true, false, "Koko", &sections),
            "62 other notes for Koko. Showing 50 of 62. Pinned 10, Recent 52."
        );
        // Identical thread ids on different machines refill.
        let line = "5 other notes for Koko. Pinned 2, Decisions 3.";
        assert_ne!(
            notes_pane_spoken_key("machine-two\0thread", line),
            notes_pane_spoken_key("machine-one\0thread", line)
        );
        assert_eq!(
            notes_pane_spoken_key("machine-one\0thread", line),
            notes_pane_spoken_key("machine-one\0thread", line)
        );
    }

    // v1 a29d4c6 fixPopoverSpoken.test.ts, verbatim cases.
    #[test]
    fn fix_popover_spoken_mirrors_v1_cases() {
        assert_eq!(
            fix_popover_spoken(FixPopover {
                sending: None,
                error: None,
                blocked: false
            }),
            ""
        );
        assert_eq!(
            fix_popover_spoken(FixPopover {
                sending: None,
                error: None,
                blocked: true
            }),
            "That conversation is busy. Choose another or wait for it to finish."
        );
        let sending = Some("Sending the build failure to a new conversation.");
        assert_eq!(
            fix_popover_spoken(FixPopover {
                sending,
                error: None,
                blocked: true
            }),
            "Sending the build failure to a new conversation."
        );
        assert_eq!(
            fix_popover_spoken(FixPopover {
                sending,
                error: Some("Could not send the failure"),
                blocked: false
            }),
            "Could not send the failure."
        );
    }

    #[test]
    fn fix_popover_send_store_mirrors_v1_cases() {
        let mut sends = FixPopoverSends::default();
        // Away and back during a send: busy, no duplicate,
        // success claimed once by the returning popover.
        let id = "project:run:job-away-back";
        sends.mount(id, "first");
        assert!(sends.begin(
            id,
            "first",
            "Sending the build failure to a new conversation.",
            "new"
        ));
        sends.unmount(id, "first");
        assert!(sends.get(id).busy);
        sends.mount(id, "second");
        assert!(sends.get(id).busy);
        assert!(!sends.begin(id, "second", "Sending again.", "new"));
        sends.settle(id, "thread-1");
        assert_eq!(sends.claim(id, "first"), None);
        assert_eq!(sends.claim(id, "second").as_deref(), Some("thread-1"));
        assert_eq!(sends.claim(id, "second"), None);
        assert!(!sends.get(id).busy);
        sends.unmount(id, "second");

        // Success settling while away claims no navigation.
        let id = "project:run:job-success-away";
        sends.mount(id, "first");
        assert!(sends.begin(id, "first", "Sending.", "new"));
        sends.unmount(id, "first");
        sends.settle(id, "thread-2");
        sends.mount(id, "second");
        assert!(!sends.get(id).busy);
        assert_eq!(sends.get(id).completed_thread_id, None);
        assert_eq!(sends.claim(id, "second"), None);
        sends.unmount(id, "second");

        // Failure settling while away is kept and spoken by
        // the returning popover; leaving drops it.
        let id = "project:run:job-failure-away";
        sends.mount(id, "first");
        assert!(sends.begin(id, "first", "Sending.", "thread-3"));
        sends.unmount(id, "first");
        sends.fail(id, "Could not send the failure.");
        assert_eq!(
            sends.get(id).error.as_deref(),
            Some("Could not send the failure.")
        );
        assert_eq!(sends.get(id).error_speaker, None);
        sends.mount(id, "second");
        assert_eq!(sends.get(id).choice.as_deref(), Some("thread-3"));
        sends.claim_error_speaker(id, "second");
        assert_eq!(sends.get(id).error_speaker.as_deref(), Some("second"));
        sends.unmount(id, "second");
        sends.mount(id, "third");
        assert_eq!(sends.get(id).error, None);
        sends.unmount(id, "third");

        // Member repositories, same run/job ids: independent.
        let repo_a = fix_popover_send_identity("project/member-a", 42, 1);
        let repo_b = fix_popover_send_identity("project/member-b", 42, 1);
        assert_ne!(repo_a, repo_b);
        sends.mount(&repo_a, "repo-a");
        assert!(sends.begin(&repo_a, "repo-a", "Sending.", "thread-a"));
        sends.fail(&repo_a, "Could not send the failure.");
        sends.mount(&repo_b, "repo-b");
        assert!(!sends.get(&repo_b).busy);
        assert_eq!(sends.get(&repo_b).error, None);
        assert_eq!(sends.get(&repo_b).choice, None);
        assert!(sends.begin(&repo_b, "repo-b", "Sending.", "new"));
        sends.settle(&repo_b, "thread-b");
        assert_eq!(sends.claim(&repo_b, "repo-b").as_deref(), Some("thread-b"));
        assert_eq!(
            sends.get(&repo_a).error.as_deref(),
            Some("Could not send the failure.")
        );
        sends.unmount(&repo_a, "repo-a");
        sends.unmount(&repo_b, "repo-b");

        // Speaker and claim transfer to a remaining popover.
        let id = fix_popover_send_identity("project/member-a", 43, 1);
        sends.mount(&id, "owner");
        sends.mount(&id, "remaining");
        assert!(sends.begin(&id, "owner", "Sending.", "new"));
        sends.fail(&id, "Could not send the failure.");
        assert_eq!(sends.get(&id).error_speaker.as_deref(), Some("owner"));
        sends.unmount(&id, "owner");
        assert_eq!(sends.get(&id).error_speaker.as_deref(), Some("remaining"));
        sends.mount(&id, "returning");
        sends.claim_error_speaker(&id, "returning");
        assert_eq!(sends.get(&id).error_speaker.as_deref(), Some("remaining"));
        sends.unmount(&id, "remaining");
        assert_eq!(sends.get(&id).error_speaker.as_deref(), Some("returning"));
        sends.unmount(&id, "returning");

        let id = fix_popover_send_identity("project/member-a", 44, 1);
        sends.mount(&id, "owner");
        sends.mount(&id, "remaining");
        assert!(sends.begin(&id, "owner", "Sending.", "new"));
        sends.settle(&id, "thread-5");
        assert_eq!(sends.get(&id).apply_to.as_deref(), Some("owner"));
        sends.unmount(&id, "owner");
        assert_eq!(sends.get(&id).apply_to.as_deref(), Some("remaining"));
        sends.mount(&id, "returning");
        assert_eq!(sends.claim(&id, "returning"), None);
        assert_eq!(sends.claim(&id, "remaining").as_deref(), Some("thread-5"));
        assert_eq!(sends.claim(&id, "remaining"), None);
        sends.unmount(&id, "remaining");
        sends.unmount(&id, "returning");

        // Another job identity is unaffected by a pending send.
        let (id, other) = ("project:run:job-one", "project:other-run:job-two");
        sends.mount(id, "first");
        sends.mount(other, "second");
        assert!(sends.begin(id, "first", "Sending.", "new"));
        assert!(!sends.get(other).busy);
        assert!(sends.begin(other, "second", "Sending.", "new"));
        sends.fail(id, "Could not send the failure.");
        sends.settle(other, "thread-4");
        assert_eq!(sends.claim(other, "second").as_deref(), Some("thread-4"));
        sends.unmount(id, "first");
        sends.unmount(other, "second");

        // Clearing a settled failure drops line and speaker.
        let id = "project:run:job-clear";
        sends.mount(id, "first");
        assert!(sends.begin(id, "first", "Sending.", "new"));
        sends.fail(id, "Could not send the failure.");
        sends.clear_error(id);
        assert_eq!(sends.get(id).error, None);
        assert_eq!(sends.get(id).error_speaker, None);
        sends.unmount(id, "first");
    }

    // Pals cases ported 1:1 from v1 a29d4c6
    // `pals/*Spoken.test.ts` +
    // `pals/learning/describePalSpoken.test.ts`.

    #[test]
    fn avatar_picker_mirrors_v1_cases() {
        let spoken = |busy, error, picked_name| {
            avatar_picker_spoken(AvatarPicker {
                busy,
                error,
                picked_name,
            })
        };
        assert_eq!(spoken(false, "", None), "");
        assert_eq!(spoken(true, "", Some("old.png")), "Reading avatar image.");
        assert_eq!(
            spoken(false, "", Some("momo.png")),
            "Avatar image ready: momo.png."
        );
        assert_eq!(
            spoken(false, "Choose an image under 5 MB", Some("momo.png")),
            "Choose an image under 5 MB"
        );
    }

    #[test]
    fn avatar_picker_drops_results_after_external_change() {
        let failed = AvatarPickerResult {
            error: Some(AvatarPickerError {
                message: "Choose an image under 5 MB".into(),
                identity: "pal-a".into(),
            }),
            picked: None,
        };
        assert_eq!(
            avatar_picker_current_result(&failed, "pal-a", None).error,
            "Choose an image under 5 MB"
        );
        assert_eq!(
            avatar_picker_current_result(&failed, "pal-b", None).error,
            ""
        );
        let picked = AvatarPickerResult {
            error: None,
            picked: Some(AvatarPickerPicked {
                name: "momo.png".into(),
                preview: "preview-a".into(),
            }),
        };
        assert_eq!(
            avatar_picker_current_result(&picked, "pal-a", Some("preview-a"))
                .picked_name
                .as_deref(),
            Some("momo.png")
        );
        assert_eq!(
            avatar_picker_current_result(&picked, "pal-a", Some("preview-b")).picked_name,
            None
        );
        assert_eq!(
            avatar_picker_current_result(&picked, "pal-a", None).picked_name,
            None
        );
    }

    #[test]
    fn avatar_picker_identity_epoch_stays_stale_after_a_b_a() {
        let mut shown = AvatarPickerIdentity {
            value: "pal-a".into(),
            epoch: 0,
        };
        let started_for = avatar_picker_identity_key(&shown);
        let failed = AvatarPickerResult {
            error: Some(AvatarPickerError {
                message: "Choose an image under 5 MB".into(),
                identity: started_for.clone(),
            }),
            picked: None,
        };
        shown = advance_avatar_picker_identity(shown, "pal-a");
        assert_eq!(avatar_picker_identity_key(&shown), started_for);
        assert_eq!(
            avatar_picker_current_result(&failed, &avatar_picker_identity_key(&shown), None).error,
            "Choose an image under 5 MB"
        );
        shown = advance_avatar_picker_identity(shown, "pal-b");
        assert_ne!(avatar_picker_identity_key(&shown), started_for);
        shown = advance_avatar_picker_identity(shown, "pal-a");
        assert_eq!(
            shown,
            AvatarPickerIdentity {
                value: "pal-a".into(),
                epoch: 2
            }
        );
        assert_ne!(avatar_picker_identity_key(&shown), started_for);
        assert_eq!(
            avatar_picker_current_result(&failed, &avatar_picker_identity_key(&shown), None).error,
            ""
        );
    }

    #[test]
    fn create_pal_mirrors_v1_cases() {
        let idle = CreatePalSpoken {
            creating_name: None,
            attempted: false,
            model_missing: false,
            problems: CreatePalProblems::default(),
            error: "",
        };
        assert_eq!(create_pal_spoken(idle), "");
        assert_eq!(
            create_pal_spoken(CreatePalSpoken {
                model_missing: true,
                problems: CreatePalProblems {
                    name: Some("Add a name"),
                    ..Default::default()
                },
                ..idle
            }),
            ""
        );
        assert_eq!(
            create_pal_spoken(CreatePalSpoken {
                attempted: true,
                model_missing: true,
                problems: CreatePalProblems {
                    name: Some("Add a name"),
                    ..Default::default()
                },
                ..idle
            }),
            "Choose a model for this Pal before creating it. Add a name."
        );
        assert_eq!(
            create_pal_spoken(CreatePalSpoken {
                attempted: true,
                problems: CreatePalProblems {
                    name: Some("Name is 61 of 60 characters"),
                    description: Some("Introduction is 501 of 500 characters"),
                    soul: Some("Personality is 12,001 of 12,000 characters"),
                },
                ..idle
            }),
            "Name is too long. Introduction is too long. Personality is too long."
        );
        assert_eq!(
            create_pal_spoken(CreatePalSpoken {
                creating_name: Some("  Momo  "),
                ..idle
            }),
            "Creating Momo."
        );
        assert_eq!(
            create_pal_spoken(CreatePalSpoken {
                creating_name: Some(""),
                ..idle
            }),
            "Creating the Pal."
        );
        assert_eq!(
            create_pal_spoken(CreatePalSpoken {
                creating_name: Some("Momo"),
                attempted: true,
                model_missing: true,
                error: "Could not create the Pal",
                ..idle
            }),
            "Creating Momo."
        );
        assert_eq!(
            create_pal_spoken(CreatePalSpoken {
                attempted: true,
                error: "Could not create the Pal. Try again.",
                ..idle
            }),
            "Could not create the Pal. Try again."
        );
        assert_eq!(
            create_pal_spoken(CreatePalSpoken {
                attempted: true,
                error: "Could not create the Pal",
                ..idle
            }),
            "Could not create the Pal."
        );
        assert_eq!(
            create_pal_spoken(CreatePalSpoken {
                attempted: true,
                problems: CreatePalProblems {
                    name: Some("Add a name"),
                    ..Default::default()
                },
                error: "Could not create the Pal",
                ..idle
            }),
            "Add a name."
        );
    }

    #[test]
    fn delete_pal_mirrors_v1_cases() {
        assert_eq!(delete_pal_spoken(None), "");
        assert_eq!(delete_pal_spoken(Some("Momo")), "Deleting Momo.");
        assert_eq!(delete_pal_spoken(Some("this Pal")), "Deleting this Pal.");
    }

    #[test]
    fn group_dialogs_mirror_v1_cases() {
        let idle = CreateGroupSpoken {
            creating: None,
            error: "",
            problems: &[],
        };
        assert_eq!(create_group_spoken(idle), "");
        assert_eq!(
            create_group_spoken(CreateGroupSpoken {
                problems: &["Add a name", "Pick at least one Pal"],
                ..idle
            }),
            "Add a name. Pick at least one Pal."
        );
        assert_eq!(
            create_group_spoken(CreateGroupSpoken {
                problems: &["Pick at least one Pal"],
                ..idle
            }),
            "Pick at least one Pal."
        );
        assert_eq!(
            create_group_spoken(CreateGroupSpoken {
                creating: Some("Launch team"),
                error: "old",
                problems: &["Add a name"],
            }),
            "Creating the Launch team group."
        );
        assert_eq!(
            create_group_spoken(CreateGroupSpoken {
                error: "Could not create the group.",
                problems: &["Add a name"],
                ..idle
            }),
            "Could not create the group."
        );
        assert_eq!(
            create_group_spoken(CreateGroupSpoken {
                error: "Could not create the group",
                ..idle
            }),
            "Could not create the group."
        );
        assert_eq!(delete_group_spoken(None), "");
        assert_eq!(
            delete_group_spoken(Some("Launch team")),
            "Deleting Launch team."
        );
    }

    #[test]
    fn describe_pal_mirrors_v1_cases() {
        let spoken = |busy, draft_name, error, applied| {
            describe_pal_spoken(DescribePal {
                busy,
                draft_name,
                error,
                applied,
            })
        };
        assert_eq!(spoken(false, None, "", false), "");
        assert_eq!(spoken(true, Some("Old"), "", true), "Writing a draft.");
        assert_eq!(spoken(false, Some("Momo"), "", false), "Draft ready: Momo.");
        assert_eq!(
            spoken(false, Some("Momo"), "", true),
            "Draft applied. Change anything below."
        );
        assert_eq!(
            spoken(false, Some("Momo"), "Could not write a draft.", false),
            "Could not write a draft."
        );
    }
}
