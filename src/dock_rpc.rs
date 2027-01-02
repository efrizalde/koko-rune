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
//! `notes.update{thread_id, expected_revision:0, body}` +
//! editor `notes.get{id}` /
//! `notes.update{id, expected_revision, title?, body}` +
//! `notes.create{scope, project_id, title, body}` (v1
//! `notes/store.ts` + `notes/session.ts` at `04b022b`);
//! environment writes `git.commit`/`git.push`/
//! `github.pr.create{thread_id}`; artifact publish prompt via
//! `threads.send`/`queue.add`.

use serde_json::{Value, json};

use crate::settings::On;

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

    /// Identity a queued diff comment revalidates against
    /// (v1 `diffSourceKey`): same source, same turn/commit.
    pub fn comment_key(&self) -> String {
        match self {
            Self::Thread => "thread".into(),
            Self::Turn { turn_id } => format!("turn:{turn_id}"),
            Self::Uncommitted => "uncommitted".into(),
            Self::Staged => "staged".into(),
            Self::Branch { base } => format!("branch:{}", base.as_deref().unwrap_or("")),
            Self::Commit { commit } => format!("commit:{commit}"),
        }
    }
}

/// One per-file git write (v1 `actOnFiles` kinds, #109/#1623):
/// stage, unstage, or discard every path in one daemon call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileVerb {
    /// `git.stage`.
    Stage,
    /// `git.unstage`.
    Unstage,
    /// `git.discard`.
    Discard,
}

impl FileVerb {
    /// RPC method for the verb.
    pub fn method(self) -> &'static str {
        match self {
            Self::Stage => "git.stage",
            Self::Unstage => "git.unstage",
            Self::Discard => "git.discard",
        }
    }

    /// Button verb (v1 batch labels build on this).
    pub fn label(self) -> &'static str {
        match self {
            Self::Stage => "Stage",
            Self::Unstage => "Unstage",
            Self::Discard => "Discard",
        }
    }

    /// Past tense for the done notice (v1 `actOnFiles`).
    pub fn done(self) -> &'static str {
        match self {
            Self::Stage => "Staged",
            Self::Unstage => "Unstaged",
            Self::Discard => "Discarded",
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
        /// An explicit user Refresh: the git-status leg
        /// bypasses the negative cache (#479). Renders,
        /// focus, reconnects and turn settles do not.
        explicit: bool,
    },
    /// Branch base candidates (`git.branches`, v1 loads
    /// once when the Branch source first shows; a failure
    /// leaves the automatic base working, never an error).
    Branches {
        /// Owning project.
        project_id: String,
    },
    /// Per-thread diff layout choice (v1 DiffPane
    /// `chooseLayout`: `threads.update{thread_id,
    /// diff_layout}`, null = follow the device default).
    /// `prev` rides along so a refused write rolls the
    /// checked row back (v1 toastProblem leg).
    DiffLayout {
        /// Thread whose layout is remembered.
        thread_id: String,
        /// "unified" / "split" / `None` for the default.
        layout: Option<String>,
        /// Choice before this pick, for rollback.
        prev: Option<String>,
    },
    /// Whole-source patch for Copy patch (v1 `copyPatch`:
    /// `threads.diff{thread_id, source, include_patch:true}`
    /// with no path).
    CopyPatch {
        /// Thread whose workspace is read.
        thread_id: String,
        /// Diff source the patch belongs to.
        source: DiffSource,
    },
    /// One file's patch for Find in diff (v1 DiffPane find:
    /// `threads.diff{thread_id, source, path,
    /// include_patch:true}`, loaded one file at a time).
    FindPatch {
        /// Thread whose workspace is read.
        thread_id: String,
        /// Diff source the patch belongs to.
        source: DiffSource,
        /// Changed file whose patch loads.
        path: String,
    },
    /// One file's patch for diff line comments (v1 FileDiff
    /// `threads.diff{..., include_patch:true}`): anchors a
    /// new comment, revalidates the file's queue, and (with
    /// the thread source) rechecks turn/commit comments for
    /// stale marking. Same wire call as FindPatch; separate
    /// fetch so find's load bookkeeping stays its own.
    CommentPatch {
        /// Thread whose workspace is read.
        thread_id: String,
        /// Diff source the patch belongs to.
        source: DiffSource,
        /// Changed file whose patch loads.
        path: String,
    },
    /// One file's patch for the Open-all diff tab (v1
    /// FileDiff `threads.diff{..., include_patch:true}`,
    /// loaded when the file card opens). Same wire call as
    /// CommentPatch; separate fetch so the tab's
    /// loading/error/truncated states stay its own.
    DiffPatch {
        /// Thread whose workspace is read.
        thread_id: String,
        /// Diff source the patch belongs to.
        source: DiffSource,
        /// Changed file whose patch loads.
        path: String,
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
        /// An explicit user Retry: bypasses the directory
        /// negative cache (#479); remounts and re-lists do
        /// not.
        explicit: bool,
    },
    /// Explorer search (`files.search`).
    Search {
        /// Owning project.
        project_id: String,
        /// Search text.
        query: String,
        /// Typed search is an explicit action and always
        /// asks; a timed refresh (`false`) is skipped while
        /// the root folder's miss is remembered (#479).
        explicit: bool,
    },
    /// Explorer text search, one batch
    /// (`files.search_content`, v1 Explorer text mode):
    /// capped batches chained by `cursor` until done,
    /// the 1000-match cap, or Stop. `run` names the
    /// search generation; a newer query, toggle, mode
    /// switch, or Stop supersedes it and its late
    /// batches drop.
    ContentSearch {
        /// Owning project.
        project_id: String,
        /// Thread the panel belongs to (v1 `panel`).
        thread_id: String,
        /// Search text, trimmed.
        query: String,
        /// Match case (v1 `case_sensitive`).
        case_sensitive: bool,
        /// Whole word only (v1 `whole_word`).
        whole_word: bool,
        /// Next-batch cursor; `None` = first batch.
        cursor: Option<String>,
        /// Search generation (see above).
        run: u64,
    },
    /// Editor tab content (`files.read`).
    File {
        /// Owning project.
        project_id: String,
        /// File relative to the project root.
        path: String,
        /// Reopen-as override (v1 `readFile` encoding):
        /// decode as this encoding instead of detecting.
        /// `None` omits the param, like v1 `undefined`.
        encoding: Option<String>,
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
        /// Issues page offset (v1 "Show more issues"
        /// appends at the loaded count); 0 = first page
        /// and every pull-request list.
        offset: u64,
    },
    /// One pull request's detail (`github.pr.detail
    /// {project_id, number, repo?}`, v1 pulls detail /
    /// `prCall`): row press in PRs & issues.
    PullDetail {
        /// Owning project.
        project_id: String,
        /// Pull-request number.
        number: u64,
        /// Group member path, when the row named one.
        repo: Option<String>,
    },
    /// One issue's detail (`github.issue.detail
    /// {project_id, number, repo?}`, v1 `useIssue`):
    /// row press in PRs & issues.
    IssueDetail {
        /// Owning project.
        project_id: String,
        /// Issue number.
        number: u64,
        /// Group member path, when the row named one.
        repo: Option<String>,
    },
    /// One timeline page (`github.pr.page
    /// {project_id, number, kind: "timeline", page,
    /// cursor?, repo?}`, v1 `useTimeline`): row press in
    /// PRs & issues, then Load more at the cursor.
    PullTimeline {
        /// Owning project.
        project_id: String,
        /// Pull-request number.
        number: u64,
        /// Group member path, when the row named one.
        repo: Option<String>,
        /// 1-based page (v1 sends it beside the cursor).
        page: u64,
        /// Previous page's `next_cursor`; `None` = first.
        cursor: Option<String>,
    },
    /// The stored review guide for the open pull
    /// request (`github.pr.guide.get {project_id,
    /// number, repo?, current_head_sha}`, v1 Guide tab
    /// at `2f5f43a`): read once per head, only while
    /// the Guide tab shows.
    PullGuide {
        /// Owning project.
        project_id: String,
        /// Pull-request number.
        number: u64,
        /// Group member path, when the row named one.
        repo: Option<String>,
        /// Head the guide is read against (stale check).
        head_sha: String,
    },
    /// Published check reports for the open pull
    /// request's head (`github.actions.artifacts
    /// {project_id, repo?, head_sha, artifact_id?}`, v1
    /// `Reports` at `4dcaca7`): `artifact_id` 0 lists the
    /// commit's report artifacts, otherwise that
    /// artifact's Markdown/HTML report files are read.
    PullReports {
        /// Owning project.
        project_id: String,
        /// Group member path, when the row named one.
        repo: Option<String>,
        /// Head commit whose reports are listed/read.
        head_sha: String,
        /// 0 = list; otherwise the artifact to read.
        artifact_id: u64,
    },
    /// Post a timeline comment (`github.pr.action`
    /// `{action: "comment", head_sha, inline_comments: []}`,
    /// v1 CommentBox PR arm): `pending_id` names the
    /// optimistic timeline row the settle keeps or drops.
    PullComment {
        /// Owning project.
        project_id: String,
        /// Pull-request number.
        number: u64,
        /// Group member path, when the row named one.
        repo: Option<String>,
        /// Head commit the comment is posted against.
        head_sha: String,
        /// Comment body, trimmed (v1 `send`).
        body: String,
        /// Optimistic row id (`pending:N`, v1).
        pending_id: String,
    },
    /// Rename the title (`github.pr.action`
    /// `{action: "rename", title}`, v1 `useReview`
    /// `rename`): `previous` is the title the settle
    /// rolls back to on refusal.
    PullRename {
        /// Owning project.
        project_id: String,
        /// Pull-request number.
        number: u64,
        /// Group member path, when the row named one.
        repo: Option<String>,
        /// New title, trimmed and checked (v1
        /// `checkTitle`).
        title: String,
        /// Title shown before the optimistic swap.
        previous: String,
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
    /// New project/global note (`notes.create`, v1
    /// `createNote`): palette New note creates empty then
    /// opens the editor; quick capture carries its draft.
    NoteCreate {
        /// Owning project; `None` = global scope.
        project_id: Option<String>,
        /// Title as typed (quick) or empty (new note).
        title: String,
        /// Body as typed (quick) or empty (new note).
        body: String,
        /// Open the editor on settle (v1 `newNote`);
        /// quick capture closes with a saved notice instead.
        open: bool,
    },
    /// One note for the editor (`notes.get`, v1 session load).
    NoteGet {
        /// Note id.
        id: String,
    },
    /// Editor autosave (`notes.update`, v1 session flush:
    /// title omitted for thread notes).
    NoteUpdate {
        /// Note id.
        id: String,
        /// Revision the edit is based on.
        expected_revision: u64,
        /// New title; `None` = thread note (title is the
        /// thread's, v1 omits it).
        title: Option<String>,
        /// Note body as typed.
        body: String,
    },
    /// Per-file write: stage/unstage/discard `paths` in one
    /// call (v1 `actOnFiles`, #1623 batch included).
    GitFiles {
        /// Thread whose workspace is written.
        thread_id: String,
        /// Which write.
        verb: FileVerb,
        /// Every selected path, visible order.
        paths: Vec<String>,
    },
    /// Per-hunk write: stage/unstage one hunk fragment
    /// of one file (v1 `actOnHunk`, #109): `git.stage`/
    /// `git.unstage` with `{thread_id, paths:[path],
    /// patch}`; the daemon validates the fragment and
    /// applies it to the index only.
    GitHunk {
        /// Thread whose workspace is written.
        thread_id: String,
        /// Stage (uncommitted source) or unstage
        /// (staged source); never discard.
        verb: FileVerb,
        /// File the hunk belongs to.
        path: String,
        /// Self-contained fragment (file header + hunk,
        /// v1 `hunkPatch`).
        patch: String,
        /// What moved, for the done notice (v1
        /// `actOnPatch` what: "hunk 1", "2 changed lines").
        what: String,
        /// Line pick: a landed write closes the pick
        /// (v1 `onActLines` resolves true, draft clears;
        /// a failed write keeps it).
        line_pick: bool,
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
    /// One diff blob over HTTP (v1 `diffBlobUrl`:
    /// `GET /threads/{id}/diff-blob?rev&path[&repo][&meta]`):
    /// the rich-Markdown document at one revision, or one
    /// binary side's metadata. `path` is the card key;
    /// `blob_path` is the path at `rev` (old path for a
    /// deleted/renamed before side).
    DiffBlob {
        /// Thread whose workspace is read.
        thread_id: String,
        /// Card path the blob belongs to.
        path: String,
        /// Which preview leg this is.
        want: BlobWant,
        /// Revision to read (`from`/`to` of the range).
        rev: String,
        /// Path at that revision.
        blob_path: String,
        /// Member repo for a group diff, when reported.
        repo: Option<String>,
    },
}

/// Which diff-blob leg a fetch carries (v1 `MarkdownDiff`
/// vs `BinaryDiff` before/after sides).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlobWant {
    /// Rendered Markdown document text.
    Markdown,
    /// Binary metadata before the change.
    BinaryBefore,
    /// Binary metadata after the change.
    BinaryAfter,
}

/// One binary side as the meta route reports it (v1
/// `BlobMetaSide` / missing / error).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlobSide {
    /// Detected format, size, blob id, header bytes.
    Meta {
        /// Detected kind label (`json.kind`).
        label: String,
        /// Byte size.
        size: u64,
        /// Blob object id, when reported.
        oid: Option<String>,
        /// First header bytes as hex.
        header_hex: String,
    },
    /// No blob at that revision (added/deleted side).
    Missing,
    /// The side could not be inspected (v1 words).
    Error(String),
}

/// What one diff-blob fetch settled as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlobOutcome {
    /// Markdown source; `None` = preview unavailable
    /// (v1 `MarkdownDiff` unavailable arm).
    Markdown(Option<String>),
    /// One binary side.
    Binary(BlobSide),
}

/// `git.status` subset the Environment section paints.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GitRow {
    /// The workspace is a git repository.
    pub is_git: bool,
    /// The working folder no longer exists (v1
    /// `GitStatus.missing`): the negative cache remembers
    /// this answer for its window (#479).
    pub missing: bool,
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
    /// Git operation in progress (`merge`, `rebase`, ...);
    /// pauses destructive writes (v1 `stagingBlocker`).
    pub operation: Option<String>,
    /// Files with merge conflicts (Commit blocker copy).
    pub conflicted_files: u64,
    /// Per-file index/worktree state (`git.status` `files`,
    /// v1 `GitFileStatus`): drives per-file and batch
    /// stage/unstage/discard. Empty from an older daemon.
    pub files: Vec<GitFileStatus>,
}

/// One file's index/worktree state (v1 `GitFileStatus`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GitFileStatus {
    /// Path relative to the workspace.
    pub path: String,
    /// Staged changes exist.
    pub staged: bool,
    /// Unstaged changes exist.
    pub unstaged: bool,
    /// Not in git yet.
    pub untracked: bool,
    /// Merge conflict.
    pub conflicted: bool,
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
    /// Change kind (`modified`/`added`/`deleted`/…,
    /// v1 `FileChange.status`): hunk staging only
    /// applies to modified/added files.
    pub status: String,
    /// Member repo in a group diff (v1 `FileChange.repo`);
    /// picks the member range for diff blobs.
    pub repo: Option<String>,
}

/// Commit range a diff compares (v1 `Diff.from`/`to` +
/// group `repos`): the revisions diff blobs read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffRange {
    /// Before revision.
    pub from: String,
    /// After revision.
    pub to: String,
    /// Per-member ranges in a group diff.
    pub repos: Vec<RepoRange>,
}

/// One member repo's range in a group diff.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoRange {
    /// Member repo name (`FileChange.repo` matches it).
    pub repo: String,
    /// Before revision.
    pub from: String,
    /// After revision.
    pub to: String,
}

/// Range for one file (v1 `diffRangeFor`): the member
/// range when the file names a repo the group reports,
/// else the root range; no range, no blob preview.
pub fn diff_range_for(range: Option<&DiffRange>, repo: Option<&str>) -> Option<(String, String)> {
    let range = range?;
    if let Some(repo) = repo
        && let Some(member) = range.repos.iter().find(|member| member.repo == repo)
    {
        return Some((member.from.clone(), member.to.clone()));
    }
    Some((range.from.clone(), range.to.clone()))
}

/// One branch base candidate (v1 `BranchInfo` subset the
/// picker paints; upstream/remote/committed_at unpainted).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchRow {
    /// Branch name (`origin/feature` for remote-tracking).
    pub name: String,
    /// Checked out here: never a base candidate (v1 filter).
    pub is_current: bool,
}

/// Base picker page size (v1 `BASE_PAGE_SIZE`).
pub const BASE_PAGE_SIZE: usize = 32;

/// Candidates matching the picker search (v1 `DiffBaseMenu`):
/// current branch excluded; a blank query keeps daemon
/// order; otherwise case-sensitive hits rank before
/// case-insensitive-only hits (v1 exact-before-folded;
/// diacritic folding is the search lane's, not faked here).
pub fn base_matches<'a>(bases: &'a [BranchRow], query: &str) -> Vec<&'a BranchRow> {
    let candidates: Vec<&BranchRow> = bases.iter().filter(|b| !b.is_current).collect();
    let needle = query.trim();
    if needle.is_empty() {
        return candidates;
    }
    let lower = needle.to_lowercase();
    let (mut exact, mut folded) = (Vec::new(), Vec::new());
    for branch in candidates {
        if branch.name.contains(needle) {
            exact.push(branch);
        } else if branch.name.to_lowercase().contains(&lower) {
            folded.push(branch);
        }
    }
    exact.extend(folded);
    exact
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
    /// Commit range the diff compares, when reported:
    /// rich-Markdown/binary previews read blobs at it.
    pub range: Option<DiffRange>,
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
    /// Graph lane the daemon laid this row out on
    /// (v1 `lane`, default 0).
    pub lane: usize,
    /// Lanes the walk needs at this row (v1
    /// `lane_count`, default 1); the widest row sets
    /// the graph column, past 12 it drops entirely.
    pub lane_count: usize,
    /// Lanes passing straight through this row.
    pub through: Vec<usize>,
    /// Lanes arriving from above into this row's node.
    pub incoming: Vec<usize>,
    /// Lanes leaving this row's node toward its parents.
    pub outgoing: Vec<usize>,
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

/// One entry in a ZIP archive listing (v1 `ArchiveEntry`,
/// 4dcaca7): name as stored (daemon neutralizes control and
/// text-direction characters), sizes as the central
/// directory declares them, ZIP64 resolved daemon-side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveEntry {
    pub name: String,
    /// Uncompressed size in bytes.
    pub size: u64,
    pub compressed_size: u64,
    pub directory: bool,
    pub encrypted: bool,
}

/// Bounded ZIP central-directory listing on a binary
/// `files.read` result (v1 `ArchiveListing`): the daemon
/// reads only the directory, capped, never unpacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveListing {
    pub entries: Vec<ArchiveEntry>,
    /// Entries the directory declares, before the shown cap.
    pub total_entries: u64,
    /// Entries past the cap, or a malformed tail, left out.
    pub truncated: bool,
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
    /// For a binary ZIP container, its bounded entry
    /// listing (v1 `archive`); absent when unlistable.
    pub archive: Option<ArchiveListing>,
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
    /// Draft/needs review/open/closed.
    Neutral,
    /// Merged (v1 `prMerged` purple, #2439).
    Merged,
    /// In queue/auto-merge.
    Info,
}

/// Merge-readiness group (v1 `readinessGroup`); merged/closed
/// pull requests have none and sort last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readiness {
    /// Conflicts, failing checks, changes requested, behind.
    NeedsAttention,
    /// Waiting on reviewers.
    AwaitingReview,
    /// Approved, or clean with no decision required.
    Approved,
    /// Draft.
    Draft,
}

/// How the linked pull requests are ordered (v1 `LinkedSort`);
/// `Updated` is the daemon's order and the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LinkedSort {
    /// Recently updated (daemon order, stacks pulled together).
    #[default]
    Updated,
    /// Merge readiness.
    Readiness,
    /// Blocked on me.
    Blocked,
    /// Number, ascending.
    Number,
}

/// v1 `LINKED_SORTS`, menu order.
pub const LINKED_SORTS: [LinkedSort; 4] = [
    LinkedSort::Updated,
    LinkedSort::Readiness,
    LinkedSort::Blocked,
    LinkedSort::Number,
];

impl LinkedSort {
    /// Menu label (v1 `LINKED_SORTS`).
    pub fn label(self) -> &'static str {
        match self {
            Self::Updated => "Recently updated",
            Self::Readiness => "Merge readiness",
            Self::Blocked => "Blocked on me",
            Self::Number => "Number",
        }
    }

    /// Test-id suffix (v1 `dock-links-sort-{value}`).
    pub fn value(self) -> &'static str {
        match self {
            Self::Updated => "updated",
            Self::Readiness => "readiness",
            Self::Blocked => "blocked",
            Self::Number => "number",
        }
    }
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
    /// Group member path, when the project is a group.
    pub repo: Option<String>,
    /// Head branch (stack key, search).
    pub head: String,
    /// Base branch (stack key).
    pub base: String,
    /// Author login (search).
    pub author: String,
    /// v1 `rowReason` label ("Needs review", "2 failing", …).
    pub reason: String,
    /// Reason tone for glyph/colour.
    pub tone: ReasonTone,
    /// v1 `readinessGroup`, folded at parse time.
    pub readiness: Option<Readiness>,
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
    /// Web URL, when reported.
    pub url: String,
    /// Group member path, when the project is a group.
    pub repo: Option<String>,
    /// Author login (search).
    pub author: String,
    /// OPEN | CLOSED, as the daemon lists it.
    pub state: String,
    /// COMPLETED | NOT_PLANNED | REOPENED, when said.
    pub state_reason: String,
    /// Labels with dot colours (first two paint in
    /// the list, all in the detail).
    pub labels: Vec<PrLabel>,
    /// Assignee logins (v1 `assignees[]`), when any.
    pub assignees: Vec<String>,
    /// Milestone title (v1 `milestone`); empty when
    /// the issue has none.
    pub milestone: String,
    /// PR numbers that close it.
    pub linked: Vec<u64>,
}

/// One issue comment (v1 `IssueComment`): painted as a
/// timeline comment row, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IssueComment {
    /// GitHub node id (the row key).
    pub id: String,
    /// Author login; empty when the account is gone.
    pub author: String,
    /// Comment text (Markdown).
    pub body: String,
    /// RFC 3339 creation time (v1 `created_at`).
    pub created_at: String,
    /// Web URL.
    pub url: String,
}

/// A pull request that closes an issue (v1
/// `IssueLinkedPull`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IssueLinkedPull {
    /// Pull-request number.
    pub number: u64,
    /// Title.
    pub title: String,
    /// Web URL.
    pub url: String,
    /// OPEN | MERGED | CLOSED.
    pub state: String,
}

/// `github.issue.detail` answer (v1 `IssueDetailResult`):
/// the issue record, its description, the first comments
/// (at most 100, oldest first) with the full count, and
/// the titled pull requests that close it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueDetail {
    /// The issue record, fresher than the list row.
    pub issue: IssueRow,
    /// Description body; empty paints v1's placeholder.
    pub body: String,
    /// First comments, oldest first.
    pub comments: Vec<IssueComment>,
    /// All comments; past `comments` the rest read on
    /// GitHub (v1 `unread`).
    pub comment_count: u64,
    /// Titled closing pull requests, when reported.
    pub pull_requests: Vec<IssueLinkedPull>,
}

impl IssueDetail {
    /// Comments past the fetched page (v1 `unread`).
    pub fn unread(&self) -> u64 {
        self.comment_count
            .saturating_sub(self.comments.len() as u64)
    }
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

/// One check on a pull request (`github.pr.detail`
/// `checks[]`, v1 detail checks list).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckRow {
    /// Check name.
    pub name: String,
    /// Run status word (`COMPLETED`, `IN_PROGRESS`, ...).
    pub status: String,
    /// Conclusion word (`SUCCESS`, `FAILURE`, ...), when done.
    pub conclusion: String,
    /// Web URL of the run (v1 `PrCheck.url`); empty when
    /// the daemon sent none, then the row is inert.
    pub url: String,
    /// Branch rules require it (`is_required`); absent
    /// reads not-required, as in v1's group fold.
    pub is_required: bool,
    /// GitLab allowed-to-fail job (`allow_failure`): a
    /// failed result folds skipped, never failed.
    pub allow_failure: bool,
    /// Workflow the job ran in (`workflow_name`), part
    /// of the group key.
    pub workflow_name: String,
    /// Start time (`started_at`, RFC 3339), when sent.
    pub started_at: String,
    /// End time (`completed_at`, RFC 3339); empty while
    /// running.
    pub completed_at: String,
}

/// Conclusions that fail a check (v1 `FAILED` in
/// `pullRequests.ts`).
const CHECK_FAILED: [&str; 6] = [
    "FAILURE",
    "TIMED_OUT",
    "CANCELLED",
    "ACTION_REQUIRED",
    "STARTUP_FAILURE",
    "ERROR",
];

/// One check bucket (v1 `CheckBucket`): failed, then
/// running, passed, skipped — also the group order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckBucket {
    /// A failed conclusion (not allowed to fail).
    Failed,
    /// Queued or running.
    Pending,
    /// Succeeded.
    Passed,
    /// Skipped, neutral, stale, or allowed to fail.
    Skipped,
}

impl CheckBucket {
    /// Sort rank (v1 `GROUP_ORDER`).
    fn rank(self) -> usize {
        match self {
            Self::Failed => 0,
            Self::Pending => 1,
            Self::Passed => 2,
            Self::Skipped => 3,
        }
    }
}

impl CheckRow {
    /// The bucket this check reads as (v1 `checkBucket`,
    /// same rule as the daemon's; paged checks carry
    /// lower-case values, so compare upper-cased).
    pub fn bucket(&self) -> CheckBucket {
        let status = self.status.to_ascii_uppercase();
        let conclusion = self.conclusion.to_ascii_uppercase();
        // A StatusContext reports its state in both fields.
        if matches!(conclusion.as_str(), "PENDING" | "EXPECTED") {
            return CheckBucket::Pending;
        }
        if !status.is_empty()
            && status != "COMPLETED"
            && !matches!(status.as_str(), "SUCCESS" | "FAILURE" | "ERROR")
        {
            return CheckBucket::Pending;
        }
        if conclusion == "SUCCESS" {
            return CheckBucket::Passed;
        }
        if CHECK_FAILED.contains(&conclusion.as_str()) {
            return if self.allow_failure {
                CheckBucket::Skipped
            } else {
                CheckBucket::Failed
            };
        }
        CheckBucket::Skipped
    }

    /// The conclusion in plain words (v1 `checkWord`):
    /// running and queued are told apart.
    pub fn word(&self) -> &'static str {
        let status = self.status.to_ascii_uppercase();
        let conclusion = self.conclusion.to_ascii_uppercase();
        if self.allow_failure && CHECK_FAILED.contains(&conclusion.as_str()) {
            return if conclusion == "CANCELLED" {
                "Cancelled \u{b7} allowed to fail"
            } else {
                "Failed \u{b7} allowed to fail"
            };
        }
        match self.bucket() {
            CheckBucket::Passed => "Passed",
            CheckBucket::Pending => {
                if status.is_empty() {
                    // A commit status: its state is the
                    // conclusion.
                    "Pending"
                } else if matches!(
                    status.as_str(),
                    "QUEUED" | "WAITING" | "PENDING" | "REQUESTED"
                ) {
                    "Queued"
                } else {
                    "Running"
                }
            }
            CheckBucket::Failed => match conclusion.as_str() {
                "CANCELLED" => "Cancelled",
                "TIMED_OUT" => "Timed out",
                "ACTION_REQUIRED" => "Needs action",
                "STARTUP_FAILURE" => "Failed to start",
                "ERROR" => "Error",
                _ => "Failed",
            },
            CheckBucket::Skipped => match conclusion.as_str() {
                "NEUTRAL" => "Neutral",
                "STALE" => "Stale",
                _ => "Skipped",
            },
        }
    }
}

/// Bucket tallies (v1 `PrChecksSummary`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChecksSummary {
    /// Every check counted.
    pub total: u64,
    /// Passed checks.
    pub passed: u64,
    /// Failed checks.
    pub failed: u64,
    /// Running or queued checks.
    pub pending: u64,
    /// Skipped checks.
    pub skipped: u64,
}

impl ChecksSummary {
    /// Tally checks by bucket (v1 `summarizeChecks`).
    pub fn of(checks: &[CheckRow]) -> Self {
        let mut out = Self {
            total: checks.len() as u64,
            ..Self::default()
        };
        for check in checks {
            match check.bucket() {
                CheckBucket::Failed => out.failed += 1,
                CheckBucket::Pending => out.pending += 1,
                CheckBucket::Passed => out.passed += 1,
                CheckBucket::Skipped => out.skipped += 1,
            }
        }
        out
    }

    /// Header line (v1 `checksSummaryLine`): failures
    /// first, empty buckets silent.
    pub fn line(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.failed > 0 {
            parts.push(format!("{} failed", self.failed));
        }
        if self.pending > 0 {
            parts.push(format!("{} running", self.pending));
        }
        if self.passed > 0 {
            parts.push(format!("{} passed", self.passed));
        }
        if self.skipped > 0 {
            parts.push(format!("{} skipped", self.skipped));
        }
        parts.join(" \u{b7} ")
    }

    /// Bar segments failed -> running -> passed
    /// -> skipped (v1 `barSegments`); the count is
    /// the flex weight.
    pub fn bar_segments(&self) -> Vec<(CheckBucket, u64)> {
        [
            (CheckBucket::Failed, self.failed),
            (CheckBucket::Pending, self.pending),
            (CheckBucket::Passed, self.passed),
            (CheckBucket::Skipped, self.skipped),
        ]
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .collect()
    }
}

/// A check name without emoji and pictographs (v1
/// `cleanCheckName`); the pictograph ranges here cover
/// the common blocks, not the full Unicode property.
fn clean_check_name(name: &str) -> String {
    let stripped: String = name
        .chars()
        .filter(|ch| {
            !matches!(
                *ch as u32,
                0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0x200D | 0xFE0F | 0x20E3
            )
        })
        .collect();
    let cleaned = stripped.split_whitespace().collect::<Vec<_>>().join(" ");
    if cleaned.is_empty() {
        name.trim().to_owned()
    } else {
        cleaned
    }
}

/// The job name without its matrix suffix (v1
/// `baseName`): a trailing parenthesized shard tag
/// drops, so shards share one row.
fn check_base_name(name: &str) -> String {
    let cleaned = clean_check_name(name);
    if let Some(open) = cleaned.rfind(" (")
        && cleaned.ends_with(')')
        && !cleaned[open + 2..cleaned.len() - 1].contains(['(', ')'])
    {
        let stripped = cleaned[..open].trim();
        if !stripped.is_empty() {
            return stripped.to_owned();
        }
    }
    cleaned
}

/// "45s", "3m 12s", "1h 4m"
/// (v1 `formatDuration`, whole seconds here).
fn format_check_duration(secs: i64) -> String {
    let total = secs.max(0);
    if total < 60 {
        return format!("{total}s");
    }
    let minutes = total / 60;
    if minutes < 60 {
        return format!("{minutes}m {:02}s", total % 60);
    }
    format!("{}h {:02}m", minutes / 60, minutes % 60)
}

/// Checks folded into one row per job (v1 `CheckGroup`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckGroup {
    /// Stable row key (`workflow::base name`).
    pub key: String,
    /// The job name without its matrix suffix.
    pub label: String,
    /// The worst bucket among its checks.
    pub bucket: CheckBucket,
    /// Any shard is required by the branch rules.
    pub required: bool,
    /// Bucket tallies over its shards.
    pub counts: ChecksSummary,
    /// Shard progress, or the lone non-green word.
    pub detail: String,
    /// Wall-clock first start to last end (to `now`
    /// while running); empty without a start.
    pub elapsed: String,
    /// The link to open: first failing shard, else first.
    pub url: String,
    /// Every shard is still queued (glyph choice).
    pub all_queued: bool,
}

impl CheckGroup {
    /// "Required \u{b7} shards 1/4 done"; empty
    /// for a plain passed check (v1 `groupSubtitle`).
    pub fn subtitle(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if self.required {
            parts.push("Required");
        }
        if !self.detail.is_empty() {
            parts.push(&self.detail);
        }
        parts.join(" \u{b7} ")
    }
}

/// Fold checks into one row per job (v1 `groupChecks`):
/// matrix shards share a row, rows run failed ->
/// running -> passed -> skipped keeping
/// first-seen order inside each bucket. `now_unix`
/// closes a running group's elapsed.
pub fn group_checks(checks: &[CheckRow], now_unix: i64) -> Vec<CheckGroup> {
    let mut order: Vec<String> = Vec::new();
    let mut members: Vec<Vec<&CheckRow>> = Vec::new();
    for check in checks {
        let key = format!("{}::{}", check.workflow_name, check_base_name(&check.name));
        match order.iter().position(|held| held == &key) {
            Some(at) => members[at].push(check),
            None => {
                order.push(key);
                members.push(vec![check]);
            }
        }
    }
    let mut groups: Vec<CheckGroup> = order
        .into_iter()
        .zip(members)
        .map(|(key, members)| {
            let owned: Vec<CheckRow> = members.iter().map(|check| (*check).clone()).collect();
            let counts = ChecksSummary::of(&owned);
            let bucket = [
                CheckBucket::Failed,
                CheckBucket::Pending,
                CheckBucket::Passed,
                CheckBucket::Skipped,
            ]
            .into_iter()
            .find(|bucket| match bucket {
                CheckBucket::Failed => counts.failed > 0,
                CheckBucket::Pending => counts.pending > 0,
                CheckBucket::Passed => counts.passed > 0,
                CheckBucket::Skipped => counts.skipped > 0,
            })
            .unwrap_or(CheckBucket::Skipped);
            let sharded = members.len() > 1;
            let done = counts.total - counts.pending;
            let mut detail = String::new();
            if sharded {
                if counts.pending == 0 && counts.failed > 0 {
                    detail = format!("{} of {} shards failed", counts.failed, counts.total);
                } else if counts.pending == 0 {
                    detail = format!("{} shards", counts.total);
                } else {
                    detail = format!("shards {done}/{} done", counts.total);
                    if counts.failed > 0 {
                        detail.push_str(&format!(" \u{b7} {} failed", counts.failed));
                    }
                }
            } else if bucket != CheckBucket::Passed {
                detail = members[0].word().to_owned();
            }
            if sharded
                && members.iter().any(|check| {
                    check.allow_failure
                        && CHECK_FAILED.contains(&check.conclusion.to_ascii_uppercase().as_str())
                })
            {
                if detail.is_empty() {
                    detail = "allowed to fail".to_owned();
                } else {
                    detail.push_str(" \u{b7} allowed to fail");
                }
            }
            let starts: Vec<i64> = members
                .iter()
                .filter_map(|check| crate::features::parse_iso_unix(&check.started_at))
                .collect();
            let ends: Vec<Option<i64>> = members
                .iter()
                .map(|check| crate::features::parse_iso_unix(&check.completed_at))
                .collect();
            let elapsed = match starts.iter().min() {
                Some(first) => {
                    let finished = counts.pending == 0 && ends.iter().all(Option::is_some);
                    let end = if finished {
                        ends.iter().filter_map(|end| *end).max().unwrap_or(*first)
                    } else {
                        now_unix
                    };
                    format_check_duration(end - first)
                }
                None => String::new(),
            };
            CheckGroup {
                label: check_base_name(&members[0].name),
                key,
                bucket,
                required: members.iter().any(|check| check.is_required),
                counts,
                detail,
                elapsed,
                url: members
                    .iter()
                    .find(|check| check.bucket() == CheckBucket::Failed)
                    .unwrap_or(&members[0])
                    .url
                    .clone(),
                all_queued: members.iter().all(|check| check.word() == "Queued"),
            }
        })
        .collect();
    groups.sort_by_key(|group| group.bucket.rank());
    groups
}

/// Checks rows split for painting (v1 `foldChecks`):
/// failed/running stay open, passed/skipped fold
/// behind one disclosure counting checks, not jobs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckRows {
    /// Failed and running groups, always painted.
    pub open: Vec<CheckGroup>,
    /// Passed and skipped groups, behind the fold.
    pub folded: Vec<CheckGroup>,
    /// Passed checks inside the fold.
    pub passed: u64,
    /// Skipped checks inside the fold.
    pub skipped: u64,
}

impl CheckRows {
    /// Split grouped checks (v1 `foldChecks`).
    pub fn of(groups: Vec<CheckGroup>) -> Self {
        let (mut open, mut folded) = (Vec::new(), Vec::new());
        for group in groups {
            match group.bucket {
                CheckBucket::Failed | CheckBucket::Pending => open.push(group),
                CheckBucket::Passed | CheckBucket::Skipped => folded.push(group),
            }
        }
        let passed = folded
            .iter()
            .filter(|group| group.bucket == CheckBucket::Passed)
            .map(|group| group.counts.passed)
            .sum();
        let skipped = folded.iter().map(|group| group.counts.skipped).sum();
        Self {
            open,
            folded,
            passed,
            skipped,
        }
    }

    /// The folded row's words (v1 `foldedWords`).
    pub fn folded_words(&self) -> Vec<String> {
        let mut words = Vec::new();
        if self.passed > 0 {
            words.push(format!("{} passed", self.passed));
        }
        if self.skipped > 0 {
            words.push(format!("{} skipped", self.skipped));
        }
        words
    }
}

/// One reviewer row (v1 `ReviewerRow` in
/// `pulls/detail/model.ts`): login plus normalized
/// state (`changes_requested|requested|approved|
/// commented|dismissed`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewerRow {
    /// Reviewer login.
    pub login: String,
    /// Normalized state key.
    pub state: String,
}

impl ReviewerRow {
    /// v1 `REVIEWER_WORDS` for the state.
    pub fn word(&self) -> &'static str {
        match self.state.as_str() {
            "changes_requested" => "Changes requested",
            "approved" => "Approved",
            "commented" => "Commented",
            "dismissed" => "Dismissed",
            _ => "Requested",
        }
    }
}

/// One label (v1 `labels[]` on a pull request or an
/// issue).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrLabel {
    /// Label name.
    pub name: String,
    /// Dot colour `0xRRGGBB` (v1 `labelColor`); `None`
    /// when the wire colour is not six hex digits.
    pub color: Option<u32>,
}

/// v1 `labelColor`: six hex digits read as a colour,
/// anything else (a leading `#`, short hex, words)
/// reads as no colour and the chip dot stays neutral.
pub fn label_color(color: &str) -> Option<u32> {
    (color.len() == 6 && color.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(color, 16).ok())
        .flatten()
}

/// Parses a v1 `labels[]` array (pull request detail,
/// issue list): nameless rows drop, colours read
/// through `label_color`.
fn parse_labels(value: Option<&Value>) -> Vec<PrLabel> {
    value
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let name = str_field(row, "name");
                    (!name.is_empty()).then(|| PrLabel {
                        name: name.to_owned(),
                        color: label_color(str_field(row, "color")),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Armed auto-merge (v1 `PrAutoMerge`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoMerge {
    /// `squash|merge|rebase` as reported.
    pub merge_method: String,
    /// Who armed it, when reported.
    pub enabled_by: Option<String>,
}

impl AutoMerge {
    /// v1 `AUTO_METHOD` words; unknown reads Squash.
    pub fn method_word(&self) -> &'static str {
        match self.merge_method.as_str() {
            "merge" => "Merge commit",
            "rebase" => "Rebase",
            _ => "Squash",
        }
    }
}

/// Merge-queue entry (v1 `PrMergeQueue`, detail reads).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeQueue {
    /// 1-based queue position.
    pub position: u64,
    /// Who queued it, when reported.
    pub enqueued_by: Option<String>,
}

/// v1 `PrTimelineCounts`: totals for the timeline
/// filter chips, including unloaded events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TimelineCounts {
    /// Comment events in the whole timeline.
    pub comments: u64,
    /// Review events in the whole timeline.
    pub reviews: u64,
    /// Commit events in the whole timeline.
    pub commits: u64,
}

/// `github.pr.detail` answer, detail-pane subset: the
/// `pull_request` record plus checks / comment count /
/// head. Fields the daemon omits stay empty/`None` and
/// the pane paints only what arrived (never invented).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PrDetail {
    /// Title as the daemon reports it now.
    pub title: String,
    /// Web URL.
    pub url: String,
    /// State word (`OPEN`/`MERGED`/`CLOSED`).
    pub state: String,
    /// Draft pull request.
    pub draft: bool,
    /// Review decision word, when reported.
    pub review: String,
    /// Mergeable word, when reported.
    pub mergeable: String,
    /// Merge-state word, when reported.
    pub merge_state: String,
    /// Head commit id, when reported.
    pub head_sha: String,
    /// Comment count, when reported.
    pub comment_count: Option<u64>,
    /// Description body (v1 `PrDetailResult.body`).
    pub body: String,
    /// Base branch (v1 `pull_request.base`), for the
    /// merge-queue-required row.
    pub base: String,
    /// Reviewer rows (v1 `reviewerRows`): `reviews[]`
    /// states merged with `reviewers[]` as requested,
    /// most pressing first.
    pub reviewer_rows: Vec<ReviewerRow>,
    /// Assignee logins (v1 `assignees[]`), when any.
    pub assignees: Vec<String>,
    /// Labels (v1 `pull_request.labels[]`): name plus
    /// the chip dot colour when GitHub sent one.
    pub labels: Vec<PrLabel>,
    /// Armed auto-merge (v1 `pull_request.auto_merge`).
    pub auto_merge: Option<AutoMerge>,
    /// Merge-queue entry (v1 `pull_request.merge_queue`).
    pub merge_queue: Option<MergeQueue>,
    /// Base merges through a queue (v1
    /// `merge_queue_required`).
    pub merge_queue_required: bool,
    /// Files changed, when reported.
    pub changed_files: Option<u64>,
    /// Full timeline totals (v1 `timeline_counts`),
    /// covering events not loaded yet; `None` when the
    /// daemon omitted it or sent a partial shape.
    pub timeline_counts: Option<TimelineCounts>,
    /// Checks, daemon order.
    pub checks: Vec<CheckRow>,
    /// Reported tallies (`pull_request.checks_summary`);
    /// `None` reads as tallied from `checks` (v1 Sidebar
    /// fallback).
    pub checks_summary: Option<ChecksSummary>,
    /// Author login (`pull_request.author`); empty when
    /// the account is gone.
    pub author: String,
    /// Creation time (`pull_request.created_at`), when
    /// reported; gates the timeline's opening row.
    pub created_at: String,
    /// This account may rename the title (v1
    /// `viewer.can_rename`); the pencil shows only
    /// then, a read-only viewer sees none.
    pub can_rename: bool,
}

/// One inline comment on a review (v1
/// `PrTimelineInline`): file, line when still anchored,
/// body, web URL.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TimelineInline {
    /// File path the comment is on.
    pub path: String,
    /// Anchored line; `None` reads outdated (v1).
    pub line: Option<u64>,
    /// Comment text (Markdown).
    pub body: String,
    /// Web URL.
    pub url: String,
}

/// One timeline event (`github.pr.page` kind `timeline`,
/// v1 `PrTimelineEvent`): comment / review / commit /
/// force-push / state change, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TimelineEvent {
    /// GitHub node id (the row key; page merge dedupes).
    pub id: String,
    /// `comment|review|commit|force_push|review_requested|
    /// ready_for_review|converted_to_draft|merged|closed|
    /// reopened`.
    pub kind: String,
    /// Author login; empty when the account is gone.
    pub author: String,
    /// RFC 3339 creation time (v1 `created_at`); the
    /// row's relative-time label reads it.
    pub created_at: String,
    /// Comment/review text, or a commit's first line.
    pub body: String,
    /// Review state word, for `review` events.
    pub state: String,
    /// Commit / new head sha, when reported.
    pub sha: String,
    /// Replaced head sha, for `force_push`.
    pub before_sha: String,
    /// Who a review was requested from, when named.
    pub target: String,
    /// Inline comments on a review, when counted.
    pub inline_count: Option<u64>,
    /// First inline comments on a review (v1
    /// `inline_comments`, capped daemon-side at 20).
    pub inline_comments: Vec<TimelineInline>,
}

impl TimelineEvent {
    /// Headline after the author's name (v1 Timeline
    /// `describe` + `reviewVerb`); `request_name` is
    /// v1's "merge request" for GitLab, else "pull
    /// request". Unknown kinds paint their own word.
    pub fn headline(&self, request_name: &str) -> String {
        match self.kind.as_str() {
            "comment" => "commented".to_owned(),
            "review" => match self.state.to_ascii_uppercase().as_str() {
                "APPROVED" => "approved these changes".to_owned(),
                "CHANGES_REQUESTED" => "requested changes".to_owned(),
                "DISMISSED" => "had a review dismissed".to_owned(),
                "PENDING" => "has a pending review".to_owned(),
                _ => "reviewed".to_owned(),
            },
            "commit" => "pushed a commit".to_owned(),
            "force_push" => "force-pushed".to_owned(),
            "review_requested" if self.target.is_empty() => "requested a review".to_owned(),
            "review_requested" => format!("requested a review from {}", self.target),
            "ready_for_review" if self.id.starts_with("opened:") => {
                format!("opened this {request_name}")
            }
            "ready_for_review" => format!("marked this {request_name} as ready for review"),
            "converted_to_draft" => format!("converted this {request_name} to a draft"),
            "merged" => format!("merged this {request_name}"),
            "closed" => format!("closed this {request_name}"),
            "reopened" => format!("reopened this {request_name}"),
            other => other.replace('_', " "),
        }
    }
}

/// Timeline pages held for the open pull request (v1
/// `useTimeline` state): events oldest first, the cursor
/// for the next page, and whether Load more shows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PrTimeline {
    /// Events held, oldest first (cap `TIMELINE_LIMIT`).
    pub events: Vec<TimelineEvent>,
    /// Cursor for the following page, while `has_more`.
    pub next_cursor: Option<String>,
    /// More pages exist (v1: `has_more && next_cursor`).
    pub has_more: bool,
    /// Pages read so far (next fetch is `page + 1`).
    pub page: u64,
}

/// Most timeline events kept (v1 `TIMELINE_LIMIT`, 10
/// pages); past it the pane ends at GitHub.
pub const TIMELINE_LIMIT: usize = 300;

/// Append one timeline page (v1 `mergeTimeline`): an
/// event already held is replaced in place, never
/// duplicated; the held list caps at `TIMELINE_LIMIT`.
pub fn append_timeline_page(mut held: PrTimeline, page: PrTimeline) -> PrTimeline {
    for event in page.events {
        match held.events.iter_mut().find(|kept| kept.id == event.id) {
            Some(kept) => *kept = event,
            None => held.events.push(event),
        }
    }
    held.events.truncate(TIMELINE_LIMIT);
    held.next_cursor = page.next_cursor;
    held.has_more = page.has_more;
    held.page = page.page;
    held
}

/// One published report artifact (`github.actions.
/// artifacts` `artifacts[]`, v1 `ReportArtifact` at
/// `4dcaca7`): a check run's uploaded bundle holding
/// Markdown/HTML reports for the head commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportArtifact {
    /// Artifact id (row key + read key).
    pub id: u64,
    /// Artifact name as uploaded.
    pub name: String,
    /// Bundle size in bytes.
    pub size_bytes: u64,
    /// Run that published it.
    pub run_id: u64,
    /// Past GitHub's retention: named, never opened.
    pub expired: bool,
}

/// One report file inside an artifact (v1 `ReportFile`):
/// Markdown renders in place, HTML opens as source text
/// only, never rendered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportFile {
    /// Path inside the artifact bundle.
    pub path: String,
    /// `markdown` or `html`.
    pub kind: String,
    /// File size in bytes.
    pub size_bytes: u64,
    /// The file as text, capped; empty when `too_large`.
    pub content: String,
    /// Past the daemon's read cap: named, never opened.
    pub too_large: bool,
}

/// `github.actions.artifacts` answer: the commit's
/// artifacts, plus the read artifact's files on a read
/// call (empty on a list call).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReportsAnswer {
    /// Report artifacts, daemon order.
    pub artifacts: Vec<ReportArtifact>,
    /// The read artifact's report files.
    pub files: Vec<ReportFile>,
}

/// A report size for a quiet row (v1 `reportSize`):
/// `812 B`, `46 KB`, `1.2 MB`.
pub fn report_size(bytes: u64) -> String {
    fn trim(value: f64) -> String {
        if value >= 100.0 {
            format!("{:.0}", value.round())
        } else {
            // v1 JS toFixed(1) rounds half up (1.25 -> 1.3);
            // Rust {:.1} rounds half to even.
            let text = format!("{:.1}", (value * 10.0).round() / 10.0);
            text.strip_suffix(".0").unwrap_or(&text).to_owned()
        }
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "report sizes are display-rounded; f64 precision is ample"
    )]
    let size = bytes as f64;
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{} KB", trim(size / 1024.0))
    } else {
        format!("{} MB", trim(size / 1024.0 / 1024.0))
    }
}

/// What opening a report file shows (v1 `reportKindWord`):
/// Markdown rendered, HTML as source.
pub fn report_kind_word(kind: &str) -> &'static str {
    if kind == "html" {
        "HTML source"
    } else {
        "Markdown"
    }
}

/// Screen reader name for an artifact row (v1
/// `reportArtifactLabel`): name, size, or expired.
pub fn report_artifact_label(artifact: &ReportArtifact) -> String {
    if artifact.expired {
        format!("{} report, Expired", artifact.name)
    } else {
        format!(
            "{} report, {}",
            artifact.name,
            report_size(artifact.size_bytes)
        )
    }
}

/// Screen reader name for a report file row (v1
/// `reportFileLabel`): path, kind, or too large.
pub fn report_file_label(file: &ReportFile) -> String {
    format!(
        "{}, {}",
        file.path,
        if file.too_large {
            "Too large"
        } else {
            report_kind_word(&file.kind)
        }
    )
}

/// Report Markdown with its headings capped (v1
/// `Reports` heading sizes 14/13.5/13 semibold under the
/// 14px Reports heading): Rune's Markdown painter has
/// one heading size, so ATX headings outside fenced code
/// demote to bold lines at body size — a report's own
/// title never outranks the section heading. Setext
/// underlines drop with their heading line bolded.
pub fn cap_report_headings(source: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut fenced = false;
    for line in source.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            out.push(line.to_owned());
            continue;
        }
        if fenced {
            out.push(line.to_owned());
            continue;
        }
        let hashes = trimmed.bytes().take_while(|byte| *byte == b'#').count();
        if (1..=6).contains(&hashes)
            && trimmed[hashes..].starts_with([' ', '\t'])
            && !trimmed[hashes..].trim().is_empty()
        {
            let text = trimmed[hashes..].trim().trim_end_matches('#').trim_end();
            out.push(format!("**{text}**"));
            continue;
        }
        // Setext underline under a just-bolded heading, or
        // a rule the painter already handles: only the
        // `===` form is a heading underline, never a rule.
        if !trimmed.is_empty()
            && trimmed.bytes().all(|byte| byte == b'=')
            && out.last().is_some_and(|last| !last.trim().is_empty())
            && let Some(last) = out.last_mut()
        {
            if !last.starts_with("**") {
                *last = format!("**{}**", last.trim());
            }
            continue;
        }
        out.push(line.to_owned());
    }
    out.join("\n")
}

impl PrDetail {
    /// The timeline's opening row (v1 Timeline: GitHub
    /// has no opening event, so `created_at` + author
    /// synthesize one leading the history); absent when
    /// the daemon sent no creation time.
    pub fn opened_event(&self, number: u64) -> Option<TimelineEvent> {
        if self.created_at.is_empty() {
            return None;
        }
        Some(TimelineEvent {
            id: format!("opened:{number}"),
            kind: "ready_for_review".to_owned(),
            author: self.author.clone(),
            created_at: self.created_at.clone(),
            ..TimelineEvent::default()
        })
    }

    /// Checks whose conclusion failed (v1 `checkBucket`
    /// failed arm, shared wording with pull-follow).
    #[cfg(test)]
    pub fn failing_checks(&self) -> usize {
        self.checks
            .iter()
            .filter(|check| check.bucket() == CheckBucket::Failed)
            .count()
    }
}

/// Append one issues page (v1 "Show more issues"): rows
/// already loaded (same repo + number) are not repeated,
/// `has_more`/failures come from the new page.
pub fn append_issues_page(mut loaded: LinksData, page: LinksData) -> LinksData {
    for issue in page.issues {
        if !loaded
            .issues
            .iter()
            .any(|kept| kept.number == issue.number && kept.repo == issue.repo)
        {
            loaded.issues.push(issue);
        }
    }
    loaded.failures = page.failures;
    loaded.has_more = page.has_more;
    loaded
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
    /// Writing thread; `None` = the user (v1 `noteAuthor`).
    pub created_by_thread: Option<String>,
    /// Coordinator category (`preference`/`decision`/
    /// `convention`/`gotcha`), when categorized.
    pub category: Option<String>,
    /// Stale claim's changed path (`stale.path`), when the
    /// note may be outdated.
    pub stale_path: Option<String>,
    /// Predates note categories (v1 Undated section).
    pub undated: bool,
}

/// One full note (`notes.get` `note`, or the bare note
/// `notes.create`/`notes.update` answer with).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NoteDetail {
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
    /// Markdown body.
    pub body: String,
    /// Content revision (autosave base).
    pub revision: u64,
    /// In Recently deleted.
    pub deleted: bool,
}

/// A settled dock fetch payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DockData {
    /// Changes pane legs.
    Changes(Box<ChangesData>),
    /// One file's patch for Find in diff.
    FindPatch {
        /// Unified patch text (may be empty).
        patch: String,
        /// The daemon cut the patch short.
        truncated: Truncated,
    },
    /// One file's patch for diff line comments.
    CommentPatch {
        /// Unified patch text (may be empty).
        patch: String,
        /// The daemon cut the patch short; a truncated patch
        /// never revalidates or rechecks (v1 skips it).
        truncated: Truncated,
    },
    /// One file's patch for the Open-all diff tab.
    DiffPatch {
        /// Unified patch text (may be empty).
        patch: String,
        /// The daemon cut the patch short; the tab says so
        /// under the body (v1 FileDiff).
        truncated: Truncated,
    },
    /// One diff blob leg (rich Markdown / binary meta).
    DiffBlob {
        /// Which leg settled.
        want: BlobWant,
        /// Source text or binary side.
        outcome: BlobOutcome,
    },
    /// Branch base candidates (`git.branches`).
    Branches(Vec<BranchRow>),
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
    /// A timed search refresh skipped inside the root
    /// folder's miss window (#479): the painted results
    /// stand, nothing settles over them.
    SearchSkipped,
    /// One text-search batch (`files.search_content`).
    ContentSearch {
        /// Search generation the batch belongs to.
        run: u64,
        /// Matches in this batch, daemon order.
        matches: Vec<ContentMatch>,
        /// Cursor for the next batch; `None` = done.
        next_cursor: Option<String>,
        /// Binary files skipped in this batch.
        skipped_binary: u64,
        /// Oversized files skipped in this batch.
        skipped_large: u64,
    },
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
    /// One pull request's detail (`github.pr.detail`).
    PullDetail(Box<PrDetail>),
    /// One issue's detail (`github.issue.detail`).
    IssueDetail(Box<IssueDetail>),
    /// One timeline page (`github.pr.page` timeline).
    PullTimeline(PrTimeline),
    /// The stored review guide (`github.pr.guide.get`;
    /// no guide is a result, not an error).
    PullGuide(crate::protocol::PrGuideResult),
    /// Timeline comment posted (`github.pr.action`
    /// comment; v1 keeps the optimistic row as-is).
    PullComment,
    /// Title renamed (`github.pr.action` rename; v1
    /// refetches the detail after the host accepts).
    PullRename,
    /// Report artifacts / one artifact's report files
    /// (`github.actions.artifacts`).
    PullReports(ReportsAnswer),
    /// Artifacts page + next cursor.
    Artifacts {
        /// Cards, newest first.
        items: Vec<ArtifactRow>,
        /// Cursor for the older page, when one exists.
        next_before_seq: Option<i64>,
    },
    /// All notes (pane filters by scope) + when categories
    /// began (`history_since`, for Undated snippets).
    Notes {
        /// Every note row.
        rows: Vec<NoteRow>,
        /// `notes.list` `history_since`, when sent.
        history_since: Option<String>,
    },
    /// One full note (`notes.get`/`create`/`update` answer).
    Note(NoteDetail),
    /// Diff layout write landed (`threads.update`).
    DiffLayout,
    /// Whole-source patch for Copy patch: text, truncation,
    /// binary file paths, and the file count (v1
    /// `patchCopyVerdict` inputs).
    CopyPatch {
        /// Unified patch text (may be empty).
        patch: String,
        /// The daemon cut the patch short.
        truncated: Truncated,
        /// Binary files in the source, in diff order.
        binary: Vec<String>,
        /// Files in the source.
        files: usize,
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

/// Diff display settings (v1 `dock/diffSettings.ts`):
/// per-device, applied the moment they change, never
/// synced; stored under `diff.settings` in the device
/// prefs. `layout` is only the default: a thread's own
/// remembered choice (`threads.update diff_layout`) wins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiffSettings {
    /// Default layout is side-by-side (else unified).
    pub layout_split: bool,
    /// Colorblind-friendly palette (else default).
    pub palette_colorblind: bool,
    /// Hide whitespace-only changes.
    pub hide_whitespace: bool,
    /// Files open by default.
    pub default_open: bool,
    /// Word-level changes inside paired lines.
    pub word_diff: bool,
    /// Rich Markdown preview instead of the raw patch.
    pub rich_markdown: bool,
}

impl Default for DiffSettings {
    fn default() -> Self {
        Self {
            layout_split: false,
            palette_colorblind: false,
            hide_whitespace: false,
            default_open: true,
            word_diff: false,
            rich_markdown: true,
        }
    }
}

impl DiffSettings {
    /// v1 `normalizeDiffSettings`: known choices survive,
    /// anything else reads as the defaults, so a
    /// hand-edited prefs file cannot wedge the pane.
    pub fn normalize(value: Option<&Value>) -> Self {
        let get = |key: &str| value.and_then(|v| v.get(key));
        Self {
            layout_split: get("layout").and_then(Value::as_str) == Some("split"),
            palette_colorblind: get("palette").and_then(Value::as_str) == Some("colorblind"),
            hide_whitespace: get("hideWhitespace").and_then(Value::as_bool) == Some(true),
            default_open: get("defaultOpen").and_then(Value::as_bool) != Some(false),
            word_diff: get("wordDiff").and_then(Value::as_bool) == Some(true),
            rich_markdown: get("richMarkdown").and_then(Value::as_bool) != Some(false),
        }
    }

    /// The stored `diff.settings` object (v1 field names).
    pub fn to_stored(self) -> Value {
        json!({
            "layout": if self.layout_split { "split" } else { "unified" },
            "palette": if self.palette_colorblind { "colorblind" } else { "default" },
            "hideWhitespace": self.hide_whitespace,
            "defaultOpen": self.default_open,
            "wordDiff": self.word_diff,
            "richMarkdown": self.rich_markdown,
        })
    }
}

/// v1 `patchCopyVerdict`: a partial patch that silently
/// drops hunks is worse than none, so truncated/binary/
/// empty sources refuse with v1's exact reason; a copied
/// patch always ends with a newline.
pub fn patch_copy_verdict(
    files: usize,
    patch: &str,
    truncated: Truncated,
    binary: &[String],
) -> Result<String, String> {
    if files == 0 || patch.trim().is_empty() {
        return Err("Nothing to copy: this source has no changes.".to_owned());
    }
    if truncated == Truncated::Yes {
        return Err("This diff is too large to copy in full, so no patch was copied.".to_owned());
    }
    if !binary.is_empty() {
        return Err(format!(
            "Binary files cannot ride in a copied patch ({}), so no patch was copied.",
            binary.join(", ")
        ));
    }
    Ok(if patch.ends_with('\n') {
        patch.to_owned()
    } else {
        format!("{patch}\n")
    })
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

fn usize_field(value: &Value, key: &str) -> Option<usize> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .and_then(|n| usize::try_from(n).ok())
}

fn usize_list(value: &Value, key: &str) -> Vec<usize> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_u64)
                .filter_map(|n| usize::try_from(n).ok())
                .collect()
        })
        .unwrap_or_default()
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

// --- Changes selection + batch writes (v1 49fe014) ----------
// Recorded from `commitActions.ts` / `Diff.tsx` at 49fe014
// (fd14728 + 362beb9 multi-select, e98b792 find-visible).
// Copy is v1's exact wording; the dock paints it.

/// How a click on a changed file edits the selection
/// (v1 `FileSelectionClick`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionClick {
    /// Plain click/Enter/Space: replace, anchor moves.
    Plain,
    /// Cmd/Ctrl-click or Ctrl+Space: flip one file.
    Toggle,
    /// Shift-click, Shift+Space, Shift+arrows: anchor range.
    Range,
}

/// The next selection after a click, in the visible order of
/// one section (v1 `nextFileSelection`). Plain replaces,
/// toggle flips one file, range takes every file between the
/// anchor and this one. The anchor moves on plain and toggle
/// clicks only, so repeated shift-clicks keep extending from
/// the same file. Selection keeps visible order.
pub fn next_file_selection(
    order: &[String],
    selected: &[String],
    anchor: Option<&str>,
    path: &str,
    click: SelectionClick,
) -> (Vec<String>, String) {
    match click {
        SelectionClick::Toggle => {
            let mut next: Vec<String> = order
                .iter()
                .filter(|p| selected.contains(p) != (*p == path))
                .cloned()
                .collect();
            // A toggled path outside the visible order (stale
            // row) still flips in, as v1's Set does.
            if !order.iter().any(|p| p == path) && !selected.iter().any(|p| p == path) {
                next.push(path.to_owned());
            }
            (next, path.to_owned())
        }
        SelectionClick::Range => {
            let span = anchor.and_then(|anchor| {
                let from = order.iter().position(|p| p == anchor)?;
                let to = order.iter().position(|p| p == path)?;
                Some((from.min(to), from.max(to), anchor.to_owned()))
            });
            match span {
                Some((from, to, anchor)) => (order[from..=to].to_vec(), anchor),
                None => (vec![path.to_owned()], path.to_owned()),
            }
        }
        SelectionClick::Plain => (vec![path.to_owned()], path.to_owned()),
    }
}

/// Drop selected paths that left the list, so a refresh never
/// acts on a vanished file (v1 `pruneFileSelection`).
pub fn prune_file_selection(selected: &[String], order: &[String]) -> Vec<String> {
    order
        .iter()
        .filter(|path| selected.contains(path))
        .cloned()
        .collect()
}

/// What discarding one file loses (v1 `discardWarning`).
pub fn discard_warning(file: &GitFileStatus) -> String {
    if file.untracked {
        format!(
            "Delete untracked {}? It is not in git and cannot be recovered from there.",
            file.path
        )
    } else if file.staged && !file.unstaged {
        format!(
            "Discard {}? Its changes are staged only; discarding removes them and returns the file to HEAD.",
            file.path
        )
    } else if file.staged {
        format!(
            "Discard {}? Both its staged and unstaged changes are lost and the file returns to HEAD.",
            file.path
        )
    } else {
        format!(
            "Discard {}? Its unstaged changes are lost and the file returns to HEAD.",
            file.path
        )
    }
}

/// What discarding several files loses, count named first
/// (v1 `discardBatchWarning`).
pub fn discard_batch_warning(files: &[GitFileStatus]) -> String {
    let untracked = files.iter().filter(|file| file.untracked).count();
    if untracked == files.len() {
        return format!(
            "Delete {} untracked files? They are not in git and cannot be recovered from there.",
            files.len()
        );
    }
    let base = format!(
        "Discard {} files? Their changes are lost and the files return to HEAD.",
        files.len()
    );
    if untracked > 0 {
        format!(
            "{base} {untracked} untracked {} will be deleted.",
            if untracked == 1 { "file" } else { "files" }
        )
    } else {
        base
    }
}

/// Paths one batch verb acts on, from the selected files'
/// statuses (v1 `selectedBatchPaths`). A mixed staged and
/// unstaged selection stages or unstages only its subset, so
/// the label names that count. Unknown statuses act on
/// nothing, discard included.
pub fn selected_batch_paths(statuses: &[Option<&GitFileStatus>], verb: FileVerb) -> Vec<String> {
    statuses
        .iter()
        .filter_map(|status| *status)
        .filter(|status| match verb {
            FileVerb::Stage => status.unstaged || status.untracked,
            FileVerb::Unstage => status.staged,
            FileVerb::Discard => true,
        })
        .map(|status| status.path.clone())
        .collect()
}

/// A batch verb's label, with the acted count when it is a
/// subset of the selection (v1 `batchVerbLabel`).
pub fn batch_verb_label(verb: &str, acted: usize, selected: usize) -> String {
    if acted < selected {
        format!("{verb} {acted}")
    } else {
        verb.to_owned()
    }
}

/// The selection bar's blocker line, scoped to the verbs it
/// blocks and dropped when the Commit row above already
/// names the same cause, so the reason prints once
/// (v1 `selectionBlockerLine`). A discard-only blocker names
/// Discard, since Stage and Unstage beside it still work.
pub fn selection_blocker_line(
    all: Option<&str>,
    discard_only: Option<&str>,
    shown_above: Option<&str>,
) -> Option<String> {
    let reason = all.or(discard_only)?;
    if let Some(above) = shown_above
        && (reason == above
            || (reason.starts_with("An agent run") && above.starts_with("An agent run")))
    {
        return None;
    }
    Some(match all {
        Some(reason) => reason.to_owned(),
        None => format!("Discard pauses. {reason}"),
    })
}

/// Why stage/unstage/discard pause on git state alone
/// (v1 `stagingBlocker` git leg): a git operation in
/// progress pauses the destructive verbs; staging a conflict
/// resolution on a detached HEAD stays allowed. The thread
/// legs (agent run, read-only, archived, moved, machine
/// away) need thread state the dock does not carry yet.
pub fn staging_blocker(git: Option<&GitRow>, verb: FileVerb) -> Option<String> {
    let operation = git.and_then(|git| git.operation.as_deref())?;
    (verb == FileVerb::Discard)
        .then(|| format!("A git {operation} is in progress. Finish or abort it first."))
}

/// Why commit/push pause on git state alone (v1
/// `gitWriteBlocker` repo leg): conflicts, an operation, or
/// a detached HEAD. The selection bar compares against this
/// so one cause never prints twice.
pub fn git_write_blocker(git: Option<&GitRow>) -> Option<String> {
    let git = git.filter(|git| git.is_git)?;
    if git.conflicted_files > 0 {
        let n = git.conflicted_files;
        return Some(format!(
            "{n} {} merge conflicts. Resolve them first.",
            if n == 1 { "file has" } else { "files have" }
        ));
    }
    if let Some(operation) = &git.operation {
        return Some(format!(
            "A git {operation} is in progress. Finish or abort it first."
        ));
    }
    if git.branch.is_none() {
        return Some(
            "HEAD is detached, so there is no branch to commit to or push. Switch to a branch first."
                .to_owned(),
        );
    }
    None
}

/// Some find patches were truncated (v1 `findTruncated`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Truncated {
    /// At least one loaded patch was truncated.
    Yes,
    /// Every loaded patch was whole.
    No,
}

/// Find-in-diff file cap (v1 `FIND_FILE_CAP`): patches load
/// for the first this many visible text files.
pub const FIND_FILE_CAP: usize = 100;

/// One matching content line (v1 `findInPatch` lines): the
/// summary under a matched file paints the sign + trimmed
/// text of the first five.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindLine {
    /// Added, removed, or context line.
    pub kind: FindLineKind,
    /// Line text without the patch sign.
    pub text: String,
}

/// Which side of the diff a matching line sits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindLineKind {
    /// `+` line.
    Add,
    /// `-` line.
    Del,
    /// Context line.
    Ctx,
}

impl FindLineKind {
    /// Sign painted before the line (v1 FileDiff summary:
    /// `+`, `\u{2212}`, or a space).
    pub fn sign(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Del => "\u{2212}",
            Self::Ctx => " ",
        }
    }
}

/// Matches in one patch (v1 `findInPatch`): count plus the
/// matching lines in patch order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FindMatch {
    /// Matching content lines.
    pub count: usize,
    /// The matching lines themselves.
    pub lines: Vec<FindLine>,
}

/// Case-insensitive substring matches over a patch's content
/// lines, headers and hunk markers excluded (v1
/// `findInPatch`). The query trims; blank matches nothing.
pub fn find_in_patch(patch: &str, query: &str) -> FindMatch {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return FindMatch::default();
    }
    let mut found = FindMatch::default();
    let mut old_left = 0usize;
    let mut new_left = 0usize;
    for line in patch.lines() {
        if old_left == 0 && new_left == 0 {
            // Hunk header: @@ -a[,b] +c[,d] @@
            if let Some(rest) = line.strip_prefix("@@ -")
                && let Some((old, rest)) = rest.split_once(" +")
                && let Some((new, _)) = rest.split_once(" @@")
            {
                old_left = hunk_count(old);
                new_left = hunk_count(new);
            }
            continue;
        }
        if line.starts_with('\\') {
            continue;
        }
        let text = line.get(1..).unwrap_or("");
        let kind = if line.starts_with('-') {
            old_left = old_left.saturating_sub(1);
            FindLineKind::Del
        } else if line.starts_with('+') {
            new_left = new_left.saturating_sub(1);
            FindLineKind::Add
        } else {
            // Context (' ' prefix or the empty line v1 counts).
            old_left = old_left.saturating_sub(1);
            new_left = new_left.saturating_sub(1);
            FindLineKind::Ctx
        };
        if text.to_lowercase().contains(&needle) {
            found.count += 1;
            found.lines.push(FindLine {
                kind,
                text: text.to_owned(),
            });
        }
    }
    found
}

/// `start[,count]` hunk span count (absent count = 1, v1).
fn hunk_count(span: &str) -> usize {
    span.split_once(',')
        .map_or(1, |(_, count)| count.parse().unwrap_or(0))
}

/// Matches for the visible files only (v1
/// `findInVisiblePatches`, e98b792): loaded patches outlive a
/// path filter change, so a filtered-out file must not add
/// to the count beside Find in diff.
pub fn find_in_visible_patches(
    patches: &[(String, String)],
    visible_paths: &[String],
    query: &str,
) -> Vec<(String, FindMatch)> {
    visible_paths
        .iter()
        .filter_map(|path| {
            patches
                .iter()
                .find(|(p, _)| p == path)
                .map(|(_, patch)| (path.clone(), find_in_patch(patch, query)))
        })
        .collect()
}

/// The count beside Find in diff (v1 `findCountText`): the
/// first-N-files cap note bases on the visible text files,
/// not every file the source holds (e98b792).
pub fn find_count_text(total: usize, visible_text_files: usize, truncated: Truncated) -> String {
    let mut text = format!("{total} {}", if total == 1 { "match" } else { "matches" });
    if visible_text_files > FIND_FILE_CAP {
        text.push_str(&format!(" in first {FIND_FILE_CAP} files"));
    }
    if truncated == Truncated::Yes {
        text.push_str(" \u{b7} some files truncated");
    }
    text
}

/// Parses one file's `threads.diff` patch answer (v1 find
/// load: `result.patch` + `result.patch_truncated`).
pub fn parse_find_patch(result: &Value) -> (String, Truncated) {
    (
        str_field(result, "patch").to_owned(),
        if bool_field(result, "patch_truncated") {
            Truncated::Yes
        } else {
            Truncated::No
        },
    )
}

/// One painted row of a file's unified patch (v1
/// `parseUnifiedDiff` + WordUnifiedDiff rows): a hunk
/// header, or a numbered content line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatchRow {
    /// `@@ -a,b +c,d @@` header, trailing context kept.
    Hunk {
        /// Old-side start line.
        old_start: u64,
        /// Old-side line count (absent count = 1).
        old_count: u64,
        /// New-side start line.
        new_start: u64,
        /// New-side line count (absent count = 1).
        new_count: u64,
        /// Context text after the closing `@@`, trimmed.
        header: String,
    },
    /// One added/removed/context line.
    Line {
        /// Added, removed, or context.
        kind: FindLineKind,
        /// Line text without the patch sign.
        text: String,
        /// Old-side number (`None` on an added line).
        old_no: Option<u64>,
        /// New-side number (`None` on a removed line).
        new_no: Option<u64>,
    },
}

/// Parses one file's unified patch into paint rows (v1
/// `shared/lib/diff.ts parseUnifiedDiff`, first file):
/// file headers and mode lines drop, `\ No newline`
/// drops, an empty line inside a hunk is context. A patch
/// with no hunks paints no rows (v1 "No text changes").
pub fn parse_patch_rows(patch: &str) -> Vec<PatchRow> {
    let mut rows = Vec::new();
    let mut seen_file = false;
    let mut in_hunk = false;
    let (mut old_no, mut new_no) = (0u64, 0u64);
    for raw in patch.lines() {
        if raw.starts_with("diff --git") {
            if seen_file {
                break;
            }
            seen_file = true;
            in_hunk = false;
            continue;
        }
        if !seen_file {
            continue;
        }
        if raw.starts_with("new file mode")
            || raw.starts_with("deleted file mode")
            || raw.starts_with("rename from ")
            || raw.starts_with("Binary files")
            || raw.starts_with("index ")
            || raw.starts_with("--- ")
            || raw.starts_with("+++ ")
            || raw.starts_with("similarity")
            || raw.starts_with("rename to ")
            || raw.starts_with("old mode")
            || raw.starts_with("new mode")
        {
            continue;
        }
        if let Some(hunk) = parse_hunk_header(raw) {
            if let PatchRow::Hunk {
                old_start,
                new_start,
                ..
            } = hunk
            {
                old_no = old_start;
                new_no = new_start;
            }
            rows.push(hunk);
            in_hunk = true;
            continue;
        }
        if !in_hunk || raw == "\\ No newline at end of file" {
            continue;
        }
        if let Some(text) = raw.strip_prefix('+') {
            rows.push(PatchRow::Line {
                kind: FindLineKind::Add,
                text: text.to_owned(),
                old_no: None,
                new_no: Some(new_no),
            });
            new_no += 1;
        } else if let Some(text) = raw.strip_prefix('-') {
            rows.push(PatchRow::Line {
                kind: FindLineKind::Del,
                text: text.to_owned(),
                old_no: Some(old_no),
                new_no: None,
            });
            old_no += 1;
        } else if raw.starts_with(' ') || raw.is_empty() {
            rows.push(PatchRow::Line {
                kind: FindLineKind::Ctx,
                text: raw.get(1..).unwrap_or("").to_owned(),
                old_no: Some(old_no),
                new_no: Some(new_no),
            });
            old_no += 1;
            new_no += 1;
        }
    }
    rows
}

/// `@@ -a[,b] +c[,d] @@[ header]` (v1 `HUNK_RE`).
fn parse_hunk_header(raw: &str) -> Option<PatchRow> {
    let rest = raw.strip_prefix("@@ -")?;
    let (old, rest) = rest.split_once(" +")?;
    let (new, header) = rest.split_once(" @@")?;
    let span = |text: &str| -> Option<(u64, u64)> {
        match text.split_once(',') {
            Some((start, count)) => Some((start.parse().ok()?, count.parse().ok()?)),
            None => Some((text.parse().ok()?, 1)),
        }
    };
    let (old_start, old_count) = span(old)?;
    let (new_start, new_count) = span(new)?;
    Some(PatchRow::Hunk {
        old_start,
        old_count,
        new_start,
        new_count,
        header: header.trim().to_owned(),
    })
}

/// One hunk of a single-file patch as a self-contained
/// fragment: the file header plus that hunk, bounded by
/// the `@@` header counts so a deleted line whose text
/// starts with `--` cannot pose as a file header (v1
/// `hunkPatch`, diffPatch.ts). `None` when the patch is
/// not one file or the hunk is missing or incomplete.
/// Binary, rename and mode patches return `None` and
/// stage by file instead.
pub fn hunk_patch(patch: &str, hunk_index: usize) -> Option<String> {
    let lines: Vec<&str> = patch.split('\n').collect();
    let mut header: Vec<&str> = Vec::new();
    let mut index: Option<usize> = None;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let Some(PatchRow::Hunk {
            old_count,
            new_count,
            ..
        }) = parse_hunk_header(line)
        else {
            if index.is_some() {
                return None;
            }
            if line.starts_with("diff --git ") && !header.is_empty() {
                return None;
            }
            if [
                "rename",
                "copy",
                "old mode",
                "new mode",
                "Binary files",
                "GIT binary patch",
            ]
            .iter()
            .any(|prefix| line.starts_with(prefix))
            {
                return None;
            }
            if !line.is_empty() {
                header.push(line);
            }
            i += 1;
            continue;
        };
        let at = index.map_or(0, |seen| seen + 1);
        index = Some(at);
        let mut old_left = i64::try_from(old_count).ok()?;
        let mut new_left = i64::try_from(new_count).ok()?;
        let mut body = vec![line];
        let mut j = i + 1;
        while j < lines.len() && (old_left > 0 || new_left > 0) {
            let body_line = lines[j];
            if body_line.starts_with('\\') {
                body.push(body_line);
                j += 1;
                continue;
            }
            if body_line.starts_with('-') {
                old_left -= 1;
            } else if body_line.starts_with('+') {
                new_left -= 1;
            } else if body_line.starts_with(' ') || body_line.is_empty() {
                old_left -= 1;
                new_left -= 1;
            } else {
                return None;
            }
            if old_left < 0 || new_left < 0 {
                return None;
            }
            body.push(body_line);
            j += 1;
        }
        if old_left != 0 || new_left != 0 {
            return None;
        }
        // A no-newline marker after the counted body
        // belongs to this hunk.
        if lines.get(j).is_some_and(|next| next.starts_with('\\')) {
            body.push(lines[j]);
            j += 1;
        }
        if at == hunk_index {
            let mut fragment = header.join("\n");
            fragment.push('\n');
            fragment.push_str(&body.join("\n"));
            fragment.push('\n');
            return Some(fragment);
        }
        i = j;
    }
    None
}

/// Whether a file stages by hunk (v1 `hunkAction` gate):
/// binary, renamed and deleted files stage by file.
pub fn hunk_stageable(file: &ChangeRow) -> bool {
    !file.binary && file.old_path.is_none() && matches!(file.status.as_str(), "modified" | "added")
}

/// Rows a picked range covers, one flag per paint row
/// (v1 `pickedRows`, diffPatch.ts): the span runs from
/// the first picked row to the last inside each hunk, so
/// changed lines between the ends that ride along in
/// `line_range_patch` read as picked too. A pick across
/// hunks highlights each hunk's part; staging refuses it.
pub fn picked_rows(
    rows: &[PatchRow],
    side: crate::diff_comments::Side,
    start_line: u64,
    end_line: u64,
) -> Vec<bool> {
    let (lo, hi) = (start_line.min(end_line), start_line.max(end_line));
    let mut picked = vec![false; rows.len()];
    let mut span: Option<(usize, usize)> = None;
    let flush = |span: &mut Option<(usize, usize)>, picked: &mut [bool]| {
        if let Some((from, to)) = span.take() {
            picked[from..=to].fill(true);
        }
    };
    for (at, row) in rows.iter().enumerate() {
        match row {
            PatchRow::Hunk { .. } => flush(&mut span, &mut picked),
            PatchRow::Line { old_no, new_no, .. } => {
                let no = match side {
                    crate::diff_comments::Side::New => *new_no,
                    crate::diff_comments::Side::Old => *old_no,
                };
                if no.is_some_and(|no| (lo..=hi).contains(&no)) {
                    span = Some(span.map_or((at, at), |(from, _)| (from, at)));
                }
            }
        }
    }
    flush(&mut span, &mut picked);
    picked
}

/// A picked range as a stageable fragment (v1
/// `lineRangePatch` ok leg).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineRangePatch {
    /// Self-contained fragment: header + rewritten hunk.
    pub patch: String,
    /// Changed lines the fragment carries.
    pub changed: usize,
}

/// A selected range of lines inside one hunk as a
/// self-contained fragment (#109, v1 `lineRangePatch`),
/// for staging or unstaging part of a hunk. The range
/// names lines on one side, like a line comment; changed
/// lines between its ends ride along. Unselected removals
/// become context and unselected additions drop out. A
/// range across hunks, a range with no changed lines, and
/// a partial pick in a hunk that ends without a newline
/// are refused with v1's reason, never staged in part.
pub fn line_range_patch(
    patch: &str,
    side: crate::diff_comments::Side,
    start_line: u64,
    end_line: u64,
) -> Result<LineRangePatch, &'static str> {
    const WHOLE: &str = "This file stages as a whole file.";
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Kind {
        Ctx,
        Add,
        Del,
        Marker,
    }
    struct BodyLine<'a> {
        raw: &'a str,
        kind: Kind,
        old_no: Option<u64>,
        new_no: Option<u64>,
    }
    struct Hunk<'a> {
        old_start: u64,
        new_start: u64,
        suffix: String,
        body: Vec<BodyLine<'a>>,
    }
    let lines: Vec<&str> = patch.split('\n').collect();
    let mut header: Vec<&str> = Vec::new();
    let mut hunks: Vec<Hunk<'_>> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let Some(PatchRow::Hunk {
            old_start,
            old_count,
            new_start,
            new_count,
            header: suffix,
        }) = parse_hunk_header(line)
        else {
            if !hunks.is_empty() && !line.is_empty() {
                return Err(WHOLE);
            }
            if line.starts_with("diff --git ") && !header.is_empty() {
                return Err(WHOLE);
            }
            if [
                "rename",
                "copy",
                "old mode",
                "new mode",
                "Binary files",
                "GIT binary patch",
            ]
            .iter()
            .any(|prefix| line.starts_with(prefix))
            {
                return Err(WHOLE);
            }
            if !line.is_empty() {
                header.push(line);
            }
            i += 1;
            continue;
        };
        let mut old_left = i64::try_from(old_count).map_err(|_| WHOLE)?;
        let mut new_left = i64::try_from(new_count).map_err(|_| WHOLE)?;
        let (mut old_no, mut new_no) = (old_start, new_start);
        let mut body: Vec<BodyLine<'_>> = Vec::new();
        let mut j = i + 1;
        while j < lines.len() && (old_left > 0 || new_left > 0) {
            let raw = lines[j];
            if raw.starts_with('\\') {
                body.push(BodyLine {
                    raw,
                    kind: Kind::Marker,
                    old_no: None,
                    new_no: None,
                });
                j += 1;
                continue;
            }
            if raw.starts_with('-') {
                body.push(BodyLine {
                    raw,
                    kind: Kind::Del,
                    old_no: Some(old_no),
                    new_no: None,
                });
                old_no += 1;
                old_left -= 1;
            } else if raw.starts_with('+') {
                body.push(BodyLine {
                    raw,
                    kind: Kind::Add,
                    old_no: None,
                    new_no: Some(new_no),
                });
                new_no += 1;
                new_left -= 1;
            } else if raw.starts_with(' ') || raw.is_empty() {
                body.push(BodyLine {
                    raw,
                    kind: Kind::Ctx,
                    old_no: Some(old_no),
                    new_no: Some(new_no),
                });
                old_no += 1;
                new_no += 1;
                old_left -= 1;
                new_left -= 1;
            } else {
                return Err(WHOLE);
            }
            if old_left < 0 || new_left < 0 {
                return Err(WHOLE);
            }
            j += 1;
        }
        if old_left != 0 || new_left != 0 {
            return Err(WHOLE);
        }
        if lines.get(j).is_some_and(|next| next.starts_with('\\')) {
            body.push(BodyLine {
                raw: lines[j],
                kind: Kind::Marker,
                old_no: None,
                new_no: None,
            });
            j += 1;
        }
        hunks.push(Hunk {
            old_start,
            new_start,
            suffix,
            body,
        });
        i = j;
    }
    let (lo, hi) = (start_line.min(end_line), start_line.max(end_line));
    let picked: Vec<(usize, usize)> = hunks
        .iter()
        .enumerate()
        .flat_map(|(hunk_index, hunk)| {
            hunk.body
                .iter()
                .enumerate()
                .filter_map(move |(index, line)| {
                    let no = match side {
                        crate::diff_comments::Side::New => line.new_no,
                        crate::diff_comments::Side::Old => line.old_no,
                    };
                    no.filter(|no| (lo..=hi).contains(no))
                        .map(|_| (hunk_index, index))
                })
        })
        .collect();
    let (Some(&(hunk_index, from)), Some(&(last_hunk, to))) = (picked.first(), picked.last())
    else {
        return Err("Pick lines the diff shows.");
    };
    if hunk_index != last_hunk {
        return Err("Pick lines inside one hunk. Stage a whole hunk for more.");
    }
    let hunk = &hunks[hunk_index];
    let changed_in = |a: usize, b: usize| {
        hunk.body[a..=b]
            .iter()
            .filter(|line| matches!(line.kind, Kind::Add | Kind::Del))
            .count()
    };
    let changed = changed_in(from, to);
    if changed == 0 {
        return Err("That range has no changed lines.");
    }
    if changed < changed_in(0, hunk.body.len() - 1)
        && hunk.body.iter().any(|line| line.kind == Kind::Marker)
    {
        return Err("This hunk ends without a newline. Stage the whole hunk instead.");
    }
    let mut out: Vec<String> = Vec::new();
    let (mut old_count, mut new_count) = (0u64, 0u64);
    for (index, line) in hunk.body.iter().enumerate() {
        let selected = (from..=to).contains(&index);
        if line.kind == Kind::Marker {
            out.push(line.raw.to_owned());
            continue;
        }
        if line.kind == Kind::Add && !selected {
            continue;
        }
        out.push(if line.kind == Kind::Del && !selected {
            format!(" {}", &line.raw[1..])
        } else {
            line.raw.to_owned()
        });
        if line.kind != Kind::Add {
            old_count += 1;
        }
        if !(line.kind == Kind::Del && selected) {
            new_count += 1;
        }
    }
    let suffix = if hunk.suffix.is_empty() {
        String::new()
    } else {
        format!(" {}", hunk.suffix)
    };
    let head = format!(
        "@@ -{},{old_count} +{},{new_count} @@{suffix}",
        hunk.old_start, hunk.new_start
    );
    let mut fragment = header.join("\n");
    if !fragment.is_empty() {
        fragment.push('\n');
    }
    fragment.push_str(&head);
    fragment.push('\n');
    fragment.push_str(&out.join("\n"));
    fragment.push('\n');
    Ok(LineRangePatch {
        patch: fragment,
        changed,
    })
}

/// Paint rows with whitespace-only changes ignored (v1
/// `hideWhitespaceOnly`, diffPatch.ts): whole
/// whitespace-only hunks fold away, and inside a mixed
/// hunk a removed line paired positionally with the
/// added line carrying the same squeezed text reads as
/// one context line in the added spelling, so line
/// numbers stay exact. `whitespace_only` says every
/// hunk folded, so the pane can say so instead of
/// showing an empty body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HiddenWhitespace {
    /// Rows left to paint.
    pub rows: Vec<PatchRow>,
    /// Whole hunks folded away.
    pub hidden_hunks: usize,
    /// Line pairs read as context inside mixed hunks.
    pub hidden_lines: usize,
    /// Every hunk was whitespace-only.
    pub whitespace_only: bool,
}

fn squeeze(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_whitespace()).collect()
}

/// v1 `hunkIsWhitespaceOnly`: removed and added lines
/// carry the same text once whitespace is squeezed out.
fn hunk_is_whitespace_only(lines: &[PatchRow]) -> bool {
    let side = |want: FindLineKind| {
        lines
            .iter()
            .filter_map(|row| match row {
                PatchRow::Line { kind, text, .. } if *kind == want => Some(squeeze(text)),
                _ => None,
            })
            .collect::<String>()
    };
    let removed = side(FindLineKind::Del);
    removed == side(FindLineKind::Add)
        && (!removed.is_empty()
            || lines.iter().any(|row| {
                matches!(
                    row,
                    PatchRow::Line {
                        kind: FindLineKind::Add | FindLineKind::Del,
                        ..
                    }
                )
            }))
}

pub fn hide_whitespace_only(rows: Vec<PatchRow>) -> HiddenWhitespace {
    // Group into hunks; any preamble rows paint as-is.
    let mut hunks: Vec<(Option<PatchRow>, Vec<PatchRow>)> = Vec::new();
    for row in rows {
        match row {
            PatchRow::Hunk { .. } => hunks.push((Some(row), Vec::new())),
            line => match hunks.last_mut() {
                Some((_, lines)) => lines.push(line),
                None => hunks.push((None, vec![line])),
            },
        }
    }
    let real_hunks = hunks.iter().filter(|(head, _)| head.is_some()).count();
    let mut out = HiddenWhitespace {
        rows: Vec::new(),
        hidden_hunks: 0,
        hidden_lines: 0,
        whitespace_only: real_hunks > 0,
    };
    for (head, lines) in hunks {
        if head.is_some() && hunk_is_whitespace_only(&lines) {
            out.hidden_hunks += 1;
            continue;
        }
        if head.is_some() {
            out.whitespace_only = false;
        }
        if let Some(head) = head {
            out.rows.push(head);
        }
        // Mixed hunk: pair each removal run positionally
        // with the additions after it (v1
        // `ignoreWhitespaceLines`).
        let mut at = 0;
        while at < lines.len() {
            let is_del = matches!(
                lines[at],
                PatchRow::Line {
                    kind: FindLineKind::Del,
                    ..
                }
            );
            if !is_del {
                out.rows.push(lines[at].clone());
                at += 1;
                continue;
            }
            let del_start = at;
            while at < lines.len()
                && matches!(
                    lines[at],
                    PatchRow::Line {
                        kind: FindLineKind::Del,
                        ..
                    }
                )
            {
                at += 1;
            }
            let dels = &lines[del_start..at];
            let add_start = at;
            while at < lines.len()
                && matches!(
                    lines[at],
                    PatchRow::Line {
                        kind: FindLineKind::Add,
                        ..
                    }
                )
            {
                at += 1;
            }
            let adds = &lines[add_start..at];
            let paired = |n: usize| match (dels.get(n), adds.get(n)) {
                (
                    Some(PatchRow::Line { text: del, .. }),
                    Some(PatchRow::Line { text: add, .. }),
                ) => squeeze(del) == squeeze(add),
                _ => false,
            };
            for (n, del) in dels.iter().enumerate() {
                if paired(n) {
                    out.hidden_lines += 1;
                    if let (PatchRow::Line { old_no, .. }, PatchRow::Line { text, new_no, .. }) =
                        (del, &adds[n])
                    {
                        out.rows.push(PatchRow::Line {
                            kind: FindLineKind::Ctx,
                            text: text.clone(),
                            old_no: *old_no,
                            new_no: *new_no,
                        });
                    }
                } else {
                    out.rows.push(del.clone());
                }
            }
            for (n, add) in adds.iter().enumerate() {
                if !paired(n) {
                    out.rows.push(add.clone());
                }
            }
        }
    }
    out
}

/// One line naming what the whitespace filter hid, or
/// `None` when it hid nothing (v1
/// `whitespaceHiddenLabel`).
pub fn whitespace_hidden_label(hidden_hunks: usize, hidden_lines: usize) -> Option<String> {
    let mut parts = Vec::new();
    if hidden_hunks > 0 {
        let noun = if hidden_hunks == 1 { "hunk" } else { "hunks" };
        parts.push(format!("{hidden_hunks} whitespace-only {noun}"));
    }
    if hidden_lines > 0 {
        let noun = if hidden_lines == 1 { "line" } else { "lines" };
        parts.push(format!("{hidden_lines} whitespace-only {noun}"));
    }
    (!parts.is_empty()).then(|| format!("{} hidden.", parts.join(" and ")))
}

/// One run of a word-diffed line (v1 `WordSegment`):
/// changed runs paint stronger tint + semibold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordSegment {
    /// Run text; segments reassemble the line.
    pub text: String,
    /// Whether this run differs from the paired line.
    pub changed: bool,
}

/// Word tokens: identifier runs, whitespace runs, single
/// other chars (v1 `WORD_TOKEN` shape).
fn word_tokens(line: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    let mut start = 0;
    let mut class: Option<u8> = None;
    for (at, ch) in line.char_indices() {
        let next = if ch.is_alphanumeric() || ch == '_' || ch == '$' {
            0
        } else if ch.is_whitespace() {
            1
        } else {
            2
        };
        if class.is_some_and(|kept| kept != next || next == 2) {
            tokens.push(&line[start..at]);
            start = at;
        }
        class = Some(next);
    }
    if start < line.len() {
        tokens.push(&line[start..]);
    }
    tokens
}

fn merge_segments(tokens: &[&str], kept: &[bool]) -> Vec<WordSegment> {
    let mut out: Vec<WordSegment> = Vec::new();
    for (text, kept) in tokens.iter().zip(kept) {
        let changed = !kept;
        match out.last_mut() {
            Some(last) if last.changed == changed => last.text.push_str(text),
            _ => out.push(WordSegment {
                text: (*text).to_owned(),
                changed,
            }),
        }
    }
    out
}

/// Word-level segments for one removed/added pair (v1
/// `wordDiffSegments`, #302): shared tokens stay plain, the
/// rest read changed. A rewrite (shared < 25% or only
/// whitespace shared) or a line past 240 tokens returns
/// plain segments; the row tint already says it changed.
pub fn word_diff_segments(removed: &str, added: &str) -> (Vec<WordSegment>, Vec<WordSegment>) {
    let plain = || {
        (
            vec![WordSegment {
                text: removed.to_owned(),
                changed: false,
            }],
            vec![WordSegment {
                text: added.to_owned(),
                changed: false,
            }],
        )
    };
    let a = word_tokens(removed);
    let b = word_tokens(added);
    if a.is_empty() || b.is_empty() || a.len() > 240 || b.len() > 240 {
        return plain();
    }
    // LCS lengths, row by row; table kept for backtrack.
    let mut table: Vec<Vec<u16>> = vec![vec![0; b.len() + 1]];
    for i in 1..=a.len() {
        let mut row = vec![0u16; b.len() + 1];
        for j in 1..=b.len() {
            row[j] = if a[i - 1] == b[j - 1] {
                table[i - 1][j - 1] + 1
            } else {
                table[i - 1][j].max(row[j - 1])
            };
        }
        table.push(row);
    }
    let shared = usize::from(table[a.len()][b.len()]);
    let (mut kept_a, mut kept_b) = (vec![false; a.len()], vec![false; b.len()]);
    let (mut i, mut j, mut shared_words) = (a.len(), b.len(), 0usize);
    while i > 0 && j > 0 {
        if a[i - 1] == b[j - 1] {
            if !a[i - 1].trim().is_empty() {
                shared_words += 1;
            }
            kept_a[i - 1] = true;
            kept_b[j - 1] = true;
            i -= 1;
            j -= 1;
        } else if table[i - 1][j] >= table[i][j - 1] {
            i -= 1;
        } else {
            j -= 1;
        }
    }
    if shared_words == 0 || shared * 4 < a.len().max(b.len()) {
        return plain();
    }
    (merge_segments(&a, &kept_a), merge_segments(&b, &kept_b))
}

/// Side-by-side pairing for one hunk's line rows (v1
/// `splitRows`): context pairs with itself, a removal run
/// pairs index-by-index with the additions after it, the
/// shorter side pads with `None`. Indices into `lines`.
pub fn split_pairs(lines: &[&PatchRow]) -> Vec<(Option<usize>, Option<usize>)> {
    let kind = |at: usize| match lines[at] {
        PatchRow::Line { kind, .. } => *kind,
        PatchRow::Hunk { .. } => FindLineKind::Ctx,
    };
    let mut rows = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if kind(i) == FindLineKind::Ctx {
            rows.push((Some(i), Some(i)));
            i += 1;
            continue;
        }
        let (mut dels, mut adds) = (Vec::new(), Vec::new());
        while i < lines.len() && kind(i) == FindLineKind::Del {
            dels.push(i);
            i += 1;
        }
        while i < lines.len() && kind(i) == FindLineKind::Add {
            adds.push(i);
            i += 1;
        }
        if dels.is_empty() && adds.is_empty() {
            rows.push((None, Some(i)));
            i += 1;
            continue;
        }
        for n in 0..dels.len().max(adds.len()) {
            rows.push((dels.get(n).copied(), adds.get(n).copied()));
        }
    }
    rows
}

/// Whether one file card in the diff tab is open (v1
/// `diffFileOpen`): the reader's explicit toggle wins; a
/// generated file starts collapsed, a hand-written one
/// follows the Files-open-by-default setting.
pub fn diff_file_open(
    overrides: &[(String, bool)],
    path: &str,
    generated: On,
    default_open: On,
) -> bool {
    if let Some((_, open)) = overrides.iter().find(|(kept, _)| kept == path) {
        return *open;
    }
    generated == On::No && default_open == On::Yes
}

/// Flip one file card, recording the reader's choice (v1
/// `toggleDiffFileOpen`).
pub fn toggle_diff_file_open(
    overrides: &mut Vec<(String, bool)>,
    path: &str,
    generated: On,
    default_open: On,
) {
    let next = !diff_file_open(overrides, path, generated, default_open);
    match overrides.iter_mut().find(|(kept, _)| kept == path) {
        Some((_, open)) => *open = next,
        None => overrides.push((path.to_owned(), next)),
    }
}

/// Expand or collapse every listed file at once (v1
/// `setAllDiffFilesOpen`): each gets its own explicit
/// entry; files outside the list stay untouched.
pub fn set_all_diff_files_open(overrides: &mut Vec<(String, bool)>, paths: &[String], open: On) {
    for path in paths {
        match overrides.iter_mut().find(|(kept, _)| kept == path) {
            Some((_, kept)) => *kept = open == On::Yes,
            None => overrides.push((path.clone(), open == On::Yes)),
        }
    }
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
        missing: bool_field(result, "missing"),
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
        operation: opt_str(result, "operation"),
        conflicted_files: u64_field(result, "conflicted_files"),
        files: result
            .get("files")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter(|row| !str_field(row, "path").is_empty())
                    .map(|row| GitFileStatus {
                        path: str_field(row, "path").to_owned(),
                        staged: bool_field(row, "staged"),
                        unstaged: bool_field(row, "unstaged"),
                        untracked: bool_field(row, "untracked"),
                        conflicted: bool_field(row, "conflicted"),
                    })
                    .collect()
            })
            .unwrap_or_default(),
    }
}

/// Parses `threads.diff` into (files, resolved base,
/// commit range). Generated files sort last (v1
/// `orderFilesGeneratedLast`).
pub fn parse_diff(result: &Value) -> (Vec<ChangeRow>, Option<String>, Option<DiffRange>) {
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
                    status: str_field(row, "status").to_owned(),
                    repo: opt_str(row, "repo"),
                })
                .collect()
        })
        .unwrap_or_default();
    files.sort_by_key(|file| file.generated);
    let range = match (opt_str(result, "from"), opt_str(result, "to")) {
        (Some(from), Some(to)) if !from.is_empty() && !to.is_empty() => Some(DiffRange {
            from,
            to,
            repos: result
                .get("repos")
                .and_then(Value::as_array)
                .map(|rows| {
                    rows.iter()
                        .filter_map(|row| {
                            Some(RepoRange {
                                repo: opt_str(row, "repo")?,
                                from: opt_str(row, "from")?,
                                to: opt_str(row, "to")?,
                            })
                        })
                        .collect()
                })
                .unwrap_or_default(),
        }),
        _ => None,
    };
    (files, opt_str(result, "base"), range)
}

/// Raster image path the native viewer decodes (v1
/// `isImageFilePath`): image diffs still paint the meta
/// view here; side-by-side/overlay compare is owed.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "image compare owed; exercised by tests, paints meta meanwhile"
    )
)]
pub fn is_image_file_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    [".png", ".jpg", ".jpeg", ".gif", ".webp", ".avif"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

/// Human-readable byte size (v1 `formatBytes`).
pub fn format_bytes(bytes: u64) -> String {
    #[expect(
        clippy::cast_precision_loss,
        reason = "byte counts for a label; f64 exact past any file size shown"
    )]
    let value = bytes as f64;
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    // Promote at 1023.5 of a unit (v1 fa16153): rounding
    // there would read "1024 KB" just under 1 MB, and
    // "1024 MB" just under 1 GB.
    if value < 1023.5 * 1024.0 {
        let kb = value / 1024.0;
        return if bytes < 10 * 1024 {
            format!("{kb:.1} KB")
        } else {
            format!("{kb:.0} KB")
        };
    }
    if value < 1023.5 * 1024.0 * 1024.0 {
        let mb = value / (1024.0 * 1024.0);
        return if bytes < 10 * 1024 * 1024 {
            format!("{mb:.1} MB")
        } else {
            format!("{mb:.0} MB")
        };
    }
    format!("{:.1} GB", value / (1024.0 * 1024.0 * 1024.0))
}

/// Byte-size delta label + sign (v1 `formatByteDelta`):
/// sign is `add`/`del`/`same` for the ink pick.
pub fn format_byte_delta(before: u64, after: u64) -> (String, &'static str) {
    if before == after {
        return ("same size".to_owned(), "same");
    }
    let (sign, prefix, diff) = if after > before {
        ("add", "+", after - before)
    } else {
        ("del", "\u{2212}", before - after)
    };
    let pct = if before > 0 {
        #[expect(clippy::cast_precision_loss, reason = "percent label from byte counts")]
        let pct = (diff as f64 / before as f64 * 100.0).round();
        format!(" ({prefix}{pct:.0}%)")
    } else {
        String::new()
    };
    (format!("{prefix}{}{pct}", format_bytes(diff)), sign)
}

/// Parse a hex string into bytes (v1 `parseHex`): odd or
/// blank reads empty, a bad pair reads zero.
pub fn parse_hex(hex: &str) -> Vec<u8> {
    let clean = hex.trim();
    if clean.is_empty() || !clean.len().is_multiple_of(2) {
        return Vec::new();
    }
    clean
        .as_bytes()
        .chunks(2)
        .map(|pair| {
            std::str::from_utf8(pair)
                .ok()
                .and_then(|text| u8::from_str_radix(text, 16).ok())
                .unwrap_or(0)
        })
        .collect()
}

/// One hex-dump byte (v1 `HexDiffByte`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HexByte {
    /// Two-digit lowercase hex.
    pub hex: String,
    /// Differs from the other side at this offset.
    pub changed: bool,
}

/// One hex-dump row (v1 `HexDiffRow`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HexRow {
    /// Four-digit hex offset.
    pub offset: String,
    /// Bytes in the row.
    pub bytes: Vec<HexByte>,
    /// Printable ASCII, `.` elsewhere.
    pub ascii: String,
}

/// Fixed-width hex + ASCII rows flagging bytes that
/// differ from `other` (v1 `formatHexRows`).
pub fn format_hex_rows(bytes: &[u8], other: Option<&[u8]>, row_width: usize) -> Vec<HexRow> {
    bytes
        .chunks(row_width.max(1))
        .enumerate()
        .map(|(index, slice)| {
            let offset = index * row_width.max(1);
            let mut ascii = String::new();
            let row_bytes = slice
                .iter()
                .enumerate()
                .map(|(i, value)| {
                    ascii.push(if (0x20..=0x7e).contains(value) {
                        char::from(*value)
                    } else {
                        '.'
                    });
                    HexByte {
                        hex: format!("{value:02x}"),
                        changed: other.is_some_and(|other| {
                            other.get(offset + i).is_none_or(|kept| kept != value)
                        }),
                    }
                })
                .collect();
            HexRow {
                offset: format!("{offset:04x}"),
                bytes: row_bytes,
                ascii,
            }
        })
        .collect()
}

/// Short status pill label (v1 `binaryStatusLabel`).
pub fn binary_status_label(status: &str) -> &'static str {
    match status {
        "added" => "Added",
        "deleted" => "Deleted",
        "renamed" => "Renamed",
        "copied" => "Copied",
        "type_changed" => "Type changed",
        _ => "Modified",
    }
}

/// Parses one binary meta answer (v1 `fetchMetaSide`):
/// `exists:false` is the missing side, anything else
/// reads kind/size/oid/header with v1 defaults.
pub fn parse_blob_meta(result: &Value) -> BlobSide {
    if result.get("exists").and_then(Value::as_bool) == Some(false) {
        return BlobSide::Missing;
    }
    BlobSide::Meta {
        label: opt_str(result, "kind").unwrap_or_else(|| "Binary file".to_owned()),
        size: u64_field(result, "size"),
        oid: opt_str(result, "oid"),
        header_hex: str_field(result, "header_hex").to_owned(),
    }
}

/// One git stash entry (v1 9f61367 `GitStash`, newest
/// first in `git.stash_list`). Model only: rune has no
/// stash surface yet, and none is faked here; when the
/// Environment stash UI lands it reads these rows and
/// sends actions through [`GitStashAction::params`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "stash model ahead of its Environment UI; exercised by tests"
    )
)]
pub struct GitStashEntry {
    /// The `stash@{index}` position; shifts as entries
    /// are created or dropped.
    pub index: u32,
    /// The stash commit id, stable while the entry
    /// exists. Empty from daemons predating the identity
    /// guard; such an entry cannot be acted on safely.
    pub id: String,
    /// Stash message.
    pub message: String,
    /// When the stash was created, unix seconds.
    pub created_at: i64,
}

/// A stash write (v1 `git.stash_apply` keeps the entry,
/// `git.stash_pop` applies and drops it, `git.stash_drop`
/// deletes it without applying).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "stash model ahead of its Environment UI; exercised by tests"
    )
)]
pub enum GitStashAction {
    /// `git.stash_apply`.
    Apply,
    /// `git.stash_pop`.
    Pop,
    /// `git.stash_drop`.
    Drop,
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "stash model ahead of its Environment UI; exercised by tests"
    )
)]
impl GitStashAction {
    /// RPC method for the action.
    pub fn method(self) -> &'static str {
        match self {
            Self::Apply => "git.stash_apply",
            Self::Pop => "git.stash_pop",
            Self::Drop => "git.stash_drop",
        }
    }

    /// Wire params naming the picked entry by index and
    /// stable id (`expected_id`): a 9f61367 daemon refuses
    /// an action that omits it, and refuses when the entry
    /// at `index` is no longer this stash, rather than
    /// acting on a shifted number. An entry without an id
    /// (older daemon) is refused here with the daemon's
    /// own words, never sent index-only.
    pub fn params(
        self,
        thread_id: &str,
        root_id: Option<&str>,
        entry: &GitStashEntry,
    ) -> Result<Value, String> {
        let expected_id = entry.id.trim();
        if expected_id.is_empty() {
            return Err(
                "Update Koko to apply, pop or drop a stash safely. Nothing was changed.".to_owned(),
            );
        }
        let mut params = json!({
            "thread_id": thread_id,
            "index": entry.index,
            "expected_id": expected_id,
        });
        if let Some(root_id) = root_id.filter(|root| !root.is_empty()) {
            params["root_id"] = json!(root_id);
        }
        Ok(params)
    }
}

/// Parses `git.stash_list` (`{stashes:[GitStash]}`).
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "stash model ahead of its Environment UI; exercised by tests"
    )
)]
pub fn parse_git_stashes(result: &Value) -> Vec<GitStashEntry> {
    result
        .get("stashes")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| GitStashEntry {
                    index: u32::try_from(u64_field(row, "index")).unwrap_or(u32::MAX),
                    id: str_field(row, "id").trim().to_owned(),
                    message: str_field(row, "message").to_owned(),
                    created_at: row
                        .get("created_at")
                        .and_then(Value::as_i64)
                        .unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Parses `git.branches` (`{branches:[BranchInfo]}`).
pub fn parse_branches(result: &Value) -> Vec<BranchRow> {
    result
        .get("branches")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| !str_field(row, "name").is_empty())
                .map(|row| BranchRow {
                    name: str_field(row, "name").to_owned(),
                    is_current: bool_field(row, "is_current"),
                })
                .collect()
        })
        .unwrap_or_default()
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
                    lane: usize_field(row, "lane").unwrap_or(0),
                    lane_count: usize_field(row, "lane_count").unwrap_or(1),
                    through: usize_list(row, "through"),
                    incoming: usize_list(row, "incoming"),
                    outgoing: usize_list(row, "outgoing"),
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

/// One text-search hit (v1 `FileContentMatch`):
/// `match_start`/`match_end` are UTF-16 code-unit
/// offsets into `text`, as the daemon reports them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentMatch {
    /// Path relative to the project root.
    pub path: String,
    /// 1-based line number.
    pub line: u64,
    /// The matching line, trimmed and clipped around
    /// the match when long.
    pub text: String,
    /// Match start in `text`, UTF-16 code units.
    pub match_start: usize,
    /// Match end in `text`, UTF-16 code units.
    pub match_end: usize,
}

impl ContentMatch {
    /// Byte range of the match in `text`, for span
    /// paint: the UTF-16 offsets converted, clamped to
    /// char boundaries (a stale or split offset lands
    /// on the nearest boundary, never mid-char).
    pub fn match_bytes(&self) -> (usize, usize) {
        let byte = |units: usize| {
            let mut seen = 0;
            for (at, ch) in self.text.char_indices() {
                if seen >= units {
                    return at;
                }
                seen += ch.len_utf16();
            }
            self.text.len()
        };
        let start = byte(self.match_start);
        (start, byte(self.match_end).max(start))
    }
}

/// Parses one `files.search_content` batch (v1
/// `FilesSearchContentResult`); the run generation is
/// the caller's, echoed into the settle.
pub fn parse_content_search(result: &Value, run: u64) -> DockData {
    let matches = result
        .get("matches")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| ContentMatch {
                    path: str_field(row, "path").to_owned(),
                    line: u64_field(row, "line"),
                    text: str_field(row, "text").to_owned(),
                    match_start: usize::try_from(u64_field(row, "match_start")).unwrap_or(0),
                    match_end: usize::try_from(u64_field(row, "match_end")).unwrap_or(0),
                })
                .collect()
        })
        .unwrap_or_default();
    DockData::ContentSearch {
        run,
        matches,
        // Opaque cursor: verbatim, never trimmed.
        next_cursor: result
            .get("next_cursor")
            .and_then(Value::as_str)
            .filter(|cursor| !cursor.is_empty())
            .map(str::to_owned),
        skipped_binary: u64_field(result, "skipped_binary"),
        skipped_large: u64_field(result, "skipped_large"),
    }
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
        archive: parse_archive(result.get("archive")),
    }
}

/// Parses the optional `archive` listing on `files.read`.
fn parse_archive(value: Option<&Value>) -> Option<ArchiveListing> {
    let value = value.filter(|v| v.is_object())?;
    let entries = value
        .get("entries")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| ArchiveEntry {
                    name: str_field(row, "name").to_owned(),
                    size: u64_field(row, "size"),
                    compressed_size: u64_field(row, "compressed_size"),
                    directory: bool_field(row, "directory"),
                    encrypted: bool_field(row, "encrypted"),
                })
                .collect()
        })
        .unwrap_or_default();
    Some(ArchiveListing {
        entries,
        total_entries: u64_field(value, "total_entries"),
        truncated: bool_field(value, "truncated"),
    })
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
        return ("Merged".into(), ReasonTone::Merged);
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

/// v1 `readinessGroup` (pullRequests.ts): merged/closed none,
/// draft, danger reason or Behind needs attention, approved or
/// clean-with-no-decision approved, else awaiting review.
pub fn readiness_group(pr: &Value) -> Option<Readiness> {
    let state = str_field(pr, "state").to_uppercase();
    if state == "MERGED" || state == "CLOSED" {
        return None;
    }
    if bool_field(pr, "is_draft") {
        return Some(Readiness::Draft);
    }
    let (label, tone) = pull_reason(pr);
    if tone == ReasonTone::Danger || label == "Behind" {
        return Some(Readiness::NeedsAttention);
    }
    let decision = str_field(pr, "review_decision").to_uppercase();
    let mss = str_field(pr, "merge_state_status").to_uppercase();
    if decision == "APPROVED"
        || (decision.is_empty() && matches!(mss.as_str(), "CLEAN" | "HAS_HOOKS"))
    {
        return Some(Readiness::Approved);
    }
    Some(Readiness::AwaitingReview)
}

/// v1 `sortLinkedPulls` (linkedItemsModel.ts): a stack (one pull
/// request based on another's head branch, same repository)
/// moves as one block in every order, base first inside the
/// block; a block takes its most urgent member's place, or its
/// lowest number under `Number`. `Updated` keeps the given
/// order apart from pulling a scattered stack back together at
/// its first member. Returns indices into `pulls`.
pub fn sort_linked_pulls(pulls: &[PullRow], sort: LinkedSort) -> Vec<usize> {
    use std::collections::{HashMap, HashSet};
    let mut parent: Vec<usize> = (0..pulls.len()).collect();
    fn find(parent: &mut [usize], i: usize) -> usize {
        if parent[i] == i {
            i
        } else {
            parent[i] = find(parent, parent[i]);
            parent[i]
        }
    }
    let stack_key =
        |repo: &Option<String>, branch: &str| format!("{}:{branch}", repo.as_deref().unwrap_or(""));
    let mut by_head: HashMap<String, usize> = HashMap::new();
    for (i, pull) in pulls.iter().enumerate() {
        by_head
            .entry(stack_key(&pull.repo, &pull.head))
            .or_insert(i);
    }
    let below = |i: usize| {
        by_head
            .get(&stack_key(&pulls[i].repo, &pulls[i].base))
            .copied()
            .filter(|&b| b != i)
    };
    for i in 0..pulls.len() {
        if let Some(b) = below(i) {
            let (ri, rb) = (find(&mut parent, i), find(&mut parent, b));
            parent[ri] = rb;
        }
    }
    // Depth in the stack; a cycle stops at the revisit.
    let depth: Vec<usize> = (0..pulls.len())
        .map(|i| {
            let (mut d, mut at) = (0, i);
            let mut seen = HashSet::from([i]);
            while let Some(b) = below(at) {
                if !seen.insert(b) {
                    break;
                }
                at = b;
                d += 1;
            }
            d
        })
        .collect();
    let mut blocks: Vec<Vec<usize>> = Vec::new();
    let mut block_of: HashMap<usize, usize> = HashMap::new();
    for i in 0..pulls.len() {
        let root = find(&mut parent, i);
        match block_of.get(&root) {
            Some(&at) => blocks[at].push(i),
            None => {
                block_of.insert(root, blocks.len());
                blocks.push(vec![i]);
            }
        }
    }
    for block in &mut blocks {
        block.sort_by_key(|&i| (depth[i], i));
    }
    // Readiness: needs attention, awaiting, approved, draft.
    // Blocked: fix first, then merge what is ready, then what
    // waits on others. Merged/closed last either way.
    let rank = |pull: &PullRow| -> usize {
        match (sort, pull.readiness) {
            (_, None) => 4,
            (_, Some(Readiness::NeedsAttention)) => 0,
            (LinkedSort::Blocked, Some(Readiness::Approved)) => 1,
            (LinkedSort::Blocked, Some(Readiness::AwaitingReview)) => 2,
            (_, Some(Readiness::AwaitingReview)) => 1,
            (_, Some(Readiness::Approved)) => 2,
            (_, Some(Readiness::Draft)) => 3,
        }
    };
    let key = |block: &[usize]| -> (usize, usize) {
        let first = block.iter().copied().min().unwrap_or(0);
        match sort {
            LinkedSort::Number => (
                block
                    .iter()
                    .map(|&i| usize::try_from(pulls[i].number).unwrap_or(usize::MAX))
                    .min()
                    .unwrap_or(0),
                first,
            ),
            LinkedSort::Updated => (first, 0),
            _ => (
                block.iter().map(|&i| rank(&pulls[i])).min().unwrap_or(4),
                first,
            ),
        }
    };
    let mut keyed: Vec<((usize, usize), Vec<usize>)> = blocks
        .into_iter()
        .map(|block| (key(&block), block))
        .collect();
    keyed.sort_by_key(|(k, _)| *k);
    keyed.into_iter().flat_map(|(_, block)| block).collect()
}

/// v1 `matchingLinkedItems` for one pull request; `query` is
/// trimmed and lowercased. `#12`/`!12` match the number exactly;
/// otherwise title, number, author, or head branch. (v1 also
/// matches the group member's display name; the dock does not
/// carry member names yet.)
pub fn pull_matches(pull: &PullRow, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    if let Some(number) = exact_ref(query) {
        return pull.number == number;
    }
    pull.title.to_lowercase().contains(query)
        || pull.number.to_string().contains(query)
        || pull.author.to_lowercase().contains(query)
        || pull.head.to_lowercase().contains(query)
}

/// v1 `matchingLinkedItems` for one issue: as pulls, with label
/// names in place of the head branch.
pub fn issue_matches(issue: &IssueRow, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    if let Some(number) = exact_ref(query) {
        return issue.number == number;
    }
    issue.title.to_lowercase().contains(query)
        || issue.number.to_string().contains(query)
        || issue.author.to_lowercase().contains(query)
        || issue
            .labels
            .iter()
            .any(|label| label.name.to_lowercase().contains(query))
}

/// v1 `/^[#!]\d+$/` exact-reference query.
fn exact_ref(query: &str) -> Option<u64> {
    let digits = query.strip_prefix(['#', '!'])?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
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
                        repo: opt_str(row, "repo"),
                        head: str_field(row, "head").to_owned(),
                        base: str_field(row, "base").to_owned(),
                        author: str_field(row, "author").to_owned(),
                        reason,
                        tone,
                        readiness: readiness_group(row),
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

/// Assignee logins (v1 `PrPerson[]`): nameless rows
/// drop, as the detail arm has always read them.
fn parse_assignees(rows: Option<&Value>) -> Vec<String> {
    rows.and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| str_field(row, "login").to_owned())
                .filter(|login| !login.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// One issue record (v1 `Issue`), shared by the list
/// rows and the detail answer; `None` without a number.
fn parse_issue_row(row: &Value) -> Option<IssueRow> {
    let number = row.get("number").and_then(Value::as_u64)?;
    let linked = row
        .get("linked_pull_requests")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().filter_map(Value::as_u64).collect())
        .unwrap_or_default();
    Some(IssueRow {
        number,
        title: str_field(row, "title").to_owned(),
        url: str_field(row, "url").to_owned(),
        repo: opt_str(row, "repo"),
        author: str_field(row, "author").to_owned(),
        state: str_field(row, "state").to_owned(),
        state_reason: str_field(row, "state_reason").to_owned(),
        labels: parse_labels(row.get("labels")),
        assignees: parse_assignees(row.get("assignees")),
        milestone: str_field(row, "milestone").to_owned(),
        linked,
    })
}

/// Parses `github.issue.list`.
pub fn parse_issues(result: &Value) -> LinksData {
    let issues = result
        .get("issues")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().filter_map(parse_issue_row).collect())
        .unwrap_or_default();
    LinksData {
        issues,
        failures: parse_failures(result),
        has_more: bool_field(result, "has_more"),
        ..LinksData::default()
    }
}

/// Two GitHub web URLs in the same repository (v1
/// `githubPull(url)?.remote === githubRepo(issue.url)`):
/// host/owner/repo, case-folded; anything unparseable
/// reads as another repository.
pub fn same_github_repo(a: &str, b: &str) -> bool {
    fn remote(url: &str) -> Option<String> {
        let rest = url.split("://").nth(1)?;
        let mut parts = rest.split('/').filter(|part| !part.is_empty());
        let host = parts.next()?;
        let owner = parts.next()?;
        let repo = parts.next()?.trim_end_matches(".git");
        (!repo.is_empty()).then(|| format!("{host}/{owner}/{repo}").to_ascii_lowercase())
    }
    matches!((remote(a), remote(b)), (Some(x), Some(y)) if x == y)
}

/// Parses `github.issue.detail`; `None` when the answer
/// carries no issue record (not a detail shape). A
/// missing `comment_count` reads as the fetched count,
/// so no phantom "rest" row paints.
pub fn parse_issue_detail(result: &Value) -> Option<IssueDetail> {
    let issue = parse_issue_row(result.get("issue")?)?;
    let comments: Vec<IssueComment> = result
        .get("comments")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|comment| IssueComment {
                    id: str_field(comment, "id").to_owned(),
                    author: str_field(comment, "author").to_owned(),
                    body: str_field(comment, "body").to_owned(),
                    created_at: str_field(comment, "created_at").to_owned(),
                    url: str_field(comment, "url").to_owned(),
                })
                .collect()
        })
        .unwrap_or_default();
    let pull_requests = result
        .get("pull_requests")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|pull| {
                    Some(IssueLinkedPull {
                        number: pull.get("number").and_then(Value::as_u64)?,
                        title: str_field(pull, "title").to_owned(),
                        url: str_field(pull, "url").to_owned(),
                        state: str_field(pull, "state").to_owned(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Some(IssueDetail {
        comment_count: result
            .get("comment_count")
            .and_then(Value::as_u64)
            .unwrap_or(comments.len() as u64),
        issue,
        body: str_field(result, "body").to_owned(),
        comments,
        pull_requests,
    })
}

/// v1 `reviewerRows` (`pulls/detail/model.ts`): one
/// row per person from `reviews[]`, names only in
/// `reviewers[]` count as requested, most pressing
/// state first (changes requested, requested,
/// approved, commented, dismissed); written order
/// holds inside a state.
fn reviewer_rows(result: &Value) -> Vec<ReviewerRow> {
    fn rank(state: &str) -> usize {
        match state {
            "changes_requested" => 0,
            "requested" => 1,
            "approved" => 2,
            "commented" => 3,
            _ => 4,
        }
    }
    let mut rows: Vec<ReviewerRow> = Vec::new();
    if let Some(reviews) = result.get("reviews").and_then(Value::as_array) {
        for review in reviews {
            let login = str_field(review, "login");
            if login.is_empty() {
                continue;
            }
            let state = match str_field(review, "state").to_ascii_uppercase().as_str() {
                "APPROVED" => "approved",
                "CHANGES_REQUESTED" => "changes_requested",
                "DISMISSED" => "dismissed",
                "REQUESTED" => "requested",
                _ => "commented",
            };
            // One row per person: a later review replaces
            // in place (v1 Map order).
            match rows.iter_mut().find(|row| row.login == login) {
                Some(row) => row.state = state.to_owned(),
                None => rows.push(ReviewerRow {
                    login: login.to_owned(),
                    state: state.to_owned(),
                }),
            }
        }
    }
    if let Some(reviewers) = result.get("reviewers").and_then(Value::as_array) {
        for login in reviewers.iter().filter_map(Value::as_str) {
            if !login.is_empty() && !rows.iter().any(|row| row.login == login) {
                rows.push(ReviewerRow {
                    login: login.to_owned(),
                    state: "requested".to_owned(),
                });
            }
        }
    }
    rows.sort_by_key(|row| rank(&row.state));
    rows
}

/// Parses `github.pr.detail`; `None` when the answer
/// carries no `pull_request` record (not a detail shape).
pub fn parse_pr_detail(result: &Value) -> Option<PrDetail> {
    let pr = result.get("pull_request")?;
    let checks = result
        .get("checks")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|check| CheckRow {
                    name: str_field(check, "name").to_owned(),
                    status: str_field(check, "status").to_owned(),
                    conclusion: str_field(check, "conclusion").to_owned(),
                    url: str_field(check, "url").to_owned(),
                    is_required: bool_field(check, "is_required"),
                    allow_failure: bool_field(check, "allow_failure"),
                    workflow_name: str_field(check, "workflow_name").to_owned(),
                    started_at: str_field(check, "started_at").to_owned(),
                    completed_at: str_field(check, "completed_at").to_owned(),
                })
                .filter(|check| !check.name.is_empty())
                .collect()
        })
        .unwrap_or_default();
    Some(PrDetail {
        title: str_field(pr, "title").to_owned(),
        url: str_field(pr, "url").to_owned(),
        state: str_field(pr, "state").to_owned(),
        draft: pr.get("is_draft").and_then(Value::as_bool).unwrap_or(false),
        review: str_field(pr, "review_decision").to_owned(),
        mergeable: str_field(pr, "mergeable").to_owned(),
        merge_state: result
            .get("merge_state_status")
            .and_then(Value::as_str)
            .filter(|word| !word.is_empty())
            .unwrap_or_else(|| str_field(pr, "merge_state_status"))
            .to_owned(),
        head_sha: str_field(result, "head_sha").to_owned(),
        comment_count: result.get("comment_count").and_then(Value::as_u64),
        body: str_field(result, "body").to_owned(),
        base: str_field(pr, "base").to_owned(),
        reviewer_rows: reviewer_rows(result),
        assignees: parse_assignees(result.get("assignees")),
        labels: parse_labels(pr.get("labels")),
        auto_merge: pr
            .get("auto_merge")
            .filter(|auto| auto.is_object())
            .map(|auto| AutoMerge {
                merge_method: str_field(auto, "merge_method").to_owned(),
                enabled_by: opt_str(auto, "enabled_by").filter(|by| !by.is_empty()),
            }),
        merge_queue: pr
            .get("merge_queue")
            .filter(|queue| queue.is_object())
            .and_then(|queue| {
                Some(MergeQueue {
                    position: queue.get("position").and_then(Value::as_u64)?,
                    enqueued_by: opt_str(queue, "enqueued_by").filter(|by| !by.is_empty()),
                })
            }),
        merge_queue_required: bool_field(result, "merge_queue_required"),
        changed_files: result.get("changed_files").and_then(Value::as_u64),
        // v1 `PrTimelineCounts` requires all three; a
        // partial shape reads as absent so chips fall
        // back to held counts, never a half total.
        timeline_counts: result.get("timeline_counts").and_then(|counts| {
            Some(TimelineCounts {
                comments: counts.get("comments").and_then(Value::as_u64)?,
                reviews: counts.get("reviews").and_then(Value::as_u64)?,
                commits: counts.get("commits").and_then(Value::as_u64)?,
            })
        }),
        checks,
        checks_summary: pr
            .get("checks_summary")
            .filter(|sum| sum.is_object())
            .map(|sum| ChecksSummary {
                total: u64_field(sum, "total"),
                passed: u64_field(sum, "passed"),
                failed: u64_field(sum, "failed"),
                pending: u64_field(sum, "pending"),
                skipped: u64_field(sum, "skipped"),
            }),
        author: str_field(pr, "author").to_owned(),
        created_at: str_field(pr, "created_at").to_owned(),
        can_rename: result
            .get("viewer")
            .is_some_and(|viewer| bool_field(viewer, "can_rename")),
    })
}

/// Parses one `github.pr.page` timeline answer (v1
/// `PrPageResult.timeline`): id-less events drop (no row
/// key to merge on), `has_more` needs its cursor (v1
/// `useTimeline`), the page number echoes the daemon's.
pub fn parse_pr_timeline(result: &Value) -> PrTimeline {
    let events = result
        .get("timeline")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|event| TimelineEvent {
                    id: str_field(event, "id").to_owned(),
                    kind: str_field(event, "kind").to_owned(),
                    author: str_field(event, "author").to_owned(),
                    created_at: str_field(event, "created_at").to_owned(),
                    body: str_field(event, "body").to_owned(),
                    state: str_field(event, "state").to_owned(),
                    sha: str_field(event, "sha").to_owned(),
                    before_sha: str_field(event, "before_sha").to_owned(),
                    target: str_field(event, "target").to_owned(),
                    inline_count: event.get("inline_count").and_then(Value::as_u64),
                    inline_comments: event
                        .get("inline_comments")
                        .and_then(Value::as_array)
                        .map(|rows| {
                            rows.iter()
                                .map(|row| TimelineInline {
                                    path: str_field(row, "path").to_owned(),
                                    line: row
                                        .get("line")
                                        .and_then(Value::as_u64)
                                        .filter(|line| *line > 0),
                                    body: str_field(row, "body").to_owned(),
                                    url: str_field(row, "url").to_owned(),
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                })
                .filter(|event| !event.id.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let next_cursor = opt_str(result, "next_cursor").filter(|cursor| !cursor.is_empty());
    PrTimeline {
        events,
        has_more: bool_field(result, "has_more") && next_cursor.is_some(),
        next_cursor,
        page: result.get("page").and_then(Value::as_u64).unwrap_or(1),
    }
}

/// Parses `github.actions.artifacts` (v1
/// `ActionsArtifactsResult`): id-less artifacts and
/// path-less files drop (no row key); absent `files`
/// reads as the list call's empty.
pub fn parse_reports(result: &Value) -> ReportsAnswer {
    let artifacts = result
        .get("artifacts")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let id = row.get("id").and_then(Value::as_u64).filter(|id| *id > 0)?;
                    Some(ReportArtifact {
                        id,
                        name: str_field(row, "name").to_owned(),
                        size_bytes: row
                            .get("size_bytes")
                            .and_then(Value::as_u64)
                            .unwrap_or_default(),
                        run_id: row
                            .get("run_id")
                            .and_then(Value::as_u64)
                            .unwrap_or_default(),
                        expired: bool_field(row, "expired"),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let files = result
        .get("files")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let path = str_field(row, "path");
                    if path.is_empty() {
                        return None;
                    }
                    Some(ReportFile {
                        path: path.to_owned(),
                        kind: str_field(row, "kind").to_owned(),
                        size_bytes: row
                            .get("size_bytes")
                            .and_then(Value::as_u64)
                            .unwrap_or_default(),
                        content: str_field(row, "content").to_owned(),
                        too_large: bool_field(row, "too_large"),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    ReportsAnswer { artifacts, files }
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

/// Parses `notes.list`: rows + `history_since`.
pub fn parse_notes(result: &Value) -> (Vec<NoteRow>, Option<String>) {
    let rows = result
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
                        created_by_thread: opt_str(row, "created_by_thread"),
                        category: opt_str(row, "category"),
                        stale_path: row.get("stale").and_then(|stale| opt_str(stale, "path")),
                        undated: bool_field(row, "undated"),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    (rows, opt_str(result, "history_since"))
}

/// Parses a full note: `notes.get` wraps it in `note`
/// (null when gone); create/update answer with the note
/// itself. `None` = no such note.
pub fn parse_note(result: &Value) -> Option<NoteDetail> {
    let note = result.get("note").unwrap_or(result);
    let id = str_field(note, "id");
    if id.is_empty() {
        return None;
    }
    Some(NoteDetail {
        id: id.to_owned(),
        scope: str_field(note, "scope").to_owned(),
        project_id: opt_str(note, "project_id"),
        thread_id: opt_str(note, "thread_id"),
        title: str_field(note, "title").to_owned(),
        body: str_field(note, "body").to_owned(),
        revision: u64_field(note, "revision"),
        deleted: note.get("deleted_at").is_some_and(|v| !v.is_null()),
    })
}

/// Quick-capture title when none was typed (v1
/// `titleFromText`, notesModel.ts): first non-empty line,
/// markdown lead-in/link/emphasis stripped, 60 chars max
/// with an ellipsis.
pub fn title_from_text(text: &str) -> String {
    let line = text
        .lines()
        .map(|raw| {
            let mut rest = raw.trim_start();
            // Blockquote / heading / list / checklist lead-ins.
            loop {
                let stripped = rest
                    .strip_prefix('>')
                    .map(str::trim_start)
                    .or_else(|| {
                        let hashes = rest.len() - rest.trim_start_matches('#').len();
                        ((1..=6).contains(&hashes)
                            && rest[hashes..].starts_with(char::is_whitespace))
                        .then(|| rest[hashes..].trim_start())
                    })
                    .or_else(|| {
                        let mut chars = rest.chars();
                        match (chars.next(), chars.next()) {
                            (Some('-' | '*' | '+'), Some(c)) if c.is_whitespace() => {
                                Some(chars.as_str().trim_start())
                            }
                            _ => None,
                        }
                    })
                    .or_else(|| {
                        let digits = rest.len()
                            - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
                        (digits > 0
                            && (rest[digits..].starts_with(". ")
                                || rest[digits..].starts_with(") ")))
                        .then(|| rest[digits + 2..].trim_start())
                    });
                match stripped {
                    Some(next) if next.len() < rest.len() => rest = next,
                    _ => break,
                }
            }
            for check in ["[ ] ", "[x] ", "[X] "] {
                if let Some(next) = rest.strip_prefix(check) {
                    rest = next;
                    break;
                }
            }
            // [label](url) keeps the label; emphasis marks drop.
            let mut out = String::new();
            let mut chars = rest.chars().peekable();
            while let Some(c) = chars.next() {
                match c {
                    '[' => {
                        let label: String = chars.by_ref().take_while(|&c| c != ']').collect();
                        if chars.peek() == Some(&'(') {
                            chars.by_ref().take_while(|&c| c != ')').count();
                            out.push_str(&label);
                        } else {
                            out.push('[');
                            out.push_str(&label);
                            out.push(']');
                        }
                    }
                    '*' | '_' | '`' | '~' => {}
                    _ => out.push(c),
                }
            }
            out.split_whitespace().collect::<Vec<_>>().join(" ")
        })
        .find(|line| !line.is_empty())
        .unwrap_or_default();
    if line.chars().count() > 60 {
        let cut: String = line.chars().take(59).collect();
        format!("{}…", cut.trim_end())
    } else {
        line
    }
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

/// Epoch seconds for an ISO timestamp's date + `HH:MM:SS`
/// prefix (UTC, as the daemon reports); `None` if the date
/// is unparsable.
fn iso_secs(iso: &str) -> Option<i64> {
    let days = iso_days(iso)?;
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
    Some(days * 86_400 + secs_of_day)
}

/// Timeline row relative time (v1 `relativeTime`,
/// `shared/lib/format.ts`): rounded at each step, "now"
/// under 45s, then m/h/d/w, and a "Dec 9" date once the
/// rounded weeks reach five; unparsable paints empty and
/// a future stamp reads "now" (v1 clamps at zero).
pub fn pr_relative_time(iso: &str, now_secs: i64) -> String {
    let Some(then) = iso_secs(iso) else {
        return String::new();
    };
    // v1 Math.round on non-negative values: half up.
    let round_div = |value: i64, unit: i64| (value + unit / 2) / unit;
    let secs = (now_secs - then).max(0);
    if secs < 45 {
        return "now".into();
    }
    let minutes = round_div(secs, 60);
    if minutes < 60 {
        return format!("{minutes}m");
    }
    let hours = round_div(minutes, 60);
    if hours < 24 {
        return format!("{hours}h");
    }
    let days = round_div(hours, 24);
    if days < 7 {
        return format!("{days}d");
    }
    let weeks = round_div(days, 7);
    if weeks < 5 {
        return format!("{weeks}w");
    }
    let (_, month, day) = civil(then.div_euclid(86_400));
    let name = MONTHS
        .get(usize::try_from(month).unwrap_or(1).saturating_sub(1))
        .copied()
        .unwrap_or("");
    format!("{name} {day}")
}

/// Note row relative time, compact ("2w" in the seeded refs):
/// minutes/hours/days/weeks/months/years, "now" under a minute.
pub fn relative_time(iso: &str, now_secs: i64) -> String {
    let Some(then) = iso_secs(iso) else {
        return String::new();
    };
    let delta = now_secs - then;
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
    #[test]
    fn content_search_batch_parses_and_match_bytes_convert_utf16() {
        use super::{DockData, parse_content_search};
        use serde_json::json;
        // Match offsets are UTF-16 units: the emoji is
        // two units but four bytes, so "needle" sits at
        // units 3..9 and bytes 5..11.
        let data = parse_content_search(
            &json!({
                "matches": [{
                    "path": "src/lib.rs", "line": 7,
                    "text": "\u{1f980} needle here",
                    "match_start": 3, "match_end": 9,
                }],
                "next_cursor": "c2", "total_files": 1,
                "skipped_binary": 2,
            }),
            41,
        );
        let DockData::ContentSearch {
            run,
            matches,
            next_cursor,
            skipped_binary,
            skipped_large,
        } = data
        else {
            panic!("content batch");
        };
        assert_eq!(run, 41);
        assert_eq!(next_cursor.as_deref(), Some("c2"));
        assert_eq!((skipped_binary, skipped_large), (2, 0));
        assert_eq!(matches[0].match_bytes(), (5, 11));
        assert_eq!(&matches[0].text[5..11], "needle");
    }

    #[test]
    fn git_stash_identity_guard_model() {
        use serde_json::json;
        // v1 9f61367 GitStash rows: id stable, index shifts.
        let rows = parse_git_stashes(&json!({"stashes": [
            {"index": 0, "id": "abc123", "message": "wip", "created_at": 42},
            {"index": 1, "message": "old daemon row", "created_at": 7},
        ]}));
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].id, "abc123");
        assert_eq!(rows[1].id, "");
        assert_eq!(parse_git_stashes(&json!({})), Vec::new());
        // Actions name the picked entry's id, never index alone.
        for (action, method) in [
            (GitStashAction::Apply, "git.stash_apply"),
            (GitStashAction::Pop, "git.stash_pop"),
            (GitStashAction::Drop, "git.stash_drop"),
        ] {
            assert_eq!(action.method(), method);
            let params = action.params("t1", None, &rows[0]).unwrap();
            assert_eq!(params["thread_id"], "t1");
            assert_eq!(params["index"], 0);
            assert_eq!(params["expected_id"], "abc123");
            assert!(params.get("root_id").is_none());
        }
        let scoped = GitStashAction::Pop
            .params("t1", Some("root-2"), &rows[0])
            .unwrap();
        assert_eq!(scoped["root_id"], "root-2");
        // No id: refused locally in the daemon's words.
        assert_eq!(
            GitStashAction::Drop
                .params("t1", None, &rows[1])
                .unwrap_err(),
            "Update Koko to apply, pop or drop a stash safely. Nothing was changed."
        );
    }

    #[test]
    fn diff_settings_normalize_like_v1() {
        use serde_json::json;
        // v1 diffSettings.test.ts cases.
        let defaults = DiffSettings::default();
        assert_eq!(DiffSettings::normalize(None), defaults);
        assert_eq!(DiffSettings::normalize(Some(&json!("split"))), defaults);
        assert_eq!(
            DiffSettings::normalize(Some(&json!({
                "layout": "diagonal", "palette": "neon",
                "hideWhitespace": "yes", "defaultOpen": "no"
            }))),
            defaults
        );
        let known = DiffSettings::normalize(Some(&json!({
            "layout": "split", "palette": "colorblind",
            "hideWhitespace": true, "defaultOpen": false,
            "wordDiff": true, "richMarkdown": false
        })));
        assert_eq!(
            known,
            DiffSettings {
                layout_split: true,
                palette_colorblind: true,
                hide_whitespace: true,
                default_open: false,
                word_diff: true,
                rich_markdown: false,
            }
        );
        assert_eq!(DiffSettings::normalize(Some(&known.to_stored())), known);
    }

    #[test]
    fn patch_copy_verdict_matches_v1() {
        assert_eq!(
            patch_copy_verdict(0, "diff", Truncated::No, &[]).unwrap_err(),
            "Nothing to copy: this source has no changes."
        );
        assert_eq!(
            patch_copy_verdict(1, "  ", Truncated::No, &[]).unwrap_err(),
            "Nothing to copy: this source has no changes."
        );
        assert_eq!(
            patch_copy_verdict(1, "diff", Truncated::Yes, &[]).unwrap_err(),
            "This diff is too large to copy in full, so no patch was copied."
        );
        assert_eq!(
            patch_copy_verdict(2, "diff", Truncated::No, &["a.png".into(), "b.bin".into()])
                .unwrap_err(),
            "Binary files cannot ride in a copied patch (a.png, b.bin), so no patch was copied."
        );
        assert_eq!(
            patch_copy_verdict(1, "diff", Truncated::No, &[]).unwrap(),
            "diff\n"
        );
        assert_eq!(
            patch_copy_verdict(1, "diff\n", Truncated::No, &[]).unwrap(),
            "diff\n"
        );
    }
    #[test]
    fn note_parse_and_title_from_text() {
        use serde_json::json;
        // notes.get wraps; create/update answer bare; null = gone.
        let wrapped = json!({"note": {"id": "n1", "scope": "global",
            "title": "T", "body": "B", "revision": 2}});
        assert_eq!(parse_note(&wrapped).unwrap().body, "B");
        let bare = json!({"id": "n2", "scope": "thread", "thread_id": "t1",
            "title": "", "body": "x", "revision": 1, "deleted_at": "2026-12-09T00:00:00Z"});
        let detail = parse_note(&bare).unwrap();
        assert!(detail.deleted && detail.thread_id.as_deref() == Some("t1"));
        assert!(parse_note(&json!({"note": null})).is_none());
        // v1 titleFromText.
        assert_eq!(title_from_text("# Ship **it**\n\nbody"), "Ship it");
        assert_eq!(
            title_from_text("\n\n- [ ] call [Ana](https://x)"),
            "call Ana"
        );
        assert_eq!(title_from_text("> quoted `code`"), "quoted code");
        assert_eq!(title_from_text("   "), "");
        let long = "word ".repeat(30);
        let title = title_from_text(&long);
        assert!(title.chars().count() <= 60 && title.ends_with('…'));
    }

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
    fn branch_candidates_parse_page_and_search_like_v1() {
        // v1 DiffBaseMenu.test.tsx: 100 branches page 32 at
        // a time, search reaches beyond the visible page;
        // the current branch is never a candidate.
        let mut rows: Vec<Value> = (0..100)
            .map(|i| {
                json!({"name": format!("feature/{i}"), "is_current": false,
                            "committed_at": 0})
            })
            .collect();
        rows.push(json!({"name": "main", "is_current": true, "committed_at": 0}));
        rows.push(json!({"name": "", "is_current": false}));
        let bases = parse_branches(&json!({"branches": rows}));
        assert_eq!(bases.len(), 101);
        let all = base_matches(&bases, "");
        assert_eq!(all.len(), 100);
        assert_eq!(all[31].name, "feature/31");
        assert_eq!(all[32].name, "feature/32");
        let found = base_matches(&bases, "feature/99");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "feature/99");
        // Exact-case hits rank before folded-only hits.
        let mixed = parse_branches(&json!({"branches": [
            {"name": "Release/1", "is_current": false},
            {"name": "release/2", "is_current": false},
        ]}));
        let ranked: Vec<&str> = base_matches(&mixed, "release")
            .iter()
            .map(|b| b.name.as_str())
            .collect();
        assert_eq!(ranked, ["release/2", "Release/1"]);
        assert!(base_matches(&mixed, "nope").is_empty());
        assert!(parse_branches(&json!({})).is_empty());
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
        let (files, ..) = parse_diff(&json!({"files": [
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
                "parents": ["9f31c2a"], "lane": 1, "lane_count": 3,
                "through": [2], "incoming": [0, 1], "outgoing": [1]},
                {"hash": "9f31c2a", "subject": "Parent"}],
            "has_more": true,
        }));
        assert!(has_more);
        assert_eq!(commits[0].parents, ["9f31c2a"]);
        assert_eq!(commits[0].lane, 1);
        assert_eq!(commits[0].lane_count, 3);
        assert_eq!(commits[0].through, [2]);
        assert_eq!(commits[0].incoming, [0, 1]);
        assert_eq!(commits[0].outgoing, [1]);
        // A daemon that reports no lanes reads as the
        // single-lane walk v1 defaults to.
        assert_eq!(commits[1].lane, 0);
        assert_eq!(commits[1].lane_count, 1);
        assert!(commits[1].through.is_empty());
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
        assert_eq!(
            pull_reason(&json!({"state": "MERGED"})).1,
            ReasonTone::Merged,
            "merged paints purple, not neutral (#2439)"
        );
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

    /// Mirrors v1 `linkedItemsModel.test.ts` sort/search cases
    /// (a29d4c6): mixed states with #12 stacked on #11.
    #[test]
    fn checks_bucket_word_group_and_fold_follow_v1() {
        let check = |name: &str, status: &str, conclusion: &str| CheckRow {
            name: name.to_owned(),
            status: status.to_owned(),
            conclusion: conclusion.to_owned(),
            url: format!("https://x/{name}"),
            is_required: false,
            allow_failure: false,
            workflow_name: "ci".to_owned(),
            started_at: "2026-12-20T00:00:00Z".to_owned(),
            completed_at: "2026-12-20T00:03:12Z".to_owned(),
        };
        // v1 checkBucket: status context, running,
        // allowed-to-fail folds skipped.
        assert_eq!(check("a", "", "PENDING").bucket(), CheckBucket::Pending);
        assert_eq!(check("a", "", "PENDING").word(), "Pending");
        assert_eq!(check("a", "QUEUED", "").word(), "Queued");
        assert_eq!(check("a", "IN_PROGRESS", "").word(), "Running");
        let mut allowed = check("a", "COMPLETED", "FAILURE");
        allowed.allow_failure = true;
        assert_eq!(allowed.bucket(), CheckBucket::Skipped);
        assert_eq!(allowed.word(), "Failed \u{b7} allowed to fail");
        assert_eq!(check("a", "COMPLETED", "TIMED_OUT").word(), "Timed out");
        assert_eq!(check("a", "COMPLETED", "NEUTRAL").word(), "Neutral");
        // Matrix shards share a row; failed first; the
        // link is the first failing shard.
        let mut shard = check("Tests (2/4)", "COMPLETED", "FAILURE");
        shard.is_required = true;
        let checks = vec![
            check("Tests (1/4)", "COMPLETED", "SUCCESS"),
            shard,
            check("Tests (3/4)", "IN_PROGRESS", ""),
            check("Tests (4/4)", "COMPLETED", "SKIPPED"),
            check("Lint", "COMPLETED", "SUCCESS"),
            check("Docs", "COMPLETED", "SKIPPED"),
        ];
        let now = crate::features::parse_iso_unix("2026-12-20T00:05:00Z").expect("now");
        let groups = group_checks(&checks, now);
        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0].label, "Tests");
        assert_eq!(groups[0].bucket, CheckBucket::Failed);
        assert!(groups[0].required);
        assert_eq!(
            groups[0].subtitle(),
            "Required \u{b7} shards 3/4 done \u{b7} 1 failed"
        );
        assert_eq!(groups[0].url, "https://x/Tests (2/4)");
        // Running group elapsed closes at now: 5m.
        assert_eq!(groups[0].elapsed, "5m 00s");
        let summary = ChecksSummary::of(&checks);
        assert_eq!(
            summary.line(),
            "1 failed \u{b7} 1 running \u{b7} 2 passed \u{b7} 2 skipped"
        );
        assert_eq!(
            summary.bar_segments(),
            [
                (CheckBucket::Failed, 1),
                (CheckBucket::Pending, 1),
                (CheckBucket::Passed, 2),
                (CheckBucket::Skipped, 2)
            ]
        );
        // Fold: passed/skipped behind the disclosure,
        // counting checks not jobs.
        let rows = CheckRows::of(groups);
        assert_eq!(rows.open.len(), 1);
        assert_eq!(rows.folded.len(), 2);
        assert_eq!(rows.folded_words(), ["1 passed", "1 skipped"]);
        // Finished sharded detail + elapsed from ends.
        let done = group_checks(
            &[
                check("Build (1/2)", "COMPLETED", "SUCCESS"),
                check("Build (2/2)", "COMPLETED", "FAILURE"),
            ],
            now,
        );
        assert_eq!(done[0].detail, "1 of 2 shards failed");
        assert_eq!(done[0].elapsed, "3m 12s");
    }

    #[test]
    fn pr_detail_parse_and_issues_paging() {
        let detail = parse_pr_detail(&json!({
            "pull_request": {"title": "Retry", "url": "https://x/pull/7",
                "state": "OPEN", "is_draft": true, "base": "main",
                "author": "ana", "created_at": "2026-12-20T00:00:00Z",
                "review_decision": "CHANGES_REQUESTED",
                "mergeable": "CONFLICTING",
                "labels": [{"name": "bug", "color": "ff0000"},
                    {"name": "odd", "color": "#00ff00"}, {"name": ""}],
                "auto_merge": {"merge_method": "merge", "enabled_by": "bo"},
                "merge_queue": {"position": 2, "state": "QUEUED",
                    "enqueued_by": "cy"},
                "checks_summary": {"total": 9, "passed": 5,
                    "failed": 1, "pending": 2, "skipped": 1}},
            "merge_state_status": "DIRTY", "head_sha": "abc1234def",
            "viewer": {"can_rename": true},
            "comment_count": 3, "body": "Why.\n\nHow.",
            "reviewers": ["bo", "", "cy"], "changed_files": 4,
            "reviews": [{"login": "cy", "state": "APPROVED"},
                {"login": "di", "state": "CHANGES_REQUESTED"},
                {"login": "cy", "state": "COMMENTED"}],
            "assignees": [{"login": "ed"}, {"login": ""}],
            "merge_queue_required": true,
            "timeline_counts": {"comments": 9, "reviews": 2, "commits": 14},
            "checks": [
                {"name": "ci", "status": "COMPLETED", "conclusion": "FAILURE",
                 "url": "https://x/runs/1", "is_required": true,
                 "workflow_name": "CI",
                 "started_at": "2026-12-20T00:00:00Z",
                 "completed_at": "2026-12-20T00:01:00Z"},
                {"name": "lint", "status": "COMPLETED", "conclusion": "SUCCESS"},
                {"name": "", "status": "COMPLETED", "conclusion": "SUCCESS"},
                {"name": "e2e", "status": "IN_PROGRESS"}]
        }))
        .expect("detail shape");
        assert!(detail.draft && detail.merge_state == "DIRTY");
        // v1 canRenameTitle: only an explicit true shows
        // the pencil; absent viewer reads read-only.
        assert!(detail.can_rename);
        assert_eq!(detail.comment_count, Some(3));
        assert_eq!(detail.body, "Why.\n\nHow.");
        // v1 reviewerRows: most pressing first, a later
        // review replaces, reviewers-only names requested.
        let rows: Vec<(&str, &str)> = detail
            .reviewer_rows
            .iter()
            .map(|row| (row.login.as_str(), row.word()))
            .collect();
        assert_eq!(
            rows,
            [
                ("di", "Changes requested"),
                ("bo", "Requested"),
                ("cy", "Commented")
            ]
        );
        assert_eq!(detail.base, "main");
        assert_eq!(detail.assignees, ["ed"]);
        // v1 labelColor: six hex digits colour the dot,
        // a `#`-prefixed colour reads neutral.
        assert_eq!(
            detail.labels,
            [
                PrLabel {
                    name: "bug".to_owned(),
                    color: Some(0x00ff_0000),
                },
                PrLabel {
                    name: "odd".to_owned(),
                    color: None,
                },
            ]
        );
        assert_eq!(label_color("FF8A83"), Some(0x00ff_8a83));
        assert_eq!(label_color("fff"), None);
        assert_eq!(label_color(""), None);
        let auto = detail.auto_merge.as_ref().expect("auto-merge armed");
        assert_eq!(auto.method_word(), "Merge commit");
        assert_eq!(auto.enabled_by.as_deref(), Some("bo"));
        let queue = detail.merge_queue.as_ref().expect("queued");
        assert_eq!(
            (queue.position, queue.enqueued_by.as_deref()),
            (2, Some("cy"))
        );
        assert!(detail.merge_queue_required);
        assert_eq!(detail.changed_files, Some(4));
        assert_eq!(
            detail.timeline_counts,
            Some(TimelineCounts {
                comments: 9,
                reviews: 2,
                commits: 14
            })
        );
        // A partial counts shape reads as absent.
        let partial = parse_pr_detail(&json!({
            "pull_request": {},
            "timeline_counts": {"comments": 1}
        }))
        .expect("detail shape");
        assert_eq!(partial.timeline_counts, None);
        assert!(!partial.can_rename);
        // Opening row: synthesized from author +
        // created_at (v1 Timeline); no created_at, no row.
        let opened = detail.opened_event(7).expect("opening row");
        assert_eq!(opened.id, "opened:7");
        assert_eq!(opened.author, "ana");
        assert_eq!(opened.headline("pull request"), "opened this pull request");
        assert_eq!(opened.created_at, "2026-12-20T00:00:00Z");
        assert!(partial.opened_event(7).is_none());
        assert_eq!(detail.checks.len(), 3);
        assert_eq!(detail.failing_checks(), 1);
        assert_eq!(detail.checks[0].url, "https://x/runs/1");
        assert!(detail.checks[0].is_required);
        assert_eq!(detail.checks[0].workflow_name, "CI");
        assert_eq!(
            detail.checks_summary,
            Some(ChecksSummary {
                total: 9,
                passed: 5,
                failed: 1,
                pending: 2,
                skipped: 1
            })
        );
        assert!(parse_pr_detail(&json!({"checks": []})).is_none());
        // v1 `IssueDetailResult`: record, body, first
        // comments, full count, titled closing pulls.
        let issue = parse_issue_detail(&json!({
            "issue": {"number": 7, "title": "Crash", "state": "OPEN",
                "url": "https://github.com/o/r/issues/7",
                "author": "ana", "assignees": [{"login": "bo"}],
                "milestone": "v1", "linked_pull_requests": [9]},
            "body": "Steps.",
            "comments": [{"id": "c1", "author": "cy", "body": "Me too",
                "created_at": "2026-12-20T00:00:00Z",
                "url": "https://github.com/o/r/issues/7#c1"}],
            "comment_count": 3,
            "pull_requests": [{"number": 9, "title": "Fix",
                "url": "https://github.com/O/R/pull/9", "state": "MERGED"},
                {"title": "numberless"}]
        }))
        .expect("issue detail shape");
        assert_eq!(issue.issue.assignees, ["bo"]);
        assert_eq!(issue.body, "Steps.");
        assert_eq!(issue.comments[0].author, "cy");
        assert_eq!(issue.unread(), 2);
        assert_eq!(issue.pull_requests.len(), 1);
        assert!(same_github_repo(
            &issue.pull_requests[0].url,
            &issue.issue.url
        ));
        assert!(!same_github_repo(
            "https://github.com/o/other/pull/9",
            &issue.issue.url
        ));
        assert!(!same_github_repo("not a url", &issue.issue.url));
        // No record, no detail; a missing count reads as
        // the fetched comments, never phantom unread.
        assert!(parse_issue_detail(&json!({"body": "x"})).is_none());
        let bare = parse_issue_detail(&json!({
            "issue": {"number": 1},
            "comments": [{"id": "c1"}]
        }))
        .expect("bare issue detail");
        assert_eq!(bare.unread(), 0);
        // Issues pages append deduped by repo+number;
        // has_more/failures ride the newest page.
        let page = |numbers: &[u64], has_more: bool| {
            parse_issues(&json!({
                "issues": numbers.iter().map(|n| json!({
                    "number": n, "title": format!("i{n}"),
                    "url": format!("https://x/issues/{n}"),
                    "state": "CLOSED", "state_reason": "NOT_PLANNED",
                    "assignees": [{"login": "ana"}, {"login": ""}],
                    "milestone": "v0.6",
                    "linked_pull_requests": [9]})).collect::<Vec<_>>(),
                "has_more": has_more
            }))
        };
        let loaded = append_issues_page(page(&[1, 2], true), page(&[2, 3], false));
        assert_eq!(
            loaded.issues.iter().map(|i| i.number).collect::<Vec<_>>(),
            [1, 2, 3]
        );
        assert!(!loaded.has_more);
        assert_eq!(loaded.issues[0].url, "https://x/issues/1");
        // The detail pill reads state + reason off the
        // row snapshot (v1 `stateWord`).
        assert_eq!(loaded.issues[0].state, "CLOSED");
        assert_eq!(loaded.issues[0].state_reason, "NOT_PLANNED");
        // The sidebar fields ride the list row (v1
        // `Issue`): assignees drop nameless rows, as
        // the PR detail arm reads them.
        assert_eq!(loaded.issues[0].assignees, ["ana"]);
        assert_eq!(loaded.issues[0].milestone, "v0.6");
        assert_eq!(loaded.issues[0].linked, [9]);
    }

    #[test]
    fn report_words_parse_and_heading_cap() {
        // v1 reportsModel.test.ts, exact words.
        assert_eq!(report_size(812), "812 B");
        assert_eq!(report_size(46 * 1024), "46 KB");
        assert_eq!(report_size(5 * 1024 * 1024 / 4), "1.3 MB");
        assert_eq!(report_size(1023), "1023 B");
        assert_eq!(report_size(100 * 1024), "100 KB");
        assert_eq!(report_kind_word("html"), "HTML source");
        assert_eq!(report_kind_word("markdown"), "Markdown");
        let answer = parse_reports(&json!({
            "artifacts": [
                {"id": 9, "name": "coverage", "size_bytes": 46 * 1024,
                 "run_id": 3},
                {"id": 0, "name": "ghost", "size_bytes": 1, "run_id": 3},
                {"id": 10, "name": "old", "size_bytes": 7, "run_id": 2,
                 "expired": true}],
            "files": [
                {"path": "out/index.html", "kind": "html",
                 "size_bytes": 812, "content": "<p>hi</p>"},
                {"path": "out/big.md", "kind": "markdown",
                 "size_bytes": 999999, "too_large": true},
                {"path": "", "kind": "markdown", "size_bytes": 1}]
        }));
        assert_eq!(answer.artifacts.len(), 2, "id-less artifact dropped");
        assert_eq!(answer.files.len(), 2, "path-less file dropped");
        assert_eq!(
            report_artifact_label(&answer.artifacts[0]),
            "coverage report, 46 KB"
        );
        assert_eq!(
            report_artifact_label(&answer.artifacts[1]),
            "old report, Expired"
        );
        assert_eq!(
            report_file_label(&answer.files[0]),
            "out/index.html, HTML source"
        );
        assert_eq!(report_file_label(&answer.files[1]), "out/big.md, Too large");
        assert!(answer.files[1].content.is_empty());
        // List call: no files key reads empty, never error.
        assert!(parse_reports(&json!({"artifacts": []})).files.is_empty());
        // Headings cap to bold; fenced code keeps its text.
        assert_eq!(
            cap_report_headings(
                "# Title\n\n## Sub ##\n\n```\n# not a heading\n```\n\nSetext\n===\n\n#tag"
            ),
            "**Title**\n\n**Sub**\n\n```\n# not a heading\n```\n\n**Setext**\n\n#tag"
        );
    }

    #[test]
    fn pr_timeline_parse_merge_and_headlines() {
        let first = parse_pr_timeline(&json!({
            "files": [], "entries": [], "page": 1, "has_more": true,
            "next_cursor": "page-2",
            "timeline": [
                {"id": "a", "kind": "comment", "author": "bo",
                 "body": "looks good", "created_at": "2026-12-28T00:00:00Z"},
                {"id": "", "kind": "comment", "author": "ghost"},
                {"id": "b", "kind": "review", "author": "cy",
                 "state": "CHANGES_REQUESTED", "inline_count": 3,
                 "inline_comments": [
                     {"path": "src/a.rs", "line": 12,
                      "body": "fix this", "url": "https://x/1"},
                     {"path": "src/b.rs", "body": "stale",
                      "url": "https://x/2"}]},
                {"id": "c", "kind": "review_requested",
                 "author": "ana", "target": "bo"}]
        }));
        assert_eq!(first.events.len(), 3, "id-less event dropped");
        assert!(first.has_more && first.page == 1);
        // Relative-time labels read `created_at` (v1
        // TimelineRow); rounding is v1 `relativeTime`'s:
        // "now" under 45s, half-up m/h/d/w, a date once
        // rounded weeks reach five, empty when unparsable.
        assert_eq!(first.events[0].created_at, "2026-12-28T00:00:00Z");
        let then = iso_secs("2026-12-28T00:00:00Z").unwrap();
        let at = |secs: i64| pr_relative_time("2026-12-28T00:00:00Z", then + secs);
        assert_eq!(at(-60), "now", "future clamps to now");
        assert_eq!(at(44), "now");
        assert_eq!(at(45), "1m");
        assert_eq!(at(90), "2m", "half rounds up");
        assert_eq!(at(59 * 60 + 30), "1h", "60m rolls into hours");
        assert_eq!(at(23 * 3600 + 1800), "1d");
        assert_eq!(at(6 * 86_400), "6d");
        assert_eq!(at(7 * 86_400), "1w");
        assert_eq!(at(31 * 86_400), "4w");
        assert_eq!(
            at(32 * 86_400),
            "Dec 28",
            "five rounded weeks read as a date"
        );
        assert_eq!(pr_relative_time("", then), "");
        assert_eq!(pr_relative_time("not a date", then), "");
        assert_eq!(first.events[0].headline("pull request"), "commented");
        assert_eq!(
            first.events[1].headline("pull request"),
            "requested changes"
        );
        assert_eq!(first.events[1].inline_count, Some(3));
        // Inline bodies ride the review (v1
        // `PrTimelineInline`); a missing line is the
        // outdated anchor, never line 0.
        let inline = &first.events[1].inline_comments;
        assert_eq!(inline.len(), 2);
        assert_eq!(inline[0].path, "src/a.rs");
        assert_eq!(inline[0].line, Some(12));
        assert_eq!(inline[0].body, "fix this");
        assert_eq!(inline[1].line, None);
        assert_eq!(
            first.events[2].headline("pull request"),
            "requested a review from bo"
        );
        // has_more without its cursor is not more (v1).
        let stranded = parse_pr_timeline(&json!({
            "page": 2, "has_more": true, "timeline": []}));
        assert!(!stranded.has_more);
        // Page 2 replaces a held event in place, appends
        // the rest, and its cursor state wins.
        let second = parse_pr_timeline(&json!({
            "page": 2, "has_more": false,
            "timeline": [
                {"id": "b", "kind": "review", "author": "cy",
                 "state": "APPROVED"},
                {"id": "d", "kind": "merged", "author": "ana"}]}));
        let held = append_timeline_page(first, second);
        assert_eq!(
            held.events
                .iter()
                .map(|e| e.id.as_str())
                .collect::<Vec<_>>(),
            ["a", "b", "c", "d"]
        );
        assert_eq!(
            held.events[1].headline("pull request"),
            "approved these changes"
        );
        assert_eq!(
            held.events[3].headline("pull request"),
            "merged this pull request"
        );
        assert!(!held.has_more && held.page == 2);
    }

    #[test]
    fn linked_sort_and_search_match_v1() {
        let pr = |number: u64, over: Value| {
            let mut row = json!({"number": number, "title": format!("Pull {number}"),
                "url": "", "state": "OPEN", "author": "ada",
                "head": format!("feat/{number}"), "base": "main", "is_draft": false});
            for (key, value) in over.as_object().unwrap() {
                row[key] = value.clone();
            }
            row
        };
        let pulls = parse_pulls(&json!({"pull_requests": [
            pr(10, json!({"review_decision": "REVIEW_REQUIRED",
                          "merge_state_status": "BLOCKED"})),
            pr(11, json!({"review_decision": "APPROVED",
                          "merge_state_status": "CLEAN"})),
            pr(13, json!({"is_draft": true, "merge_state_status": "DRAFT"})),
            pr(12, json!({"base": "feat/11", "checks_summary":
                          {"total": 3, "passed": 1, "failed": 2,
                           "pending": 0, "skipped": 0}})),
            pr(14, json!({"state": "MERGED"})),
            pr(9, json!({"mergeable": "CONFLICTING",
                         "merge_state_status": "DIRTY"})),
        ]}))
        .pulls;
        let numbers = |sort| {
            sort_linked_pulls(&pulls, sort)
                .iter()
                .map(|&i| pulls[i].number)
                .collect::<Vec<_>>()
        };
        assert_eq!(numbers(LinkedSort::Updated), [10, 11, 12, 13, 14, 9]);
        // The stack takes its most urgent member's place (#12),
        // so #11 rides with it ahead of awaiting review.
        assert_eq!(numbers(LinkedSort::Readiness), [11, 12, 9, 10, 13, 14]);
        assert_eq!(numbers(LinkedSort::Blocked), [11, 12, 9, 10, 13, 14]);
        assert_eq!(numbers(LinkedSort::Number), [9, 10, 11, 12, 13, 14]);

        let pair = parse_pulls(&json!({"pull_requests": [
            pr(20, json!({"review_decision": "REVIEW_REQUIRED",
                          "merge_state_status": "BLOCKED"})),
            pr(21, json!({"review_decision": "APPROVED",
                          "merge_state_status": "CLEAN"})),
        ]}))
        .pulls;
        let pair_numbers = |sort| {
            sort_linked_pulls(&pair, sort)
                .iter()
                .map(|&i| pair[i].number)
                .collect::<Vec<_>>()
        };
        assert_eq!(pair_numbers(LinkedSort::Readiness), [20, 21]);
        assert_eq!(pair_numbers(LinkedSort::Blocked), [21, 20]);

        // A scattered stack stays together in stack order under
        // every sort; the same head name in another repository
        // is not a stack.
        let scattered = parse_pulls(&json!({"pull_requests": [
            pr(31, json!({"base": "feat/30"})),
            pr(40, json!({"is_draft": true})),
            pr(30, json!({})),
            pr(32, json!({"base": "feat/31"})),
        ]}))
        .pulls;
        for sort in LINKED_SORTS {
            let out: Vec<u64> = sort_linked_pulls(&scattered, sort)
                .iter()
                .map(|&i| scattered[i].number)
                .collect();
            let stack: Vec<u64> = out.iter().copied().filter(|n| *n != 40).collect();
            assert_eq!(stack, [30, 31, 32], "{sort:?}");
        }
        let cross = parse_pulls(&json!({"pull_requests": [
            pr(50, json!({"repo": "api", "head": "feat/x"})),
            pr(51, json!({"repo": "ui", "base": "feat/x"})),
            pr(52, json!({"repo": "api", "is_draft": true})),
        ]}))
        .pulls;
        let cross_numbers: Vec<u64> = sort_linked_pulls(&cross, LinkedSort::Readiness)
            .iter()
            .map(|&i| cross[i].number)
            .collect();
        assert_eq!(cross_numbers, [50, 51, 52]);

        // Search: exact refs, branch, author; issue labels.
        let pull = &pulls[1];
        assert!(pull_matches(pull, "#11"));
        assert!(!pull_matches(pull, "#1"), "exact ref, not substring");
        assert!(pull_matches(pull, "feat/11"));
        assert!(pull_matches(pull, "ada"));
        assert!(!pull_matches(pull, "feat/12"));
        let issues = parse_issues(&json!({"issues": [
            {"number": 7, "repo": "api", "title": "Login hangs",
             "author": "ada",
             "labels": [{"name": "bug", "color": "d73a4a"},
                 {"name": "odd", "color": "#00ff00"}, {"name": ""}]},
        ]}))
        .issues;
        // Issue labels keep their dot colours, read as
        // the detail arm reads them (v1 `labelColor`).
        assert_eq!(
            issues[0].labels,
            [
                PrLabel {
                    name: "bug".to_owned(),
                    color: Some(0x00d7_3a4a),
                },
                PrLabel {
                    name: "odd".to_owned(),
                    color: None,
                },
            ]
        );
        assert!(issue_matches(&issues[0], "!7"));
        assert!(issue_matches(&issues[0], "bug"));
        assert!(!issue_matches(&issues[0], "#8"));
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
        let (notes, history_since) = parse_notes(&json!({"notes": [
            {"id": "n1", "scope": "project", "project_id": "alpha",
             "thread_id": null, "title": "Rollout order", "preview": "First",
             "checklist": {"done": 2, "total": 3}, "pinned": true,
             "revision": 1, "updated_at": "2026-12-09T09:20:00Z",
             "created_by_thread": "t9", "category": "gotcha",
             "stale": {"path": "src/auth/session.ts"}, "undated": true},
        ], "history_since": "2026-10-25"}));
        assert_eq!(notes[0].checklist, (2, 3));
        assert_eq!(notes[0].created_by_thread.as_deref(), Some("t9"));
        assert_eq!(notes[0].category.as_deref(), Some("gotcha"));
        assert_eq!(notes[0].stale_path.as_deref(), Some("src/auth/session.ts"));
        assert!(notes[0].undated);
        assert_eq!(history_since.as_deref(), Some("2026-10-25"));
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
        assert!(file.archive.is_none());
        // v1 `archive` on a binary ZIP container (4dcaca7):
        // entries, declared total, truncated; absent flags
        // default false.
        let zipped = parse_file(&json!({
            "content": "", "binary": true, "size": 2048,
            "archive": {
                "entries": [
                    {"name": "docs/", "size": 0, "compressed_size": 0, "directory": true},
                    {"name": "secret.txt", "size": 5000000000u64,
                     "compressed_size": 123, "directory": false, "encrypted": true},
                ],
                "total_entries": 600, "truncated": true,
            },
        }));
        let listing = zipped.archive.expect("archive listing");
        assert_eq!(listing.total_entries, 600);
        assert!(listing.truncated);
        assert!(listing.entries[0].directory);
        assert!(!listing.entries[0].encrypted);
        assert_eq!(listing.entries[1].size, 5_000_000_000);
        assert_eq!(listing.entries[1].compressed_size, 123);
        assert!(listing.entries[1].encrypted);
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

    fn paths(list: &[&str]) -> Vec<String> {
        list.iter().map(|p| (*p).to_owned()).collect()
    }

    fn status(path: &str) -> GitFileStatus {
        GitFileStatus {
            path: path.into(),
            ..GitFileStatus::default()
        }
    }

    #[test]
    fn file_selection_plain_toggle_range_prune() {
        // v1 commitActions.test.ts file selection cases.
        let order = paths(&["a.txt", "b.txt", "c.txt", "d.txt"]);
        let (plain, anchor) = next_file_selection(
            &order,
            &paths(&["a.txt", "b.txt"]),
            Some("a.txt"),
            "c.txt",
            SelectionClick::Plain,
        );
        assert_eq!(plain, paths(&["c.txt"]));
        assert_eq!(anchor, "c.txt");
        let (toggled, anchor) = next_file_selection(
            &order,
            &plain,
            Some(&anchor),
            "a.txt",
            SelectionClick::Toggle,
        );
        assert_eq!(toggled, paths(&["a.txt", "c.txt"]));
        let (untoggled, _) = next_file_selection(
            &order,
            &toggled,
            Some(&anchor),
            "a.txt",
            SelectionClick::Toggle,
        );
        assert_eq!(untoggled, paths(&["c.txt"]));
        let (range, anchor) = next_file_selection(
            &order,
            &paths(&["c.txt"]),
            Some("c.txt"),
            "a.txt",
            SelectionClick::Range,
        );
        assert_eq!(range, paths(&["a.txt", "b.txt", "c.txt"]));
        assert_eq!(anchor, "c.txt", "range keeps the anchor");
        let (bare, _) = next_file_selection(&order, &[], None, "b.txt", SelectionClick::Range);
        assert_eq!(bare, paths(&["b.txt"]));
        assert_eq!(
            prune_file_selection(&paths(&["a.txt", "gone.txt"]), &order),
            paths(&["a.txt"])
        );
    }

    #[test]
    fn batch_subsets_labels_blockers_and_warnings() {
        // v1 batch subsets and blocker scope cases.
        let a = GitFileStatus {
            unstaged: true,
            ..status("a.txt")
        };
        let b = GitFileStatus {
            staged: true,
            ..status("b.txt")
        };
        let c = GitFileStatus {
            staged: true,
            unstaged: true,
            ..status("c.txt")
        };
        let mixed = [Some(&a), Some(&b), Some(&c), None];
        assert_eq!(
            selected_batch_paths(&mixed, FileVerb::Stage),
            paths(&["a.txt", "c.txt"])
        );
        assert_eq!(
            selected_batch_paths(&mixed, FileVerb::Unstage),
            paths(&["b.txt", "c.txt"])
        );
        assert_eq!(
            selected_batch_paths(&mixed, FileVerb::Discard),
            paths(&["a.txt", "b.txt", "c.txt"])
        );
        assert_eq!(batch_verb_label("Stage", 2, 3), "Stage 2");
        assert_eq!(batch_verb_label("Stage", 3, 3), "Stage");
        let operation = "A git merge is in progress. Finish or abort it first.";
        assert_eq!(
            selection_blocker_line(None, Some(operation), Some(operation)),
            None
        );
        assert_eq!(
            selection_blocker_line(
                None,
                Some(operation),
                Some("2 files have merge conflicts. Resolve them first.")
            )
            .as_deref(),
            Some("Discard pauses. A git merge is in progress. Finish or abort it first.")
        );
        assert_eq!(
            selection_blocker_line(Some("This thread is read only."), None, None).as_deref(),
            Some("This thread is read only.")
        );
        assert_eq!(
            selection_blocker_line(
                Some("An agent run is in progress. Staging pauses until it finishes."),
                None,
                Some("An agent run is in progress. Commit and push pause until it finishes.")
            ),
            None
        );
        assert_eq!(selection_blocker_line(None, None, Some(operation)), None);
        // Batch discard warning names the count (fd14728).
        assert!(discard_batch_warning(&[a.clone(), b.clone()]).contains("Discard 2 files?"));
        let untracked = GitFileStatus {
            untracked: true,
            ..status("b.txt")
        };
        assert!(
            discard_batch_warning(&[a.clone(), untracked.clone()])
                .contains("1 untracked file will be deleted")
        );
        assert!(
            discard_batch_warning(&[
                GitFileStatus {
                    untracked: true,
                    ..status("a.txt")
                },
                untracked
            ])
            .contains("Delete 2 untracked files?")
        );
        assert!(discard_warning(&a).contains("Discard a.txt? Its unstaged changes"));
    }

    #[test]
    fn find_counts_only_visible_files() {
        // v1 diffPatch.test.ts e98b792 case shape.
        let patch = "diff --git a/a.ts b/a.ts\n--- a/a.ts\n+++ b/a.ts\n@@ -9,3 +9,3 @@\n const a = 1\n-const b = 2\n+const b = 3\n";
        let patches = vec![
            ("a.ts".to_owned(), patch.to_owned()),
            ("b.ts".to_owned(), patch.to_owned()),
        ];
        let visible = find_in_visible_patches(&patches, &paths(&["a.ts"]), "const b");
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].0, "a.ts");
        assert_eq!(visible[0].1.count, 2);
        // Match lines keep kind + text (v1 summary rows).
        assert_eq!(visible[0].1.lines[0].kind, FindLineKind::Del);
        assert_eq!(visible[0].1.lines[0].text, "const b = 2");
        assert_eq!(visible[0].1.lines[1].kind, FindLineKind::Add);
        assert!(find_in_visible_patches(&patches, &[], "const b").is_empty());
        // Headers never count; empty query counts nothing.
        assert_eq!(find_in_patch(patch, "a.ts").count, 0);
        assert_eq!(find_in_patch(patch, "  ").count, 0);
        assert_eq!(find_count_text(1, 3, Truncated::No), "1 match");
        assert_eq!(
            find_count_text(2, FIND_FILE_CAP + 1, Truncated::Yes),
            "2 matches in first 100 files \u{b7} some files truncated"
        );
        assert_eq!(
            find_count_text(2, FIND_FILE_CAP, Truncated::No),
            "2 matches"
        );
    }

    #[test]
    fn patch_rows_number_both_sides_like_v1() {
        // v1 shared/lib/diff.ts parseUnifiedDiff: headers
        // drop, counts default to 1, empty hunk line is
        // context, no-newline marker drops, second file
        // never paints in a one-file patch.
        let patch = "diff --git a/src/a.ts b/src/a.ts\nindex 111..222 100644\n--- a/src/a.ts\n+++ b/src/a.ts\n@@ -9,3 +9,4 @@ fn main\n const a = 1\n-const b = 2\n+const b = 3\n+const c = 4\n\\ No newline at end of file\n@@ -20 +21 @@\n\n+tail\ndiff --git a/b.ts b/b.ts\n@@ -1 +1 @@\n+x\n";
        let rows = parse_patch_rows(patch);
        assert_eq!(
            rows[0],
            PatchRow::Hunk {
                old_start: 9,
                old_count: 3,
                new_start: 9,
                new_count: 4,
                header: "fn main".into(),
            }
        );
        let lines: Vec<&PatchRow> = rows
            .iter()
            .filter(|row| matches!(row, PatchRow::Line { .. }))
            .collect();
        assert_eq!(lines.len(), 6);
        assert_eq!(
            lines[1],
            &PatchRow::Line {
                kind: FindLineKind::Del,
                text: "const b = 2".into(),
                old_no: Some(10),
                new_no: None,
            }
        );
        assert_eq!(
            lines[3],
            &PatchRow::Line {
                kind: FindLineKind::Add,
                text: "const c = 4".into(),
                old_no: None,
                new_no: Some(11),
            }
        );
        // Second hunk: absent counts are 1, empty context
        // line numbers both sides.
        assert_eq!(
            rows[5],
            PatchRow::Hunk {
                old_start: 20,
                old_count: 1,
                new_start: 21,
                new_count: 1,
                header: String::new(),
            }
        );
        assert_eq!(
            lines[4],
            &PatchRow::Line {
                kind: FindLineKind::Ctx,
                text: String::new(),
                old_no: Some(20),
                new_no: Some(21),
            }
        );
        assert!(parse_patch_rows("").is_empty());
        assert!(parse_patch_rows("Binary files a/x and b/x differ").is_empty());
    }

    #[test]
    fn hunk_patch_matches_v1() {
        // v1 diffPatch.test.ts hunkPatch cases: header
        // plus one hunk, bounded by the @@ counts; a
        // deleted line that looks like a header stays
        // body; rename/binary fall back to whole-file.
        let patch = "diff --git a/a.ts b/a.ts\n--- a/a.ts\n+++ b/a.ts\n@@ -1,3 +1,3 @@\n const a = 1\n-const b = 2\n+const b = 3\n const c = 4\n@@ -10,2 +10,2 @@\n-  indented()\n+    indented()\n const d = 5\n";
        let first = hunk_patch(patch, 0).expect("first hunk");
        assert!(first.contains("diff --git a/a.ts b/a.ts"));
        assert!(first.contains("const b = 3"));
        assert!(!first.contains("indented()"));
        assert!(first.ends_with("\n"));
        let second = hunk_patch(patch, 1).expect("second hunk");
        assert!(second.contains("@@ -10,2 +10,2 @@"));
        assert!(!second.contains("const b"));
        assert_eq!(hunk_patch(patch, 2), None);
        let tricky = "diff --git a/a.ts b/a.ts\n--- a/a.ts\n+++ b/a.ts\n@@ -1,2 +1,1 @@\n--- comment\n keep\n";
        assert!(
            hunk_patch(tricky, 0)
                .expect("tricky hunk")
                .contains("--- comment")
        );
        assert_eq!(
            hunk_patch(
                "diff --git a/a.ts b/b.ts\nrename from a.ts\nrename to b.ts\n@@ -1,1 +1,1 @@\n-x\n+y\n",
                0
            ),
            None
        );
        assert_eq!(
            hunk_patch(
                "diff --git a/a.bin b/a.bin\nBinary files a/a.bin and b/a.bin differ\n",
                0
            ),
            None
        );
        // Incomplete body (counts unmet) stages by file.
        assert_eq!(
            hunk_patch("diff --git a/a.ts b/a.ts\n@@ -1,3 +1,3 @@\n-x\n", 0),
            None
        );
        // No-newline marker rides its hunk.
        let marker = "diff --git a/a.ts b/a.ts\n--- a/a.ts\n+++ b/a.ts\n@@ -1 +1 @@\n-x\n\\ No newline at end of file\n+y\n\\ No newline at end of file\n";
        assert!(
            hunk_patch(marker, 0)
                .expect("marker hunk")
                .contains("\\ No newline at end of file\n")
        );
        // Stageable gate (v1 hunkAction): modified/added
        // only, never binary or renamed.
        let row = |status: &str, binary: bool, old: Option<&str>| ChangeRow {
            path: "a.ts".into(),
            old_path: old.map(str::to_owned),
            additions: 1,
            deletions: 1,
            generated: false,
            binary,
            status: status.into(),
            repo: None,
        };
        assert!(hunk_stageable(&row("modified", false, None)));
        assert!(hunk_stageable(&row("added", false, None)));
        assert!(!hunk_stageable(&row("deleted", false, None)));
        assert!(!hunk_stageable(&row("modified", true, None)));
        assert!(!hunk_stageable(&row("modified", false, Some("b.ts"))));
    }

    #[test]
    fn line_range_patch_and_picked_rows_match_v1() {
        // v1 diffPatch.test.ts line-range cases (#109):
        // one addition stages alone (removals read as
        // context, the other addition drops), one removal
        // drops both additions, context-only and unseen
        // ranges refuse, cross-hunk and no-newline partial
        // picks refuse with the reason, an added file
        // keeps only the picked additions.
        use crate::diff_comments::Side;
        let patch = "diff --git a/a.ts b/a.ts\n--- a/a.ts\n+++ b/a.ts\n@@ -1,4 +1,4 @@\n const a = 1\n-const b = 2\n-const c = 4\n+const b = 3\n+const c = 5\n const d = 6\n";
        let first = line_range_patch(patch, Side::New, 2, 2).expect("one addition");
        assert_eq!(first.changed, 1);
        assert!(first.patch.contains("@@ -1,4 +1,5 @@"));
        assert!(
            first
                .patch
                .contains(" const b = 2\n const c = 4\n+const b = 3")
        );
        assert!(!first.patch.contains("const c = 5"));
        let removed = line_range_patch(patch, Side::Old, 2, 2).expect("one removal");
        assert_eq!(removed.changed, 1);
        assert!(removed.patch.contains("@@ -1,4 +1,3 @@"));
        assert!(removed.patch.contains("-const b = 2\n const c = 4"));
        assert!(!removed.patch.contains("const b = 3"));
        assert_eq!(
            line_range_patch(patch, Side::New, 1, 1),
            Err("That range has no changed lines.")
        );
        assert_eq!(
            line_range_patch(patch, Side::New, 40, 41),
            Err("Pick lines the diff shows.")
        );
        // Picked rows span between the ends; reversed
        // ends read the same; unseen picks nothing.
        let rows = parse_patch_rows(patch);
        let flags = |side, start, end| {
            picked_rows(&rows, side, start, end)
                .iter()
                .enumerate()
                .filter_map(|(at, on)| on.then_some(at))
                .collect::<Vec<_>>()
        };
        assert_eq!(flags(Side::Old, 2, 2), [2], "one removal picks itself");
        assert_eq!(flags(Side::New, 4, 1), [1, 2, 3, 4, 5, 6]);
        assert!(flags(Side::New, 40, 41).is_empty());
        // Cross-hunk and no-newline partial picks refuse.
        let two = "diff --git a/a.ts b/a.ts\n--- a/a.ts\n+++ b/a.ts\n@@ -1,2 +1,2 @@\n-old one\n+new one\n keep\n@@ -10,2 +10,2 @@\n-old two\n+new two\n keep\n";
        assert!(
            line_range_patch(two, Side::New, 1, 10)
                .expect_err("crossed")
                .contains("one hunk")
        );
        let no_newline = "diff --git a/a.ts b/a.ts\n--- a/a.ts\n+++ b/a.ts\n@@ -1,2 +1,2 @@\n-old\n+new\n-last\n\\ No newline at end of file\n+final\n\\ No newline at end of file\n";
        assert!(
            line_range_patch(no_newline, Side::New, 1, 1)
                .expect_err("partial")
                .contains("without a newline")
        );
        assert!(line_range_patch(no_newline, Side::New, 1, 2).is_err());
        assert!(line_range_patch(no_newline, Side::Old, 1, 2).is_err());
        // Added file keeps only the picked additions.
        let added = "diff --git a/new.ts b/new.ts\nnew file mode 100644\n--- /dev/null\n+++ b/new.ts\n@@ -0,0 +1,3 @@\n+one\n+two\n+three\n";
        let kept = line_range_patch(added, Side::New, 2, 3).expect("added pick");
        assert!(kept.patch.contains("@@ -0,0 +1,2 @@"));
        assert!(!kept.patch.contains("+one"));
        assert!(kept.patch.contains("+two\n+three"));
        // Rename stages whole-file, never in part.
        assert_eq!(
            line_range_patch(
                "diff --git a/a.ts b/b.ts\nrename from a.ts\nrename to b.ts\n@@ -1,1 +1,1 @@\n-x\n+y\n",
                Side::New,
                1,
                1
            ),
            Err("This file stages as a whole file.")
        );
    }

    #[test]
    fn hide_whitespace_only_matches_v1() {
        // v1 diffPatch.test.ts: whitespace-only hunks
        // fold, real changes stay, a whitespace-only
        // patch says so, mixed-hunk pairs read as
        // context in the added spelling with exact
        // numbers, and the hidden label pluralizes.
        let patch = "diff --git a/a.ts b/a.ts\n--- a/a.ts\n+++ b/a.ts\n@@ -1,3 +1,3 @@\n const a = 1\n-const b = 2\n+const b = 3\n const c = 4\n@@ -10,2 +10,2 @@\n-  indented()\n+    indented()\n const d = 5\n";
        let result = hide_whitespace_only(parse_patch_rows(patch));
        assert_eq!(result.hidden_hunks, 1);
        assert_eq!(result.hidden_lines, 0);
        assert!(!result.whitespace_only);
        let texts: Vec<&str> = result
            .rows
            .iter()
            .filter_map(|row| match row {
                PatchRow::Line { text, .. } => Some(text.as_str()),
                PatchRow::Hunk { .. } => None,
            })
            .collect();
        assert!(texts.contains(&"const b = 3"));
        assert!(!texts.iter().any(|text| text.contains("indented()")));

        let only =
            "diff --git a/a.ts b/a.ts\n--- a/a.ts\n+++ b/a.ts\n@@ -1,1 +1,1 @@\n-  x()\n+    x()\n";
        let result = hide_whitespace_only(parse_patch_rows(only));
        assert!(result.whitespace_only);
        assert_eq!(result.hidden_hunks, 1);
        assert!(result.rows.is_empty());

        let mixed = "diff --git a/a.ts b/a.ts\n--- a/a.ts\n+++ b/a.ts\n@@ -1,4 +1,4 @@\n const a = 1\n-  indented()\n-const b = 2\n+    indented()\n+const b = 3\n const c = 4\n";
        let result = hide_whitespace_only(parse_patch_rows(mixed));
        assert_eq!(result.hidden_hunks, 0);
        assert_eq!(result.hidden_lines, 1);
        assert!(!result.whitespace_only);
        let lines: Vec<(FindLineKind, Option<u64>, Option<u64>)> = result
            .rows
            .iter()
            .filter_map(|row| match row {
                PatchRow::Line {
                    kind,
                    old_no,
                    new_no,
                    ..
                } => Some((*kind, *old_no, *new_no)),
                PatchRow::Hunk { .. } => None,
            })
            .collect();
        assert_eq!(
            lines,
            vec![
                (FindLineKind::Ctx, Some(1), Some(1)),
                (FindLineKind::Ctx, Some(2), Some(2)),
                (FindLineKind::Del, Some(3), None),
                (FindLineKind::Add, None, Some(3)),
                (FindLineKind::Ctx, Some(4), Some(4)),
            ]
        );
        assert!(result.rows.iter().any(|row| matches!(
            row,
            PatchRow::Line { kind: FindLineKind::Ctx, text, .. } if text == "    indented()"
        )));
        assert_eq!(
            whitespace_hidden_label(0, 1).as_deref(),
            Some("1 whitespace-only line hidden.")
        );
        assert_eq!(
            whitespace_hidden_label(1, 2).as_deref(),
            Some("1 whitespace-only hunk and 2 whitespace-only lines hidden.")
        );
        assert_eq!(whitespace_hidden_label(0, 0), None);
        // Blank-line-only change still folds (v1: empty
        // squeeze with a non-context line).
        let blank = "diff --git a/a.ts b/a.ts\n--- a/a.ts\n+++ b/a.ts\n@@ -1,1 +1,1 @@\n-   \n+\n";
        assert!(hide_whitespace_only(parse_patch_rows(blank)).whitespace_only);
        // No hunks: nothing hidden, not whitespace-only.
        let none = hide_whitespace_only(parse_patch_rows(""));
        assert!(!none.whitespace_only && none.hidden_hunks == 0);
    }

    #[test]
    fn word_diff_and_split_pairs_match_v1() {
        // v1 diffPatch.test.ts: changed token picked out,
        // segments reassemble, rewrite/overlong/empty stay
        // plain, split pairs context with itself and pads
        // the shorter side.
        let plain_seg = |text: &str| WordSegment {
            text: text.into(),
            changed: false,
        };
        let changed_seg = |text: &str| WordSegment {
            text: text.into(),
            changed: true,
        };
        let (removed, added) = word_diff_segments("const b = 2", "const b = 3");
        assert_eq!(removed, vec![plain_seg("const b = "), changed_seg("2")]);
        assert_eq!(added, vec![plain_seg("const b = "), changed_seg("3")]);
        let pair = word_diff_segments(
            "return render(oldName, count)",
            "return render(newName, count + 1)",
        );
        let join = |segs: &[WordSegment]| segs.iter().map(|s| s.text.as_str()).collect::<String>();
        assert_eq!(join(&pair.0), "return render(oldName, count)");
        assert_eq!(join(&pair.1), "return render(newName, count + 1)");
        let changed: Vec<&str> = pair
            .0
            .iter()
            .filter(|s| s.changed)
            .map(|s| s.text.as_str())
            .collect();
        assert_eq!(changed, vec!["oldName"]);
        let rewrite = word_diff_segments("alpha beta gamma delta", "one two three four five six");
        assert_eq!(rewrite.0, vec![plain_seg("alpha beta gamma delta")]);
        let long = format!("{}end", "word ".repeat(300));
        assert_eq!(
            word_diff_segments(&long, &format!("{long}!")).0,
            vec![plain_seg(&long)]
        );
        assert_eq!(
            word_diff_segments("", "new line").1,
            vec![plain_seg("new line")]
        );
        let patch = "diff --git a/a.ts b/a.ts\n--- a/a.ts\n+++ b/a.ts\n@@ -1,3 +1,3 @@\n const a = 1\n-const b = 2\n+const b = 3\n const c = 4\n";
        let rows = parse_patch_rows(patch);
        let lines: Vec<&PatchRow> = rows
            .iter()
            .filter(|row| matches!(row, PatchRow::Line { .. }))
            .collect();
        assert_eq!(
            split_pairs(&lines),
            vec![(Some(0), Some(0)), (Some(1), Some(2)), (Some(3), Some(3))]
        );
        let uneven: Vec<PatchRow> = ["one", "two"]
            .iter()
            .map(|text| PatchRow::Line {
                kind: FindLineKind::Del,
                text: (*text).into(),
                old_no: Some(1),
                new_no: None,
            })
            .chain([PatchRow::Line {
                kind: FindLineKind::Add,
                text: "uno".into(),
                old_no: None,
                new_no: Some(1),
            }])
            .collect();
        let refs: Vec<&PatchRow> = uneven.iter().collect();
        assert_eq!(
            split_pairs(&refs),
            vec![(Some(0), Some(2)), (Some(1), None)]
        );
    }

    #[test]
    fn diff_card_open_rules_match_v1() {
        // v1 generatedFiles.ts: generated starts collapsed,
        // hand-written follows the default, explicit toggle
        // wins, expand/collapse-all leaves outsiders alone.
        let mut overrides: Vec<(String, bool)> = Vec::new();
        assert!(diff_file_open(&overrides, "a.ts", On::No, On::Yes));
        assert!(!diff_file_open(&overrides, "a.ts", On::No, On::No));
        assert!(!diff_file_open(&overrides, "Cargo.lock", On::Yes, On::Yes));
        toggle_diff_file_open(&mut overrides, "Cargo.lock", On::Yes, On::Yes);
        assert!(diff_file_open(&overrides, "Cargo.lock", On::Yes, On::Yes));
        toggle_diff_file_open(&mut overrides, "a.ts", On::No, On::Yes);
        assert!(!diff_file_open(&overrides, "a.ts", On::No, On::Yes));
        set_all_diff_files_open(&mut overrides, &paths(&["a.ts", "b.ts"]), On::Yes);
        assert!(diff_file_open(&overrides, "a.ts", On::No, On::No));
        assert!(diff_file_open(&overrides, "b.ts", On::No, On::No));
        assert!(diff_file_open(&overrides, "Cargo.lock", On::Yes, On::Yes));
        set_all_diff_files_open(&mut overrides, &paths(&["a.ts"]), On::No);
        assert!(!diff_file_open(&overrides, "a.ts", On::No, On::Yes));
        assert!(diff_file_open(&overrides, "b.ts", On::No, On::No));
    }

    #[test]
    fn parse_git_carries_file_status_and_operation() {
        let git = parse_git(&json!({
            "is_git": true, "branch": "main", "dirty_files": 2,
            "operation": "merge", "conflicted_files": 1,
            "files": [
                {"path": "a.txt", "staged": true, "unstaged": true},
                {"path": "b.txt", "untracked": true},
                {"path": ""},
            ],
        }));
        assert_eq!(git.operation.as_deref(), Some("merge"));
        assert_eq!(git.conflicted_files, 1);
        assert_eq!(git.files.len(), 2);
        assert!(git.files[0].staged && git.files[0].unstaged);
        assert!(git.files[1].untracked);
        assert_eq!(
            staging_blocker(Some(&git), FileVerb::Discard).as_deref(),
            Some("A git merge is in progress. Finish or abort it first.")
        );
        assert_eq!(staging_blocker(Some(&git), FileVerb::Stage), None);
        assert_eq!(
            git_write_blocker(Some(&git)).as_deref(),
            Some("1 file has merge conflicts. Resolve them first.")
        );
    }

    #[test]
    fn binary_diff_info_matches_v1() {
        // v1 binaryDiffInfo.test.ts cases (image fit is
        // owed with the compare view).
        assert!(is_image_file_path("a/b/shot.png"));
        assert!(is_image_file_path("photo.JPEG"));
        assert!(is_image_file_path("anim.webp"));
        assert!(is_image_file_path("icon.avif"));
        assert!(!is_image_file_path("cache/{6AF}.db"));
        assert!(!is_image_file_path("diagram.svg"));
        let range = DiffRange {
            from: "root-from".into(),
            to: "root-to".into(),
            repos: vec![RepoRange {
                repo: "api".into(),
                from: "api-from".into(),
                to: "api-to".into(),
            }],
        };
        assert_eq!(
            diff_range_for(Some(&range), Some("api")),
            Some(("api-from".into(), "api-to".into()))
        );
        assert_eq!(
            diff_range_for(Some(&range), None),
            Some(("root-from".into(), "root-to".into()))
        );
        assert_eq!(diff_range_for(None, None), None);
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2.0 KB");
        assert_eq!(format_bytes(24 * 1024), "24 KB");
        assert_eq!(format_bytes(2_621_440), "2.5 MB");
        // 1023.5 promotion (v1 binaryDiffInfo.test.ts):
        // just under 1 MB / 1 GB reads 1.0 of the next
        // unit, never "1024 KB" / "1024 MB".
        assert_eq!(format_bytes(1_048_063), "1023 KB");
        assert_eq!(format_bytes(1_048_064), "1.0 MB");
        assert_eq!(format_bytes(1_073_217_536), "1.0 GB");
        assert_eq!(format_byte_delta(1024, 1024), ("same size".into(), "same"));
        assert_eq!(
            format_byte_delta(1000, 1250),
            ("+250 B (+25%)".into(), "add")
        );
        assert_eq!(
            format_byte_delta(1000, 500),
            ("\u{2212}500 B (\u{2212}50%)".into(), "del")
        );
        let before = parse_hex("53514c6974650001");
        let after = parse_hex("53514c6974650002");
        let rows = format_hex_rows(&before, Some(&after), 8);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].offset, "0000");
        assert_eq!(rows[0].ascii, "SQLite..");
        assert!(!rows[0].bytes[0].changed);
        assert!(rows[0].bytes[7].changed);
        assert_eq!(binary_status_label("added"), "Added");
        assert_eq!(binary_status_label("deleted"), "Deleted");
        assert_eq!(binary_status_label("renamed"), "Renamed");
        assert_eq!(binary_status_label("modified"), "Modified");
        // Range + repo parse off threads.diff; meta parse
        // defaults like v1 fetchMetaSide.
        let (files, _, range) = parse_diff(&json!({
            "from": "aaa", "to": "bbb",
            "repos": [{"repo": "api", "from": "a1", "to": "b1"}],
            "files": [{"path": "logo.png", "binary": true,
                       "status": "modified", "repo": "api"}],
        }));
        assert_eq!(files[0].repo.as_deref(), Some("api"));
        assert_eq!(
            diff_range_for(range.as_ref(), files[0].repo.as_deref()),
            Some(("a1".into(), "b1".into()))
        );
        assert_eq!(
            parse_blob_meta(&json!({"exists": false})),
            BlobSide::Missing
        );
        assert_eq!(
            parse_blob_meta(&json!({"exists": true, "size": 42})),
            BlobSide::Meta {
                label: "Binary file".into(),
                size: 42,
                oid: None,
                header_hex: String::new(),
            }
        );
    }
}
