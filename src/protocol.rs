//! Daemon protocol delta `7d6028d` -> `a29d4c6` (360
//! commits, r54 audit): client-side recognition for every
//! additive wire change, recorded from v1
//! `crates/koko-protocol/src/{methods,model,move_thread,
//! network,schedule}.rs` + `packages/koko-client/src/
//! types.ts` at `a29d4c6`. Pure parse/params logic in the
//! house style (`storage_rpc`, `pals_rpc`); no UI lives
//! here — the composer/dock/pals/settings lanes consume
//! these shapes when they surface the features.
//!
//! The delta is purely additive: 8 methods added
//! (`assets.pin`, `storage.worktrees`,
//! `storage.worktrees.free`, `projects.clone.{start,list,
//! cancel,retry,dismiss}`), 0 removed, 0 renamed, 2
//! feature flags added (`storage.worktrees.v1`,
//! `projects.clone.v1`), provider kinds unchanged (the
//! same 10), no new event/notification types. Widened
//! shapes: `threads.interrupt` params gain optional
//! `seen_through`, `threads.move.abandon` params gain
//! optional `operation_id` and its outcome gains `stale`,
//! `Thread` gains optional `recap`, `Usage` gains
//! `fast`, `Schedule` gains optional `cleanup_at`. The
//! store side is daemon-only (4 migrations: `asset_pins`
//! table, `schedules.cleanup_after`, `turn_usage.fast`,
//! `threads.recap`); nothing client-side reads it.

use serde_json::{Value, json};

/// Feature flag: daemon answers `storage.worktrees` and
/// `storage.worktrees.free` (#1071). Hide the Storage
/// worktrees section without it.
pub const STORAGE_WORKTREES_FEATURE: &str = "storage.worktrees.v1";
/// Feature flag: daemon answers `projects.clone.*`
/// (#461). Hide the clone entry without it.
pub const PROJECTS_CLONE_FEATURE: &str = "projects.clone.v1";

fn s(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn opt_s(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn flag(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// One step of a guided review (v1 `PrGuideStep` at
/// `4dcaca7`, #426): a stop in the reading order, linked
/// to the exact hunks it covers when it names a path and
/// line range. The daemon stores mechanical steps after
/// every other step; the Guide tab that paints this
/// landed in v1 at `2f5f43a` (`pulls/guide/Guide.tsx`,
/// #426).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrGuideStep {
    /// Step heading.
    pub title: String,
    /// What to read here and why.
    pub body: String,
    /// File the step covers, when linked.
    pub path: Option<String>,
    /// First covered line, when linked.
    pub start_line: Option<u64>,
    /// Last covered line, when linked.
    pub end_line: Option<u64>,
    /// Risky or subtle: slow down here.
    pub look_closely: bool,
    /// Renames, formatting, generated output.
    pub mechanical: bool,
}

/// An agent-written reading order for one pull request
/// (v1 `PrReviewGuide`), tied to the head it was
/// written for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrReviewGuide {
    /// Head the guide was written for.
    pub head_sha: String,
    /// The change in one paragraph.
    pub summary: String,
    /// Reading order, mechanical steps last.
    pub steps: Vec<PrGuideStep>,
    /// When the guide was written (RFC 3339).
    pub written_at: String,
}

/// `github.pr.guide.get` answer (v1 `PrGuideResult`):
/// the stored guide, marked stale when it was written
/// for a different head than the one asked about.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PrGuideResult {
    /// The stored guide, when one exists.
    pub guide: Option<PrReviewGuide>,
    /// Written for another head; always false when no
    /// current head was given.
    pub stale: bool,
}

/// `github.pr.guide.get` params (v1 `PrGuideGetParams`):
/// repo/current head omitted when absent, never null.
pub fn pr_guide_get_params(
    project_id: &str,
    number: u64,
    repo: Option<&str>,
    current_head_sha: Option<&str>,
) -> Value {
    let mut params = json!({ "project_id": project_id, "number": number });
    if let Some(repo) = repo {
        params["repo"] = json!(repo);
    }
    if let Some(head) = current_head_sha {
        params["current_head_sha"] = json!(head);
    }
    params
}

/// Parse a `github.pr.guide.get` answer; a guide shape
/// without steps reads as no guide rather than a
/// half-painted order.
pub fn parse_pr_guide(result: &Value) -> PrGuideResult {
    let guide = result.get("guide").and_then(|guide| {
        let steps = guide.get("steps")?.as_array()?;
        let mut steps: Vec<PrGuideStep> = steps
            .iter()
            .map(|step| {
                let mechanical = flag(step, "mechanical");
                PrGuideStep {
                    title: s(step, "title"),
                    body: s(step, "body"),
                    path: opt_s(step, "path").filter(|path| !path.is_empty()),
                    start_line: step.get("start_line").and_then(Value::as_u64),
                    end_line: step.get("end_line").and_then(Value::as_u64),
                    // The daemon refuses a mechanical step
                    // marked look-closely; never paint both.
                    look_closely: flag(step, "look_closely") && !mechanical,
                    mechanical,
                }
            })
            .collect();
        // A guide needs a non-mechanical step (daemon
        // `review_guide.rs`); empty or mechanical-only
        // reads as no guide, not a half-painted order.
        if steps.iter().all(|step| step.mechanical) {
            return None;
        }
        // Reading order first, mechanical last, written
        // order kept inside each group — the stored
        // contract, enforced here so an interleaved
        // answer still paints in guide order.
        steps.sort_by_key(|step| step.mechanical);
        Some(PrReviewGuide {
            head_sha: s(guide, "head_sha"),
            summary: s(guide, "summary"),
            steps,
            written_at: s(guide, "written_at"),
        })
    });
    PrGuideResult {
        stale: guide.is_some() && flag(result, "stale"),
        guide,
    }
}

/// Guide words and grouping (v1 `guideModel.ts` at
/// `2f5f43a`): the story steps, then the mechanical
/// ones, each in stored order. The daemon stores
/// mechanical steps after the story, so the tab only
/// splits the two groups for its heading.
pub fn guide_groups(guide: &PrReviewGuide) -> (Vec<&PrGuideStep>, Vec<&PrGuideStep>) {
    (
        guide.steps.iter().filter(|step| !step.mechanical).collect(),
        guide.steps.iter().filter(|step| step.mechanical).collect(),
    )
}

/// Where a step points: `src/app.ts`, `src/app.ts:40`,
/// or `src/app.ts:40-58`. Empty when it points nowhere
/// (v1 `stepAnchor`; a zero start line is no line, as
/// v1's falsy check reads it).
pub fn guide_step_anchor(step: &PrGuideStep) -> String {
    let Some(path) = &step.path else {
        return String::new();
    };
    match step.start_line {
        None | Some(0) => path.clone(),
        Some(start) => match step.end_line {
            Some(end) if end != start => format!("{path}:{start}-{end}"),
            _ => format!("{path}:{start}"),
        },
    }
}

/// Screen reader name for a step row: its place, title,
/// marks, and anchor (v1 `stepLabel`).
pub fn guide_step_label(index: usize, step: &PrGuideStep) -> String {
    let mut parts = vec![format!("Step {}", index + 1), step.title.clone()];
    if step.look_closely {
        parts.push("Look closely".to_owned());
    }
    if step.mechanical {
        parts.push("Mechanical".to_owned());
    }
    let anchor = guide_step_anchor(step);
    if !anchor.is_empty() {
        parts.push(anchor);
    }
    parts.join(", ")
}

/// The stale line names both heads, so a moved head is
/// never read as current (v1 `staleLine`, 8-char heads).
pub fn guide_stale_line(guide_head: &str, current_head: &str) -> String {
    let short = |head: &str| head.chars().take(8).collect::<String>();
    format!(
        "Written for commit {}. The current commit is {}, so steps may point at moved code.",
        short(guide_head),
        short(current_head)
    )
}

/// `assets.pin` params (#1877): pin uploads a composer
/// draft borrowed from a sent prompt, so the daemon keeps
/// each file while the pin lease lasts even if the
/// original thread is deleted. Renew on draft restore /
/// load; an abandoned draft's pin expires on its own.
pub fn assets_pin_params(asset_ids: &[String]) -> Value {
    json!({ "asset_ids": asset_ids })
}

/// Whether bulk free-up may remove a worktree, and if
/// not, why (v1 `WorktreeHealth`, snake_case wire).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorktreeHealth {
    /// Free-up removes it: unused, clean, branch landed,
    /// only build output ignored.
    Safe,
    /// A running turn/session/terminal/process or another
    /// conversation uses it.
    InUse,
    /// Uncommitted changes.
    Dirty,
    /// Branch has commits not landed in the main branch.
    Unmerged,
    /// Ignored files other than build output would go.
    IgnoredFiles,
    /// Made in the last day by a non-archived conversation.
    New,
    /// Folder already gone; nothing to free.
    Missing,
    /// Koko can't check it (another repository, outside
    /// the managed folder, changed outside Koko). Also
    /// the landing spot for a health word this client
    /// doesn't know yet: unknown is never safe to free.
    Blocked,
}

impl WorktreeHealth {
    /// Parse the wire word; unknown words read `Blocked`.
    pub fn from_wire(word: &str) -> Self {
        match word {
            "safe" => Self::Safe,
            "in_use" => Self::InUse,
            "dirty" => Self::Dirty,
            "unmerged" => Self::Unmerged,
            "ignored_files" => Self::IgnoredFiles,
            "new" => Self::New,
            "missing" => Self::Missing,
            _ => Self::Blocked,
        }
    }

    /// Only `Safe` may be listed for bulk free-up.
    pub fn freeable(self) -> bool {
        self == Self::Safe
    }
}

/// A conversation that used a worktree
/// (v1 `WorktreeThreadRef`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeThreadRef {
    /// Thread id.
    pub thread_id: String,
    /// Thread title.
    pub title: String,
    /// Archived threads are marked, not hidden.
    pub archived: bool,
}

/// One Koko-managed thread worktree as Storage lists it
/// (v1 `StorageWorktree`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageWorktree {
    /// Worktree folder path (the free-up key).
    pub path: String,
    /// Owning project id.
    pub project_id: String,
    /// Owning project name.
    pub project_name: String,
    /// Checked-out branch.
    pub branch: String,
    /// Free-up verdict.
    pub health: WorktreeHealth,
    /// What keeps it from being safe, in plain words.
    /// Empty when safe.
    pub reasons: Vec<String>,
    /// Conversations that used it.
    pub threads: Vec<WorktreeThreadRef>,
    /// Estimated disk space from the last measurement,
    /// when there is one.
    pub estimated_bytes: Option<u64>,
    /// Of that, the build output free-up removes first.
    pub build_output_bytes: Option<u64>,
    /// Creation instant (ISO).
    pub created_at: String,
}

impl StorageWorktree {
    /// Parse one row of `storage.worktrees`.
    pub fn parse(v: &Value) -> Self {
        Self {
            path: s(v, "path"),
            project_id: s(v, "project_id"),
            project_name: s(v, "project_name"),
            branch: s(v, "branch"),
            health: WorktreeHealth::from_wire(&s(v, "health")),
            reasons: v
                .get("reasons")
                .and_then(Value::as_array)
                .map(|rows| {
                    rows.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
            threads: v
                .get("threads")
                .and_then(Value::as_array)
                .map(|rows| {
                    rows.iter()
                        .map(|row| WorktreeThreadRef {
                            thread_id: s(row, "thread_id"),
                            title: s(row, "title"),
                            archived: flag(row, "archived"),
                        })
                        .collect()
                })
                .unwrap_or_default(),
            estimated_bytes: v.get("estimated_bytes").and_then(Value::as_u64),
            build_output_bytes: v.get("build_output_bytes").and_then(Value::as_u64),
            created_at: s(v, "created_at"),
        }
    }
}

/// `storage.worktrees` params: every managed worktree,
/// or one project's when `project_id` is set.
pub fn storage_worktrees_params(project_id: Option<&str>) -> Value {
    match project_id {
        Some(id) => json!({ "project_id": id }),
        None => json!({}),
    }
}

/// Parse a `storage.worktrees` answer (by project name,
/// then path, as the daemon orders it).
pub fn parse_storage_worktrees(v: &Value) -> Vec<StorageWorktree> {
    v.get("worktrees")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().map(StorageWorktree::parse).collect())
        .unwrap_or_default()
}

/// `storage.worktrees.free` params: paths from
/// `storage.worktrees` (any other path is refused);
/// `project_id` scopes the view free-up started from.
pub fn storage_worktrees_free_params(paths: &[String], project_id: Option<&str>) -> Value {
    let mut params = json!({ "paths": paths });
    if let Some(id) = project_id {
        params["project_id"] = json!(id);
    }
    params
}

/// One worktree free-up removed (v1 `WorktreeFreed`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeFreed {
    /// Removed path.
    pub path: String,
    /// The estimate it had before removal, when measured.
    pub estimated_bytes: Option<u64>,
}

/// One worktree free-up kept (v1 `WorktreeKept`): it
/// turned unsafe since the list, or removal failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeKept {
    /// Kept path.
    pub path: String,
    /// Health at the re-check just before removal.
    pub health: WorktreeHealth,
    /// Why it stayed, in plain words.
    pub reason: String,
}

/// A `storage.worktrees.free` answer
/// (v1 `StorageWorktreesFreeResult`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StorageWorktreesFreeResult {
    /// Removed worktrees.
    pub removed: Vec<WorktreeFreed>,
    /// Kept worktrees; absent on the wire when empty.
    pub kept: Vec<WorktreeKept>,
}

impl StorageWorktreesFreeResult {
    /// Parse the answer; absent lists read empty.
    pub fn parse(v: &Value) -> Self {
        let rows = |key: &str| {
            v.get(key)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        };
        Self {
            removed: rows("removed")
                .iter()
                .map(|row| WorktreeFreed {
                    path: s(row, "path"),
                    estimated_bytes: row.get("estimated_bytes").and_then(Value::as_u64),
                })
                .collect(),
            kept: rows("kept")
                .iter()
                .map(|row| WorktreeKept {
                    path: s(row, "path"),
                    health: WorktreeHealth::from_wire(&s(row, "health")),
                    reason: s(row, "reason"),
                })
                .collect(),
        }
    }
}

/// Where a `projects.clone.start` clone stands
/// (v1 `ProjectCloneStatus`, snake_case wire).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectCloneStatus {
    /// Still cloning.
    Cloning,
    /// Failed or cancelled; `problem` says why.
    Failed,
    /// Done; `project_id` names the project it became.
    Done,
}

impl ProjectCloneStatus {
    /// Parse the wire word; an unknown word reads
    /// `Cloning` (still in flight, never done).
    pub fn from_wire(word: &str) -> Self {
        match word {
            "failed" => Self::Failed,
            "done" => Self::Done,
            _ => Self::Cloning,
        }
    }
}

/// One git progress report from a background clone
/// (v1 `CloneProgress`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneProgress {
    /// `fetching` while objects transfer, `checking-out`
    /// while files are written.
    pub phase: String,
    /// Percent complete, 0-100.
    pub percent: u8,
    /// Bytes transferred so far, when git reports them.
    pub bytes_done: Option<u64>,
    /// Transfer rate, when git reports it.
    pub bytes_per_sec: Option<u64>,
}

/// Why a clone failed (v1 `Problem` subset the clone row
/// paints; the full shape carries actions this lane
/// doesn't model yet).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneProblem {
    /// Problem kind wire word (network, sign-in, ...).
    pub kind: String,
    /// Short title, when present.
    pub title: Option<String>,
    /// What to do about it, when present.
    pub hint: Option<String>,
    /// Full technical error, for a Details disclosure.
    pub detail: Option<String>,
    /// Whether retrying can succeed.
    pub retryable: bool,
}

/// One clone started by `projects.clone.start`, kept in
/// daemon memory until dismissed or the daemon restarts
/// (v1 `ProjectClone`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectClone {
    /// Clone id (cancel/retry/dismiss key).
    pub id: String,
    /// The address without credentials.
    pub url: String,
    /// Folder cloned into.
    pub path: String,
    /// Project name.
    pub name: String,
    /// Only the newest commit was fetched.
    pub shallow: bool,
    /// Where the clone stands.
    pub status: ProjectCloneStatus,
    /// Live progress while cloning.
    pub progress: Option<CloneProgress>,
    /// Why the last try failed.
    pub problem: Option<CloneProblem>,
    /// The project it became, once done.
    pub project_id: Option<String>,
    /// Start instant (ISO).
    pub started_at: String,
}

impl ProjectClone {
    /// Parse one clone row (start/retry answer, or a
    /// `projects.clone.list` entry).
    pub fn parse(v: &Value) -> Self {
        Self {
            id: s(v, "id"),
            url: s(v, "url"),
            path: s(v, "path"),
            name: s(v, "name"),
            shallow: flag(v, "shallow"),
            status: ProjectCloneStatus::from_wire(&s(v, "status")),
            progress: v
                .get("progress")
                .filter(|p| p.is_object())
                .map(|p| CloneProgress {
                    phase: s(p, "phase"),
                    percent: p
                        .get("percent")
                        .and_then(Value::as_u64)
                        .unwrap_or(0)
                        .min(100) as u8,
                    bytes_done: p.get("bytes_done").and_then(Value::as_u64),
                    bytes_per_sec: p.get("bytes_per_sec").and_then(Value::as_u64),
                }),
            problem: v
                .get("problem")
                .filter(|p| p.is_object())
                .map(|p| CloneProblem {
                    kind: s(p, "kind"),
                    title: opt_s(p, "title"),
                    hint: opt_s(p, "hint"),
                    detail: opt_s(p, "detail"),
                    retryable: flag(p, "retryable"),
                }),
            project_id: opt_s(v, "project_id"),
            started_at: s(v, "started_at"),
        }
    }
}

/// Parse a `projects.clone.list` answer (newest first).
pub fn parse_project_clones(v: &Value) -> Vec<ProjectClone> {
    v.get("clones")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().map(ProjectClone::parse).collect())
        .unwrap_or_default()
}

/// `projects.clone.start` params (#461): clone `url`
/// (https/ssh address, `user@host:path`, or `file://`)
/// into a new project. Absent `path`: a folder named
/// after the repository beside most projects. Absent
/// `name`: the folder's name. `shallow` fetches only the
/// newest commit. Answers at once; progress via
/// `projects.clone.list`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProjectsCloneStart {
    /// Clone address.
    pub url: String,
    /// Folder to clone into.
    pub path: Option<String>,
    /// Project name.
    pub name: Option<String>,
    /// Space to add the project to.
    pub space_id: Option<String>,
    /// Fetch only the newest commit.
    pub shallow: bool,
}

impl ProjectsCloneStart {
    /// Wire params; absent/false fields omitted, as v1
    /// serializes them.
    pub fn params(&self) -> Value {
        let mut params = json!({ "url": self.url });
        if let Some(path) = &self.path {
            params["path"] = json!(path);
        }
        if let Some(name) = &self.name {
            params["name"] = json!(name);
        }
        if let Some(space_id) = &self.space_id {
            params["space_id"] = json!(space_id);
        }
        if self.shallow {
            params["shallow"] = json!(true);
        }
        params
    }
}

/// `projects.clone.cancel` / `projects.clone.dismiss`
/// params. Cancel stops a running clone (partial folder
/// removed, stays listed as cancelled); dismiss forgets
/// a finished/failed/cancelled one (running is refused).
pub fn projects_clone_ref_params(clone_id: &str) -> Value {
    json!({ "clone_id": clone_id })
}

/// Clone depth for `projects.clone.retry`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneDepth {
    /// Full history.
    Full,
    /// Only the newest commit this time.
    Shallow,
}

/// `projects.clone.retry` params: try a failed or
/// cancelled clone again into the same folder.
pub fn projects_clone_retry_params(clone_id: &str, depth: CloneDepth) -> Value {
    let mut params = json!({ "clone_id": clone_id });
    if depth == CloneDepth::Shallow {
        params["shallow"] = json!(true);
    }
    params
}

/// How a thread's latest turn ended, for the attention
/// list (#178; v1 `TurnRecapOutcome`, snake_case wire).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnRecapOutcome {
    /// Finished, nothing waiting.
    Completed,
    /// Finished, and the thread waits on the person.
    Waiting,
    /// Ended in an error, with or without a reply.
    Failed,
    /// Stopped before it finished.
    Stopped,
}

impl TurnRecapOutcome {
    /// Parse the wire word; unknown words read `None`
    /// (no recap claim rather than a wrong one).
    pub fn from_wire(word: &str) -> Option<Self> {
        match word {
            "completed" => Some(Self::Completed),
            "waiting" => Some(Self::Waiting),
            "failed" => Some(Self::Failed),
            "stopped" => Some(Self::Stopped),
            _ => None,
        }
    }
}

/// A one-line account of a thread's latest turn
/// (v1 `TurnRecap` on `Thread.recap`): built by the
/// daemon from turn facts, never by a model; a new turn
/// clears it. Absent from older daemons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnRecap {
    /// The turn it accounts for.
    pub turn_id: String,
    /// How it ended.
    pub outcome: TurnRecapOutcome,
    /// Files the turn changed, from its checkpoint.
    /// Absent when unknown (no checkpoint), never a
    /// measured zero.
    pub files_changed: Option<u32>,
    /// How long the turn ran; absent for a failure that
    /// reported no duration.
    pub duration_ms: Option<u64>,
    /// When the turn ended (ISO).
    pub at: String,
}

impl TurnRecap {
    /// Parse a thread row's `recap`; `None` when absent
    /// or the outcome word is unknown.
    pub fn parse_thread(thread: &Value) -> Option<Self> {
        let v = thread.get("recap").filter(|r| r.is_object())?;
        Some(Self {
            turn_id: s(v, "turn_id"),
            outcome: TurnRecapOutcome::from_wire(&s(v, "outcome"))?,
            files_changed: v
                .get("files_changed")
                .and_then(Value::as_u64)
                .map(|n| u32::try_from(n.min(u64::from(u32::MAX))).unwrap_or(u32::MAX)),
            duration_ms: v.get("duration_ms").and_then(Value::as_u64),
            at: s(v, "at"),
        })
    }
}

/// Whether some of a `Usage` ran at the agent's fast
/// speed tier (v1 `Usage.fast`, #1442). Absent reads
/// standard, which is what older rows were priced at.
pub fn usage_fast(usage: &Value) -> bool {
    flag(usage, "fast")
}

/// When the home daemon removes a finished one-time
/// schedule and its run history on its own (v1
/// `Schedule.cleanup_at`, #1523; ISO). Absent while it
/// can still run or needs a person, for repository
/// schedules, and from older daemons.
pub fn schedule_cleanup_at(schedule: &Value) -> Option<String> {
    opt_s(schedule, "cleanup_at")
}

/// `threads.interrupt` params (v1 `ThreadsStopParams`,
/// #869): `seen_through` is the newest event sequence
/// the sender's view of the thread holds. A stop whose
/// view predates the thread's latest session clear is
/// refused and stops nothing; without it a stop acts as
/// before.
pub fn threads_stop_params(thread_id: &str, seen_through: Option<i64>) -> Value {
    let mut params = json!({ "thread_id": thread_id });
    if let Some(seq) = seen_through {
        params["seen_through"] = json!(seq);
    }
    params
}

/// `threads.move.abandon` outcome (v1
/// `MoveAbandonOutcome`); `stale` is the `a29d4c6`
/// addition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveAbandonOutcome {
    /// The move was released.
    Released,
    /// The move had already completed.
    Completed,
    /// There was no move to abandon.
    Nothing,
    /// The named move is no longer current; nothing was
    /// abandoned.
    Stale,
}

impl MoveAbandonOutcome {
    /// Parse the wire word; unknown words read `None`.
    pub fn from_wire(word: &str) -> Option<Self> {
        match word {
            "released" => Some(Self::Released),
            "completed" => Some(Self::Completed),
            "nothing" => Some(Self::Nothing),
            "stale" => Some(Self::Stale),
            _ => None,
        }
    }

    /// Parse a `threads.move.abandon` answer.
    pub fn parse(v: &Value) -> Option<Self> {
        Self::from_wire(&s(v, "outcome"))
    }
}

/// `threads.move.abandon` params: `operation_id` names
/// the move meant (a different current move is left
/// alone and answered `stale`); absent means whichever
/// move is current. `force` gives up even when the
/// target cannot be asked.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ThreadsMoveAbandon {
    /// Thread whose move is abandoned.
    pub thread_id: String,
    /// The move meant, when known.
    pub operation_id: Option<String>,
    /// Give up even when the target cannot be asked.
    pub force: bool,
}

impl ThreadsMoveAbandon {
    /// Wire params; absent/false fields omitted.
    pub fn params(&self) -> Value {
        let mut params = json!({ "thread_id": self.thread_id });
        if let Some(id) = &self.operation_id {
            params["operation_id"] = json!(id);
        }
        if self.force {
            params["force"] = json!(true);
        }
        params
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worktrees_parse_and_unknown_health_is_blocked() {
        let rows = parse_storage_worktrees(&json!({ "worktrees": [
            { "path": "/wt/a", "project_id": "p1", "project_name": "koko",
              "branch": "feat/a", "health": "safe",
              "threads": [{ "thread_id": "t1", "title": "fix", "archived": true }],
              "estimated_bytes": 10, "build_output_bytes": 4,
              "created_at": "2026-12-27T00:00:00Z" },
            { "path": "/wt/b", "project_id": "p1", "project_name": "koko",
              "branch": "feat/b", "health": "from_the_future",
              "reasons": ["new check"], "threads": [],
              "created_at": "2026-12-27T00:00:00Z" },
        ]}));
        assert_eq!(rows.len(), 2);
        assert!(rows[0].health.freeable());
        assert!(rows[0].threads[0].archived);
        assert_eq!(rows[0].estimated_bytes, Some(10));
        assert_eq!(rows[1].health, WorktreeHealth::Blocked);
        assert!(!rows[1].health.freeable());
        assert_eq!(rows[1].estimated_bytes, None);
        assert_eq!(storage_worktrees_params(None), json!({}));
        assert_eq!(
            storage_worktrees_free_params(&["/wt/a".into()], Some("p1")),
            json!({ "paths": ["/wt/a"], "project_id": "p1" })
        );
        let freed = StorageWorktreesFreeResult::parse(&json!({
            "removed": [{ "path": "/wt/a", "estimated_bytes": 10 }],
        }));
        assert_eq!(freed.removed.len(), 1);
        assert!(freed.kept.is_empty());
    }

    #[test]
    fn clone_parse_and_params_omit_absent() {
        let clone = ProjectClone::parse(&json!({
            "id": "c1", "url": "https://example.com/r.git",
            "path": "/home/u/projects/r", "name": "r", "shallow": true,
            "status": "cloning",
            "progress": { "phase": "fetching", "percent": 42,
                          "bytes_done": 100, "bytes_per_sec": 9 },
            "started_at": "2026-12-27T00:00:00Z",
        }));
        assert_eq!(clone.status, ProjectCloneStatus::Cloning);
        assert_eq!(clone.progress.as_ref().map(|p| p.percent), Some(42));
        assert_eq!(clone.project_id, None);
        let failed = ProjectClone::parse(&json!({
            "id": "c2", "url": "git@h:r.git", "path": "/p/r", "name": "r",
            "shallow": false, "status": "failed",
            "problem": { "kind": "network", "hint": "check wifi",
                         "retryable": true },
            "started_at": "2026-12-27T00:00:00Z",
        }));
        assert_eq!(failed.status, ProjectCloneStatus::Failed);
        assert_eq!(failed.problem.as_ref().map(|p| p.retryable), Some(true));
        assert_eq!(
            ProjectsCloneStart {
                url: "https://e/r.git".into(),
                ..Default::default()
            }
            .params(),
            json!({ "url": "https://e/r.git" })
        );
        assert_eq!(
            projects_clone_retry_params("c2", CloneDepth::Shallow),
            json!({ "clone_id": "c2", "shallow": true })
        );
        assert_eq!(parse_project_clones(&json!({})).len(), 0);
    }

    #[test]
    fn recap_usage_cleanup_recognition() {
        let recap = TurnRecap::parse_thread(&json!({ "recap": {
            "turn_id": "u1", "outcome": "waiting", "files_changed": 3,
            "duration_ms": 1200, "at": "2026-12-27T00:00:00Z",
        }}))
        .expect("recap");
        assert_eq!(recap.outcome, TurnRecapOutcome::Waiting);
        assert_eq!(recap.files_changed, Some(3));
        // Older daemon / unknown outcome: no claim.
        assert_eq!(TurnRecap::parse_thread(&json!({})), None);
        assert_eq!(
            TurnRecap::parse_thread(&json!({ "recap": { "outcome": "later" } })),
            None
        );
        assert!(usage_fast(&json!({ "fast": true })));
        assert!(!usage_fast(&json!({})));
        assert_eq!(
            schedule_cleanup_at(&json!({ "cleanup_at": "2027-01-03T00:00:00Z" })),
            Some("2027-01-03T00:00:00Z".into())
        );
        assert_eq!(schedule_cleanup_at(&json!({ "cleanup_at": null })), None);
    }

    #[test]
    fn pr_guide_params_and_parse() {
        assert_eq!(
            pr_guide_get_params("p1", 7, None, None),
            json!({ "project_id": "p1", "number": 7 })
        );
        assert_eq!(
            pr_guide_get_params("p1", 7, Some("member"), Some("abc123")),
            json!({ "project_id": "p1", "number": 7, "repo": "member",
                    "current_head_sha": "abc123" })
        );
        let parsed = parse_pr_guide(&json!({
            "guide": {
                "head_sha": "abc123", "summary": "Retry path first.",
                "written_at": "2026-12-31T00:00:00Z",
                "steps": [
                    {"title": "Backoff", "body": "The new cap.",
                     "path": "src/retry.rs", "start_line": 10,
                     "end_line": 24, "look_closely": true},
                    {"title": "Rename", "body": "Mechanical.",
                     "mechanical": true}]},
            "stale": true
        }));
        assert!(parsed.stale);
        let guide = parsed.guide.expect("guide held");
        assert_eq!(guide.steps.len(), 2);
        assert!(guide.steps[0].look_closely && !guide.steps[0].mechanical);
        assert_eq!(guide.steps[0].start_line, Some(10));
        assert!(guide.steps[1].mechanical && guide.steps[1].path.is_none());
        // No guide: stale never paints alone.
        assert_eq!(
            parse_pr_guide(&json!({ "guide": null, "stale": true })),
            PrGuideResult::default()
        );
        assert_eq!(parse_pr_guide(&json!({})), PrGuideResult::default());
        // Interleaved mechanical steps move last in
        // written order; mechanical never look-closely.
        let mixed = parse_pr_guide(&json!({ "guide": {
            "head_sha": "abc", "summary": "s", "written_at": "t",
            "steps": [
                {"title": "Rename", "body": "b", "mechanical": true,
                 "look_closely": true},
                {"title": "Core", "body": "b"},
                {"title": "Format", "body": "b", "mechanical": true},
                {"title": "Edge", "body": "b", "look_closely": true}]},
            "stale": false }));
        let titles: Vec<&str> = mixed
            .guide
            .as_ref()
            .expect("guide held")
            .steps
            .iter()
            .map(|step| step.title.as_str())
            .collect();
        assert_eq!(titles, ["Core", "Edge", "Rename", "Format"]);
        assert!(!mixed.guide.expect("guide").steps[2].look_closely);
        // Mechanical-only / empty: no guide, stale silent.
        for steps in [
            json!([{"title": "Rename", "body": "b", "mechanical": true}]),
            json!([]),
        ] {
            assert_eq!(
                parse_pr_guide(&json!({ "guide": {
                    "head_sha": "abc", "summary": "s",
                    "written_at": "t", "steps": steps },
                    "stale": true })),
                PrGuideResult::default()
            );
        }
    }

    #[test]
    fn pr_guide_words_follow_v1_guide_model() {
        // v1 guideModel.test.ts at 2f5f43a, same fixture.
        let guide = parse_pr_guide(&json!({ "guide": {
            "head_sha": "abcdef1234567", "summary": "The story.",
            "written_at": "2027-01-02T00:00:00Z",
            "steps": [
                {"title": "Core", "body": "Read it.", "path": "src/core.ts",
                 "start_line": 40, "end_line": 58, "look_closely": true},
                {"title": "Wiring", "body": "Then this.", "path": "src/app.ts",
                 "start_line": 12, "end_line": 12},
                {"title": "Renames", "body": "Skim.", "mechanical": true}]},
            "stale": false }))
        .guide
        .expect("guide held");
        let (story, mechanical) = guide_groups(&guide);
        assert_eq!(
            story
                .iter()
                .map(|step| step.title.as_str())
                .collect::<Vec<_>>(),
            ["Core", "Wiring"]
        );
        assert_eq!(
            mechanical
                .iter()
                .map(|step| step.title.as_str())
                .collect::<Vec<_>>(),
            ["Renames"]
        );
        assert_eq!(guide_step_anchor(&guide.steps[0]), "src/core.ts:40-58");
        assert_eq!(guide_step_anchor(&guide.steps[1]), "src/app.ts:12");
        assert_eq!(guide_step_anchor(&guide.steps[2]), "");
        let bare = PrGuideStep {
            title: "T".into(),
            body: "B".into(),
            path: Some("README.md".into()),
            start_line: None,
            end_line: None,
            look_closely: false,
            mechanical: false,
        };
        assert_eq!(guide_step_anchor(&bare), "README.md");
        assert_eq!(
            guide_step_label(0, &guide.steps[0]),
            "Step 1, Core, Look closely, src/core.ts:40-58"
        );
        assert_eq!(
            guide_step_label(2, &guide.steps[2]),
            "Step 3, Renames, Mechanical"
        );
        let stale = guide_stale_line("abcdef1234567", "1234567abcdef");
        assert!(
            stale.contains("abcdef12") && stale.contains("1234567a"),
            "{stale}"
        );
    }

    #[test]
    fn stop_and_abandon_widened_shapes() {
        assert_eq!(
            threads_stop_params("t1", None),
            json!({ "thread_id": "t1" })
        );
        assert_eq!(
            threads_stop_params("t1", Some(77)),
            json!({ "thread_id": "t1", "seen_through": 77 })
        );
        assert_eq!(
            MoveAbandonOutcome::parse(&json!({ "outcome": "stale" })),
            Some(MoveAbandonOutcome::Stale)
        );
        assert_eq!(
            ThreadsMoveAbandon {
                thread_id: "t1".into(),
                operation_id: Some("op1".into()),
                force: false,
            }
            .params(),
            json!({ "thread_id": "t1", "operation_id": "op1" })
        );
        assert_eq!(
            assets_pin_params(&["a1".into(), "a2".into()]),
            json!({ "asset_ids": ["a1", "a2"] })
        );
    }
}
