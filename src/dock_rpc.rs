//! Dock daemon RPC: request/response shapes for the R3 dock
//! panes, recorded from v1 `efrizalde/koko` `b482d8f`
//! (`packages/koko-client/src/types.ts` + the dock panes in
//! `apps/gpuix/src/dock/`). The daemon client
//! (`crate::daemon`) runs these on its `task::serve` thread;
//! `crate::dock` renders the rows. Seeded parity scenes never
//! touch this module.
//!
//! Recorded v1 calls (docs/dock-rpc.md has the full table):
//! Changes `git.status{thread_id}` +
//! `threads.diff{thread_id, source, include_patch:false}` +
//! `threads.checkpoints{thread_id}`; history
//! `git.log{thread_id, limit:100, offset, all_branches,
//! query?}`; Explorer `files.list{project_id, path}` +
//! `files.search{project_id, query, limit:80}`; editor
//! `files.read{project_id, path, max_bytes:2MiB}` + save
//! `files.write{project_id, path, content, expected_version?,
//! encoding?, convert_to_utf8?}` (v1 `fileBuffers.ts`
//! `saveBuffer`); PRs/issues
//! `github.pr.list`/`github.issue.list{project_id, state,
//! limit:100, offset:0}`; Artifacts
//! `threads.artifacts.list{thread_id, before_seq?}`; Notes
//! `notes.list{}` + thread-note save
//! `notes.update{thread_id, expected_revision:0, body}`;
//! environment writes `git.commit`/`git.push`/
//! `github.pr.create{thread_id}`; artifact publish prompt via
//! `threads.send`/`queue.add`.

use serde_json::{Value, json};

/// Editor read cap (v1 `EDITABLE_BYTES`).
pub const EDITABLE_BYTES: u64 = 2 * 1024 * 1024;
/// Commit-history page size (v1 `HISTORY_PAGE`).
pub const HISTORY_PAGE: u64 = 100;
/// PRs/issues page size (v1 LinkedItems `LIMIT`).
pub const LINKS_LIMIT: u64 = 100;

/// What a diff compares (v1 `DiffSource`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffSource {
    /// Everything since the thread started.
    Thread,
    /// One turn's checkpoint diff.
    Turn {
        /// Checkpoint turn id.
        turn_id: String,
    },
    /// Working tree against HEAD, untracked included.
    Uncommitted,
    /// Index against HEAD.
    Staged,
    /// Merge-base with the base branch to working tree.
    Branch {
        /// Base branch; `None` = daemon's automatic base.
        base: Option<String>,
    },
    /// One commit against its parent.
    Commit {
        /// Commit hash.
        commit: String,
    },
}

impl DiffSource {
    /// Wire `source` object for `threads.diff`.
    pub fn params(&self) -> Value {
        match self {
            Self::Thread => json!({ "kind": "thread" }),
            Self::Turn { turn_id } => json!({ "kind": "turn", "turn_id": turn_id }),
            Self::Uncommitted => json!({ "kind": "uncommitted" }),
            Self::Staged => json!({ "kind": "staged" }),
            Self::Branch { base } => match base {
                Some(base) => json!({ "kind": "branch", "base": base }),
                None => json!({ "kind": "branch" }),
            },
            Self::Commit { commit } => json!({ "kind": "commit", "commit": commit }),
        }
    }
}

/// PRs vs issues (v1 LinkedItems kinds).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinksKind {
    /// `github.pr.list`.
    Pulls,
    /// `github.issue.list`.
    Issues,
}

/// Environment write actions (v1 Diff `run`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitAction {
    /// `git.commit` (daemon generates the message).
    Commit,
    /// `git.push`.
    Push,
    /// `github.pr.create`.
    CreatePr,
}

impl GitAction {
    /// RPC method for the action.
    pub fn method(self) -> &'static str {
        match self {
            Self::Commit => "git.commit",
            Self::Push => "git.push",
            Self::CreatePr => "github.pr.create",
        }
    }
}

/// One dock fetch/write the UI asks the daemon client to run.
/// The settle event echoes it back so stale answers (thread or
/// source switched meanwhile) are dropped, never painted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DockFetch {
    /// Changes pane: git status + diff + checkpoints.
    Changes {
        /// Thread whose workspace is read.
        thread_id: String,
        /// Diff source picked in the strip.
        source: DiffSource,
    },
    /// Commit history page (`git.log`).
    History {
        /// Thread whose repository is walked.
        thread_id: String,
        /// Search text; empty = unfiltered walk.
        query: String,
        /// All branches vs current branch only.
        all_branches: bool,
        /// Page offset (append when > 0).
        offset: u64,
    },
    /// One Explorer directory listing (`files.list`).
    Tree {
        /// Owning project.
        project_id: String,
        /// Directory relative to the project root ("" = root).
        path: String,
    },
    /// Explorer search (`files.search`).
    Search {
        /// Owning project.
        project_id: String,
        /// Search text.
        query: String,
    },
    /// Editor tab content (`files.read`).
    File {
        /// Owning project.
        project_id: String,
        /// File relative to the project root.
        path: String,
    },
    /// Editor save (`files.write`, v1 `saveBuffer`): atomic
    /// replace; `expected_version` makes a newer file on disk
    /// a CONFLICT the conflict bar decides, never a silent
    /// overwrite.
    FileSave {
        /// Owning project.
        project_id: String,
        /// File relative to the project root.
        path: String,
        /// Buffer text as typed (the settle compares it with
        /// the live buffer: typed-during-save stays dirty).
        content: String,
        /// Disk version the buffer is based on, when known.
        expected_version: Option<String>,
        /// Legacy encoding the file was read in; the save
        /// writes it back in that encoding. `None` = UTF-8.
        encoding: Option<String>,
        /// The user chose Convert to UTF-8 on this save.
        convert_to_utf8: bool,
    },
    /// PRs & issues list.
    Links {
        /// Owning project.
        project_id: String,
        /// Pull requests or issues.
        kind: LinksKind,
        /// `open` | `closed` | `all`.
        state: String,
    },
    /// Artifacts list page (`threads.artifacts.list`).
    Artifacts {
        /// Thread whose artifact receipts are read.
        thread_id: String,
        /// Page cursor; `None` = newest page.
        before_seq: Option<i64>,
    },
    /// Notes list (`notes.list`, all scopes; the pane filters).
    Notes,
    /// Thread-note first save (`notes.update` create form).
    NoteSave {
        /// Thread the note belongs to.
        thread_id: String,
        /// Note body as typed.
        body: String,
    },
    /// New project/global note (`notes.create`).
    NoteCreate {
        /// Owning project; `None` = global scope.
        project_id: Option<String>,
    },
    /// Environment write (commit/push/create PR).
    Git {
        /// Thread whose workspace is written.
        thread_id: String,
        /// Which write.
        action: GitAction,
    },
    /// Artifact publish check: prompt the agent (v1
    /// `publishArtifactPrompt` via send/queue).
    Publish {
        /// Thread to prompt.
        thread_id: String,
        /// Artifact source path.
        path: String,
        /// Existing publication URL, when updating one.
        url: Option<String>,
        /// Thread is running: queue instead of send.
        running: bool,
    },
}

/// `git.status` subset the Environment section paints.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GitRow {
    /// The workspace is a git repository.
    pub is_git: bool,
    /// Checked-out branch; `None` = detached.
    pub branch: Option<String>,
    /// Changed files (Commit trailing count).
    pub dirty_files: u64,
    /// Files with staged changes (Commit subline); absent
    /// from an older daemon.
    pub staged_files: Option<u64>,
    /// Files with unstaged/untracked changes (Commit
    /// subline); absent from an older daemon.
    pub unstaged_files: Option<u64>,
    /// Commits ahead of upstream.
    pub ahead: u64,
    /// Commits behind upstream.
    pub behind: u64,
    /// Push remote name, when one exists.
    pub remote: Option<String>,
    /// Remote URL for the Repository row.
    pub remote_url: Option<String>,
    /// Open PR for the branch: (number, title, url).
    pub pull_request: Option<(u64, String, String)>,
    /// Why a repository reads as not git, when reported.
    pub issue: Option<String>,
}

/// One changed file (`threads.diff` `FileChange` subset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeRow {
    /// Path relative to the workspace.
    pub path: String,
    /// Previous path for a rename (v1 `old_path`); the
    /// changes filter matches it too (f6b138f).
    pub old_path: Option<String>,
    /// Added lines.
    pub additions: u64,
    /// Deleted lines.
    pub deletions: u64,
    /// Generated file (lockfile etc.), badged in the list.
    pub generated: bool,
    /// Binary change (no line counts).
    pub binary: bool,
}

/// One turn checkpoint (Turn source picker data).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnRow {
    /// Turn id for `DiffSource::Turn`.
    pub turn_id: String,
    /// Checkpoint time (ISO), for the Turn label.
    pub created_at: String,
}

/// Changes pane payload: each leg settles on its own so a
/// missing checkpoint never hides the git status (v1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangesData {
    /// `git.status` answer or its error line.
    pub git: Result<GitRow, String>,
    /// `threads.diff` files or its error line.
    pub files: Result<Vec<ChangeRow>, String>,
    /// Branch source base the daemon resolved, when reported.
    pub base: Option<String>,
    /// Turn checkpoints (empty when none/error: v1 ignores).
    pub turns: Vec<TurnRow>,
}

/// One commit-history row (`git.log` `GitLogEntry` subset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitRow {
    /// Full hash.
    pub hash: String,
    /// Author name.
    pub author: String,
    /// Commit date (ISO).
    pub date: String,
    /// Subject line.
    pub subject: String,
    /// Parent hashes (detail line).
    pub parents: Vec<String>,
    /// Ref labels (branch/tag chips).
    pub refs: Vec<String>,
    /// HEAD commit (filled graph node + HEAD chip).
    pub is_head: bool,
    /// Full message (detail body line), when reported.
    pub message: String,
}

/// One Explorer entry (`files.list` `FileEntry`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryRow {
    /// Base name.
    pub name: String,
    /// Path relative to the project root.
    pub path: String,
    /// Directory (expandable) vs file.
    pub is_dir: bool,
}

/// Editor tab payload (`files.read` subset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileData {
    /// File text (empty for binary).
    pub content: String,
    /// Read hit the byte cap.
    pub truncated: bool,
    /// Binary file: no text to paint.
    pub binary: bool,
    /// On-disk size in bytes.
    pub size: u64,
    /// Opaque on-disk version (mtime/size); a save sends it
    /// back as `expected_version` (v1 buffer `version`).
    pub version: Option<String>,
    /// Legacy encoding `content` was decoded from; `None`
    /// is UTF-8. A save writes back in this encoding.
    pub encoding: Option<String>,
    /// Outside the workspace, user-allowed: nothing writes
    /// to it (v1 `read_only`).
    pub read_only: bool,
}

impl FileData {
    /// v1 `editable`: a text file up to 2MiB, fully read,
    /// writable. Anything else paints read-only.
    pub fn editable(&self) -> bool {
        !self.binary && !self.truncated && !self.read_only && self.size <= EDITABLE_BYTES
    }
}

/// Why a PR row sits where it does (v1 `rowReason` tone).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReasonTone {
    /// Ready/approved.
    Success,
    /// Conflicts/failing/changes requested.
    Danger,
    /// Behind/blocked/running.
    Warning,
    /// Draft/needs review/open/merged/closed.
    Neutral,
    /// In queue/auto-merge.
    Info,
}

/// One pull-request row, reason folded at parse time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRow {
    /// PR number.
    pub number: u64,
    /// Title.
    pub title: String,
    /// Web URL.
    pub url: String,
    /// v1 `rowReason` label ("Needs review", "2 failing", …).
    pub reason: String,
    /// Reason tone for glyph/colour.
    pub tone: ReasonTone,
    /// Added lines, when reported.
    pub additions: Option<u64>,
    /// Deleted lines, when reported.
    pub deletions: Option<u64>,
}

/// One issue row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueRow {
    /// Issue number.
    pub number: u64,
    /// Title.
    pub title: String,
    /// Label names (first two paint).
    pub labels: Vec<String>,
    /// PR numbers that close it.
    pub linked: Vec<u64>,
}

/// PRs/issues payload; per-repo failures ride along (v1 shows
/// the failing repo names above the problem line).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LinksData {
    /// Pull requests (kind = Pulls).
    pub pulls: Vec<PullRow>,
    /// Issues (kind = Issues).
    pub issues: Vec<IssueRow>,
    /// Repos whose list failed: "name: error" lines.
    pub failures: Vec<String>,
    /// More issues exist past this page.
    pub has_more: bool,
}

/// Artifact publication state (v1 `artifactView` status).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactStatus {
    /// Receipt carries a claude.ai URL.
    Published,
    /// Tool call still running (no output yet).
    Publishing,
    /// Tool call errored.
    Failed,
    /// Finished without a publication URL.
    Completed,
}

impl ArtifactStatus {
    /// Card status line (v1 Artifacts pane copy).
    pub fn label(self) -> &'static str {
        match self {
            Self::Published => "Published on Claude",
            Self::Publishing => "Waiting for Claude to publish",
            Self::Failed => "Publication failed",
            Self::Completed => "Check Claude\u{2019}s publication result",
        }
    }
}

/// One artifact card (v1 `ArtifactView`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactRow {
    /// Receipt sequence (card key + page cursor).
    pub seq: i64,
    /// Card title.
    pub title: String,
    /// Source file path, when the receipt names one.
    pub path: Option<String>,
    /// Publication URL, when published.
    pub url: Option<String>,
    /// Publication state.
    pub status: ArtifactStatus,
}

/// One note row (`notes.list` `NoteSummary` subset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteRow {
    /// Note id.
    pub id: String,
    /// `global` | `project` | `thread` scope word.
    pub scope: String,
    /// Owning project, when scoped to one.
    pub project_id: Option<String>,
    /// Owning thread for a thread note.
    pub thread_id: Option<String>,
    /// Title (thread notes carry the thread title).
    pub title: String,
    /// Plain-text body excerpt.
    pub preview: String,
    /// Checklist progress (done, total); total 0 = none.
    pub checklist: (u64, u64),
    /// Pinned notes section first.
    pub pinned: bool,
    /// Content revision.
    pub revision: u64,
    /// Last update (ISO), relative label painted.
    pub updated_at: String,
    /// In Recently deleted: hidden from the pane.
    pub deleted: bool,
}

/// A settled dock fetch payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DockData {
    /// Changes pane legs.
    Changes(Box<ChangesData>),
    /// History page + whether older commits exist.
    History {
        /// Commits, newest first.
        commits: Vec<CommitRow>,
        /// Older page exists.
        has_more: bool,
    },
    /// Explorer listing for one directory.
    Tree(Vec<EntryRow>),
    /// Explorer search hit paths.
    Search(Vec<String>),
    /// Editor file content.
    File(FileData),
    /// Editor save landed (`files.write` result).
    FileSaved {
        /// New on-disk version after the save.
        version: String,
        /// New on-disk size in bytes.
        size: u64,
    },
    /// PRs/issues page.
    Links(LinksData),
    /// Artifacts page + next cursor.
    Artifacts {
        /// Cards, newest first.
        items: Vec<ArtifactRow>,
        /// Cursor for the older page, when one exists.
        next_before_seq: Option<i64>,
    },
    /// All notes (pane filters by scope).
    Notes(Vec<NoteRow>),
    /// Saved/created note id + revision.
    NoteSaved {
        /// Note id.
        id: String,
        /// Revision after the save.
        revision: u64,
    },
    /// Environment write / publish notice line (v1 toast copy).
    Notice(String),
    /// `github.pr.create` answer: the opened pull request
    /// (auto-followed, v1 `autoFollowPull`).
    PrCreated {
        /// PR number.
        number: u64,
        /// PR title.
        title: String,
        /// Web URL.
        url: String,
        /// State word when reported (`OPEN` follows).
        state: Option<String>,
    },
}

fn str_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn opt_str(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn u64_field(value: &Value, key: &str) -> u64 {
    value.get(key).and_then(Value::as_u64).unwrap_or(0)
}

fn bool_field(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn str_list(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// Parses `git.status`.
pub fn parse_git(result: &Value) -> GitRow {
    let pull_request = result.get("pull_request").and_then(|pr| {
        let number = pr.get("number").and_then(Value::as_u64)?;
        Some((
            number,
            str_field(pr, "title").to_owned(),
            str_field(pr, "url").to_owned(),
        ))
    });
    GitRow {
        is_git: bool_field(result, "is_git"),
        branch: opt_str(result, "branch"),
        dirty_files: u64_field(result, "dirty_files"),
        staged_files: result.get("staged_files").and_then(Value::as_u64),
        unstaged_files: result.get("unstaged_files").and_then(Value::as_u64),
        ahead: u64_field(result, "ahead"),
        behind: u64_field(result, "behind"),
        remote: opt_str(result, "remote"),
        remote_url: opt_str(result, "remote_url"),
        pull_request,
        issue: opt_str(result, "issue"),
    }
}

/// Parses `threads.diff` into (files, resolved base).
/// Generated files sort last (v1 `orderFilesGeneratedLast`).
pub fn parse_diff(result: &Value) -> (Vec<ChangeRow>, Option<String>) {
    let mut files: Vec<ChangeRow> = result
        .get("files")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| !str_field(row, "path").is_empty())
                .map(|row| ChangeRow {
                    path: str_field(row, "path").to_owned(),
                    old_path: opt_str(row, "old_path"),
                    additions: u64_field(row, "additions"),
                    deletions: u64_field(row, "deletions"),
                    generated: bool_field(row, "generated"),
                    binary: bool_field(row, "binary"),
                })
                .collect()
        })
        .unwrap_or_default();
    files.sort_by_key(|file| file.generated);
    (files, opt_str(result, "base"))
}

/// Parses `threads.checkpoints`.
pub fn parse_turns(result: &Value) -> Vec<TurnRow> {
    result
        .get("checkpoints")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| !str_field(row, "turn_id").is_empty())
                .map(|row| TurnRow {
                    turn_id: str_field(row, "turn_id").to_owned(),
                    created_at: str_field(row, "created_at").to_owned(),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Parses `git.log` into (commits, has_more).
pub fn parse_history(result: &Value) -> (Vec<CommitRow>, bool) {
    let commits = result
        .get("commits")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| !str_field(row, "hash").is_empty())
                .map(|row| CommitRow {
                    hash: str_field(row, "hash").to_owned(),
                    author: str_field(row, "author").to_owned(),
                    date: str_field(row, "date").to_owned(),
                    subject: str_field(row, "subject").to_owned(),
                    parents: str_list(row, "parents"),
                    refs: str_list(row, "refs"),
                    is_head: bool_field(row, "is_head"),
                    message: str_field(row, "message").to_owned(),
                })
                .collect()
        })
        .unwrap_or_default();
    (commits, bool_field(result, "has_more"))
}

/// Parses `files.list`; directories first, then name (v1 tree
/// sort), so seeded order (docs/src/tests, files) holds live.
pub fn parse_tree(result: &Value) -> Vec<EntryRow> {
    let mut entries: Vec<EntryRow> = result
        .get("entries")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| !str_field(row, "path").is_empty())
                .map(|row| EntryRow {
                    name: {
                        let name = str_field(row, "name");
                        if name.is_empty() {
                            str_field(row, "path")
                                .rsplit('/')
                                .next()
                                .unwrap_or_default()
                                .to_owned()
                        } else {
                            name.to_owned()
                        }
                    },
                    path: str_field(row, "path").to_owned(),
                    is_dir: str_field(row, "kind") == "directory",
                })
                .collect()
        })
        .unwrap_or_default();
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    entries
}

/// Parses `files.search` hit paths.
pub fn parse_search(result: &Value) -> Vec<String> {
    str_list(result, "files")
}

/// Parses `files.read`.
pub fn parse_file(result: &Value) -> FileData {
    FileData {
        content: str_field(result, "content").to_owned(),
        truncated: bool_field(result, "truncated"),
        binary: bool_field(result, "binary"),
        size: u64_field(result, "size"),
        version: opt_str(result, "version"),
        encoding: opt_str(result, "encoding"),
        read_only: bool_field(result, "read_only"),
    }
}

/// Parses `files.write` (`FilesWriteResult`).
pub fn parse_file_saved(result: &Value) -> DockData {
    DockData::FileSaved {
        version: str_field(result, "version").to_owned(),
        size: u64_field(result, "size"),
    }
}

/// A save refused because the file moved on disk (v1
/// `writeBuffer`: CONFLICT `-32004` or /changed on disk/).
/// The daemon client settles errors as message strings, so
/// the message arm is the one that can fire here.
pub fn save_conflicted(reason: &str) -> bool {
    reason.contains("changed on disk")
}

/// A save refused because the text holds characters the
/// file's legacy encoding cannot represent (v1
/// /cannot be saved in ([^.]+)\./): the encoding named, for
/// the Convert to UTF-8 bar.
pub fn save_convert_encoding(reason: &str) -> Option<String> {
    let rest = reason.split("cannot be saved in ").nth(1)?;
    let encoding = rest.split('.').next()?.trim();
    (!encoding.is_empty()).then(|| encoding.to_owned())
}

/// v1 `rowReason` (packages/koko-client pullRequests.ts):
/// merged/closed > draft > conflicts > failing checks >
/// changes requested > behind > queue/auto-merge > running >
/// needs review > ready/blocked/approved > open.
pub fn pull_reason(pr: &Value) -> (String, ReasonTone) {
    let state = str_field(pr, "state").to_uppercase();
    if state == "MERGED" {
        return ("Merged".into(), ReasonTone::Neutral);
    }
    if state == "CLOSED" {
        return ("Closed".into(), ReasonTone::Neutral);
    }
    if bool_field(pr, "is_draft") {
        return ("Draft".into(), ReasonTone::Neutral);
    }
    let mss = str_field(pr, "merge_state_status").to_uppercase();
    if str_field(pr, "mergeable") == "CONFLICTING" || mss == "DIRTY" {
        return ("Conflicts".into(), ReasonTone::Danger);
    }
    let checks = pr.get("checks_summary");
    let failed = checks.map_or(0, |c| u64_field(c, "failed"));
    if failed > 0 {
        return (format!("{failed} failing"), ReasonTone::Danger);
    }
    let decision = str_field(pr, "review_decision").to_uppercase();
    if decision == "CHANGES_REQUESTED" {
        return ("Changes requested".into(), ReasonTone::Danger);
    }
    if mss == "BEHIND" {
        return ("Behind".into(), ReasonTone::Warning);
    }
    if let Some(queue) = pr.get("merge_queue").filter(|q| !q.is_null()) {
        return (
            format!("In queue \u{b7} #{}", u64_field(queue, "position")),
            ReasonTone::Info,
        );
    }
    if pr.get("auto_merge").is_some_and(|a| !a.is_null()) {
        return ("Auto-merge on".into(), ReasonTone::Info);
    }
    let pending = checks.map_or(0, |c| u64_field(c, "pending"));
    if pending > 0 {
        return (format!("{pending} running"), ReasonTone::Warning);
    }
    if decision == "REVIEW_REQUIRED" {
        return ("Needs review".into(), ReasonTone::Neutral);
    }
    let mergeable = matches!(mss.as_str(), "CLEAN" | "HAS_HOOKS" | "UNSTABLE");
    if decision == "APPROVED" {
        return if mergeable {
            ("Ready".into(), ReasonTone::Success)
        } else if mss == "BLOCKED" {
            ("Blocked".into(), ReasonTone::Warning)
        } else {
            ("Approved".into(), ReasonTone::Success)
        };
    }
    if matches!(mss.as_str(), "CLEAN" | "HAS_HOOKS") {
        return ("Ready".into(), ReasonTone::Success);
    }
    if mss == "BLOCKED" {
        return ("Blocked".into(), ReasonTone::Warning);
    }
    ("Open".into(), ReasonTone::Neutral)
}

fn parse_failures(result: &Value) -> Vec<String> {
    result
        .get("repos")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| !bool_field(row, "skipped"))
                .filter_map(|row| {
                    let error = opt_str(row, "error")?;
                    let name = opt_str(row, "name").unwrap_or_else(|| "Repository".into());
                    Some(format!("{name}: {error}"))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Parses `github.pr.list`.
pub fn parse_pulls(result: &Value) -> LinksData {
    let pulls = result
        .get("pull_requests")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let number = row.get("number").and_then(Value::as_u64)?;
                    let (reason, tone) = pull_reason(row);
                    Some(PullRow {
                        number,
                        title: str_field(row, "title").to_owned(),
                        url: str_field(row, "url").to_owned(),
                        reason,
                        tone,
                        additions: row.get("additions").and_then(Value::as_u64),
                        deletions: row.get("deletions").and_then(Value::as_u64),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    LinksData {
        pulls,
        failures: parse_failures(result),
        ..LinksData::default()
    }
}

/// Parses `github.issue.list`.
pub fn parse_issues(result: &Value) -> LinksData {
    let issues = result
        .get("issues")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let number = row.get("number").and_then(Value::as_u64)?;
                    let labels = row
                        .get("labels")
                        .and_then(Value::as_array)
                        .map(|labels| {
                            labels
                                .iter()
                                .map(|label| str_field(label, "name").to_owned())
                                .filter(|name| !name.is_empty())
                                .collect()
                        })
                        .unwrap_or_default();
                    let linked = row
                        .get("linked_pull_requests")
                        .and_then(Value::as_array)
                        .map(|rows| rows.iter().filter_map(Value::as_u64).collect())
                        .unwrap_or_default();
                    Some(IssueRow {
                        number,
                        title: str_field(row, "title").to_owned(),
                        labels,
                        linked,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    LinksData {
        issues,
        failures: parse_failures(result),
        has_more: bool_field(result, "has_more"),
        ..LinksData::default()
    }
}

/// A claude.ai artifact URL, exactly as v1 `claudeArtifactUrl`
/// accepts one: https, host claude.ai, no port/credentials,
/// `/artifacts/<id>` in the path.
fn claude_artifact_url(value: &str) -> Option<String> {
    if value.chars().any(char::is_whitespace) {
        return None;
    }
    let rest = value.strip_prefix("https://claude.ai")?;
    if rest.starts_with(':') || rest.starts_with('@') {
        return None;
    }
    let path = rest.split(['?', '#']).next().unwrap_or(rest);
    let mut segments = path.split('/').filter(|s| !s.is_empty());
    if segments.next() != Some("artifacts") || segments.next().is_none() {
        return None;
    }
    Some(value.to_owned())
}

/// Finds a publication URL in a receipt output (v1
/// `publishedUrl`: exact URL fields first, then any string,
/// bounded walk).
fn published_url(output: &Value) -> Option<String> {
    fn visit(value: &Value, budget: &mut u32) -> Option<String> {
        if *budget == 0 {
            return None;
        }
        *budget -= 1;
        match value {
            Value::String(text) => {
                if text.len() < 2048
                    && let Some(url) = claude_artifact_url(text)
                {
                    return Some(url);
                }
                for token in text.split(|c: char| c.is_whitespace() || "\"'<>)]".contains(c)) {
                    let token = token.trim_end_matches(['.', ',']);
                    if let Some(url) = claude_artifact_url(token) {
                        return Some(url);
                    }
                }
                None
            }
            Value::Array(rows) => rows.iter().find_map(|row| visit(row, budget)),
            Value::Object(fields) => {
                for key in ["url", "artifact_url", "published_url", "share_url"] {
                    if let Some(Value::String(text)) = fields.get(key)
                        && let Some(url) = claude_artifact_url(text)
                    {
                        return Some(url);
                    }
                }
                fields.values().find_map(|row| visit(row, budget))
            }
            _ => None,
        }
    }
    visit(output, &mut 256)
}

/// Parses `threads.artifacts.list` (v1 `artifactView`: only
/// native Artifact receipts, `list` actions dropped).
pub fn parse_artifacts(result: &Value) -> (Vec<ArtifactRow>, Option<i64>) {
    let items = result
        .get("artifacts")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let call = row.get("call")?;
                    if str_field(call, "name") != "Artifact" {
                        return None;
                    }
                    let input = call.get("input")?;
                    if str_field(input, "action") == "list" {
                        return None;
                    }
                    let path = opt_str(input, "file_path");
                    let is_error = bool_field(row, "is_error");
                    let output = row.get("output").cloned().unwrap_or(Value::Null);
                    let url = if is_error {
                        None
                    } else {
                        published_url(&output)
                    };
                    let title = opt_str(input, "title").unwrap_or_else(|| {
                        path.as_deref()
                            .and_then(|p| p.rsplit(['/', '\\']).next())
                            .filter(|name| !name.is_empty())
                            .unwrap_or("Claude artifact")
                            .to_owned()
                    });
                    let status = if is_error {
                        ArtifactStatus::Failed
                    } else if url.is_some() {
                        ArtifactStatus::Published
                    } else if output.is_null() {
                        ArtifactStatus::Publishing
                    } else {
                        ArtifactStatus::Completed
                    };
                    Some(ArtifactRow {
                        seq: row.get("seq").and_then(Value::as_i64).unwrap_or(0),
                        title,
                        path,
                        url,
                        status,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let next = result.get("next_before_seq").and_then(Value::as_i64);
    (items, next)
}

/// Parses `notes.list`.
pub fn parse_notes(result: &Value) -> Vec<NoteRow> {
    result
        .get("notes")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| !str_field(row, "id").is_empty())
                .map(|row| {
                    let checklist = row.get("checklist");
                    NoteRow {
                        id: str_field(row, "id").to_owned(),
                        scope: str_field(row, "scope").to_owned(),
                        project_id: opt_str(row, "project_id"),
                        thread_id: opt_str(row, "thread_id"),
                        title: str_field(row, "title").to_owned(),
                        preview: str_field(row, "preview").to_owned(),
                        checklist: (
                            checklist.map_or(0, |c| u64_field(c, "done")),
                            checklist.map_or(0, |c| u64_field(c, "total")),
                        ),
                        pinned: bool_field(row, "pinned"),
                        revision: u64_field(row, "revision"),
                        updated_at: str_field(row, "updated_at").to_owned(),
                        deleted: row.get("deleted_at").is_some_and(|v| !v.is_null()),
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Environment-write notice copy (v1 Diff `run` toasts).
pub fn git_notice(action: GitAction, result: &Value) -> String {
    match action {
        GitAction::Commit => {
            let ahead = u64_field(result, "ahead");
            let suffix = if ahead > 0 {
                format!(" \u{b7} \u{2191}{ahead}")
            } else {
                String::new()
            };
            format!("Committed \u{b7} {}{suffix}", str_field(result, "message"))
        }
        GitAction::Push => format!(
            "Pushed \u{b7} {} \u{2192} {}",
            str_field(result, "branch"),
            str_field(result, "remote")
        ),
        GitAction::CreatePr => format!(
            "Pull request opened \u{b7} #{} {}",
            u64_field(result, "number"),
            str_field(result, "title")
        ),
    }
}

/// Artifact publish prompt (v1 `publishArtifactPrompt`).
pub fn publish_prompt(path: &str, url: Option<&str>) -> String {
    let update = url.map_or_else(String::new, |url| {
        format!(
            " Update {} only if the tool supports that publication, preserving its URL and version history.",
            json!(url)
        )
    });
    format!(
        "Check whether a publishing tool is actually available in this session before attempting to publish {}. Koko does not supply Claude's hosted Artifact tool. If no publishing tool is available, explain that limitation and link the local file for preview. Do not promise that another message or turn will make the tool available. If a suitable tool is available, use its documented inputs.{update} Preserve the file's functionality. Never force an overwrite of a newer version. Claim publication only after a successful tool receipt, and report the URL returned by that tool.",
        json!(path)
    )
}

/// Repository label from a remote URL (v1 Environment row:
/// `owner/repo`, `.git` and scp-style prefix stripped).
pub fn repo_label(remote_url: &str) -> String {
    let trimmed = remote_url
        .trim()
        .trim_end_matches('/')
        .trim_end_matches(".git");
    let path = match trimmed.rsplit_once("://") {
        // https://host/owner/repo: drop the host segment.
        Some((_, rest)) => rest.split_once('/').map_or(rest, |(_, rest)| rest),
        // git@host:owner/repo (scp-style): drop up to the colon.
        None => trimmed
            .split_once(':')
            .map_or(trimmed, |(_, rest)| rest.trim_start_matches('/')),
    };
    let mut parts = path.rsplit('/');
    match (parts.next(), parts.next()) {
        (Some(repo), Some(owner)) if !owner.is_empty() && !repo.is_empty() => {
            format!("{owner}/{repo}")
        }
        _ => path.to_owned(),
    }
}

/// Days since the Unix epoch for an ISO date prefix
/// (`YYYY-MM-DD`), civil-date algorithm; `None` if unparsable.
fn iso_days(iso: &str) -> Option<i64> {
    let mut parts = iso.get(..10)?.split('-');
    let year: i64 = parts.next()?.parse().ok()?;
    let month: i64 = parts.next()?.parse().ok()?;
    let day: i64 = parts.next()?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// (year, month, day) for epoch days (inverse of `iso_days`).
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (
        if month <= 2 { y + 1 } else { y },
        u32::try_from(month).unwrap_or(1),
        u32::try_from(day).unwrap_or(1),
    )
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Commit row date (v1 `commitDate`: "Dec 9", year when the
/// commit is not from the current year). `now_days` is epoch
/// days today; unparsable dates paint empty (v1).
pub fn commit_date(iso: &str, now_days: i64) -> String {
    let Some(days) = iso_days(iso) else {
        return String::new();
    };
    let (year, month, day) = civil(days);
    let (now_year, _, _) = civil(now_days);
    let name = MONTHS
        .get(usize::try_from(month).unwrap_or(1).saturating_sub(1))
        .copied()
        .unwrap_or("");
    if year == now_year {
        format!("{name} {day}")
    } else {
        format!("{name} {day}, {year}")
    }
}

/// Note row relative time, compact ("2w" in the seeded refs):
/// minutes/hours/days/weeks/months/years, "now" under a minute.
pub fn relative_time(iso: &str, now_secs: i64) -> String {
    let Some(days) = iso_days(iso) else {
        return String::new();
    };
    let time = iso.get(11..19).unwrap_or("");
    let mut parts = time.split(':');
    let secs_of_day: i64 = [3600, 60, 1]
        .iter()
        .map(|unit| {
            parts
                .next()
                .and_then(|p| p.parse::<i64>().ok())
                .unwrap_or(0)
                * unit
        })
        .sum();
    let delta = now_secs - (days * 86_400 + secs_of_day);
    if delta < 60 {
        return "now".into();
    }
    let minutes = delta / 60;
    if minutes < 60 {
        return format!("{minutes}m");
    }
    let hours = minutes / 60;
    if hours < 24 {
        return format!("{hours}h");
    }
    let days = hours / 24;
    if days < 7 {
        return format!("{days}d");
    }
    if days < 30 {
        return format!("{}w", days / 7);
    }
    if days < 365 {
        return format!("{}mo", days / 30);
    }
    format!("{}y", days / 365)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diff_source_params_match_v1() {
        assert_eq!(DiffSource::Thread.params(), json!({"kind": "thread"}));
        assert_eq!(
            DiffSource::Turn {
                turn_id: "t3".into()
            }
            .params(),
            json!({"kind": "turn", "turn_id": "t3"})
        );
        assert_eq!(
            DiffSource::Branch { base: None }.params(),
            json!({"kind": "branch"})
        );
        assert_eq!(
            DiffSource::Commit {
                commit: "a41f9c2".into()
            }
            .params(),
            json!({"kind": "commit", "commit": "a41f9c2"})
        );
    }

    #[test]
    fn parses_seed_shaped_changes_history_tree() {
        let git = parse_git(&json!({
            "is_git": true, "branch": "main", "dirty_files": 3,
            "staged_files": 1, "unstaged_files": 2,
            "ahead": 1, "behind": 0, "remote": "origin",
            "remote_url": "https://github.com/efrizalde/alpha-service",
            "pull_request": null,
        }));
        assert_eq!(git.branch.as_deref(), Some("main"));
        assert_eq!(git.dirty_files, 3);
        assert_eq!(git.staged_files, Some(1));
        assert_eq!(git.unstaged_files, Some(2));
        // Older daemon omits both: no subline, never faked.
        let old = parse_git(&json!({"is_git": true, "dirty_files": 1}));
        assert_eq!(old.staged_files, None);
        assert_eq!(old.unstaged_files, None);
        assert_eq!(
            repo_label(git.remote_url.as_deref().unwrap()),
            "efrizalde/alpha-service"
        );
        assert_eq!(
            repo_label("git@github.com:efrizalde/alpha-service.git"),
            "efrizalde/alpha-service"
        );
        let (files, _) = parse_diff(&json!({"files": [
            {"path": "Cargo.lock", "additions": 12, "deletions": 12,
             "generated": true},
            {"path": "src/payments/webhook.rs", "additions": 42,
             "deletions": 18},
            {"path": "", "additions": 1, "deletions": 0},
        ]}));
        assert_eq!(files.len(), 2, "blank paths dropped");
        assert_eq!(files[0].path, "src/payments/webhook.rs", "generated last");
        assert!(files[1].generated);
        let (commits, has_more) = parse_history(&json!({
            "commits": [{"hash": "a41f9c2e", "author": "Grope",
                "date": "2026-12-09T08:42:00Z", "subject": "Retry",
                "refs": ["main"], "is_head": true,
                "parents": ["9f31c2a"]}],
            "has_more": true,
        }));
        assert!(has_more);
        assert_eq!(commits[0].parents, ["9f31c2a"]);
        // 2026-12-23 is epoch day 20810.
        assert_eq!(commit_date(&commits[0].date, 20_810), "Dec 9");
        assert_eq!(commit_date("2025-01-02T00:00:00Z", 20_810), "Jan 2, 2025");
        assert_eq!(commit_date("junk", 20_810), "");
        let tree = parse_tree(&json!({"entries": [
            {"name": "README.md", "path": "README.md", "kind": "file"},
            {"name": "src", "path": "src", "kind": "directory"},
            {"name": "Cargo.toml", "path": "Cargo.toml", "kind": "file"},
        ]}));
        assert_eq!(tree[0].name, "src", "directories first");
        assert_eq!(tree[1].name, "Cargo.toml");
    }

    #[test]
    fn pull_reason_matches_v1_precedence() {
        let reason = |pr: Value| pull_reason(&pr).0;
        assert_eq!(
            reason(
                json!({"state": "OPEN", "review_decision": "REVIEW_REQUIRED",
                          "merge_state_status": "BLOCKED"})
            ),
            "Needs review"
        );
        assert_eq!(
            reason(json!({"state": "OPEN", "review_decision": "APPROVED",
                          "merge_state_status": "CLEAN"})),
            "Ready"
        );
        assert_eq!(
            reason(json!({"state": "OPEN", "is_draft": true,
                          "checks_summary": {"failed": 2}})),
            "Draft",
            "draft beats failing checks"
        );
        assert_eq!(
            reason(json!({"state": "OPEN",
                          "checks_summary": {"failed": 2, "pending": 1}})),
            "2 failing"
        );
        assert_eq!(reason(json!({"state": "MERGED"})), "Merged");
        assert_eq!(reason(json!({"state": "OPEN"})), "Open");
        let links = parse_pulls(&json!({
            "pull_requests": [{"number": 128, "title": "Retry",
                "url": "https://github.com/x/y/pull/128", "state": "OPEN",
                "additions": 193, "deletions": 24}],
            "repos": [{"name": "api", "error": "gh failed"},
                      {"name": "docs", "skipped": true, "error": "no remote"}],
        }));
        assert_eq!(links.pulls[0].additions, Some(193));
        assert_eq!(links.failures, ["api: gh failed"], "skipped repos quiet");
    }

    #[test]
    fn artifact_view_and_notes_parse() {
        let (items, next) = parse_artifacts(&json!({
            "artifacts": [
                {"seq": 41, "call": {"id": "a", "name": "Artifact",
                    "input": {"title": "Dash", "file_path": "artifacts/d.html"}},
                 "output": {"url": "https://claude.ai/artifacts/dash"},
                 "is_error": false},
                {"seq": 38, "call": {"id": "b", "name": "Artifact",
                    "input": {"title": "List", "file_path": "artifacts/c.html"}},
                 "output": {"status": "completed"}, "is_error": false},
                {"seq": 37, "call": {"id": "c", "name": "Artifact",
                    "input": {"action": "list"}}, "output": null,
                 "is_error": false},
                {"seq": 36, "call": {"id": "d", "name": "Other",
                    "input": {}}, "output": null, "is_error": false},
                {"seq": 35, "call": {"id": "e", "name": "Artifact",
                    "input": {"file_path": "artifacts/x.html"}},
                 "output": "see https://claude.ai/artifacts/x.",
                 "is_error": true},
            ],
            "next_before_seq": 35,
        }));
        assert_eq!(items.len(), 3, "list + non-Artifact receipts dropped");
        assert_eq!(items[0].status, ArtifactStatus::Published);
        assert_eq!(items[1].status, ArtifactStatus::Completed);
        assert_eq!(items[2].status, ArtifactStatus::Failed);
        assert_eq!(items[2].title, "x.html", "title falls back to file name");
        assert_eq!(items[2].url, None, "errored receipt claims no URL");
        assert_eq!(next, Some(35));
        assert!(claude_artifact_url("https://claude.ai/artifacts/x").is_some());
        assert!(claude_artifact_url("https://claude.ai.evil.test/artifacts/x").is_none());
        assert!(claude_artifact_url("https://claude.ai:8443/artifacts/x").is_none());
        let notes = parse_notes(&json!({"notes": [
            {"id": "n1", "scope": "project", "project_id": "alpha",
             "thread_id": null, "title": "Rollout order", "preview": "First",
             "checklist": {"done": 2, "total": 3}, "pinned": true,
             "revision": 1, "updated_at": "2026-12-09T09:20:00Z"},
        ]}));
        assert_eq!(notes[0].checklist, (2, 3));
        // Two weeks after 2026-12-09T09:20Z reads "2w" (seeded refs).
        let then = iso_days("2026-12-09").unwrap() * 86_400 + 9 * 3600 + 20 * 60;
        assert_eq!(
            relative_time("2026-12-09T09:20:00Z", then + 14 * 86_400),
            "2w"
        );
        assert_eq!(relative_time("2026-12-09T09:20:00Z", then + 30), "now");
    }

    #[test]
    fn notices_and_publish_prompt_match_v1_copy() {
        assert_eq!(
            git_notice(
                GitAction::Commit,
                &json!({"message": "Add retry", "ahead": 1})
            ),
            "Committed \u{b7} Add retry \u{b7} \u{2191}1"
        );
        assert_eq!(
            git_notice(
                GitAction::Push,
                &json!({"branch": "main", "remote": "origin"})
            ),
            "Pushed \u{b7} main \u{2192} origin"
        );
        assert_eq!(
            git_notice(
                GitAction::CreatePr,
                &json!({"number": 129, "title": "Retry"})
            ),
            "Pull request opened \u{b7} #129 Retry"
        );
        let prompt = publish_prompt("artifacts/d.html", None);
        assert!(prompt.contains("\"artifacts/d.html\""), "{prompt}");
        assert!(!prompt.contains("Update"), "no update clause unpublished");
        let prompt = publish_prompt("a.html", Some("https://claude.ai/artifacts/x"));
        assert!(prompt.contains("Update \"https://claude.ai/artifacts/x\""));
    }

    #[test]
    fn editor_save_shapes_match_v1() {
        let file = parse_file(&json!({
            "content": "fn main() {}\n", "truncated": false,
            "binary": false, "size": 13, "version": "v1",
            "encoding": "GBK",
        }));
        assert!(file.editable());
        assert_eq!(file.version.as_deref(), Some("v1"));
        assert_eq!(file.encoding.as_deref(), Some("GBK"));
        assert!(!file.read_only);
        // v1 editable: binary / truncated / read-only / over
        // 2MiB all paint read-only.
        for patch in [
            json!({"binary": true}),
            json!({"truncated": true}),
            json!({"read_only": true}),
            json!({"size": EDITABLE_BYTES + 1}),
        ] {
            let mut value = json!({
                "content": "x", "truncated": false,
                "binary": false, "size": 1,
            });
            value
                .as_object_mut()
                .unwrap()
                .extend(patch.as_object().unwrap().clone());
            assert!(!parse_file(&value).editable(), "{patch}");
        }
        assert_eq!(
            parse_file_saved(&json!({"version": "v2", "size": 14})),
            DockData::FileSaved {
                version: "v2".into(),
                size: 14,
            }
        );
        assert!(save_conflicted(
            "src/lib.rs changed on disk since it was read"
        ));
        assert!(!save_conflicted("permission denied"));
        assert_eq!(
            save_convert_encoding("some characters cannot be saved in GBK."),
            Some("GBK".into())
        );
        assert_eq!(save_convert_encoding("permission denied"), None);
    }
}
