//! Daemon client on `rune::task::serve`: discovery, connect/auth,
//! initial lists, event subscription, heartbeat, reconnect backoff.
//!
//! Wire behaviour mirrors the v2 `koko-client` (which mirrors v1):
//! `KOKO_URL`/`KOKO_TOKEN` env pair wins (remote override),
//! else our own bundled-kokod data dir (`crate::bundle`:
//! `KokoRune/data`, never v1's `~/.koko`) `daemon.token` with
//! `daemon.listen` over `daemon.port`;
//! Bearer auth at the WS upgrade; `daemon.info` protocol-version
//! probe, `projects.list` + `threads.list`, then
//! `events.subscribe(after_seq = head_seq)`. `http(s)://`
//! spellings normalize to `ws(s)://`; the one HTTP surface is
//! attachment upload, `POST /assets` on the daemon origin
//! (v1 `uploadAsset`), everything else is WS JSON-RPC.
//!
//! The serve thread owns the socket (blocking tungstenite, 250ms
//! read ticks so commands/heartbeat stay responsive) and posts
//! [`Event`]s to the UI, waking it via the setup [`rune::Waker`];
//! `poll` drains them into app state. Commands flow back over a
//! second channel the loop checks between ticks.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::dock_rpc::{
    BlobOutcome, BlobSide, BlobWant, ChangesData, DockData, DockFetch, EDITABLE_BYTES, GitAction,
    GitRow, HISTORY_PAGE, LINKS_LIMIT, LinksKind, git_notice, parse_artifacts, parse_blob_meta,
    parse_branches, parse_content_search, parse_diff, parse_file, parse_file_saved,
    parse_find_patch, parse_git, parse_history, parse_issues, parse_note, parse_notes, parse_pulls,
    parse_search, parse_tree, parse_turns, publish_prompt,
};
use crate::machines_rpc::{
    MachineAction, MachineOutcome, NetworkStatus, parse_network_changed, parse_outcome,
};
use crate::negative_cache::{
    GitStatusMisses, NegativeCache, NegativeProbe, PermanentMissKind, branch_miss_key,
    directory_miss_key, git_status_miss_key, media_miss_key, permanent_miss_kind_problem,
    permanent_miss_kind_status,
};
use crate::rest::{
    PaletteCall, PaletteOutcome, SecretTarget, Space, Task, TaskBatchSettle, TaskCall, TaskFailure,
    TaskProblem, TaskRun, TaskStatus, relative_when, split_criteria,
};
use crate::search_rpc::{SearchData, SearchFetch, parse_find, parse_thread_history};
use tungstenite::client::IntoClientRequest;
use tungstenite::protocol::WebSocketConfig;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

/// Default port for a bare remote host spelling. The bundled
/// daemon never uses it: it binds port 0 (OS-chosen), so a
/// running v1 on 4173 never clashes with this app.
pub const DEFAULT_PORT: u16 = 4173;
/// Wire protocol version this client speaks (`daemon.info` probe).
pub const PROTOCOL_VERSION: u64 = 1;
/// Free-chat pseudo-project: its threads render under Recents.
pub const FREE_CHAT_PROJECT_ID: &str = "00000000-0000-0000-0000-000000000001";

const READ_TICK: Duration = Duration::from_millis(250);
const CALL_TIMEOUT: Duration = Duration::from_secs(30);
const HEARTBEAT: Duration = Duration::from_secs(20);
const REFRESH_MIN_GAP: Duration = Duration::from_millis(500);
/// Live activity/pending re-read debounce (v1
/// `ACTIVITY_DEBOUNCE_MS`, `nav/live.ts` and
/// `nav/remoteLive.ts`): a burst of runtime-task or
/// request events folds into one list read after a
/// quiet moment, per socket/machine.
const ACTIVITY_DEBOUNCE: Duration = Duration::from_millis(600);
/// Seeded `providers.list` re-reads (v1 `providerFollowUp`:
/// 2s apart, at most 15, fresh answer resets the count).
const PROVIDER_FOLLOW_UP: Duration = Duration::from_secs(2);
const PROVIDER_FOLLOW_UP_MAX: u32 = 15;
/// Frame cap matching the protocol's `MAX_FRAME_BYTES`.
const MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;

/// Connection state painted in the sidebar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Conn {
    /// First connect in flight (also the pre-setup default).
    #[default]
    Connecting,
    /// Authenticated, lists loaded, events subscribed.
    Connected,
    /// Was connected; backing off / retrying after a loss.
    Reconnecting {
        /// Delay before the next attempt, when backing off.
        delay_ms: u64,
        /// Failure line while backing off (failed banner pill);
        /// `None` while an attempt is in flight.
        reason: Option<String>,
    },
    /// Never connected yet; discovery/connect keeps failing.
    Unavailable {
        /// Human-readable failure (never carries the token).
        reason: String,
    },
    /// Daemon rejected the credential (401 at upgrade).
    NeedsPairing,
}

/// What identifies a repository across machines (v1
/// `RepoIdentity`, types.ts): root commits are the strong
/// signal, the normalized `origin` remote the fallback.
/// Absent until the daemon's first Git refresh.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RepoIdentity {
    /// Smallest root commit (`root_commit`).
    pub root_commit: Option<String>,
    /// Every root commit (`root_commits`); absent on older
    /// daemons and shallow clones.
    pub root_commits: Vec<String>,
    /// `origin` as `host/owner/repo` (`remote`).
    pub remote: Option<String>,
}

impl RepoIdentity {
    /// Every root commit named, distinct and sorted (v1
    /// `rootsOf` in machineMerge.ts).
    pub fn roots(&self) -> Vec<String> {
        let mut roots: Vec<String> = self
            .root_commit
            .iter()
            .chain(self.root_commits.iter())
            .cloned()
            .collect();
        roots.sort();
        roots.dedup();
        roots
    }

    /// Whether the identity names anything at all (v1
    /// `identityKey` presence).
    pub fn named(&self) -> bool {
        self.root_commit.is_some() || self.remote.is_some()
    }
}

/// The thread on another machine that started this one
/// (v1 `Origin` subset, machineMerge `MachineThread`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadOrigin {
    /// Machine the delegating thread lives on.
    pub machine_id: String,
    /// Delegating thread id there.
    pub thread_id: String,
}

/// One project row from `projects.list`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRow {
    /// Project id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Project folder (`path`); empty for free chat.
    pub path: String,
    /// Machines with a checkout of this project, for the
    /// sidebar machine filter (v1 `machinesOfProject`):
    /// `None` = free chat (always shown), `Some([])` = none
    /// recorded (local only), `Some(ids)` = known checkouts.
    /// Client-side federation data, not a wire field: v1
    /// `Project` (b482d8f `packages/koko-client/src/types.ts`)
    /// carries no machine/checkout-machine field; the v1 hub
    /// merge (`machineMerge.ts`) knows checkouts from each
    /// machine's own `projects.list`. Filled by
    /// `crate::merged::merge_lists`; a single-daemon list
    /// records none yet and a remote filter hides it, as
    /// v1 does for a project with no checkout there.
    pub checkout_machines: Option<Vec<String>>,
    /// Repository identity (wire `repo`); a group's is its
    /// primary member's. The merged-list grouping key.
    pub repo: Option<RepoIdentity>,
    /// A group's member identities (wire `repos`).
    pub repos: Vec<RepoIdentity>,
    /// Group member count (wire `members` length, v1
    /// `Project.members`): the header badge's count.
    /// `repos` undercounts it — a member with no
    /// identity yet drops out of that list.
    pub members: usize,
    /// A group member is missing on disk (wire member
    /// `status` other than `ok`, v1 `RepoBadge`): the
    /// badge paints its warning dot.
    pub member_missing: bool,
    /// Wire `is_git`: the tasks tray worktree chip and
    /// `use_worktree` default read it (v1 `Project.is_git`).
    pub is_git: bool,
    /// Space this project belongs to (wire `space_id`,
    /// v1 `Project.space_id`): absent for free chat and
    /// on daemons without spaces.
    pub space_id: Option<String>,
    /// Wire `kind == "group"` (v1 `isGroupProject`): a
    /// parent folder of several repositories. Absent means
    /// single; dropping it painted group cards as singles.
    pub group: bool,
}

/// Whether a thread is archived, for wording that
/// differs by it (two-variant enum, house bool rule).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Archived {
    /// Archived.
    Yes,
    /// Not archived.
    No,
}

/// Durable problem keeping a thread from being read
/// (v1 9f61367 `ThreadProblem`, `threadProblem.ts`):
/// startup recovery marks it, status stays Failed (or
/// Archived). Unknown spellings read as no problem,
/// never an error that hides the thread (v1
/// `from_stored`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadProblem {
    /// A stored event this build cannot decode.
    StoredEventUnreadable,
}

impl ThreadProblem {
    /// Parse the wire word; anything else is no problem.
    pub fn from_wire(word: &str) -> Option<Self> {
        match word.trim() {
            "stored_event_unreadable" => Some(Self::StoredEventUnreadable),
            _ => None,
        }
    }

    /// Short status word for lists (v1
    /// `THREAD_PROBLEM_LABEL`), replacing Failed/Archived.
    pub fn label(self) -> &'static str {
        "Damaged"
    }

    /// Problem-row headline (v1 `THREAD_PROBLEM_TITLE`).
    pub fn title(self) -> &'static str {
        "This thread cannot be read"
    }

    /// Problem-row explanation (v1 `threadProblemBody`):
    /// an archived thread is told to delete, not archive.
    pub fn body(self, archived: Archived) -> &'static str {
        if archived == Archived::Yes {
            "A stored event is damaged, so Koko cannot open this conversation. Its data is untouched. Delete it, or update Koko and restart."
        } else {
            "A stored event is damaged, so Koko cannot open this conversation. Its data is untouched. Archive or delete it, or update Koko and restart."
        }
    }
}

/// One thread row from `threads.list` (sidebar subset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadRow {
    /// Thread id (transcript fetch key).
    pub id: String,
    /// Owning project id ([`FREE_CHAT_PROJECT_ID`] for free chats).
    pub project_id: String,
    /// Thread title.
    pub title: String,
    /// Pinned threads carry the pin glyph.
    pub pinned: bool,
    /// Last turn failed (red octagon glyph).
    pub failed: bool,
    /// Waiting on the user (`awaiting-approval`).
    pub pending: bool,
    /// A turn is running.
    pub running: bool,
    /// Settled into Older (`older_at` present).
    pub settled: bool,
    /// Snoozed now (`snoozed_indefinitely`, or a future
    /// `snoozed_until`; #1490).
    pub snoozed: bool,
    /// Wake deadline (wire `snoozed_until`); the wake
    /// label and Snoozed order read it (v1 `wakeLabel`,
    /// `compareSnoozed`).
    pub snoozed_until: Option<String>,
    /// Snoozed with no deadline (wire
    /// `snoozed_indefinitely`).
    pub snoozed_indefinitely: bool,
    /// Deadline wake marker (wire `snooze_woke_at`):
    /// the snooze ended at this stamp; one reminder
    /// per marker (v1 `noteSnoozeWake`).
    pub snooze_woke_at: Option<String>,
    /// Folder the thread works in (wire `cwd`); Copy
    /// reference names it (v1 `threadCopyReference`).
    pub cwd: String,
    /// Model the thread runs (wire `model`, empty when
    /// unset); Copy reference's agent line.
    pub model: String,
    /// Archived threads hide from the list.
    pub archived: bool,
    /// Subagent/delegated child: hidden from top-level lists.
    pub child: bool,
    /// Parent thread (wire `parent_thread_id`); the Pal
    /// desk strip reads delegated children of the Pal's
    /// canonical thread (v1 `PalDeskStrip`).
    pub parent_thread_id: Option<String>,
    /// Delegated background task (wire `delegation`
    /// present): desk-visible even when also a subagent.
    pub delegation: bool,
    /// Delegation task id (wire `delegation.task_id`);
    /// matches a child on another machine to this
    /// daemon's record of it (v1 `withRemoteRecords`
    /// by `task_id`). `None` on plain rows.
    pub delegation_task_id: Option<String>,
    /// Native subagent child (wire `subagent` present):
    /// desk-hidden unless delegated (v1 filter).
    pub subagent: bool,
    /// Owning machine for the sidebar machine filter; `None`
    /// = the local machine (v1 `filterByMachine` owner rule).
    /// Client-side federation tag, not a wire field: v1
    /// `Thread` (b482d8f types.ts) has no `machine_id`; the
    /// v1 hub merge tags threads from other machines'
    /// daemons with `machineId` (`machineMerge.ts`,
    /// `state.ts`: "threads of other machines carry
    /// `machineId`"). Filled by `crate::merged::merge_lists`
    /// for other machines' threads; a single-daemon list
    /// stays `None` (local-owned).
    pub machine_id: Option<String>,
    /// The thread's own project on its machine, when the
    /// merge moved `project_id` to the listed row (v1
    /// `ownProjectId`); routing back uses this.
    pub own_project_id: Option<String>,
    /// Own project's name when it differs from the listed
    /// row's (v1 `ownProjectName`, subfolder projects).
    pub own_project_name: Option<String>,
    /// Owning machine unreachable: last cached copy (v1
    /// `offline` on the merged row).
    pub machine_offline: bool,
    /// When an offline machine's list was last read, ms
    /// (v1 `lastSeenAt`).
    pub last_seen_at: Option<i64>,
    /// Delegating thread on another machine (wire
    /// `origin`); names a remote child (v1
    /// `isRemoteChildThread`).
    pub origin: Option<ThreadOrigin>,
    /// Worktree branch (wire `worktree.branch`), when the
    /// thread runs in its own git worktree.
    pub worktree_branch: Option<String>,
    /// Worktree folder (wire `worktree.path`); `Some`
    /// whenever the wire carries a worktree at all, even
    /// with an empty path (v1 `worktreeOf` then groups by
    /// `cwd`, a29d4c6 `sidebar/worktreeGroups.ts`).
    pub worktree_path: Option<String>,
    /// Last update (wire `updated_at`, ISO).
    pub updated_at: String,
    /// Harness kind (wire `provider.kind`); names the agent
    /// in waiting toasts (v1 `agentName(thread.provider.kind)`).
    pub provider_kind: String,
    /// Account instance the thread runs (wire
    /// `provider.instance`); the signed-out problem row
    /// signs this account in again (v1 `TurnProblem`
    /// `provider.instance`). Empty when absent.
    pub provider_instance: String,
    /// Interaction mode wire word (#111, `interaction_mode`);
    /// empty when absent, which v1 reads as `default`.
    pub interaction_mode: String,
    /// Durable damage state (wire `problem`, v1 9f61367);
    /// absent on older daemons and healthy threads.
    pub problem: Option<ThreadProblem>,
    /// Model-comparison group (wire `comparison_group_id`,
    /// #42): runs of one prompt share it and one title, so
    /// the sidebar labels them apart (#1888).
    pub comparison_group_id: Option<String>,
    /// Creation instant (wire `created_at`, ISO); orders
    /// comparison runs oldest first. Empty when absent.
    pub created_at: String,
    /// Child launch stamp (v1 `childStartedAt`):
    /// `delegation.started_at`, else
    /// `subagent.started_at`, else `created_at`;
    /// orders nested siblings in launch order.
    /// Empty when the wire carries none of them.
    pub child_started_at: String,
    /// Child phase word (v1 `rowPhase`):
    /// `subagent.status` when a subagent record
    /// rides the row, else `delegation.status`;
    /// empty for plain rows and older daemons.
    pub child_status: String,
    /// Child settle stamp (v1 `childClock`):
    /// `subagent.completed_at` when a subagent
    /// record rides the row, else
    /// `delegation.completed_at`; empty while the
    /// child works and for plain rows. The sidebar
    /// visibility window reads it.
    pub child_completed_at: String,
    /// Inbound thread (wire `inbound`): never a
    /// comparison run for labelling (v1 `comparisonLabels`).
    pub inbound: bool,
    /// Last event sequence (wire `last_seq`); attention
    /// dismissals cover claims up to it.
    pub last_seq: i64,
    /// Group thread (wire `members` snapshot non-empty);
    /// only group threads raise mention reminders.
    pub group_members: bool,
    /// Person's own labels (wire `tags`, #307), normalized
    /// like v1 `normalizeThreadTags`.
    pub tags: Vec<String>,
    /// Latest turn recap (wire `recap`, #178); the
    /// sidebar cue/peek read it.
    pub recap: Option<crate::protocol::TurnRecap>,
    /// Pending next-turn pick as the sidebar reads it
    /// (wire `next_turn_target`, #496/#2323): the
    /// `Next: …` label from [`next_turn_list_label`],
    /// computed at list parse. The daemon fills the
    /// target only on `threads.list`/`threads.get`/peer
    /// snapshot while a manual pick differs from what
    /// the thread runs; absent on older daemons and
    /// once the consuming send lands, so the label
    /// clears with the next list refresh.
    pub next_turn_label: Option<String>,
    /// Coordinator thread for this project (wire
    /// `coordinator_project_id`); v1 lists it first in
    /// its project and exempts it from the Snoozed and
    /// Older groups and the settle affordance
    /// (sidebar/model.ts `buildRows`). Absent on plain
    /// threads and older daemons.
    pub coordinator_project_id: Option<String>,
    /// Never auto-settle (wire `keep_out_of_older`);
    /// the thread menu's checked row reads it (v1
    /// rows.tsx `ThreadRowContextMenu`). Absent on
    /// older daemons.
    pub keep_out_of_older: bool,
    /// When the thread settled (wire `older_at`, ISO);
    /// empty when unset. The Activity Settled section
    /// orders by it, newest first (v1 `activityRows`
    /// settledAt), so the stamp rides beside `settled`.
    pub older_at: String,
    /// Branch the thread last ran on (wire `branch`);
    /// the composer branch-resume notice reads it (v1
    /// `BranchNotice`). `None` when unrecorded.
    pub branch: Option<String>,
}

/// Manually chosen next-turn target (wire
/// `next_turn_target`, `SessionTarget` subset, #496).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextTurnTarget {
    /// Harness kind picked for the next turn.
    pub provider_kind: String,
    /// Account instance picked (`default` = CLI).
    pub provider_instance: String,
    /// Model selector picked; `None` = agent default.
    pub model: Option<String>,
    /// Effort picked; `None` = model default.
    pub effort: Option<String>,
}

/// The thread list's pending line (v1
/// `nextTurnListLabel`, #496/#2323): `Next: <model>`
/// while a manual next-turn pick is stored, beside
/// what the thread runs now. Only the changed part
/// names itself: another harness by name, else the
/// model, else the effort, else the account. `None`
/// when nothing is pending, and once the thread
/// already runs the pick (the send that consumed
/// it), so a kept list value never outlives its send.
/// A pick clearing the model/effort back to the
/// default names nothing, as in v1.
pub fn next_turn_list_label(
    provider_kind: &str,
    provider_instance: &str,
    model: Option<&str>,
    effort: Option<&str>,
    target: Option<&NextTurnTarget>,
) -> Option<String> {
    let target = target?;
    if target.provider_kind != provider_kind {
        return Some(format!(
            "Next: {}",
            crate::features::provider_name(&target.provider_kind)
        ));
    }
    if target.model.as_deref() != model {
        return target.model.as_ref().map(|model| format!("Next: {model}"));
    }
    if target.effort.as_deref() != effort {
        return target
            .effort
            .as_ref()
            .map(|effort| format!("Next: {effort} effort"));
    }
    if target.provider_instance != provider_instance {
        return Some("Next: another account".to_owned());
    }
    None
}

/// Reads one listed row's pending line: current
/// provider/model/effort beside wire
/// `next_turn_target` (blank words are absent, as in
/// [`parse_target_state`]; a missing instance is the
/// CLI account). No target, or a target naming no
/// harness, is no pending pick.
fn next_turn_label_of(row: &Value) -> Option<String> {
    let target = row.get("next_turn_target").filter(|v| v.is_object())?;
    let word = |value: &Value, key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|w| !w.is_empty())
            .map(str::to_owned)
    };
    let provider = row.get("provider").unwrap_or(&Value::Null);
    let target_provider = target.get("provider").unwrap_or(&Value::Null);
    let target = NextTurnTarget {
        provider_kind: word(target_provider, "kind")?,
        provider_instance: word(target_provider, "instance")
            .unwrap_or_else(|| "default".to_owned()),
        model: word(target, "model"),
        effort: word(target, "effort"),
    };
    next_turn_list_label(
        &word(provider, "kind").unwrap_or_default(),
        &word(provider, "instance").unwrap_or_else(|| "default".to_owned()),
        word(row, "model").as_deref(),
        word(row, "effort").as_deref(),
        Some(&target),
    )
}

/// v1 `normalizeThreadTags` (#307): trimmed, inner
/// whitespace collapsed, empties and case-insensitive
/// duplicates dropped (first spelling wins), each tag cut
/// to 24 chars, list cut to 8.
pub fn normalize_tags(tags: Vec<&str>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for tag in tags {
        let cleaned: String = tag
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(24)
            .collect();
        let cleaned = cleaned.trim_end().to_owned();
        if cleaned.is_empty() || out.iter().any(|kept| kept.eq_ignore_ascii_case(&cleaned)) {
            continue;
        }
        out.push(cleaned);
        if out.len() == 8 {
            break;
        }
    }
    out
}

/// "Compare 1 of 3" per live comparison run, oldest first
/// (v1 `comparisonLabels`, #1888): runs share one title,
/// so the row needs the label to tell them apart before
/// one is opened. Archiving a run drops it and renumbers
/// the rest; a lone remaining run, inbound threads, and
/// ordinary threads get no label. Keyed by thread id.
pub fn comparison_labels(threads: &[ThreadRow]) -> std::collections::HashMap<String, String> {
    let mut groups: std::collections::HashMap<&str, Vec<&ThreadRow>> =
        std::collections::HashMap::new();
    for thread in threads {
        let Some(group) = thread.comparison_group_id.as_deref() else {
            continue;
        };
        if thread.archived || thread.inbound {
            continue;
        }
        groups.entry(group).or_default().push(thread);
    }
    let mut labels = std::collections::HashMap::new();
    for group in groups.values_mut() {
        if group.len() < 2 {
            continue;
        }
        group.sort_by(|a, b| {
            a.created_at
                .cmp(&b.created_at)
                .then_with(|| a.id.cmp(&b.id))
        });
        let total = group.len();
        for (index, thread) in group.iter().enumerate() {
            labels.insert(
                thread.id.clone(),
                format!("Compare {} of {total}", index + 1),
            );
        }
    }
    labels
}

/// Initial/refresh lists, replace semantics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lists {
    /// All projects, daemon order.
    pub projects: Vec<ProjectRow>,
    /// All threads, daemon order.
    pub threads: Vec<ThreadRow>,
    /// Project ids with archived threads (Archived row).
    pub archived_projects: Vec<String>,
    /// Event head at list time; the subscribe cursor.
    pub head_seq: i64,
    /// v1 9f61367 `threads.list` completeness: false means
    /// absence proves nothing, so apply must not prune
    /// unnamed threads (rows, drafts, unread). Absent on
    /// the wire (pre-9f61367 kokod, remote override) parses
    /// as true: those lists were authoritative, and delete
    /// propagation must keep working against them.
    pub complete: bool,
    /// Other machines' lists (v1 hub merged view):
    /// fetched over each machine's relay connection,
    /// last cached copy marked offline while it is
    /// unreachable. Empty single-machine, so seeded
    /// scenes never see it. `apply_lists` folds these
    /// through `crate::merged::merge_lists`.
    pub remote: Vec<crate::merged::MachineLists>,
    /// Live signals by thread id (v1 `threads.list`
    /// `activity` summaries through `activityMaps`):
    /// background working/monitoring state and waiting
    /// requests the thread rows' status words do not
    /// carry. Absent on an older daemon = empty.
    pub signals: Vec<(String, crate::projects::Signals)>,
    /// Settled threads per project the bounded first
    /// list left on the daemon (v1 `threads.list`
    /// `omitted`, `threadListCursor.ts`): the sidebar's
    /// Show-more counts, paged in by
    /// [`Command::LoadMoreThreads`]. Empty on a daemon
    /// without list cursors (its answer is the full
    /// list) and once every page has loaded.
    pub omitted: Vec<(String, u64)>,
    /// The answer carried a list cursor (`head_seq`):
    /// refreshes may ask `since_seq` and Show more may
    /// page. Absent on daemons without cursors.
    pub cursor: bool,
    /// This daemon's records of its threads' children
    /// on other machines (v1 `remoteDelegationStore`
    /// beside the lists): the sidebar lays them over
    /// the child set, so a stale copy still saying
    /// Working settles and a child the other machine's
    /// list lacks still has a row. Empty until a read
    /// or notification lands one.
    pub remote_records: Vec<RemoteChildRecord>,
}

/// One child on another machine as the delegating
/// daemon records it (v1 `RemoteChild`, sidebar
/// subset): read per parent (`delegations.remote_list`)
/// and pushed whole on every change
/// (`delegations.remote_changed`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteChildRecord {
    /// Delegation task id; matches the listed child's
    /// `delegation.task_id`.
    pub task_id: String,
    /// Delegating thread on this machine.
    pub parent_thread_id: String,
    /// Machine the child runs on.
    pub target: String,
    /// The child's thread id there; `None` until that
    /// machine acknowledges it (no row to open yet).
    pub remote_thread_id: Option<String>,
    /// `pending`/`running`/`completed`/`failed`/
    /// `cancelled`/`unreachable` (wire `state`).
    pub state: String,
    /// Stop asked for, target has not confirmed yet.
    pub stop_requested: bool,
    /// Child title as delegated.
    pub title: String,
    /// Harness kind, when named.
    pub provider: Option<String>,
    /// Model selector, when named.
    pub model: Option<String>,
    /// Delegation start (wire `info.started_at`).
    pub started_at: String,
    /// End stamp (wire `info.completed_at`).
    pub completed_at: Option<String>,
    /// `completed_at` is the target machine's own
    /// clock, comparable with the listed copy's
    /// `updated_at` (v1 `completed_at_from_target`).
    pub completed_at_from_target: bool,
    /// Record creation (wire `created_at`, ISO).
    pub created_at: String,
    /// Last record write (wire `updated_at`, ISO); an
    /// older copy never replaces a newer one.
    pub updated_at: String,
}

impl RemoteChildRecord {
    /// Ended by this record (v1 `isRemoteChildSettled`):
    /// finished, failed, stopped or disappeared.
    pub fn settled(&self) -> bool {
        !matches!(self.state.as_str(), "pending" | "running")
    }

    /// The delegation status word this state reports
    /// (v1 `remoteDelegationStatus`).
    pub fn status_word(&self) -> &'static str {
        match self.state.as_str() {
            "pending" | "running" => "running",
            "completed" => "completed",
            "cancelled" => "cancelled",
            _ => "failed",
        }
    }
}

/// Parse one `RemoteChild`; a record naming no task
/// or no parent carries nothing (v1 notification
/// guard) and drops.
fn parse_remote_record(row: &Value) -> Option<RemoteChildRecord> {
    let task_id = str_field(row, "task_id").trim();
    let parent = str_field(row, "parent_thread_id").trim();
    if task_id.is_empty() || parent.is_empty() {
        return None;
    }
    let word = |value: &Value, key: &str| {
        let word = str_field(value, key).trim();
        (!word.is_empty()).then(|| word.to_owned())
    };
    let info = row.get("info").unwrap_or(&Value::Null);
    Some(RemoteChildRecord {
        task_id: task_id.to_owned(),
        parent_thread_id: parent.to_owned(),
        target: str_field(row, "target").trim().to_owned(),
        remote_thread_id: word(row, "remote_thread_id"),
        state: str_field(row, "state").trim().to_owned(),
        stop_requested: row
            .get("stop_requested")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        title: str_field(row, "title").to_owned(),
        provider: word(row, "provider"),
        model: word(row, "model"),
        started_at: str_field(info, "started_at").trim().to_owned(),
        completed_at: word(info, "completed_at"),
        completed_at_from_target: row
            .get("completed_at_from_target")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        created_at: str_field(row, "created_at").trim().to_owned(),
        updated_at: str_field(row, "updated_at").trim().to_owned(),
    })
}

/// Whether stamp `a` is after stamp `b` (v1
/// `Date.parse` comparison): unparseable stamps
/// compare false, as `NaN` comparisons do.
pub fn stamp_after(a: &str, b: &str) -> bool {
    match (crate::rest::rfc3339_secs(a), crate::rest::rfc3339_secs(b)) {
        (Some(a_secs), Some(b_secs)) => (a_secs, a) > (b_secs, b),
        _ => false,
    }
}

/// The records this daemon holds (v1
/// `RemoteDelegationStore`): keyed by task, each
/// stamped with a write version so a read sent
/// before a notification cannot drop its record.
/// Outlives a reconnect (the run loop carries it),
/// so known parents re-read on the next connection.
#[derive(Debug, Clone, Default)]
pub struct RemoteRecordStore {
    records: Vec<(RemoteChildRecord, u64)>,
    version: u64,
}

impl RemoteRecordStore {
    /// Every record, write order.
    pub fn list(&self) -> Vec<RemoteChildRecord> {
        self.records
            .iter()
            .map(|(record, _)| record.clone())
            .collect()
    }

    /// One task's record, when held.
    pub fn get(&self, task_id: &str) -> Option<&RemoteChildRecord> {
        self.records
            .iter()
            .find(|(record, _)| record.task_id == task_id)
            .map(|(record, _)| record)
    }

    /// Parents records are known for, to re-read
    /// after a reconnect.
    pub fn parents(&self) -> Vec<String> {
        let mut parents: Vec<String> = Vec::new();
        for (record, _) in &self.records {
            if !parents.contains(&record.parent_thread_id) {
                parents.push(record.parent_thread_id.clone());
            }
        }
        parents
    }

    /// A mark for a read sent now (`replace_parent`).
    pub fn mark(&self) -> u64 {
        self.version
    }

    /// One record (a notification): an older or
    /// unchanged copy changes nothing. `None` =
    /// unchanged; `Some(previous)` = written.
    pub fn put(&mut self, record: RemoteChildRecord) -> Option<Option<RemoteChildRecord>> {
        let at = self
            .records
            .iter()
            .position(|(held, _)| held.task_id == record.task_id);
        if let Some(at) = at {
            let held = &self.records[at].0;
            if stamp_after(&held.updated_at, &record.updated_at) || same_record(held, &record) {
                return None;
            }
        }
        self.version += 1;
        let version = self.version;
        let previous = match at {
            Some(at) => Some(std::mem::replace(&mut self.records[at], (record, version)).0),
            None => {
                self.records.push((record, version));
                None
            }
        };
        Some(previous)
    }

    /// A full read of one parent's records, sent at
    /// `since`: they replace what was known for it.
    /// A record the daemon no longer has leaves,
    /// unless a notification wrote it after the read
    /// was sent. Returns whether anything changed
    /// and the records whose target list should be
    /// read again (appeared or ended, v1
    /// `needsListRead`).
    pub fn replace_parent(
        &mut self,
        parent: &str,
        records: Vec<RemoteChildRecord>,
        since: u64,
    ) -> (bool, Vec<RemoteChildRecord>) {
        let mut changed = false;
        let held = self.records.len();
        self.records.retain(|(record, written)| {
            record.parent_thread_id != parent
                || records.iter().any(|next| next.task_id == record.task_id)
                || *written > since
        });
        changed |= self.records.len() != held;
        let mut moved = Vec::new();
        for record in records {
            let current = self.get(&record.task_id).cloned();
            if let Some(current) = &current
                && (stamp_after(&current.updated_at, &record.updated_at)
                    || same_record(current, &record))
            {
                continue;
            }
            if current
                .as_ref()
                .is_none_or(|current| needs_list_read(current, &record))
            {
                moved.push(record.clone());
            }
            self.version += 1;
            let version = self.version;
            match self
                .records
                .iter_mut()
                .find(|(held, _)| held.task_id == record.task_id)
            {
                Some(slot) => *slot = (record, version),
                None => self.records.push((record, version)),
            }
            changed = true;
        }
        (changed, moved)
    }
}

/// Same record for sidebar purposes (v1 `same`).
fn same_record(a: &RemoteChildRecord, b: &RemoteChildRecord) -> bool {
    a.updated_at == b.updated_at
        && a.state == b.state
        && a.remote_thread_id == b.remote_thread_id
        && a.stop_requested == b.stop_requested
}

/// A change the target's own list should show too:
/// the child was made there, or ended (v1
/// `needsListRead`). Progress alone is not.
fn needs_list_read(previous: &RemoteChildRecord, next: &RemoteChildRecord) -> bool {
    previous.state != next.state || previous.remote_thread_id != next.remote_thread_id
}

/// One model row from `providers.list` (`ProviderModel` subset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelRow {
    /// Model selector accepted by the provider.
    pub id: String,
    /// Picker display name (falls back to `id`).
    pub display_name: String,
    /// One-line description under the name.
    pub description: String,
    /// Effort values this model accepts, preferred order.
    pub efforts: Vec<String>,
    /// Provider behind the model (`provider`); omp's
    /// on-device `apple` model proves no setup.
    pub provider: Option<String>,
    /// Default effort for this model.
    pub default_effort: Option<String>,
    /// The catalog's default model.
    pub is_default: bool,
}

/// One provider row from `providers.list` (`ProviderStatus` subset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderRow {
    /// Harness kind (`claude-code`, `codex`, ...).
    pub kind: String,
    /// Picker display name (falls back to `kind`).
    pub display_name: String,
    /// The provider binary is usable on the daemon host.
    pub available: bool,
    /// Why the provider is unavailable, when reported.
    pub unavailable_reason: Option<String>,
    /// Installed version beside the name (`version`).
    pub version: Option<String>,
    /// Executable path behind the row chevron
    /// (`binary_path`).
    pub binary_path: Option<String>,
    /// Fallback efforts when the catalog does not vary by model.
    pub supported_efforts: Vec<String>,
    /// Models the installed harness reports.
    pub models: Vec<ModelRow>,
    /// Configured account instance ids.
    pub instances: Vec<String>,
}

/// One uploaded attachment part for a send (`ContentPart`
/// `attachment`): the `POST /assets` result, named as picked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentPart {
    /// Asset id from the upload response.
    pub asset_id: String,
    /// File name.
    pub name: String,
    /// MIME type.
    pub media_type: String,
    /// Size in bytes.
    pub size: u64,
}

/// A composer send: `threads.send` when `thread_id` is set,
/// else `threads.create` (free chat when `project_id` is
/// `None`) carrying the message, as v1's composer does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendRequest {
    /// Existing thread to send to; `None` creates one.
    pub thread_id: Option<String>,
    /// Owning project for a created thread; omit = free chat.
    pub project_id: Option<String>,
    /// Harness kind for a created thread.
    pub provider_kind: String,
    /// Account instance for a created thread (`default` = CLI).
    pub provider_instance: String,
    /// Model selector for a created thread, when picked.
    pub model: Option<String>,
    /// Effort value for a created thread, when picked.
    pub effort: Option<String>,
    /// Permission mode wire word for a created thread.
    pub permission_mode: Option<String>,
    /// Interaction mode wire word (#111): on a create it is
    /// the mode the thread starts in; on an idle send it
    /// overrides for that turn only (v1
    /// `ThreadsSendParams`). `None` omits the field, so an
    /// older daemon and a default thread see no change.
    /// Queue/steer carry no such field in v1 and omit it.
    pub interaction_mode: Option<String>,
    /// Draft text (trimmed by the caller; may be empty when
    /// attachments carry the message).
    pub text: String,
    /// Structured text parts when picked tokens stand in
    /// the draft (Pal mentions, v1
    /// `buildStructuredTextParts`): replaces the plain
    /// text part in order. Empty = plain text.
    pub structured_parts: Vec<Value>,
    /// Tagged Pals for a regular-thread send (v1
    /// `ThreadsSendParams.pal_mentions`, #2266): rides
    /// `threads.send` only, omitted when empty so an
    /// older daemon sees no unknown field.
    pub pal_mentions: Vec<crate::pal_mentions::Mention>,
    /// Ready uploaded attachments, chip order.
    pub attachments: Vec<AttachmentPart>,
    /// How the message reaches the thread (v1 composer
    /// delivery): idle sends, a running turn queues by
    /// default and steers only when picked.
    pub delivery: Delivery,
    /// Client message id: `threads.send`/`threads.create`
    /// `message_id` idempotency, `queue.add`/`threads.steer`
    /// `id` (v1 mints one uuid per send).
    pub message_id: String,
    /// Running turn a steer means to join
    /// (`expected_turn_id`); the daemon refuses a steer
    /// whose turn ended, and it queues instead (v1
    /// `requeueRefusedSteer`). Steer only.
    pub expected_turn_id: Option<String>,
}

/// Composer delivery (v1 `sendToThread` delivery).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    /// `threads.send` (or `threads.create`): start a turn.
    Send,
    /// `queue.add`: wait behind the running turn.
    Queue,
    /// `threads.steer`: join the running turn (#1587).
    Steer,
    /// A failed turn's Try again (v1 `resend`):
    /// `threads.send` with the exact parts and no
    /// message id; its settle is swallowed, never
    /// the composer's.
    Resend,
}

/// A settled send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendOutcome {
    /// Thread the message landed in (created id, or the target).
    pub thread_id: String,
    /// The message waits in the daemon queue instead of
    /// starting a turn (`threads.send` result `queued`).
    pub queued: bool,
}

/// One attachment upload (`POST /assets`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadRequest {
    /// Caller chip key the settle event names.
    pub key: u64,
    /// File name (`x-koko-filename`; see `filename_header`).
    pub name: String,
    /// MIME type (`Content-Type`).
    pub media_type: String,
    /// File bytes (request body).
    pub bytes: Vec<u8>,
}

/// A model/effort switch inside an existing thread
/// (`threads.target.set`): the next-message target. Permission
/// is not part of the target; it rides `threads.update`
/// ([`Command::SetPermission`]), as in v1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetRequest {
    /// Existing thread whose target changes.
    pub thread_id: String,
    /// Harness kind.
    pub provider_kind: String,
    /// Account instance (`default` = CLI account).
    pub provider_instance: String,
    /// Model selector; `None` = agent default (omitted).
    pub model: Option<String>,
    /// Effort value; `None` = model default (omitted).
    pub effort: Option<String>,
}

/// Resolved next-message target (`threads.target.get` /
/// `threads.target.set` result, `ThreadTargetState` subset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetState {
    /// Harness kind the thread resolves to.
    pub provider_kind: String,
    /// Account instance it resolves to.
    pub provider_instance: String,
    /// Model selector, when set.
    pub model: Option<String>,
    /// Effort value, when set.
    pub effort: Option<String>,
    /// Permission mode wire word currently in force.
    pub effective_permission_mode: Option<String>,
    /// Mode change waiting for the running turn to settle.
    pub pending_permission_mode: Option<String>,
}

/// `POST /assets` response (`AssetInfo` subset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetRow {
    /// Asset id.
    pub id: String,
    /// Stored file name.
    pub name: String,
    /// MIME type.
    pub media_type: String,
    /// Size in bytes.
    pub size: u64,
}

/// What the client posts into app state.
#[derive(Debug)]
pub enum Event {
    /// Connection state changed.
    Conn(Conn),
    /// `daemon.info` verified; hostname for the machine row.
    Info {
        /// Daemon machine hostname (may be empty).
        hostname: String,
        /// `daemon.info.features` (ACP gate etc.).
        features: Vec<String>,
        /// `daemon.info.environment_id` (pairing link).
        environment_id: String,
        /// `daemon.info.scopes` (access_write gate).
        scopes: Vec<String>,
        /// `daemon.info.version` (About > Daemon; empty
        /// where an older daemon does not report it).
        version: String,
        /// `daemon.info.protocol_version` (About).
        protocol_version: u64,
        /// `daemon.info.os` / `arch` (About > Host).
        os: String,
        arch: String,
        /// `daemon.info.data_dir` (About > Data).
        data_dir: String,
    },
    /// Project/thread lists loaded or refreshed.
    Lists(Box<Lists>),
    /// Open thread's transcript folded from `threads.get`,
    /// with its pending approvals as request cards.
    Transcript {
        /// Thread the turns belong to.
        thread_id: String,
        /// Folded turns, daemon order.
        turns: Vec<crate::transcript::Turn>,
        /// Pending approvals, daemon order (front paints).
        requests: Vec<crate::settings::Request>,
        /// Approvals ledger (pending + historical, v1
        /// `extractPalApprovals`) for the Pal detail pane.
        approvals: Vec<crate::pals_detail::ApprovalItem>,
        /// Pinned messages, transcript order (v1
        /// `threads.get` `pins`; Pal Work tab).
        pins: Vec<crate::pals_detail::MessagePin>,
    },
    /// One `message_pin_updated` event (v1
    /// `applyMessagePinEvent` fold).
    PinUpdated {
        /// Thread the pin belongs to.
        thread_id: String,
        /// Message pinned or unpinned.
        message_id: String,
        /// Now pinned?
        pinned: bool,
        /// The pin row when pinned.
        pin: Option<crate::pals_detail::MessagePin>,
    },
    /// A `threads.pins.set` unpin settled.
    UnpinSettled {
        /// Message the unpin named.
        message_id: String,
        /// Answered, or the daemon's error line.
        result: Result<(), String>,
    },
    /// `settings.get`/`settings.update` document.
    SettingsDoc(Value),
    /// `schedules.list` rows, daemon order, plus the home
    /// daemon's time zone for new schedules.
    Schedules {
        rows: Vec<crate::settings::ScheduleRow>,
        time_zone: String,
    },
    /// One daemon event arrived; lists refresh separately when
    /// its kind changes them.
    DaemonSeq {
        /// Per-daemon monotonic sequence number.
        seq: i64,
    },
    /// `providers.list` answered: the live picker catalog,
    /// replacing the seeded one.
    Providers(Vec<ProviderRow>),
    /// `providers.list` failed; the seeded catalog stands.
    ProvidersFailed(String),
    /// A send settled: delivered, or the daemon's error line.
    SendSettled(Result<SendOutcome, String>),
    /// The agent accepted a message into the running turn
    /// (`message_steered`, #1587): label that user bubble.
    Steered {
        /// Thread the steer landed in.
        thread_id: String,
        /// Steered message id.
        message_id: String,
        /// Steered text (matches the bubble before ids fold).
        text: String,
    },
    /// A `thread_created`/`thread_updated` event whose
    /// thread carries a `snooze_woke_at` deadline-wake
    /// marker (v1 `upsertThread` notes it at once, and
    /// a remote machine's event patches the merged
    /// lists the same way, `remoteLive.ts`).
    SnoozeWake {
        /// Thread that woke.
        thread_id: String,
        /// Thread title for the reminder.
        title: String,
        /// Owning machine; `None` = this machine.
        machine_id: Option<String>,
        /// Wake stamp (wire `snooze_woke_at`).
        woke_at: String,
    },
    /// A turn finished on another machine (v1
    /// `remoteLive.ts` `turn_completed`): a completed,
    /// non-quiet, non-idle-compaction end, so the
    /// merged row can mark unread like a local one.
    RemoteFinished {
        /// Thread whose turn finished.
        thread_id: String,
        /// Owning machine (the relay socket's).
        machine_id: String,
    },
    /// The daemon itself changed a thread's interaction
    /// mode (`interaction_mode_changed`, #111); only the
    /// daemon issues it (reason `plan_approved` today).
    InteractionModeChanged {
        /// Thread whose mode flipped.
        thread_id: String,
        /// New mode wire word.
        mode: String,
        /// Why the daemon flipped it.
        reason: String,
    },
    /// An upload settled, naming its chip key.
    UploadSettled {
        /// Chip key from the request.
        key: u64,
        /// Asset, or the failure line.
        result: Result<AssetRow, String>,
    },
    /// A thread-export archive fetch settled
    /// (`GET /exports/{id}`, relay HTTP when remote).
    ExportFetched {
        /// Thread the dialog names.
        thread_id: String,
        /// Archive id fetched.
        export_id: String,
        /// ZIP bytes, or the failure line.
        result: Result<Vec<u8>, String>,
    },
    /// A viewer image fetch settled (`GET
    /// /threads/{id}/image` or `/assets/{id}`):
    /// bytes, or the HTTP status (0 = transport).
    ImageFetched {
        /// The fetch that settled (stale-drop key).
        fetch: Box<crate::image_viewer::Fetch>,
        /// Image bytes, or the failure status.
        result: Result<Vec<u8>, u16>,
    },
    /// An attachment text-preview head settled
    /// (`GET /assets/{id}` with a Range bound, v1
    /// `assetTextHead`): the head bytes and the
    /// file's full size, or `None` when the upload
    /// cannot be read.
    AssetTextHead {
        /// Asset the preview names (stale-drop key).
        asset_id: String,
        /// Head bytes + full size, or `None`.
        result: Option<(Vec<u8>, u64)>,
    },
    /// An attachment's full bytes settled (`GET
    /// /assets/{id}`, v1 `assetBytes`): the whole
    /// upload for Edit copy, or `None` when it
    /// cannot be read.
    AssetBytes {
        /// Asset the preview names (stale-drop key).
        asset_id: String,
        /// Full bytes, or `None`.
        result: Option<Vec<u8>>,
    },
    /// A thread's resolved target: `threads.target.get` on
    /// open (`from_set` false) or the `threads.target.set`
    /// settle (`from_set` true), or the failure line.
    TargetState {
        /// Thread the target belongs to.
        thread_id: String,
        /// True when this settles a switch the UI sent.
        from_set: bool,
        /// Resolved target, or the failure line.
        result: Result<TargetState, String>,
    },
    /// A live Pal consultation event on the open thread
    /// (`pal_mention_sent` / `pal_consultation_*`,
    /// fcd3d08); raw so the UI folds it into turns.
    PalConsultation {
        /// Thread the event names.
        thread_id: String,
        /// The raw event payload.
        event: Box<Value>,
    },
    /// A `threads.pal.stop` / `threads.pal.retry` settled.
    PalConsultationSettled {
        /// Consultation acted on.
        consultation_id: String,
        /// True for retry, false for stop.
        retry: bool,
        /// Answered, or the failure line.
        result: Result<(), String>,
    },
    /// A `threads.interrupt` settled (silence-notice Stop).
    InterruptSettled {
        /// Thread whose turn was interrupted.
        thread_id: String,
        /// Answered, or the failure line.
        result: Result<(), String>,
    },
    /// An `approvals.respond` settled (request card
    /// send claim, v1 `send`).
    RespondSettled {
        /// Approval answered.
        id: String,
        /// Answered, or the failure line.
        result: Result<(), String>,
    },
    /// A permission switch (`threads.update`) settled.
    PermissionSettled {
        /// Thread whose mode was set.
        thread_id: String,
        /// Applied (or pending the running turn), or the
        /// failure line.
        result: Result<(), String>,
    },
    /// An interaction-mode switch (`threads.update`) settled.
    InteractionSettled {
        /// Thread whose mode was set.
        thread_id: String,
        /// Applied, or the failure line.
        result: Result<(), String>,
    },
    /// A dock fetch/write settled; `fetch` echoes the request
    /// so the pane can drop stale answers.
    Dock {
        /// The fetch that settled.
        fetch: Box<DockFetch>,
        /// Parsed payload, or the daemon's error line.
        result: Result<DockData, String>,
    },
    /// A turn settled / the workspace reverted under a thread
    /// (v1 Diff/Artifacts refresh trigger).
    WorkspaceChanged {
        /// Thread whose workspace changed.
        thread_id: String,
    },
    /// `notes.changed`: re-read the notes list.
    NotesChanged,
    /// `usage.limits.changed`: re-ask pooled limits cached
    /// while the Limits tab is open (v1 UsagePage effect).
    LimitsChanged,
    /// `storage.reclaim.progress`: live reclaim status
    /// for Settings > Storage (v1 `useStorageStats`
    /// notification leg); terminal states re-read sizes.
    StorageReclaimProgress(crate::storage_rpc::Reclaim),
    /// `providers.accounts.login.changed`: params are a
    /// full AccountLogin for the account sheet.
    AccountLogin(Box<Value>),
    /// A queue/hold-relevant thread event arrived; the
    /// open thread's queue re-reads (v1 onThreadEvent).
    QueueChanged {
        /// Thread whose queue may have changed.
        thread_id: String,
        /// Event kind, for the queued-edit hold
        /// release rules (v1 `onThreadEvent`).
        kind: String,
        /// Row the event names: removed / merged /
        /// dispatched / updated message id, if any.
        message_id: String,
        /// Fingerprint of an updated row's parts,
        /// read from its message (the queue-updated
        /// event carries a queued message, so its
        /// parts live one level down).
        fingerprint: Option<String>,
    },
    /// An agent-toast-relevant thread event (turn settled/
    /// failed, approval/question, resumed, reply, resolved;
    /// v1 `agentToasts.ts`), raw so the UI can name the
    /// agent from its thread list before parsing the body.
    Agent(Box<Value>),
    /// `tasks.items.list` settled (bootstrap or retry):
    /// rows replace, or the failure line (v1 LoadFailure /
    /// problem line; prior rows stay on a refresh failure).
    TasksList(Result<(Vec<Task>, Option<String>), TaskFailure>),
    /// One queued tasks mutation settled; `call` echoes the
    /// request so the page folds the right settle. `Ok`
    /// carries the daemon's task (create/update/restore),
    /// `None` for delete.
    TaskSettled {
        /// The call that settled.
        call: Box<TaskCall>,
        /// Daemon task / deleted, or the failure line.
        result: Result<Option<Task>, TaskFailure>,
        /// `send_batch` started/skipped payload; `None`
        /// for every other call.
        batch: Option<TaskBatchSettle>,
    },
    /// `tasks.items.changed`: upsert and/or delete fold.
    TasksChanged {
        /// Changed task, when the event carries one.
        task: Option<Task>,
        /// Deleted task id, when the event carries one.
        deleted_id: Option<String>,
    },
    /// A search fetch settled; `fetch` echoes the request
    /// so the surface can drop stale answers.
    Search {
        /// The fetch that settled.
        fetch: Box<SearchFetch>,
        /// Parsed payload, or the daemon's error line.
        result: Result<SearchData, String>,
    },
    /// Terminal settle/notification (`crate::terminal`).
    Terminal(crate::terminal::In),
    /// A machines/network call settled; `action` echoes the
    /// request so only its own guard settles.
    Machines {
        /// The action that settled.
        action: Box<MachineAction>,
        /// Parsed status/code, or the daemon's error line.
        result: Result<MachineOutcome, String>,
    },
    /// `network.changed` push (v1 `useNetwork`): `Some`
    /// carries the whole status, shown as-is with no
    /// re-read; `None` is a payload that is no status
    /// (older daemon `{}`) or `network.machine.changed`,
    /// where v1 re-reads `network.status` (debounced,
    /// surface showing only).
    NetworkChanged(Option<Box<NetworkStatus>>),
    /// `outbox.changed` push (v1 `useNetwork`): re-read
    /// `network.status` + `outbox.list` while the
    /// Machines surface shows. The composer pending-send
    /// consumer (v1 `watchOutbox`) is separate, owed.
    OutboxChanged,
    /// A `projects.add` / `projects.scan_repos` settled;
    /// `request` echoes the call so the checklist sheet
    /// takes the candidates, or the optimistic card adopts
    /// the daemon id / is removed naming the failure (never
    /// faked added).
    ProjectAdded {
        /// The create/scan that settled.
        request: Box<crate::projects::AddRequest>,
        /// Daemon project id or scan result, or the failure.
        result: Result<crate::projects::Outcome, String>,
    },
    /// A `projects.clone.*` call settled; `call` echoes
    /// the request, the outcome carries the re-read list
    /// (v1 `act()` loads after every mutation).
    ProjectClone {
        /// The clone call that settled.
        call: Box<crate::projects::CloneCall>,
        /// Re-read clones (+ mutation refusal), or the
        /// list read's failure.
        result: Result<crate::projects::CloneOutcome, String>,
    },
    /// A `projects.roots.apply` settled (folders review).
    RootsApplied {
        /// Ok, or the daemon's error line.
        result: Result<(), String>,
    },
    /// A palette-command call settled; `call` echoes the
    /// request. `Ok` carries answered spaces (create: the
    /// new space, list: all, settle: none).
    Palette {
        /// The call that settled.
        call: Box<PaletteCall>,
        /// Answered spaces, or the daemon's error line.
        result: Result<PaletteOutcome, String>,
    },
    /// An agent-browser call settled
    /// (`crate::agent_browser::Call`); `call` echoes it.
    BrowserCall {
        /// The call that settled.
        call: Box<crate::agent_browser::Call>,
        /// Raw daemon result, or its error line.
        result: Result<Value, String>,
    },
    /// A settings-pane call settled (registry / paired
    /// devices / harness check, `crate::settings::Call`);
    /// `call` echoes the request.
    SettingsCall {
        /// The call that settled.
        call: Box<crate::settings::Call>,
        /// Raw daemon result, or its error line.
        result: Result<Value, String>,
    },
    /// A sessions picker call settled (`crate::sessions`:
    /// list/resume); `call` echoes the request.
    Sessions {
        /// The call that settled.
        call: Box<crate::sessions::Call>,
        /// Raw daemon result, or its error line.
        result: Result<Value, String>,
    },
    /// A Pals/memory call settled (`crate::pals_rpc`);
    /// `action` echoes the request.
    Pals {
        /// The action that settled.
        action: Box<crate::pals_rpc::PalAction>,
        /// Raw daemon result, or its error line.
        result: Result<Value, String>,
    },
    /// `pals.changed`: re-read `pals.list` (plus groups
    /// when a Pal was deleted).
    PalsChanged(crate::pals_rpc::PalsChanged),
    /// `pals.groups.changed`: re-read `pals.groups.list`
    /// (plus the open group's grown timeline; a deletion
    /// drops it).
    PalGroupsChanged(crate::pals_rpc::PalGroupsChanged),
    /// `memory.changed`: re-read the named scope.
    PalMemoryChanged(crate::pals_rpc::MemoryChanged),
    /// Pal desk children read settled
    /// (`threads.list {parent_thread_id}`, v1
    /// `useChildThreads`); a failure is silent in v1.
    PalDesk {
        /// Canonical thread the children belong to.
        parent_thread_id: String,
        /// Child rows, or the daemon's error line.
        result: Result<Vec<ThreadRow>, String>,
    },
    /// `pals.channels.changed`: re-read
    /// `pals.channels.list` (Pal detail Mind tab).
    PalChannelsChanged,
    /// `threads.list {parent_thread_id}` settled (Pal
    /// detail Work tab delegated children).
    PalChildren {
        /// Canonical thread the children belong to.
        parent_id: String,
        /// Folded children, or the daemon's error line.
        result: Result<Vec<crate::pals_detail::ChildThread>, String>,
    },
    /// A Pals call settled on another computer (relay);
    /// `action` echoes the request.
    PalsRemote {
        /// Computer it ran on.
        machine_id: String,
        /// The action that settled.
        action: Box<crate::pals_rpc::PalAction>,
        /// Raw daemon result, or its error line.
        result: Result<Value, String>,
    },
    /// Another computer's `pals.changed`: re-read its
    /// `pals.list` over the relay.
    RemotePalsChanged {
        /// Computer whose Pals changed.
        machine_id: String,
    },
    /// A relay connect verified `daemon.info`: its
    /// feature list (move-target readiness).
    RemoteFeatures {
        /// Computer that connected.
        machine_id: String,
        /// `daemon.info.features` there.
        features: Vec<String>,
    },
    /// A lane-C feature call settled (`crate::features`:
    /// aside/goal/usage/migrate); `call` echoes the request.
    Feature {
        /// The call that settled.
        call: Box<crate::features::Call>,
        /// Raw daemon result, or its error line.
        result: Result<Value, String>,
    },
    /// A skill completion call settled
    /// (`skills.list`/`skills.read`, #857);
    /// `call` echoes the request.
    SkillText {
        /// The call that settled.
        call: Box<crate::skill_text::Call>,
        /// Raw daemon result, or its error line.
        result: Result<Value, String>,
    },
}

/// UI → client commands, checked between read ticks. Dropping
/// the handle stops the client thread (channel disconnect).
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Drop the socket / cut the backoff and retry now.
    Reconnect,
    /// Open a thread: fetch + fold its transcript, refetch on
    /// later events naming it.
    OpenThread(String),
    /// Re-read `providers.list` bypassing the daemon cache
    /// (picker refresh).
    RefreshProviders,
    /// Page one project's next older settled threads
    /// in (v1 `loadMoreThreads` behind the sidebar's
    /// Show-more rows), then re-read the lists.
    LoadMoreThreads(String),
    /// Deliver a composer send (`threads.create`/`threads.send`).
    Send(Box<SendRequest>),
    /// Upload one attachment (`POST /assets`).
    Upload(Box<UploadRequest>),
    /// Fetch one built thread export (`GET
    /// /exports/{id}`; v1 ExportThread Save).
    ExportFetch(Box<crate::export_thread::Fetch>),
    /// Fetch one viewer image (`GET
    /// /threads/{id}/image` / `/assets/{id}`).
    ImageFetch(Box<crate::image_viewer::Fetch>),
    /// Fetch one attachment's bounded text head
    /// (`GET /assets/{id}`, v1 `assetTextHead`) for
    /// the read-only preview.
    AssetTextHead {
        /// Asset to read the head of.
        asset_id: String,
    },
    /// Fetch one attachment's full bytes (`GET
    /// /assets/{id}`, v1 `assetBytes`) for Edit
    /// copy from the text preview.
    AssetBytes {
        /// Asset to read whole.
        asset_id: String,
    },
    /// Switch model/effort inside an existing thread
    /// (`threads.target.set`).
    SetTarget(Box<TargetRequest>),
    /// Stop or retry one Pal consultation
    /// (`threads.pal.stop` / `threads.pal.retry`).
    PalConsultation {
        /// Thread holding the consultation.
        thread_id: String,
        /// Consultation to act on.
        consultation_id: String,
        /// True for retry, false for stop.
        retry: bool,
    },
    /// Interrupt the running turn (`threads.interrupt`;
    /// v1 silence-notice Stop).
    Interrupt {
        /// Thread whose turn stops.
        thread_id: String,
    },
    /// Switch permission mode inside an existing thread
    /// (`threads.update`; pends while a turn runs).
    SetPermission {
        /// Thread whose mode changes.
        thread_id: String,
        /// Permission mode wire word.
        mode: String,
    },
    /// Switch interaction mode inside an existing thread
    /// (#111, `threads.update` `interaction_mode`; the
    /// thread row carries it back on the next list).
    SetInteraction {
        /// Thread whose mode changes.
        thread_id: String,
        /// Interaction mode wire word.
        mode: String,
    },
    /// Run one dock fetch/write (`crate::dock_rpc`).
    Dock(Box<DockFetch>),
    /// Run one terminal request (`crate::terminal`).
    Terminal(Box<crate::terminal::Out>),
    /// Run one terminal request on another machine
    /// (embedded login terminal; relay transport).
    RemoteTerminal {
        /// Target machine id.
        machine_id: String,
        /// Terminal request.
        out: Box<crate::terminal::Out>,
    },
    /// Whole-document `settings.update` with its base.
    UpdateSettings {
        /// Edited settings document.
        settings: Value,
        /// Document it was edited from.
        base: Value,
    },
    /// `approvals.respond` for one answered request.
    RespondApproval {
        /// Approval id.
        id: String,
        /// Decision word (`allow_once`/`allow_always`/`deny`/`submit`).
        decision: String,
        /// Submit payload (password value stays out of logs).
        response: Option<Value>,
        /// Decline note on a `deny` (v1
        /// `{decision: 'deny', reason}`).
        reason: Option<String>,
    },
    /// Run one search fetch (`crate::search_rpc`).
    Search(Box<SearchFetch>),
    /// `schedules.set_enabled` for one schedule.
    SetScheduleEnabled {
        /// Schedule id.
        id: String,
        /// New enabled state.
        enabled: bool,
    },
    /// Run one tasks call (`crate::rest::TaskCall`):
    /// list/create/update/delete/restore.
    Tasks(Box<TaskCall>),
    /// Run one machines/network call (`crate::machines_rpc`).
    Machines(Box<MachineAction>),
    /// Add one project (`projects.add`), or scan a group
    /// folder for the checklist (`projects.scan_repos`).
    AddProject(Box<crate::projects::AddRequest>),
    /// Run one `projects.clone.*` call (clone sheet).
    Clone(Box<crate::projects::CloneCall>),
    /// `projects.roots.apply` for a just-created project's
    /// extra folders (revision 0, read-only access).
    ApplyRoots {
        /// Daemon project id.
        project_id: String,
        /// Extra folder paths, pick order.
        paths: Vec<String>,
    },
    /// Run one palette-command call (settle / spaces).
    Palette(Box<PaletteCall>),
    /// Run one settings-pane call (`crate::settings::Call`).
    SettingsCall(Box<crate::settings::Call>),
    /// Run one agent-browser call (`browser.*`).
    BrowserCall(Box<crate::agent_browser::Call>),
    /// Run one lane-C feature call (`crate::features::Call`).
    Feature(Box<crate::features::Call>),
    /// Run one sessions picker call (`crate::sessions::Call`).
    Sessions(Box<crate::sessions::Call>),
    /// Run one Pals/memory call (`crate::pals_rpc::PalAction`).
    Pals(Box<crate::pals_rpc::PalAction>),
    /// Read a Pal canonical thread's children for the
    /// desk strip (`threads.list {parent_thread_id}`).
    PalDesk {
        /// Canonical thread whose children to read.
        parent_thread_id: String,
    },
    /// Read a Pal canonical thread's delegated children
    /// (`threads.list {parent_thread_id}`, v1
    /// `useChildThreads`).
    PalChildren {
        /// Canonical thread id.
        parent_id: String,
    },
    /// Run one Pals call on another computer (relay
    /// transport, v1 `clientOfComputer`).
    PalsRemote {
        /// Target machine id.
        machine_id: String,
        /// The call to run there.
        action: Box<crate::pals_rpc::PalAction>,
    },
    /// Unpin one message (`threads.pins.set`
    /// `pinned: false`, v1 `useUnpin`).
    UnpinMessage {
        /// Thread holding the pin.
        thread_id: String,
        /// Message to unpin.
        message_id: String,
    },
    /// Run one skill completion call
    /// (`crate::skill_text`): list or read, on
    /// the chat's machine (relay when remote).
    SkillText(Box<crate::skill_text::Call>),
}

/// UI-side handle: drain `events` in `poll`, send `commands`.
#[derive(Debug)]
pub struct Handle {
    /// Client → UI events.
    pub events: Receiver<Event>,
    /// UI → client commands.
    pub commands: Sender<Command>,
}

/// Starts the client on a `rune::task::serve` thread. The serve
/// channel carries one start tick; the loop then runs until
/// [`Command::Shutdown`] or the UI side hangs up.
pub fn start(waker: rune::Waker) -> Handle {
    start_at(waker, None)
}

/// `fixed` pins the endpoint (tests); production re-resolves
/// discovery on every attempt so a daemon starting later, or a
/// rotated token file, is picked up without a restart.
fn start_at(waker: rune::Waker, fixed: Option<Endpoint>) -> Handle {
    let (events_tx, events_rx) = channel::<Event>();
    let (commands_tx, commands_rx) = channel::<Command>();
    let (start_tx, start_rx) = channel::<()>();
    let boot_tx = events_tx.clone();
    let served = rune::task::serve("kokod-client", start_rx, move |()| {
        run_loop(&events_tx, &commands_rx, &waker, fixed.as_ref());
        ControlFlow::Break(())
    });
    match served {
        Ok(()) => {
            // Receiver lives in the serve thread; a failed send
            // means it already exited before starting.
            if start_tx.send(()).is_err() {
                drop(boot_tx.send(Event::Conn(Conn::Unavailable {
                    reason: "daemon client thread exited at startup".to_owned(),
                })));
            }
        }
        Err(err) => {
            drop(boot_tx.send(Event::Conn(Conn::Unavailable {
                reason: format!("could not start daemon client: {err}"),
            })));
        }
    }
    Handle {
        events: events_rx,
        commands: commands_tx,
    }
}

// ---------------------------------------------------------------- discovery

/// A resolved daemon endpoint + credential.
#[derive(Debug, Clone)]
struct Endpoint {
    ws_url: String,
    token: String,
}

/// Our own bundled-kokod data dir (see `crate::bundle`).
fn default_data_dir() -> PathBuf {
    crate::bundle::data_dir()
}

fn read_trimmed(path: &Path) -> Option<String> {
    std::fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

/// Env pair wins when both are present, non-blank, and the URL
/// names a dialable authority; else the data-dir files. A named
/// data dir without a port file is an error, never a fallback.
fn resolve_with(
    env_url: Option<String>,
    env_token: Option<String>,
    data_dir: Option<&Path>,
) -> Result<Endpoint, String> {
    if let (Some(url), Some(token)) = (env_url, env_token) {
        let (url, token) = (url.trim(), token.trim());
        let ws_url = normalize_ws_url(url);
        if !token.is_empty() && usable_authority(&ws_url) {
            return Ok(Endpoint {
                ws_url,
                token: token.to_owned(),
            });
        }
    }
    let dir = data_dir.map_or_else(default_data_dir, Path::to_path_buf);
    let token = read_trimmed(&dir.join("daemon.token")).ok_or_else(|| {
        format!(
            "no daemon.token in {} (bundled kokod not running?)",
            dir.display()
        )
    })?;
    let ws_url = match (
        read_trimmed(&dir.join("daemon.listen")),
        read_trimmed(&dir.join("daemon.port")),
    ) {
        (Some(listen), _) => {
            let ws_url = normalize_ws_url(&listen);
            if !usable_authority(&ws_url) {
                return Err(format!(
                    "invalid daemon.listen in {} (bundled kokod not running?)",
                    dir.display()
                ));
            }
            ws_url
        }
        (None, Some(port)) => {
            // Digits only: `+4173` parses as u16 but is not a
            // port spelling any daemon writes.
            let port: u16 = port
                .bytes()
                .all(|b| b.is_ascii_digit())
                .then(|| port.parse().ok())
                .flatten()
                .filter(|port| *port != 0)
                .ok_or_else(|| {
                    format!(
                        "invalid daemon.port in {} (bundled kokod not running?)",
                        dir.display()
                    )
                })?;
            format!("ws://127.0.0.1:{port}/ws")
        }
        (None, None) => {
            return Err(format!(
                "no daemon.port in {} (bundled kokod not running?)",
                dir.display()
            ));
        }
    };
    Ok(Endpoint { ws_url, token })
}

fn resolve() -> Result<Endpoint, String> {
    resolve_with(
        std::env::var("KOKO_URL").ok(),
        std::env::var("KOKO_TOKEN").ok(),
        None,
    )
}

/// Whether a normalized URL names a dialable authority: non-empty
/// host and, when spelled out, a real port. Whitespace/control
/// anywhere makes the whole URL one no socket accepts.
pub(crate) fn usable_authority(ws_url: &str) -> bool {
    if ws_url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let Some((_, rest)) = ws_url.split_once("://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let valid_port = |port: &str| {
        !port.is_empty()
            && port.bytes().all(|b| b.is_ascii_digit())
            && port.parse::<u16>().is_ok_and(|port| port != 0)
    };
    if let Some(bracketed) = host.strip_prefix('[') {
        return bracketed.split_once(']').is_some_and(|(inside, after)| {
            inside.parse::<std::net::Ipv6Addr>().is_ok()
                && match after.strip_prefix(':') {
                    Some(port) => valid_port(port),
                    None => after.is_empty(),
                }
        });
    }
    if host.contains(['[', ']']) {
        return false;
    }
    match host.rsplit_once(':') {
        Some((name, port)) => !name.is_empty() && !name.contains(':') && valid_port(port),
        None => !host.is_empty(),
    }
}

/// Normalizes a daemon address to a `/ws` WebSocket URL:
/// http→ws, https→wss, default port for bare hosts, `/ws` suffix.
pub(crate) fn normalize_ws_url(raw: &str) -> String {
    let raw = raw.trim();
    if raw.is_empty() {
        return String::new();
    }
    let secure = |scheme: &str| matches!(scheme.to_ascii_lowercase().as_str(), "https" | "wss");
    let (scheme, rest) = match raw.split_once("://") {
        Some((scheme, rest)) => (if secure(scheme) { "wss" } else { "ws" }, rest),
        // A known scheme with one slash (or none) still names
        // the scheme, not a host called "ws".
        None => match raw.split_once(':') {
            Some((scheme, rest))
                if matches!(
                    scheme.to_ascii_lowercase().as_str(),
                    "ws" | "wss" | "http" | "https"
                ) =>
            {
                (
                    if secure(scheme) { "wss" } else { "ws" },
                    rest.trim_start_matches('/'),
                )
            }
            _ => ("ws", raw),
        },
    };
    let (authority_path, suffix) = match rest.find(['?', '#']) {
        Some(at) => rest.split_at(at),
        None => (rest, ""),
    };
    let (authority, path) = match authority_path.split_once('/') {
        Some((authority, path)) => (authority, format!("/{path}")),
        None => (authority_path, String::new()),
    };
    let authority = with_default_port(authority);
    let path = path.trim_end_matches('/');
    let path = if path.ends_with("/ws") {
        path.to_owned()
    } else {
        format!("{path}/ws")
    };
    format!("{scheme}://{authority}{path}{suffix}")
}

/// Adds [`DEFAULT_PORT`] when the authority carries no port
/// (userinfo and IPv6 literals handled).
fn with_default_port(authority: &str) -> String {
    let (userinfo, host) = match authority.rsplit_once('@') {
        Some((userinfo, host)) => (format!("{userinfo}@"), host),
        None => (String::new(), authority),
    };
    if host.is_empty() {
        return authority.to_owned();
    }
    if let Some(rest) = host.strip_prefix('[') {
        return match rest.split_once(']') {
            Some((_, "")) => format!("{userinfo}{host}:{DEFAULT_PORT}"),
            Some((_, ":")) => format!("{userinfo}{host}{DEFAULT_PORT}"),
            _ => authority.to_owned(),
        };
    }
    match host.matches(':').count() {
        0 => format!("{userinfo}{host}:{DEFAULT_PORT}"),
        1 if host.ends_with(':') => format!("{userinfo}{host}{DEFAULT_PORT}"),
        1 => authority.to_owned(),
        // Bare IPv6 literal: bracket it before adding the port.
        _ if host.parse::<std::net::Ipv6Addr>().is_ok() => {
            format!("{userinfo}[{host}]:{DEFAULT_PORT}")
        }
        _ => authority.to_owned(),
    }
}

// ------------------------------------------------------------------ backoff

/// Reconnect backoff: 500ms doubling to a 15s cap, full jitter
/// (v1/v2 reference client), reset on a successful session.
#[derive(Debug, Clone, Default)]
struct Backoff {
    attempt: u32,
}

impl Backoff {
    fn reset(&mut self) {
        self.attempt = 0;
    }

    fn ceiling(&self) -> Duration {
        let exp = 500u64.saturating_mul(1u64 << self.attempt.min(8));
        Duration::from_millis(exp.min(15_000))
    }

    /// Next delay: uniform in `[0, ceiling]`; `rand_unit` is
    /// caller-supplied so tests stay deterministic.
    fn next_delay(&mut self, rand_unit: f64) -> Duration {
        let ceiling = self.ceiling();
        self.attempt = self.attempt.saturating_add(1);
        // NaN would panic in `mul_f64`; a broken jitter source
        // means full ceiling, not a reconnect hammer.
        let unit = if rand_unit.is_nan() {
            1.0
        } else {
            rand_unit.clamp(0.0, 1.0)
        };
        ceiling.mul_f64(unit)
    }
}

/// Jitter source without a rand dependency: sub-second clock bits.
fn jitter_unit() -> f64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    f64::from(nanos % 1_000_000) / 1_000_000.0
}

// ------------------------------------------------------------------- frames

/// One RPC error answer: the message every surface names,
/// its code, plus the daemon `data.problem` when it sent
/// one this client knows — v1 `problemOf`; a steer refused
/// because its turn ended is conflict/`steer_turn_ended`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RpcError {
    message: String,
    code: Option<i64>,
    problem: Option<Box<TaskProblem>>,
}

impl From<RpcError> for TaskFailure {
    fn from(error: RpcError) -> Self {
        Self {
            message: error.message,
            code: error.code,
            problem: error.problem,
        }
    }
}

/// One inbound JSON-RPC frame, classified.
#[derive(Debug, PartialEq)]
enum Frame {
    Response {
        id: i64,
        result: Result<Value, RpcError>,
    },
    Notification {
        method: String,
        params: Value,
    },
    Ignore,
}

/// Parses one text frame. A frame with `method`/`params` but no
/// `result`/`error` is server-initiated even when it carries an
/// id (v2 envelope rule); error wins over result.
fn parse_frame(text: &str) -> Frame {
    if text.len() > MAX_FRAME_BYTES {
        return Frame::Ignore;
    }
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return Frame::Ignore;
    };
    let Some(object) = value.as_object() else {
        return Frame::Ignore;
    };
    let server_initiated = (object.contains_key("method") || object.contains_key("params"))
        && !object.contains_key("result")
        && !object.contains_key("error");
    if server_initiated {
        return match object.get("method").and_then(Value::as_str) {
            Some(method) => Frame::Notification {
                method: method.to_owned(),
                params: object.get("params").cloned().unwrap_or(Value::Null),
            },
            None => Frame::Ignore,
        };
    }
    let Some(id) = object.get("id").and_then(Value::as_i64) else {
        return Frame::Ignore;
    };
    if let Some(error) = object.get("error") {
        let message = error
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("daemon error")
            .to_owned();
        let code = error.get("code").and_then(Value::as_i64);
        let problem = error
            .get("data")
            .and_then(|data| data.get("problem"))
            .and_then(|problem| {
                let kind = problem.get("kind").and_then(Value::as_str)?;
                // v1 `problemOf`: an unknown kind is no
                // problem; legacy sorting words it instead.
                if !matches!(
                    kind,
                    "tool_missing"
                        | "signed_out"
                        | "permission"
                        | "offline"
                        | "conflict"
                        | "invalid_input"
                        | "not_found"
                        | "update_needed"
                        | "internal"
                ) {
                    return None;
                }
                let field = |key: &str| {
                    problem
                        .get(key)
                        .and_then(Value::as_str)
                        .filter(|value| !value.is_empty())
                        .map(str::to_owned)
                };
                Some(Box::new(TaskProblem {
                    kind: kind.to_owned(),
                    subject: field("subject"),
                    title: field("title"),
                    hint: field("hint"),
                }))
            });
        return Frame::Response {
            id,
            result: Err(RpcError {
                message,
                code,
                problem,
            }),
        };
    }
    Frame::Response {
        id,
        result: Ok(object.get("result").cloned().unwrap_or(Value::Null)),
    }
}

/// Subscribe cursor from a raw `threads.list` result: malformed
/// or negative heads clamp to 0, u64 heads past `i64::MAX`
/// saturate instead of replaying from the beginning.
fn head_seq_of(threads: &Value) -> i64 {
    threads.get("head_seq").map_or(0, |value| {
        value
            .as_i64()
            .or_else(|| value.as_u64().map(|n| i64::try_from(n).unwrap_or(i64::MAX)))
            .unwrap_or(0)
            .max(0)
    })
}

fn str_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// One wire `RepoIdentity`; blank words read as absent,
/// an identity naming nothing is no identity.
fn parse_repo_identity(value: Option<&Value>) -> Option<RepoIdentity> {
    let value = value.filter(|v| v.is_object())?;
    let word = |key: &str| {
        let word = str_field(value, key).trim();
        (!word.is_empty()).then(|| word.to_owned())
    };
    let identity = RepoIdentity {
        root_commit: word("root_commit"),
        root_commits: value
            .get("root_commits")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(Value::as_str)
                    .map(str::trim)
                    .filter(|root| !root.is_empty())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
        remote: word("remote"),
    };
    (identity.named() || !identity.root_commits.is_empty()).then_some(identity)
}

/// One `terminal.activity` notification (v1
/// `TerminalActivityNotification`): kind + outcome
/// fields only; a blank id or unknown kind drops.
fn parse_activity(params: &Value) -> Option<crate::terminal::In> {
    use crate::terminal::ActivityKind;
    let terminal_id = str_field(params, "terminal_id").trim().to_owned();
    if terminal_id.is_empty() {
        return None;
    }
    let exit_code = params
        .get("exit_code")
        .and_then(Value::as_i64)
        .and_then(|n| i32::try_from(n).ok());
    let count = |key: &str| params.get(key).and_then(Value::as_u64).unwrap_or_default();
    let kind = match str_field(params, "kind") {
        "output" => ActivityKind::Output {
            bytes: count("output_bytes"),
        },
        "command_finished" => ActivityKind::CommandFinished {
            exit_code,
            duration_ms: count("duration_ms"),
        },
        "exited" => ActivityKind::Exited { exit_code },
        _ => return None,
    };
    Some(crate::terminal::In::Activity { terminal_id, kind })
}

/// A `projects.scan_repos` answer for the checklist sheet
/// (v1 `ProjectsScanReposResult`): candidates keep daemon
/// order (`.` first, then by path); rows without a path
/// name no repository and drop.
fn parse_scan(value: &Value) -> Result<crate::projects::Scan, String> {
    let Some(rows) = value.get("candidates").and_then(Value::as_array) else {
        return Err("projects.scan_repos answered without candidates".to_owned());
    };
    let opt_field = |row: &Value, key: &str| {
        let text = str_field(row, key).trim();
        (!text.is_empty()).then(|| text.to_owned())
    };
    let mut candidates: Vec<crate::projects::Candidate> = rows
        .iter()
        .filter_map(|row| {
            let path = str_field(row, "path").trim();
            if path.is_empty() {
                return None;
            }
            let name = str_field(row, "name").trim();
            Some(crate::projects::Candidate {
                path: path.to_owned(),
                name: if name.is_empty() {
                    crate::projects::derive_name(path)
                } else {
                    name.to_owned()
                },
                branch: opt_field(row, "branch"),
                detached: row
                    .get("detached")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                submodule_of: opt_field(row, "submodule_of"),
                added: row.get("added").and_then(Value::as_bool).unwrap_or(false),
            })
        })
        .collect();
    let order = crate::projects::order_members(
        &candidates
            .iter()
            .map(|c| c.path.clone())
            .collect::<Vec<_>>(),
    );
    candidates.sort_by_key(|c| {
        order
            .iter()
            .position(|path| path == &c.path)
            .unwrap_or(usize::MAX)
    });
    Ok(crate::projects::Scan {
        path: str_field(value, "path").to_owned(),
        name: str_field(value, "name").to_owned(),
        candidates,
        existing_project_id: opt_field(value, "existing_project_id"),
    })
}

/// A `projects.clone.list` answer (v1 `ProjectClone[]`):
/// daemon order kept; rows without an id name no clone
/// and drop, an unknown status reads as still cloning
/// (never faked done/failed).
fn parse_clones(value: &Value) -> Result<Vec<crate::projects::CloneRow>, String> {
    use crate::projects::{CloneProgress, CloneRow, CloneStatus};
    let Some(rows) = value.get("clones").and_then(Value::as_array) else {
        return Err("projects.clone.list answered without clones".to_owned());
    };
    Ok(rows
        .iter()
        .filter_map(|row| {
            let id = str_field(row, "id").trim();
            if id.is_empty() {
                return None;
            }
            let progress = row.get("progress").and_then(|p| {
                p.is_object().then(|| CloneProgress {
                    phase: str_field(p, "phase").to_owned(),
                    percent: p.get("percent").and_then(Value::as_i64).unwrap_or(0),
                    bytes_done: p.get("bytes_done").and_then(Value::as_u64),
                    bytes_per_sec: p.get("bytes_per_sec").and_then(Value::as_u64),
                })
            });
            let problem = row.get("problem").and_then(|p| {
                ["hint", "title"]
                    .iter()
                    .map(|key| str_field(p, key).trim())
                    .find(|text| !text.is_empty())
                    .map(str::to_owned)
            });
            Some(CloneRow {
                id: id.to_owned(),
                name: str_field(row, "name").to_owned(),
                path: str_field(row, "path").to_owned(),
                shallow: row.get("shallow").and_then(Value::as_bool).unwrap_or(false),
                status: match str_field(row, "status") {
                    "failed" => CloneStatus::Failed,
                    "done" => CloneStatus::Done,
                    _ => CloneStatus::Cloning,
                },
                progress,
                problem,
            })
        })
        .collect())
}

/// The RPC a palette call becomes (v1 shapes).
fn palette_call_rpc(call: &PaletteCall) -> (&'static str, Value) {
    match call {
        PaletteCall::Settle { thread_id } => (
            "threads.update",
            json!({ "thread_id": thread_id, "settle": true }),
        ),
        PaletteCall::Snooze {
            thread_id,
            until,
            client_now,
        } => (
            "threads.update",
            match until {
                // v1 `snoozePatch`: a timed choice
                // carries the client's clock reading
                // so the daemon can shift the
                // deadline by the clock difference.
                Some(until) => match client_now {
                    Some(now) => json!({
                        "thread_id": thread_id,
                        "snoozed_until": until,
                        "snooze_client_now": now,
                    }),
                    None => json!({ "thread_id": thread_id, "snoozed_until": until }),
                },
                None => json!({ "thread_id": thread_id, "snooze_indefinitely": true }),
            },
        ),
        PaletteCall::Wake { thread_id } => (
            "threads.update",
            json!({
                "thread_id": thread_id,
                "snoozed_until": Value::Null,
                "snooze_indefinitely": false,
            }),
        ),
        PaletteCall::Archive { thread_id } => {
            ("threads.archive", json!({ "thread_id": thread_id }))
        }
        PaletteCall::Rename {
            thread_id, title, ..
        } => (
            "threads.update",
            json!({ "thread_id": thread_id, "title": title }),
        ),
        PaletteCall::Tags {
            thread_id, tags, ..
        } => (
            "threads.update",
            json!({ "thread_id": thread_id, "tags": tags }),
        ),
        PaletteCall::Pin {
            thread_id, pinned, ..
        } => (
            "threads.update",
            json!({ "thread_id": thread_id, "pinned": pinned }),
        ),
        PaletteCall::KeepOutOfOlder {
            thread_id, keep, ..
        } => (
            "threads.update",
            json!({ "thread_id": thread_id, "keep_out_of_older": keep }),
        ),
        PaletteCall::Reopen { thread_id } => (
            "threads.update",
            json!({ "thread_id": thread_id, "move_out_of_older": true }),
        ),
        PaletteCall::RenameProject {
            project_id, name, ..
        } => (
            "projects.update",
            json!({ "project_id": project_id, "name": name }),
        ),
        PaletteCall::RemoveProject { project_id, .. } => {
            ("projects.remove", json!({ "project_id": project_id }))
        }
        PaletteCall::CreateSpace { name, .. } => ("spaces.create", json!({ "name": name })),
        PaletteCall::ListSpaces => ("spaces.list", json!({})),
        PaletteCall::UpdateSpace {
            space_id,
            name,
            color,
        } => (
            "spaces.update",
            json!({ "space_id": space_id, "name": name, "color": color }),
        ),
        PaletteCall::DeleteSpace { space_id, .. } => {
            ("spaces.delete", json!({ "space_id": space_id }))
        }
        PaletteCall::ReorderSpaces { space_ids, .. } => {
            ("spaces.reorder", json!({ "space_ids": space_ids }))
        }
        // v1 `moveProjectToSpace`: `spaces.place` with the
        // project descriptor when the instance is known,
        // else `projects.update {space_id}`. Repo identity
        // is not carried by our project rows yet, so the
        // descriptor omits the optional `repo`/`repos`.
        PaletteCall::PlaceProject {
            project_id,
            group,
            machine_id: Some(machine_id),
            space_id,
            ..
        } => (
            "spaces.place",
            json!({
                "project": {
                    "machine_id": machine_id,
                    "project_id": project_id,
                    "kind": if *group { "group" } else { "single" },
                },
                "space_id": space_id,
            }),
        ),
        PaletteCall::PlaceProject {
            project_id,
            space_id,
            ..
        } => (
            "projects.update",
            json!({ "project_id": project_id, "space_id": space_id }),
        ),
        // v1 `SecretsWorkspace`: exactly one id rides.
        PaletteCall::SecretTarget {
            thread_id,
            project_id,
            env_key,
            file,
        } => (
            "secrets.target",
            secret_params(thread_id, project_id, env_key, file, None),
        ),
        PaletteCall::SecretCatchTarget {
            thread_id,
            project_id,
            env_key,
            file,
        } => (
            "secrets.target",
            secret_params(thread_id, project_id, env_key, file, None),
        ),
        PaletteCall::SecretStore {
            thread_id,
            project_id,
            env_key,
            value,
            file,
            add_to_gitignore,
        } => {
            // v1 `SecretsStoreParams`: the add shape
            // plus `add_to_gitignore`.
            let mut params = secret_params(thread_id, project_id, env_key, file, Some(&value.0));
            params["add_to_gitignore"] = json!(add_to_gitignore);
            ("secrets.store", params)
        }
        PaletteCall::SecretAdd {
            thread_id,
            project_id,
            env_key,
            value,
            file,
        } => (
            "secrets.add",
            secret_params(thread_id, project_id, env_key, file, Some(&value.0)),
        ),
    }
}

/// `secrets.target`/`secrets.add` params (v1
/// `SecretsTargetParams`/`SecretsAddParams`).
fn secret_params(
    thread_id: &Option<String>,
    project_id: &Option<String>,
    env_key: &str,
    file: &str,
    value: Option<&str>,
) -> Value {
    let mut params = json!({ "env_key": env_key, "file": file });
    if let Some(thread_id) = thread_id {
        params["thread_id"] = json!(thread_id);
    }
    if let Some(project_id) = project_id {
        params["project_id"] = json!(project_id);
    }
    if let Some(value) = value {
        params["value"] = json!(value);
    }
    params
}

/// One space row; blank id/name names no space.
fn parse_space(value: &Value) -> Option<Space> {
    let id = str_field(value, "id").trim();
    let name = str_field(value, "name").trim();
    if id.is_empty() || name.is_empty() {
        return None;
    }
    let color = str_field(value, "color").trim();
    Some(Space {
        id: id.to_owned(),
        name: name.to_owned(),
        color: if color.is_empty() {
            "blue".to_owned()
        } else {
            color.to_owned()
        },
        is_default: value
            .get("is_default")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
}

/// Palette result fold: settle answers no spaces, create
/// answers the space (bare or wrapped), list answers
/// `{spaces: [...]}` sorted by daemon position when given.
fn parse_palette_result(call: &PaletteCall, value: &Value) -> Result<PaletteOutcome, String> {
    match call {
        PaletteCall::Settle { .. }
        | PaletteCall::Snooze { .. }
        | PaletteCall::Wake { .. }
        | PaletteCall::Archive { .. }
        | PaletteCall::Rename { .. }
        | PaletteCall::Tags { .. }
        | PaletteCall::Pin { .. }
        | PaletteCall::KeepOutOfOlder { .. }
        | PaletteCall::Reopen { .. }
        | PaletteCall::RenameProject { .. }
        | PaletteCall::RemoveProject { .. } => Ok(PaletteOutcome::default()),
        PaletteCall::CreateSpace { .. } | PaletteCall::UpdateSpace { .. } => {
            let space = parse_space(value)
                .or_else(|| value.get("space").and_then(parse_space))
                .ok_or_else(|| "spaces call answered without a space".to_owned())?;
            Ok(vec![space].into())
        }
        PaletteCall::DeleteSpace { .. } => {
            let moved_to = str_field(value, "moved_to").trim();
            if moved_to.is_empty() {
                return Err("spaces.delete answered without moved_to".to_owned());
            }
            Ok(PaletteOutcome {
                moved_to: Some(moved_to.to_owned()),
                ..PaletteOutcome::default()
            })
        }
        PaletteCall::SecretTarget { .. } | PaletteCall::SecretCatchTarget { .. } => {
            let file = str_field(value, "file").trim();
            if file.is_empty() {
                return Err("secrets.target answered without a file".to_owned());
            }
            let flag = |name: &str| value.get(name).and_then(Value::as_bool).unwrap_or(false);
            Ok(PaletteOutcome {
                secret_target: Some(SecretTarget {
                    file: file.to_owned(),
                    replaces: flag("replaces"),
                    ignored: flag("ignored"),
                    tracked: flag("tracked"),
                    exists: flag("exists"),
                }),
                ..PaletteOutcome::default()
            })
        }
        PaletteCall::SecretAdd { .. } => {
            let env_key = str_field(value, "env_key").trim();
            let file = str_field(value, "file").trim();
            if env_key.is_empty() || file.is_empty() {
                return Err("secrets.add answered without env_key/file".to_owned());
            }
            Ok(PaletteOutcome {
                secret_saved: Some((
                    env_key.to_owned(),
                    file.to_owned(),
                    value
                        .get("replaced")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                )),
                ..PaletteOutcome::default()
            })
        }
        PaletteCall::SecretStore { .. } => {
            let env_key = str_field(value, "env_key").trim();
            let file = str_field(value, "file").trim();
            if env_key.is_empty() || file.is_empty() {
                return Err("secrets.store answered without env_key/file".to_owned());
            }
            let flag = |name: &str| value.get(name).and_then(Value::as_bool).unwrap_or(false);
            Ok(PaletteOutcome {
                secret_stored: Some((
                    env_key.to_owned(),
                    file.to_owned(),
                    flag("replaced"),
                    flag("gitignore_updated"),
                )),
                ..PaletteOutcome::default()
            })
        }
        // `spaces.place` answers the whole list (adopted);
        // the `projects.update` fallback answers the
        // project, which carries no spaces list.
        PaletteCall::PlaceProject { .. } if value.get("spaces").is_none() => {
            Ok(PaletteOutcome::default())
        }
        PaletteCall::ListSpaces
        | PaletteCall::PlaceProject { .. }
        | PaletteCall::ReorderSpaces { .. } => {
            let rows = value
                .get("spaces")
                .and_then(Value::as_array)
                .ok_or_else(|| "spaces call answered without spaces".to_owned())?;
            let mut spaces: Vec<(i64, Space)> = rows
                .iter()
                .filter_map(|row| {
                    parse_space(row).map(|space| {
                        (
                            row.get("position").and_then(Value::as_i64).unwrap_or(0),
                            space,
                        )
                    })
                })
                .collect();
            spaces.sort_by_key(|(position, _)| *position);
            Ok(spaces
                .into_iter()
                .map(|(_, space)| space)
                .collect::<Vec<_>>()
                .into())
        }
    }
}

/// Unix seconds now (0 before the epoch, never panics).
#[must_use]
pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

/// RFC3339 UTC stamp for a unix second (snooze deadlines,
/// #1490; civil-from-days, no chrono dependency).
#[must_use]
pub fn rfc3339_utc(unix: i64) -> String {
    let days = unix.div_euclid(86_400);
    let secs = unix.rem_euclid(86_400);
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    )
}

/// True when an RFC3339 stamp is still ahead of now.
/// Same-format UTC stamps compare lexically; an offset
/// stamp is taken at face value (daemon writes UTC).
fn is_future_rfc3339(stamp: &str) -> bool {
    let stamp = stamp.trim();
    !stamp.is_empty() && stamp > rfc3339_utc(now_unix()).as_str()
}

/// Live signals from a `threads.list` result's
/// `activity` summaries (v1 `activityMaps` over
/// `ThreadActivitySummary`): a summary naming no
/// thread, or neither a state nor a waiting
/// request, carries nothing and drops; unknown
/// state/kind words read as absent, as an older
/// daemon's missing fields do.
fn parse_signals(threads: &Value) -> Vec<(String, crate::projects::Signals)> {
    use crate::projects::{ActivityState, Pending, PendingKind, Signals};
    let kind = |row: &Value, key: &str| match str_field(row, key).trim() {
        "approval" => Some(PendingKind::Approval),
        "question" => Some(PendingKind::Question),
        _ => None,
    };
    threads
        .get("activity")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let id = str_field(row, "thread_id").trim();
                    if id.is_empty() {
                        return None;
                    }
                    let activity = match str_field(row, "state").trim() {
                        "working" => Some(ActivityState::Working),
                        "monitoring" => Some(ActivityState::Monitoring),
                        _ => None,
                    };
                    let pending = Pending {
                        own: kind(row, "pending_request"),
                        child: kind(row, "pending_child_request"),
                    };
                    let pending =
                        (pending.own.is_some() || pending.child.is_some()).then_some(pending);
                    (activity.is_some() || pending.is_some())
                        .then(|| (id.to_owned(), Signals { activity, pending }))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Decodes `projects.list` + `threads.list` results, skipping
/// rows that do not carry the fields the sidebar paints.
fn parse_lists(projects: &Value, threads: &Value) -> Lists {
    let projects = projects
        .get("projects")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| !str_field(row, "id").is_empty())
                .map(|row| ProjectRow {
                    checkout_machines: if str_field(row, "id") == FREE_CHAT_PROJECT_ID {
                        None
                    } else {
                        Some(Vec::new())
                    },
                    id: str_field(row, "id").to_owned(),
                    name: str_field(row, "name").to_owned(),
                    path: str_field(row, "path").to_owned(),
                    space_id: {
                        let space = str_field(row, "space_id").trim();
                        (!space.is_empty()).then(|| space.to_owned())
                    },
                    is_git: row.get("is_git").and_then(Value::as_bool).unwrap_or(false),
                    group: str_field(row, "kind").trim() == "group",
                    repo: parse_repo_identity(row.get("repo")),
                    repos: row
                        .get("repos")
                        .and_then(Value::as_array)
                        .map(|rows| {
                            rows.iter()
                                .filter_map(|repo| parse_repo_identity(Some(repo)))
                                .collect()
                        })
                        .unwrap_or_default(),
                    members: row
                        .get("members")
                        .and_then(Value::as_array)
                        .map_or(0, Vec::len),
                    member_missing: row.get("members").and_then(Value::as_array).is_some_and(
                        |members| {
                            members
                                .iter()
                                .any(|member| str_field(member, "status").trim() != "ok")
                        },
                    ),
                })
                .collect()
        })
        .unwrap_or_default();
    let thread_rows = threads
        .get("threads")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| !str_field(row, "id").is_empty())
                .map(|row| ThreadRow {
                    id: str_field(row, "id").to_owned(),
                    project_id: str_field(row, "project_id").to_owned(),
                    title: str_field(row, "title").to_owned(),
                    pinned: row.get("pinned").and_then(Value::as_bool).unwrap_or(false),
                    failed: str_field(row, "status").trim() == "failed",
                    pending: str_field(row, "status").trim() == "awaiting-approval",
                    running: str_field(row, "status").trim() == "running",
                    settled: !str_field(row, "older_at").trim().is_empty(),
                    snoozed: row
                        .get("snoozed_indefinitely")
                        .and_then(Value::as_bool)
                        .unwrap_or(false)
                        || is_future_rfc3339(str_field(row, "snoozed_until")),
                    snoozed_until: {
                        let until = str_field(row, "snoozed_until").trim();
                        (!until.is_empty()).then(|| until.to_owned())
                    },
                    snoozed_indefinitely: row
                        .get("snoozed_indefinitely")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    snooze_woke_at: {
                        let woke = str_field(row, "snooze_woke_at").trim();
                        (!woke.is_empty()).then(|| woke.to_owned())
                    },
                    cwd: str_field(row, "cwd").to_owned(),
                    model: str_field(row, "model").to_owned(),
                    archived: str_field(row, "status").trim() == "archived",
                    child: row.get("subagent").is_some_and(|v| !v.is_null())
                        || row.get("delegation").is_some_and(|v| !v.is_null()),
                    parent_thread_id: {
                        let parent = str_field(row, "parent_thread_id").trim();
                        (!parent.is_empty()).then(|| parent.to_owned())
                    },
                    delegation: row.get("delegation").is_some_and(|v| !v.is_null()),
                    delegation_task_id: row
                        .get("delegation")
                        .and_then(|info| info.get("task_id"))
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|task| !task.is_empty())
                        .map(str::to_owned),
                    subagent: row.get("subagent").is_some_and(|v| !v.is_null()),
                    // No wire machine_id in v1 Thread; the
                    // federation merge tags it client-side.
                    machine_id: None,
                    own_project_id: None,
                    own_project_name: None,
                    machine_offline: false,
                    last_seen_at: None,
                    origin: row.get("origin").and_then(|origin| {
                        let machine = str_field(origin, "machine_id").trim();
                        let thread = str_field(origin, "thread_id").trim();
                        (!machine.is_empty() && !thread.is_empty()).then(|| ThreadOrigin {
                            machine_id: machine.to_owned(),
                            thread_id: thread.to_owned(),
                        })
                    }),
                    worktree_branch: row
                        .get("worktree")
                        .and_then(|w| w.get("branch"))
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|branch| !branch.is_empty())
                        .map(str::to_owned),
                    // Presence is the signal: a recorded
                    // worktree with no path still groups
                    // (by `cwd`), so keep `Some("")`.
                    worktree_path: row.get("worktree").filter(|w| w.is_object()).map(|w| {
                        w.get("path")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .trim()
                            .to_owned()
                    }),
                    updated_at: str_field(row, "updated_at").to_owned(),
                    provider_kind: row
                        .get("provider")
                        .and_then(|p| p.get("kind"))
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    provider_instance: row
                        .get("provider")
                        .and_then(|p| p.get("instance"))
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .trim()
                        .to_owned(),
                    interaction_mode: str_field(row, "interaction_mode").to_owned(),
                    problem: ThreadProblem::from_wire(str_field(row, "problem")),
                    comparison_group_id: {
                        let group = str_field(row, "comparison_group_id").trim();
                        (!group.is_empty()).then(|| group.to_owned())
                    },
                    created_at: str_field(row, "created_at").to_owned(),
                    // v1 `childStartedAt`: the delegation
                    // clock wins, then the subagent clock,
                    // then creation.
                    child_started_at: {
                        let stamp = |key: &str| {
                            row.get(key)
                                .map(|info| str_field(info, "started_at").trim())
                                .filter(|at| !at.is_empty())
                        };
                        stamp("delegation")
                            .or_else(|| stamp("subagent"))
                            .unwrap_or_else(|| str_field(row, "created_at").trim())
                            .to_owned()
                    },
                    // v1 `rowPhase`: the subagent word
                    // wins over the delegation's.
                    child_status: {
                        let word = |key: &str| {
                            row.get(key)
                                .filter(|info| !info.is_null())
                                .map(|info| str_field(info, "status").trim().to_owned())
                        };
                        word("subagent")
                            .or_else(|| word("delegation"))
                            .unwrap_or_default()
                    },
                    // v1 `childClock`: a subagent record
                    // owns the settle stamp outright (no
                    // delegation fallback), else the
                    // delegation's.
                    child_completed_at: {
                        let stamp = |key: &str| {
                            row.get(key)
                                .filter(|info| !info.is_null())
                                .map(|info| str_field(info, "completed_at").trim().to_owned())
                        };
                        stamp("subagent")
                            .or_else(|| stamp("delegation"))
                            .unwrap_or_default()
                    },
                    // Wire `inbound` is an info object, not
                    // a bool (v1 `isInboundThread`: presence).
                    inbound: row.get("inbound").is_some_and(|v| !v.is_null()),
                    last_seq: row.get("last_seq").and_then(Value::as_i64).unwrap_or(0),
                    group_members: row
                        .get("members")
                        .and_then(Value::as_array)
                        .is_some_and(|members| !members.is_empty()),
                    recap: crate::protocol::TurnRecap::parse_thread(row),
                    next_turn_label: next_turn_label_of(row),
                    coordinator_project_id: {
                        let coord = str_field(row, "coordinator_project_id").trim();
                        (!coord.is_empty()).then(|| coord.to_owned())
                    },
                    keep_out_of_older: row
                        .get("keep_out_of_older")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    older_at: str_field(row, "older_at").trim().to_owned(),
                    branch: {
                        let branch = str_field(row, "branch").trim();
                        (!branch.is_empty()).then(|| branch.to_owned())
                    },
                    tags: normalize_tags(
                        row.get("tags")
                            .and_then(Value::as_array)
                            .map(|tags| tags.iter().filter_map(Value::as_str).collect::<Vec<_>>())
                            .unwrap_or_default(),
                    ),
                })
                .collect()
        })
        .unwrap_or_default();
    let archived_projects = threads
        .get("archived")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| row.get("count").and_then(Value::as_u64).unwrap_or(0) > 0)
                .map(|row| str_field(row, "project_id").to_owned())
                .filter(|id| !id.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let signals = parse_signals(threads);
    Lists {
        projects,
        threads: thread_rows,
        signals,
        archived_projects,
        head_seq: head_seq_of(threads),
        complete: threads
            .get("complete")
            .and_then(Value::as_bool)
            .unwrap_or(true),
        remote: Vec::new(),
        omitted: parse_omitted(threads),
        cursor: threads
            .get("head_seq")
            .is_some_and(|value| !value.is_null()),
        remote_records: Vec::new(),
    }
}

/// Settled threads per project a bounded `threads.list`
/// left out (v1 `omittedMap`): blank ids and zero
/// counts carry nothing and drop.
fn parse_omitted(threads: &Value) -> Vec<(String, u64)> {
    threads
        .get("omitted")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let id = str_field(row, "project_id").trim();
                    let count = row.get("count").and_then(Value::as_u64).unwrap_or(0);
                    (!id.is_empty() && count > 0).then(|| (id.to_owned(), count))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Settled threads per project on the first load (v1
/// `FIRST_LIST_SETTLED_LIMIT`).
const FIRST_LIST_SETTLED_LIMIT: u64 = 25;
/// Older settled threads one Show more fetches (v1
/// `MORE_THREADS_PAGE`).
const MORE_THREADS_PAGE: u64 = 50;

/// What one `threads.list` read asked, so its answer
/// folds the v1 way (`applyThreadList`): a full list
/// replaces, `since_seq` holds changed rows only, a
/// page adds one project's older settled rows.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ListRequest {
    Full,
    Since,
    Page { project_id: String, offset: u64 },
}

/// The local thread list as the daemon's cursor sees
/// it (v1 `ThreadListState`, `threadListCursor.ts`):
/// the first load is bounded, refreshes merge changed
/// rows, Show more pages older settled rows in. Held
/// per connection; a reconnect starts over, as v1's
/// `listOwner` reset does.
#[derive(Debug, Clone, Default)]
struct ThreadListState {
    threads: Vec<ThreadRow>,
    /// Subagent/delegated children (v1 nav `children`):
    /// `threads.list` leaves them out, so they load per
    /// parent (`loadChildren`) and follow live events;
    /// list reads never replace them.
    children: Vec<ThreadRow>,
    signals: Vec<(String, crate::projects::Signals)>,
    /// Cursor for the next `since_seq` read; `None`
    /// when the daemon has no list cursors.
    head_seq: Option<i64>,
    omitted: Vec<(String, u64)>,
    /// Settled rows per project already paged in, the
    /// next page's `settled_offset`.
    loaded_settled: HashMap<String, u64>,
}

/// Settled for the daemon's `settled_limit` count
/// (v1 `isSettled`): not pinned, not running or
/// waiting, no activity summary.
fn list_settled(row: &ThreadRow, signals: &[(String, crate::projects::Signals)]) -> bool {
    !row.pinned && !row.running && !row.pending && !signals.iter().any(|(id, _)| id == &row.id)
}

/// Replace or add changed rows in place (v1
/// `mergeRows`): archived rows leave a list that
/// hides them, new rows go first.
fn merge_list_rows(previous: Vec<ThreadRow>, changed: Vec<ThreadRow>) -> Vec<ThreadRow> {
    if changed.is_empty() {
        return previous;
    }
    let order: Vec<String> = changed.iter().map(|row| row.id.clone()).collect();
    let mut incoming: HashMap<String, ThreadRow> = changed
        .into_iter()
        .map(|row| (row.id.clone(), row))
        .collect();
    let mut kept = Vec::with_capacity(previous.len());
    for row in previous {
        match incoming.remove(&row.id) {
            Some(next) => {
                if !next.archived {
                    kept.push(next);
                }
            }
            None => kept.push(row),
        }
    }
    // New rows first, in the order the daemon named
    // them (the map above only replaced in place).
    let mut added: Vec<ThreadRow> = order
        .iter()
        .filter_map(|id| incoming.remove(id))
        .filter(|row| !row.archived)
        .collect();
    added.extend(kept);
    added
}

/// Every thread in `ids` gets the returned summary
/// or none; the others keep theirs (v1
/// `mergeActivity`). A page clears nothing it did
/// not name a summary for (`clear_missing` false).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn merge_list_signals(
    previous: Vec<(String, crate::projects::Signals)>,
    ids: &[String],
    summaries: Vec<(String, crate::projects::Signals)>,
    clear_missing: bool,
) -> Vec<(String, crate::projects::Signals)> {
    let replaced: HashSet<&str> = if clear_missing {
        ids.iter().map(String::as_str).collect()
    } else {
        summaries.iter().map(|(id, _)| id.as_str()).collect()
    };
    let mut next: Vec<(String, crate::projects::Signals)> = previous
        .into_iter()
        .filter(|(id, _)| !replaced.contains(id.as_str()))
        .collect();
    next.extend(summaries);
    next
}

impl ThreadListState {
    /// Fold one `threads.list` answer in (v1
    /// `applyThreadList`). `answer` is the parsed
    /// result; only its thread/signal/omitted/head
    /// fields fold here.
    fn apply(&mut self, request: &ListRequest, answer: &Lists) {
        // A full list: the first load, a daemon
        // without cursors, or a reconnect.
        if !answer.cursor || *request == ListRequest::Full {
            self.threads = answer.threads.clone();
            self.signals = answer.signals.clone();
            if answer.cursor {
                self.head_seq = Some(answer.head_seq);
                self.omitted = answer.omitted.clone();
                self.loaded_settled.clear();
                for row in &self.threads {
                    if list_settled(row, &self.signals) {
                        *self
                            .loaded_settled
                            .entry(row.project_id.clone())
                            .or_default() += 1;
                    }
                }
            } else {
                self.head_seq = None;
                self.omitted.clear();
                self.loaded_settled.clear();
            }
            return;
        }
        match request {
            // Full lists returned above.
            ListRequest::Full => {}
            // An older page of one project: add its
            // rows; the cursor stays (rows outside
            // the page may have changed).
            ListRequest::Page { project_id, offset } => {
                self.threads =
                    merge_list_rows(std::mem::take(&mut self.threads), answer.threads.clone());
                let left = answer
                    .omitted
                    .iter()
                    .find(|(id, _)| id == project_id)
                    .map_or(0, |(_, count)| *count);
                self.omitted.retain(|(id, _)| id != project_id);
                if left > 0 {
                    self.omitted.push((project_id.clone(), left));
                }
                self.signals = merge_list_signals(
                    std::mem::take(&mut self.signals),
                    &[],
                    answer.signals.clone(),
                    false,
                );
                let paged = answer
                    .threads
                    .iter()
                    .filter(|row| list_settled(row, &self.signals))
                    .count() as u64;
                self.loaded_settled
                    .insert(project_id.clone(), offset + paged);
            }
            // Changed rows since the cursor.
            ListRequest::Since => {
                let mut changed_ids: Vec<String> =
                    answer.threads.iter().map(|row| row.id.clone()).collect();
                for (id, _) in &answer.signals {
                    if !changed_ids.contains(id) {
                        changed_ids.push(id.clone());
                    }
                }
                self.threads =
                    merge_list_rows(std::mem::take(&mut self.threads), answer.threads.clone());
                self.signals = merge_list_signals(
                    std::mem::take(&mut self.signals),
                    &changed_ids,
                    answer.signals.clone(),
                    true,
                );
                self.head_seq = Some(self.head_seq.unwrap_or(0).max(answer.head_seq));
            }
        }
    }
}

impl ThreadListState {
    /// Fold one parent's loaded children in (v1
    /// `loadChildren`): only child rows (subagent or
    /// delegated, v1 `isChildThread`) that are not
    /// archived land, a row the events already moved
    /// past (`last_seq`) is never wound back, and
    /// absence removes nothing. Returns whether the
    /// sidebar state changed (v1 posts only then).
    fn fold_children(&mut self, rows: Vec<ThreadRow>) -> bool {
        fold_child_rows(&mut self.children, rows)
    }

    /// Fold one live child event in (v1 `upsertThread`
    /// child branch): an archived child leaves the map,
    /// any other child row replaces its held copy. A
    /// parentless child names no sidebar branch (a
    /// remote-origin child nests through the merge).
    fn upsert_child(&mut self, row: ThreadRow) -> bool {
        if row.parent_thread_id.is_none() {
            return false;
        }
        if row.archived {
            let held = self.children.len();
            self.children.retain(|child| child.id != row.id);
            return self.children.len() != held;
        }
        self.fold_children(vec![row])
    }
}

/// Fold loaded child rows into a held set (v1
/// `loadChildren` local, `RemoteChildStore.put`
/// remote): only child rows (subagent or delegated,
/// v1 `isChildThread`) that are not archived land, a
/// row the events already moved past (`last_seq`) is
/// never wound back, and absence removes nothing.
/// Returns whether the sidebar state changed (v1
/// posts only then).
fn fold_child_rows(held: &mut Vec<ThreadRow>, rows: Vec<ThreadRow>) -> bool {
    let mut changed = false;
    for row in rows {
        if !row.child || row.archived || row.inbound {
            continue;
        }
        match held.iter_mut().find(|held| held.id == row.id) {
            Some(held) => {
                if held.last_seq <= row.last_seq && *held != row {
                    *held = row;
                    changed = true;
                }
            }
            None => {
                held.push(row);
                changed = true;
            }
        }
    }
    changed
}

/// Fold one machine's loaded/event child rows in (v1
/// `RemoteChildStore.put`): a child names its parent
/// or it names no branch, an archived row removes
/// and tombstones, a tombstoned id stays out however
/// late its copy arrives.
fn remote_children_put(cached: &mut crate::merged::MachineLists, rows: Vec<ThreadRow>) -> bool {
    let mut changed = false;
    let mut live = Vec::new();
    for row in rows {
        if !row.child || row.inbound || row.parent_thread_id.is_none() {
            continue;
        }
        if row.archived {
            changed |= remote_child_remove(cached, &row.id);
        } else if !cached.archived_children.contains(&row.id) {
            live.push(row);
        }
    }
    changed | fold_child_rows(&mut cached.children, live)
}

/// A child archived on its machine (v1 store
/// `remove`): tombstoned even when no copy was held,
/// so a late update cannot bring it back. Returns
/// whether a held row left (v1 notifies only then).
fn remote_child_remove(cached: &mut crate::merged::MachineLists, id: &str) -> bool {
    if !cached.archived_children.iter().any(|held| held == id) {
        cached.archived_children.push(id.to_owned());
    }
    let held = cached.children.len();
    cached.children.retain(|child| child.id != id);
    cached.children.len() != held
}

/// Parents whose children a list answer says to load
/// (v1 `applyActivity`): a summary with agents or
/// delegated children at work. Delegated children are
/// no runtime tasks of their parent, so they count in
/// `active_children`, not `active_agents`.
fn child_parents_of(threads: &Value) -> Vec<String> {
    activity_parents_of(threads, false)
}

/// Parents with delegated children at work (v1
/// `applyActivity` delegations ensure): their
/// records say whether a child on another machine
/// really still works.
fn record_parents_of(threads: &Value) -> Vec<String> {
    activity_parents_of(threads, true)
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn activity_parents_of(threads: &Value, children_only: bool) -> Vec<String> {
    threads
        .get("activity")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| {
                    (!children_only
                        && row
                            .get("active_agents")
                            .and_then(Value::as_u64)
                            .unwrap_or(0)
                            > 0)
                        || row
                            .get("active_children")
                            .and_then(Value::as_u64)
                            .unwrap_or(0)
                            > 0
                })
                .map(|row| str_field(row, "thread_id").trim().to_owned())
                .filter(|id| !id.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// The parent whose children an agent runtime task
/// starting or finishing names (v1 `handleLiveEvent`:
/// `runtime_task_started`/`runtime_task_completed`
/// with `task.kind === 'agent'` load children; an
/// update in between does not).
fn agent_task_parent(event: &Value) -> Option<String> {
    if !matches!(
        str_field(event, "kind"),
        "runtime_task_started" | "runtime_task_completed"
    ) || event.pointer("/task/kind").and_then(Value::as_str) != Some("agent")
    {
        return None;
    }
    let parent = str_field(event, "thread_id").trim();
    (!parent.is_empty()).then(|| parent.to_owned())
}

/// The same trigger on another machine (v1
/// `remoteLive.ts` `onEvent`): only a task starting
/// loads children there; finishing only re-reads
/// that machine's lists, unlike the local daemon.
fn remote_agent_task_parent(event: &Value) -> Option<String> {
    (str_field(event, "kind") == "runtime_task_started")
        .then(|| agent_task_parent(event))
        .flatten()
}

/// Other machines whose lists the merged view wants,
/// member order, with whether each is readable now
/// (online, unpaused, paired). The local machine's
/// lists are the primary's, never re-read (v1 hub:
/// the set never reads lists the app already has).
/// Network off wants nobody, so caches drop.
fn wanted_machines(status: &NetworkStatus) -> Vec<(String, bool)> {
    if !status.enabled {
        return Vec::new();
    }
    status
        .machines
        .iter()
        .filter(|member| !member.local)
        .map(|member| {
            (
                member.id.clone(),
                member.online && !member.paused && member.status != "Unpaired",
            )
        })
        .collect()
}

/// Wall clock ms, for a cached copy's last-seen stamp.
fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

/// Event kinds that change the sidebar lists; events naming
/// the open thread also refetch its transcript (fold).
fn refreshes_lists(kind: &str) -> bool {
    matches!(
        kind,
        "thread_created"
            | "thread_updated"
            | "thread_deleted"
            | "project_created"
            | "project_updated"
            | "project_deleted"
            | "projects_changed"
    )
}

/// Event kinds that move the live activity/pending
/// summaries without naming a whole thread (v1
/// `handleLiveEvent`/`remoteLive.ts` `onEvent` ->
/// `scheduleActivity`/`scheduleRead`): a request
/// raised or answered anywhere (a delegated agent's
/// included) and every runtime-task change re-read
/// the summaries after [`ACTIVITY_DEBOUNCE`], and
/// an archive schedules the read that confirms the
/// Archived count. V1 also schedules on unarchive;
/// here `thread_updated` already re-reads the
/// lists, signals included, so it needs no twin.
fn schedules_activity(kind: &str) -> bool {
    matches!(
        kind,
        "approval_requested"
            | "user_input_requested"
            | "approval_resolved"
            | "runtime_task_started"
            | "runtime_task_updated"
            | "runtime_task_completed"
            | "thread_archived"
    )
}

/// Fold one `thread_archived` into a held list at
/// once (v1 `thread_archived` in `live.ts`/
/// `remoteLive.ts`): the row leaves and its busy/
/// needs-attention signals clear, not one debounced
/// re-read later. Returns whether anything changed,
/// so the caller posts only then (v1 publishes the
/// cleared maps only when the row had any).
fn fold_archived(
    threads: &mut Vec<ThreadRow>,
    signals: &mut Vec<(String, crate::projects::Signals)>,
    thread_id: &str,
) -> bool {
    let rows = threads.len();
    threads.retain(|row| row.id != thread_id);
    let had = signals.len();
    signals.retain(|(id, _)| id != thread_id);
    threads.len() != rows || signals.len() != had
}

/// The deadline wake one live thread event carries
/// (v1 `upsertThread` → `noteSnoozeWake`): only
/// `thread_created`/`thread_updated` name a whole
/// thread, and an inbound record or a child
/// (subagent/delegated, v1 `isChildThread`) returns
/// before the wake is noted, so neither reminds here.
/// Returns `(thread_id, title, woke_at)`.
fn snooze_wake_of(event: &Value) -> Option<(String, String, String)> {
    if !matches!(
        str_field(event, "kind"),
        "thread_created" | "thread_updated"
    ) {
        return None;
    }
    let thread = event.get("thread")?;
    let present = |key: &str| thread.get(key).is_some_and(|v| !v.is_null());
    if present("inbound") || present("subagent") || present("delegation") {
        return None;
    }
    let id = str_field(thread, "id").trim();
    let woke = str_field(thread, "snooze_woke_at").trim();
    if id.is_empty() || woke.is_empty() {
        return None;
    }
    Some((
        id.to_owned(),
        str_field(thread, "title").to_owned(),
        woke.to_owned(),
    ))
}

/// The thread a remote `turn_completed` finished
/// (v1 `remoteLive.ts`): only a completed, non-quiet
/// end marks unread; an interrupted/failed stop or a
/// quiet scheduled check leaves no mark. The row
/// lookup (known, top-level, not the open thread)
/// stays with the UI, which owns the merged lists.
fn remote_finished_of(event: &Value) -> Option<String> {
    if str_field(event, "kind") != "turn_completed"
        || str_field(event, "stop_reason") != "completed"
        || event.get("quiet").and_then(Value::as_bool) == Some(true)
    {
        return None;
    }
    let id = str_field(event, "thread_id").trim();
    (!id.is_empty()).then(|| id.to_owned())
}

/// Whether a remote event belongs to an idle
/// compaction and passes silently (v1
/// `IdleCompactionTurns`, one follower for every
/// other machine): the start is remembered (capped
/// at 64, oldest dropped), its end is consumed and
/// marks nothing unread.
fn idle_compaction_silent(turns: &mut Vec<String>, event: &Value) -> bool {
    let turn_id = str_field(event, "turn_id");
    match str_field(event, "kind") {
        "idle_compaction_started" => {
            if !turn_id.is_empty() && !turns.iter().any(|t| t == turn_id) {
                turns.push(turn_id.to_owned());
                if turns.len() > 64 {
                    turns.remove(0);
                }
            }
            true
        }
        "turn_completed" | "turn_failed" if !turn_id.is_empty() => {
            let before = turns.len();
            turns.retain(|t| t != turn_id);
            turns.len() != before
        }
        _ => false,
    }
}

fn str_list(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .filter(|v| !v.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn opt_str(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty())
        .map(str::to_owned)
}

/// Decodes a `providers.list` result, skipping rows without a
/// kind (they name no harness a send could target).
fn parse_providers(result: &Value) -> Vec<ProviderRow> {
    result
        .get("providers")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| !str_field(row, "kind").is_empty())
                .map(|row| ProviderRow {
                    kind: str_field(row, "kind").to_owned(),
                    display_name: {
                        // A blank catalog name never titles
                        // a row (v1 592600c).
                        let name = str_field(row, "display_name").trim();
                        if name.is_empty() {
                            str_field(row, "kind").to_owned()
                        } else {
                            name.to_owned()
                        }
                    },
                    available: row
                        .get("available")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    unavailable_reason: opt_str(row, "unavailable_reason"),
                    version: opt_str(row, "version"),
                    binary_path: opt_str(row, "binary_path"),
                    supported_efforts: str_list(row, "supported_efforts"),
                    models: row
                        .get("models")
                        .and_then(Value::as_array)
                        .map(|models| {
                            models
                                .iter()
                                .filter(|m| !str_field(m, "id").is_empty())
                                .map(|m| ModelRow {
                                    id: str_field(m, "id").to_owned(),
                                    display_name: {
                                        let name = str_field(m, "display_name").trim();
                                        if name.is_empty() {
                                            str_field(m, "id").to_owned()
                                        } else {
                                            name.to_owned()
                                        }
                                    },
                                    description: str_field(m, "description").to_owned(),
                                    provider: opt_str(m, "provider"),
                                    efforts: str_list(m, "efforts"),
                                    default_effort: opt_str(m, "default_effort"),
                                    is_default: m
                                        .get("is_default")
                                        .and_then(Value::as_bool)
                                        .unwrap_or(false),
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                    instances: str_list(row, "instances"),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `UserMessage` parts: attachments first (chip order), then
/// the text part when there is text (v1 composer order).
fn message_parts(req: &SendRequest) -> Value {
    let mut parts: Vec<Value> = req
        .attachments
        .iter()
        .map(|a| {
            json!({
                "type": "attachment",
                "asset_id": a.asset_id,
                "name": a.name,
                "media_type": a.media_type,
                "size": a.size,
            })
        })
        .collect();
    if !req.structured_parts.is_empty() {
        parts.extend(req.structured_parts.iter().cloned());
    } else if !req.text.is_empty() {
        parts.push(json!({ "type": "text", "text": req.text }));
    }
    json!({ "parts": parts })
}

/// The RPC a send becomes: method + params, v1 shapes
/// (`ThreadsSendParams` / `ThreadsCreateParams` subsets;
/// unset optionals are omitted, never null).
fn send_call(req: &SendRequest) -> (&'static str, Value) {
    let message = message_parts(req);
    if let Some(thread_id) = &req.thread_id {
        return match req.delivery {
            // v1 queue.add: the client id names the queued
            // follow-up; a repeat is the same row.
            Delivery::Queue => (
                "queue.add",
                json!({
                    "id": req.message_id,
                    "thread_id": thread_id,
                    "message": message,
                }),
            ),
            Delivery::Steer => {
                let mut params = json!({
                    "id": req.message_id,
                    "thread_id": thread_id,
                    "message": message,
                });
                if let Some(turn_id) = &req.expected_turn_id
                    && let Some(object) = params.as_object_mut()
                {
                    object.insert("expected_turn_id".into(), json!(turn_id));
                }
                ("threads.steer", params)
            }
            // message_id idempotency: a repeat send is
            // answered from the first delivery (v1).
            Delivery::Send | Delivery::Resend => {
                let mut params = json!({
                    "thread_id": thread_id,
                    "message": message,
                });
                // v1 `resend` names no message id.
                if req.delivery == Delivery::Send
                    && let Some(object) = params.as_object_mut()
                {
                    object.insert("message_id".into(), json!(req.message_id));
                }
                if let Some(mode) = &req.interaction_mode
                    && let Some(object) = params.as_object_mut()
                {
                    object.insert("interaction_mode".into(), json!(mode));
                }
                if !req.pal_mentions.is_empty()
                    && let Some(object) = params.as_object_mut()
                {
                    object.insert(
                        "pal_mentions".into(),
                        Value::Array(req.pal_mentions.iter().map(|m| m.json()).collect()),
                    );
                }
                ("threads.send", params)
            }
        };
    }
    let mut params = json!({
        "provider": {
            "kind": req.provider_kind,
            "instance": req.provider_instance,
        },
        "message": message,
        "message_id": req.message_id,
    });
    if let Some(object) = params.as_object_mut() {
        if let Some(project_id) = &req.project_id {
            object.insert("project_id".into(), json!(project_id));
        }
        if let Some(model) = &req.model {
            object.insert("model".into(), json!(model));
        }
        if let Some(effort) = &req.effort {
            object.insert("effort".into(), json!(effort));
        }
        if let Some(mode) = &req.permission_mode {
            object.insert("permission_mode".into(), json!(mode));
        }
        if let Some(mode) = &req.interaction_mode {
            object.insert("interaction_mode".into(), json!(mode));
        }
    }
    ("threads.create", params)
}

/// `threads.target.set` params (`ThreadTargetParams` subset):
/// blank model/effort words name nothing and are omitted,
/// never sent as empty selectors (v1 canonicalisation).
fn target_params(req: &TargetRequest) -> Value {
    let mut target = json!({
        "provider": {
            "kind": req.provider_kind.trim(),
            "instance": req.provider_instance.trim(),
        },
    });
    if let Some(object) = target.as_object_mut() {
        for (key, word) in [("model", &req.model), ("effort", &req.effort)] {
            if let Some(word) = word.as_deref().map(str::trim).filter(|w| !w.is_empty()) {
                object.insert(key.into(), json!(word));
            }
        }
    }
    json!({ "thread_id": req.thread_id, "target": target })
}

/// Decodes a `ThreadTargetState` result; blank words are
/// absent, not empty selectors to adopt or send back.
fn parse_target_state(result: &Value) -> TargetState {
    let target = result.get("target").unwrap_or(&Value::Null);
    let provider = target.get("provider").unwrap_or(&Value::Null);
    let word = |value: &Value, key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|w| !w.is_empty())
            .map(str::to_owned)
    };
    TargetState {
        provider_kind: word(provider, "kind").unwrap_or_default(),
        provider_instance: word(provider, "instance").unwrap_or_else(|| "default".to_owned()),
        model: word(target, "model"),
        effort: word(target, "effort"),
        effective_permission_mode: word(result, "effective_permission_mode"),
        pending_permission_mode: word(result, "pending_permission_mode"),
    }
}

// -------------------------------------------------------------------- loop

/// How a session ended.
enum End {
    /// UI asked to stop (or hung up).
    Shutdown,
    /// UI asked for an immediate reconnect.
    Reconnect,
    /// Credential rejected; wait for an explicit reconnect.
    Pairing,
    /// Transient failure; back off and retry.
    Retry(String),
}

fn emit(events: &Sender<Event>, waker: &rune::Waker, event: Event) -> bool {
    if events.send(event).is_err() {
        return false;
    }
    waker();
    true
}

fn run_loop(
    events: &Sender<Event>,
    commands: &Receiver<Command>,
    waker: &rune::Waker,
    fixed: Option<&Endpoint>,
) {
    let mut backoff = Backoff::default();
    // The shared negative cache (#479) outlives sessions:
    // a reconnect inside the window must not re-probe a
    // deleted/denied folder. Account scoping inside it
    // keeps a different daemon/account from inheriting
    // misses.
    let mut misses = Misses::default();
    let mut ever_connected = false;
    let mut open_thread: Option<String> = None;
    // Sends/uploads/refreshes queued while disconnected run
    // on the next session instead of being dropped.
    let mut pending: VecDeque<Command> = VecDeque::new();
    // Records of children on other machines outlive
    // a reconnect (v1 module store): known parents
    // re-read on the next connection.
    let mut records = RemoteRecordStore::default();
    loop {
        if !emit(
            events,
            waker,
            Event::Conn(if ever_connected {
                Conn::Reconnecting {
                    delay_ms: 0,
                    reason: None,
                }
            } else {
                Conn::Connecting
            }),
        ) {
            return;
        }
        match session(
            events,
            commands,
            waker,
            &mut misses,
            fixed,
            &mut ever_connected,
            &mut open_thread,
            &mut pending,
            &mut records,
        ) {
            End::Shutdown => return,
            End::Reconnect => backoff.reset(),
            End::Pairing => {
                if !emit(events, waker, Event::Conn(Conn::NeedsPairing)) {
                    return;
                }
                // Terminal until paired: only an explicit
                // reconnect (or shutdown) moves it on.
                match commands.recv() {
                    Ok(Command::Reconnect) => backoff.reset(),
                    Ok(Command::OpenThread(id)) => open_thread = Some(id),
                    Ok(other) => push_pending(&mut pending, other),
                    Err(_) => return,
                }
            }
            End::Retry(reason) => {
                let delay = backoff.next_delay(jitter_unit());
                let delay_ms = u64::try_from(delay.as_millis()).unwrap_or(u64::MAX);
                let conn = if ever_connected {
                    Conn::Reconnecting {
                        delay_ms,
                        reason: Some(reason),
                    }
                } else {
                    Conn::Unavailable { reason }
                };
                if !emit(events, waker, Event::Conn(conn)) {
                    return;
                }
                match commands.recv_timeout(delay) {
                    Ok(Command::Reconnect) => backoff.reset(),
                    Ok(Command::OpenThread(id)) => open_thread = Some(id),
                    Ok(other) => push_pending(&mut pending, other),
                    Err(RecvTimeoutError::Disconnected) => return,
                    Err(RecvTimeoutError::Timeout) => {}
                }
            }
        }
    }
}

type Socket = WebSocket<MaybeTlsStream<TcpStream>>;

/// Queue a command for the next session. A search fetch
/// supersedes a queued one of the same surface: the older
/// query could only settle stale.
fn push_pending(pending: &mut VecDeque<Command>, command: Command) {
    if let Command::Search(fetch) = &command {
        pending.retain(|queued| !matches!(queued, Command::Search(old) if old.same_kind(fetch)));
    }
    pending.push_back(command);
}

/// Whether a `providers.list` read bypasses the daemon's
/// catalog cache (`force_refresh`, v1 picker refresh).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refresh {
    Cached,
    Force,
}

/// Busy-waited RPC in flight (see [`Client::in_flight`]).
enum InFlight {
    Send,
    Target(String),
    Permission(String),
    Interaction(String),
    Interrupt(String),
    Respond(String),
}

/// Whether an `events.lagged` resyncs the
/// subscription `mine`: unnamed (older daemon)
/// resyncs all, a named one only its own, and a
/// name this socket no longer holds is gone (v1
/// client.ts).
fn lagged_resyncs(named: Option<&str>, mine: Option<&str>) -> bool {
    match named {
        None => true,
        Some(id) => mine == Some(id),
    }
}

/// The `subscription_id` an `events.subscribe`
/// answer carries, when it names one. Exact: v1
/// compares ids as-is, so no trimming here or in
/// the lagged decode below.
fn subscription_id_of(answer: &Value) -> Option<String> {
    answer
        .get("subscription_id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
}

/// The subscription an `events.lagged` names:
/// absent/null is unnamed (older daemon, resync
/// all); a string names that one exactly (empty
/// names a gone one, never all); any other JSON
/// type is a name no socket here holds.
fn lagged_named(params: &Value) -> Option<&str> {
    match params.get("subscription_id") {
        None | Some(Value::Null) => None,
        Some(Value::String(id)) => Some(id),
        Some(_) => Some(""),
    }
}

/// The shared negative cache plus the git-status answers
/// it serves (#479, v1 `sharedNegativeCache` +
/// `gitStatusMisses`): one per client process, owned by
/// the serve loop so the window survives reconnects.
#[derive(Default)]
struct Misses {
    /// Shared with the media fetch threads, which settle
    /// their permanent misses into the same cache the
    /// serve loop reads (v1 `sharedNegativeCache`).
    cache: Arc<Mutex<NegativeCache>>,
    git: GitStatusMisses<GitRow>,
}

impl Misses {
    /// The shared cache, poison-tolerant: a panicked
    /// fetch thread must not wedge every later read.
    fn locked(&self) -> MutexGuard<'_, NegativeCache> {
        self.cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// The status a remembered media miss serves (v1
/// `assetSource`/`AttachmentImage`: the failed state
/// without re-fetching), or `None` to probe. An explicit
/// Retry bypasses, as v1's explicit actions do.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1 explicit-action flag, as in NegativeCache::lookup"
)]
fn remembered_media_status(
    cache: &Mutex<NegativeCache>,
    account: &str,
    key: &str,
    explicit: bool,
) -> Option<u16> {
    let mut cache = cache
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    cache
        .lookup(account, key, explicit)
        .map(|entry| match entry.kind {
            PermanentMissKind::NotFound => 404,
            PermanentMissKind::Permission => 403,
        })
}

/// Folds one media fetch into the shared cache (v1
/// `assetSource` settle): success forgets the miss, a
/// confirmed permanent status records it under the probe
/// captured before the request, a transient failure
/// (401/5xx/transport) records nothing.
fn settle_media_miss(
    cache: &Mutex<NegativeCache>,
    account: &str,
    probe: &NegativeProbe,
    key: &str,
    result: &Result<Vec<u8>, u16>,
) {
    let mut cache = cache
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match result {
        Ok(_) => cache.forget(account, key),
        Err(status) => {
            if let Some(kind) = permanent_miss_kind_status(*status) {
                cache.record(probe, key, kind);
            }
        }
    }
}

/// The negative-cache account scope for one endpoint (v1
/// `activeEnvironment().id`): the daemon address plus a
/// hash of its credential, so re-pairing the same address
/// under another account never inherits misses. Scoping
/// only; never persisted or logged.
fn account_of(endpoint: &Endpoint) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in endpoint.token.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{}#{hash:016x}", endpoint.ws_url)
}

struct Client<'a> {
    ws: Socket,
    endpoint: Endpoint,
    /// Shared negative cache (#479); see [`Misses`].
    misses: &'a mut Misses,
    /// This session's negative-cache account scope.
    account: String,
    pending: VecDeque<Command>,
    providers_at: Option<Instant>,
    providers_rereads: u32,
    /// An RPC whose settle the UI is busy-waiting on; if the
    /// session ends first, its settle is posted as a
    /// connection-lost error instead of leaving the composer
    /// busy forever (and success is never faked).
    in_flight: Option<InFlight>,
    /// The open thread changed; its target is owed a
    /// `threads.target.get` before queued picks run.
    target_dirty: bool,
    /// A dock fetch is out; if the session ends first, its
    /// settle is posted as a connection-lost error instead
    /// of leaving the pane loading forever.
    dock_in_flight: Option<DockFetch>,
    /// A tasks call is out; if the session ends first, its
    /// settle is posted as a connection-lost error instead
    /// of leaving quick-add busy / the page loading forever.
    tasks_in_flight: Option<TaskCall>,
    /// A search fetch is out; if the session ends first,
    /// its settle is posted as a connection-lost error
    /// instead of leaving the surface searching forever.
    search_in_flight: Option<SearchFetch>,
    /// A terminal request is out; session end settles it
    /// connection-lost (input line restored, never faked).
    term_in_flight: Option<crate::terminal::Out>,
    /// A machines mutation is out; if the session ends first,
    /// its settle is posted as a connection-lost error instead
    /// of leaving the page/dialog busy forever.
    machines_in_flight: Option<MachineAction>,
    /// A `projects.add`/`scan_repos` is out; session end
    /// settles it connection-lost (card removed / sheet
    /// error, named).
    project_in_flight: Option<crate::projects::AddRequest>,
    /// A `projects.clone.*` call is out; session end
    /// settles it connection-lost (sheet unbusies, named;
    /// a started clone keeps running daemon-side).
    clone_in_flight: Option<crate::projects::CloneCall>,
    /// A `projects.roots.apply` is out; session end settles
    /// it connection-lost (review draft stays, named).
    roots_in_flight: bool,
    /// A palette-command call is out; session end settles
    /// it connection-lost (settle rolls back, space dialog
    /// unbusies with the error named).
    palette_in_flight: Option<PaletteCall>,
    /// A lane-C feature call is out; session end settles it
    /// connection-lost (aside card / goal editor / usage
    /// page / migrate dialog unbusy with the error named).
    feature_in_flight: Option<crate::features::Call>,
    /// A sessions list/resume is out; session end settles
    /// it connection-lost (picker unbusies, named).
    sessions_in_flight: Option<crate::sessions::Call>,
    next_id: i64,
    events: &'a Sender<Event>,
    commands: &'a Receiver<Command>,
    waker: &'a rune::Waker,
    last_seq: i64,
    /// This socket's `events.subscribe` id, so an
    /// `events.lagged` naming another (or a gone)
    /// subscription resyncs nothing here (v1
    /// client.ts named-subscription resync).
    subscription_id: Option<String>,
    lists_dirty: bool,
    /// When the debounced activity re-read falls due
    /// (v1 `activityTimer`); each scheduling event
    /// pushes it out by [`ACTIVITY_DEBOUNCE`].
    activity_at: Option<Instant>,
    /// Parents whose children wait to load (v1
    /// `loadChildren` through `ChildLoads`): queued
    /// from agent task events, activity summaries and
    /// opening a thread, drained in the session loop
    /// so a burst coalesces into one read per parent
    /// and a trigger mid-read queues one trailing read.
    child_loads: Vec<String>,
    /// Last list answer's projects/archived counts/
    /// completeness, so a fold that posts without a
    /// fresh read (an archive clearing at once) rides
    /// the same lists the UI last folded.
    last_projects: Vec<ProjectRow>,
    last_archived: Vec<String>,
    last_complete: bool,
    last_cursor: bool,
    last_head: i64,
    /// The bounded/cursor thread list this connection
    /// holds (v1 `listState`); reset with the socket,
    /// so a reconnect re-reads the bounded first list.
    list_state: ThreadListState,
    last_refresh: Instant,
    open_thread: Option<String>,
    transcript_dirty: bool,
    /// settings.changed / schedules.changed arrived.
    r4_dirty: bool,
    /// spaces.changed / spaces.placements_changed arrived:
    /// re-read `spaces.list` (v1 `followSpaces`).
    spaces_dirty: bool,
    /// Per-machine relay connections for account-sheet
    /// calls + embedded login terminals, keyed by
    /// machine id. Grant tokens live only inside these
    /// sockets' upgrades: never logged or persisted.
    remotes: HashMap<String, Remote>,
    /// Last `network.status` this session read (connect,
    /// mutation answers, `network.changed` pushes): who
    /// the other machines are and whether each is online.
    network: Option<NetworkStatus>,
    /// Other machines' cached lists, member order (v1
    /// `MachineCache` narrowed to memory: a restart
    /// re-reads, nothing persists). An unreachable
    /// machine keeps its last copy marked offline; a
    /// machine never read contributes nothing — no
    /// invented rows.
    remote_lists: Vec<crate::merged::MachineLists>,
    /// Membership/online state moved: re-sync remote
    /// lists in the session loop (never inside a
    /// notification fold, which a relay call can re-enter).
    remote_sync: bool,
    /// `network.machine.changed` carried no status:
    /// re-read `network.status`, then sync.
    network_reread: bool,
    /// Machines whose own event stream said their lists
    /// moved; refetch just those.
    remote_dirty: HashSet<String>,
    /// Per-machine debounced activity re-reads (v1
    /// `remoteLive.ts` `reads`): due machines join
    /// `remote_dirty`, so the sync refetches just
    /// that machine's lists, signals included.
    remote_activity_at: HashMap<String, Instant>,
    /// (machine, parent) child loads waiting (v1
    /// `RemoteLive.loadChildren` through its
    /// `ChildLoads`): queued from that machine's agent
    /// task starts, activity summaries and opening
    /// its thread, drained in the session loop so a
    /// burst coalesces into one relay read per pair.
    remote_child_loads: Vec<(String, String)>,
    /// Idle-compaction turns running on other
    /// machines, oldest first (v1 `remoteLive.ts`
    /// `IdleCompactionTurns`): their end marks no
    /// remote row unread.
    remote_idle_turns: Vec<String>,
    /// Foreign task owners from the last merged
    /// (`machine: "all"`) list read (v1 `recordFederation`):
    /// `(task id, machine id, machine name)`. Writes to
    /// these tasks route to their owner over the relay;
    /// a local-only read clears it.
    task_owners: Vec<(String, String, String)>,
    /// This daemon's records of children on other
    /// machines (v1 `remoteDelegationStore`); carried
    /// across reconnects by the run loop.
    records: RemoteRecordStore,
    /// Parents whose records wait to load (v1
    /// `RemoteDelegations.ensure`/`reread`): queued
    /// from opening a thread, activity summaries,
    /// listed working remote children and reconnect,
    /// drained in the session loop once per parent
    /// per connection.
    record_loads: Vec<String>,
    /// Parents read on this connection: notifications
    /// keep them current, so `ensure` does not read
    /// them again (v1 `read`).
    record_read: HashSet<String>,
    /// A daemon older than `delegations.remote_list`:
    /// nothing to read until it reconnects or a
    /// resync hint arrives (v1 `unsupported`).
    record_unsupported: bool,
}

/// One relay connection to another machine's daemon
/// (v1 hub relay route, narrowed to the account lane:
/// grant minted by the local daemon, dialled through
/// it, identity checked against `daemon.info`).
struct Remote {
    ws: Socket,
    next_id: i64,
    /// `events.subscribe` issued on this socket, so its
    /// list-moving events refetch its lists (v1 set
    /// follows each machine's stream). Reset with the
    /// socket: a redial re-subscribes after its lists.
    subscribed: bool,
    /// That socket's subscription id (named lagged
    /// resync, as the local socket's).
    subscription_id: Option<String>,
}

/// Relay URL for a machine through the local daemon:
/// `{local_base}/relay/{machine_id}/ws` (v1 hub).
/// `encodeURIComponent` for one path segment (relay
/// machine ids, export ids).
fn percent_encode(word: &str) -> String {
    let mut encoded = String::new();
    for byte in word.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(char::from(byte));
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

fn relay_url(local_ws_url: &str, machine_id: &str) -> String {
    let base = local_ws_url
        .strip_suffix("/ws")
        .unwrap_or(local_ws_url)
        .trim_end_matches('/');
    format!("{base}/relay/{}/ws", percent_encode(machine_id))
}

impl Client<'_> {
    fn post(&self, event: Event) -> Result<(), End> {
        if emit(self.events, self.waker, event) {
            Ok(())
        } else {
            Err(End::Shutdown)
        }
    }

    /// Non-blocking command check between read ticks. Sends,
    /// uploads and catalog refreshes queue for the session
    /// loop; they never interrupt an in-flight call.
    fn poll_command(&mut self) -> Result<(), End> {
        loop {
            match self.commands.try_recv() {
                Ok(Command::Reconnect) => return Err(End::Reconnect),
                Ok(Command::OpenThread(id)) => {
                    if self.open_thread.as_deref() != Some(id.as_str()) {
                        self.target_dirty = true;
                        // An opened thread reads its children
                        // (v1 `loadSelectedChildren`); one
                        // another machine lists reads them
                        // there instead (v1 open-thread
                        // subscription in `live.ts`), the
                        // owning machine read off its cache.
                        if self.local_thread(&id) {
                            self.queue_child_load(&id);
                            // An open thread here reads what
                            // its daemon records of its
                            // children on other machines
                            // (v1 `loadSelectedChildren`).
                            self.queue_record_ensure(&id);
                        } else {
                            let machines: Vec<String> = self
                                .remote_lists
                                .iter()
                                .filter(|cached| cached.threads.iter().any(|row| row.id == id))
                                .map(|cached| cached.machine_id.clone())
                                .collect();
                            if machines.is_empty() {
                                self.queue_child_load(&id);
                                self.queue_record_ensure(&id);
                            }
                            for machine in machines {
                                self.queue_remote_child_load(&machine, &id);
                            }
                        }
                    }
                    self.open_thread = Some(id);
                    self.transcript_dirty = true;
                }
                Ok(other) => push_pending(&mut self.pending, other),
                Err(TryRecvError::Disconnected) => return Err(End::Shutdown),
                Err(TryRecvError::Empty) => return Ok(()),
            }
        }
    }

    /// Reads one text frame; `Ok(None)` on a read tick timeout.
    fn read_text(&mut self) -> Result<Option<String>, End> {
        match self.ws.read() {
            Ok(Message::Text(text)) => Ok(Some(text.to_string())),
            Ok(Message::Close(_)) => Err(End::Retry("daemon closed the connection".into())),
            Ok(_) => {
                // Ping/pong/binary: flush any queued pong.
                self.ws
                    .flush()
                    .map_err(|e| End::Retry(format!("daemon socket write failed: {e}")))?;
                Ok(None)
            }
            Err(tungstenite::Error::Io(err))
                if matches!(err.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) =>
            {
                Ok(None)
            }
            Err(err) => Err(End::Retry(format!("daemon connection lost: {err}"))),
        }
    }

    fn on_notification(&mut self, method: &str, params: &Value) -> Result<(), End> {
        match method {
            "event" => {
                let event = params.get("event").unwrap_or(&Value::Null);
                let seq = event.get("seq").and_then(Value::as_i64).unwrap_or(0);
                let kind = str_field(event, "kind").to_owned();
                if seq > self.last_seq {
                    self.last_seq = seq;
                    self.post(Event::DaemonSeq { seq })?;
                }
                if refreshes_lists(&kind) {
                    self.lists_dirty = true;
                }
                if schedules_activity(&kind) {
                    self.activity_at = Some(Instant::now() + ACTIVITY_DEBOUNCE);
                }
                // An agent task starting or finishing
                // loads its parent's children (v1
                // `loadChildren` on the task event).
                if let Some(parent) = agent_task_parent(event) {
                    self.queue_child_load(&parent);
                }
                // A live child event folds into the held
                // children at once (v1 `upsertThread`
                // child branch; an inbound record or an
                // archived child leaves the map), not
                // one list read later — the list read
                // excludes children either way.
                if matches!(kind.as_str(), "thread_created" | "thread_updated")
                    && let Some(thread) = event.get("thread")
                {
                    let present = |key: &str| thread.get(key).is_some_and(|v| !v.is_null());
                    let changed = if present("inbound") {
                        let id = str_field(thread, "id");
                        let held = self.list_state.children.len();
                        self.list_state.children.retain(|child| child.id != id);
                        self.list_state.children.len() != held
                    } else if present("subagent") || present("delegation") {
                        parse_lists(&json!({}), &json!({ "threads": [thread] }))
                            .threads
                            .into_iter()
                            .next()
                            .is_some_and(|row| self.list_state.upsert_child(row))
                    } else {
                        false
                    };
                    if changed {
                        let lists = self.lists_from_cache();
                        self.post(Event::Lists(Box::new(lists)))?;
                    }
                }
                if kind == "thread_archived"
                    && let Some(thread_id) = event.get("thread_id").and_then(Value::as_str)
                {
                    // The row, its signals and any held
                    // child copy leave at once (v1
                    // `thread_archived` clearing nav
                    // `children` too).
                    let mut changed = fold_archived(
                        &mut self.list_state.threads,
                        &mut self.list_state.signals,
                        thread_id,
                    );
                    let held = self.list_state.children.len();
                    self.list_state
                        .children
                        .retain(|child| child.id != thread_id);
                    changed |= self.list_state.children.len() != held;
                    if changed {
                        let lists = self.lists_from_cache();
                        self.post(Event::Lists(Box::new(lists)))?;
                    }
                }
                // A wake marker on the event itself reminds
                // now (v1 `upsertThread`), not one list
                // refresh later; the refresh then sees the
                // same marker and stays silent.
                if let Some((thread_id, title, woke_at)) = snooze_wake_of(event) {
                    self.post(Event::SnoozeWake {
                        thread_id,
                        title,
                        machine_id: None,
                        woke_at,
                    })?;
                }
                if self.open_thread.as_deref() == event.get("thread_id").and_then(Value::as_str) {
                    self.transcript_dirty = true;
                }
                if matches!(
                    kind.as_str(),
                    "pal_mention_sent"
                        | "pal_consultation_started"
                        | "pal_consultation_delta"
                        | "pal_consultation_completed"
                ) && self.open_thread.as_deref()
                    == event.get("thread_id").and_then(Value::as_str)
                    && let Some(thread_id) = event.get("thread_id").and_then(Value::as_str)
                {
                    self.post(Event::PalConsultation {
                        thread_id: thread_id.to_owned(),
                        event: Box::new(event.clone()),
                    })?;
                }
                if kind == "message_steered"
                    && let Some(thread_id) = event.get("thread_id").and_then(Value::as_str)
                {
                    let text = event
                        .pointer("/message/parts")
                        .and_then(Value::as_array)
                        .map(|parts| {
                            parts
                                .iter()
                                .filter_map(|part| part.get("text").and_then(Value::as_str))
                                .collect::<Vec<_>>()
                                .join("\n")
                        })
                        .unwrap_or_default();
                    self.post(Event::Steered {
                        thread_id: thread_id.to_owned(),
                        message_id: str_field(event, "message_id").to_owned(),
                        text,
                    })?;
                }
                if kind == "interaction_mode_changed"
                    && let Some(thread_id) = event.get("thread_id").and_then(Value::as_str)
                {
                    self.post(Event::InteractionModeChanged {
                        thread_id: thread_id.to_owned(),
                        mode: str_field(event, "mode").to_owned(),
                        reason: str_field(event, "reason").to_owned(),
                    })?;
                }
                if kind == "message_pin_updated"
                    && let Some(thread_id) = event.get("thread_id").and_then(Value::as_str)
                {
                    self.post(Event::PinUpdated {
                        thread_id: thread_id.to_owned(),
                        message_id: str_field(event, "message_id").to_owned(),
                        pinned: event
                            .get("pinned")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                        pin: event.get("pin").and_then(crate::pals_detail::parse_pin),
                    })?;
                }
                if matches!(
                    kind.as_str(),
                    "turn_completed" | "turn_failed" | "workspace_reverted"
                ) && let Some(thread_id) = event.get("thread_id").and_then(Value::as_str)
                {
                    self.post(Event::WorkspaceChanged {
                        thread_id: thread_id.to_owned(),
                    })?;
                }
                if matches!(
                    kind.as_str(),
                    "message_queued"
                        | "message_removed"
                        | "message_queue_updated"
                        | "message_queue_moved"
                        | "message_queue_merged"
                        | "turn_completed"
                        | "turn_failed"
                        | "turn_started"
                        | "turn_resumed"
                        | "thread_archived"
                ) && let Some(thread_id) = event.get("thread_id").and_then(Value::as_str)
                {
                    // Hold-release identity (v1 store
                    // `onThreadEvent`): removed and
                    // dispatched rows name `message_id`,
                    // a merge names `merged_id`, an
                    // update carries the queued message
                    // whose own `message.parts` are the
                    // changed row parts.
                    let message_id = match kind.as_str() {
                        "message_queue_merged" => str_field(event, "merged_id"),
                        "message_queue_updated" => event
                            .get("message")
                            .map(|message| str_field(message, "id"))
                            .unwrap_or_default(),
                        _ => str_field(event, "message_id"),
                    }
                    .to_owned();
                    let fingerprint = (kind == "message_queue_updated").then(|| {
                        let message = event
                            .get("message")
                            .and_then(|message| message.get("message"))
                            .map(Value::to_string)
                            .unwrap_or_default();
                        crate::drafts::fingerprint_message(&message)
                    });
                    self.post(Event::QueueChanged {
                        thread_id: thread_id.to_owned(),
                        kind,
                        message_id,
                        fingerprint,
                    })?;
                }
                if crate::agent_toasts::parse(event, "The agent", "").is_some() {
                    self.post(Event::Agent(Box::new(event.clone())))?;
                }
            }
            "delegations.remote_changed" => {
                // This daemon's record of a child on
                // another machine changed (v1
                // `RemoteDelegations`): fold it at
                // once; a child made there or ended
                // also re-reads that machine's lists.
                if let Some(record) = parse_remote_record(params) {
                    let target = record.target.clone();
                    if let Some(previous) = self.records.put(record.clone()) {
                        if previous
                            .as_ref()
                            .is_none_or(|previous| needs_list_read(previous, &record))
                            && !target.is_empty()
                        {
                            self.remote_dirty.insert(target);
                        }
                        let lists = self.lists_from_cache();
                        self.post(Event::Lists(Box::new(lists)))?;
                    }
                }
            }
            "delegations.remote_resync" => {
                // Changes this connection was too slow
                // to take were dropped: what the daemon
                // records is read again (v1 resync).
                self.record_unsupported = false;
                self.record_read.clear();
                for parent in self.records.parents() {
                    self.queue_record_load(&parent);
                }
            }
            "notes.changed" => {
                self.post(Event::NotesChanged)?;
            }
            crate::pals_rpc::PALS_CHANGED => {
                self.post(Event::PalsChanged(crate::pals_rpc::PalsChanged::parse(
                    params,
                )))?;
            }
            crate::pals_rpc::PAL_GROUPS_CHANGED => {
                self.post(Event::PalGroupsChanged(
                    crate::pals_rpc::PalGroupsChanged::parse(params),
                ))?;
            }
            crate::pals_rpc::MEMORY_CHANGED => {
                self.post(Event::PalMemoryChanged(
                    crate::pals_rpc::MemoryChanged::parse(params),
                ))?;
            }
            crate::pals_rpc::PAL_CHANNELS_CHANGED => {
                self.post(Event::PalChannelsChanged)?;
            }
            "network.changed" => {
                let status = parse_network_changed(params);
                if let Some(status) = &status {
                    self.network = Some(status.clone());
                    self.remote_sync = true;
                }
                self.post(Event::NetworkChanged(status.map(Box::new)))?;
            }
            "network.machine.changed" => {
                // No status rides this push; federation
                // re-reads it even while the pane is
                // hidden (the UI fold still only re-reads
                // for the pane, v1 useNetwork).
                self.network_reread = true;
                self.post(Event::NetworkChanged(None))?;
            }
            "outbox.changed" => {
                self.post(Event::OutboxChanged)?;
            }
            "usage.limits.changed" => {
                self.post(Event::LimitsChanged)?;
            }
            crate::storage_rpc::RECLAIM_PROGRESS_NOTIFICATION => {
                self.post(Event::StorageReclaimProgress(
                    crate::storage_rpc::Reclaim::parse(params),
                ))?;
            }
            "providers.accounts.login.changed" => {
                self.post(Event::AccountLogin(Box::new(params.clone())))?;
            }
            "tasks.items.changed" => {
                self.post(Event::TasksChanged {
                    task: params
                        .get("task")
                        .and_then(|task| parse_task(task, now_secs())),
                    deleted_id: params
                        .get("deleted_id")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|id| !id.is_empty())
                        .map(str::to_owned),
                })?;
            }
            "events.ready" => {
                let head = params
                    .get("head_seq")
                    .and_then(Value::as_i64)
                    .unwrap_or(0)
                    .max(0);
                self.last_seq = self.last_seq.max(head);
            }
            "events.lagged" => {
                // v1 client.ts: a named subscription
                // resyncs alone; one already gone has
                // nothing to resync. Unnamed (older
                // daemon) resyncs this socket and
                // refreshes the lists to close the gap.
                let named = lagged_named(params);
                if lagged_resyncs(named, self.subscription_id.as_deref()) {
                    let after = self.last_seq;
                    let answer =
                        self.call_or_end("events.subscribe", json!({ "after_seq": after }))?;
                    self.subscription_id = subscription_id_of(&answer);
                    if named.is_none() {
                        self.lists_dirty = true;
                    }
                }
            }
            "settings.changed" | "schedules.changed" => {
                self.r4_dirty = true;
            }
            "spaces.changed" => {
                self.spaces_dirty = true;
            }
            "spaces.placements_changed" => {
                // A project moved spaces: the list and the
                // projects' `space_id`s both re-read (v1
                // `followSpaces` + placements refresh).
                self.spaces_dirty = true;
                self.lists_dirty = true;
            }
            "terminal.output" => {
                let terminal_id = str_field(params, "terminal_id").trim().to_owned();
                if !terminal_id.is_empty() {
                    // Base64 PTY bytes; undecodable drops.
                    let bytes = crate::terminal::base64_decode(str_field(params, "data"))
                        .unwrap_or_default();
                    self.post(Event::Terminal(crate::terminal::In::Output {
                        terminal_id,
                        bytes,
                        replay: params.get("replay").and_then(Value::as_bool) == Some(true),
                    }))?;
                }
            }
            "terminal.exited" => {
                let terminal_id = str_field(params, "terminal_id").trim().to_owned();
                if !terminal_id.is_empty() {
                    self.post(Event::Terminal(crate::terminal::In::Exited {
                        terminal_id,
                        exit_code: params
                            .get("exit_code")
                            .and_then(Value::as_i64)
                            .and_then(|n| i32::try_from(n).ok()),
                    }))?;
                }
            }
            "terminal.lagged" => {
                // Daemon dropped output for this client:
                // the pane resets and replays (v1 Screen).
                let terminal_id = str_field(params, "terminal_id").trim().to_owned();
                if !terminal_id.is_empty() {
                    self.post(Event::Terminal(crate::terminal::In::Lagged { terminal_id }))?;
                }
            }
            "terminal.activity" => {
                // Name/outcome only, never output text (v1
                // attention): output heartbeats, long
                // commands, exits feed the tab markers and
                // notices in `crate::terminal`.
                if let Some(incoming) = parse_activity(params) {
                    self.post(Event::Terminal(incoming))?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// One RPC call; notifications arriving meanwhile are folded,
    /// never mistaken for the response. An RPC error answer is
    /// `Err(String)` — the session stands; transport failure
    /// ends it. Bootstrap callers map the error onto `End`
    /// via [`Client::call_or_end`].
    fn call_rpc(&mut self, method: &str, params: Value) -> Result<Result<Value, String>, End> {
        Ok(self
            .call_rpc_full(method, params)?
            .map_err(|error| error.message))
    }

    /// [`Client::call_rpc`] keeping the daemon problem, for
    /// the send path's steer-refusal requeue.
    fn call_rpc_full(
        &mut self,
        method: &str,
        params: Value,
    ) -> Result<Result<Value, RpcError>, End> {
        let id = self.next_id;
        self.next_id += 1;
        let frame = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        })
        .to_string();
        if frame.len() > MAX_FRAME_BYTES {
            return Err(End::Retry(format!("{method} frame too large")));
        }
        self.ws
            .send(Message::Text(frame.into()))
            .map_err(|e| End::Retry(format!("daemon socket write failed: {e}")))?;
        let deadline = Instant::now() + CALL_TIMEOUT;
        loop {
            if Instant::now() >= deadline {
                return Err(End::Retry(format!("{method} timed out")));
            }
            self.poll_command()?;
            let Some(text) = self.read_text()? else {
                continue;
            };
            match parse_frame(&text) {
                Frame::Response { id: got, result } if got == id => {
                    return Ok(result);
                }
                Frame::Notification { method, params } => {
                    self.on_notification(&method, &params)?;
                }
                Frame::Response { .. } | Frame::Ignore => {}
            }
        }
    }

    /// Post one remote notification the account lane
    /// follows; everything else on a relay socket is
    /// that machine's own business and drops.
    fn on_remote_notification(
        &mut self,
        machine: &str,
        method: &str,
        params: &Value,
    ) -> Result<(), End> {
        match method {
            "providers.accounts.login.changed" => {
                self.post(Event::AccountLogin(Box::new(params.clone())))
            }
            "terminal.output" => {
                let terminal_id = str_field(params, "terminal_id").trim().to_owned();
                if terminal_id.is_empty() {
                    return Ok(());
                }
                let bytes =
                    crate::terminal::base64_decode(str_field(params, "data")).unwrap_or_default();
                self.post(Event::Terminal(crate::terminal::In::Output {
                    terminal_id,
                    bytes,
                    replay: params.get("replay").and_then(Value::as_bool) == Some(true),
                }))
            }
            "terminal.exited" => {
                let terminal_id = str_field(params, "terminal_id").trim().to_owned();
                if terminal_id.is_empty() {
                    return Ok(());
                }
                self.post(Event::Terminal(crate::terminal::In::Exited {
                    terminal_id,
                    exit_code: params
                        .get("exit_code")
                        .and_then(Value::as_i64)
                        .and_then(|n| i32::try_from(n).ok()),
                }))
            }
            "terminal.lagged" => {
                let terminal_id = str_field(params, "terminal_id").trim().to_owned();
                if terminal_id.is_empty() {
                    return Ok(());
                }
                self.post(Event::Terminal(crate::terminal::In::Lagged { terminal_id }))
            }
            "event" => {
                let event = params.get("event");
                let kind = event
                    .map(|event| str_field(event, "kind"))
                    .unwrap_or_default();
                // An idle compaction on that machine
                // passes silently (v1 `remoteLive.ts`
                // checks before its switch): no unread
                // mark for a turn Koko started itself.
                if let Some(event) = event
                    && idle_compaction_silent(&mut self.remote_idle_turns, event)
                {
                    return Ok(());
                }
                if refreshes_lists(kind) {
                    self.remote_dirty.insert(machine.to_owned());
                }
                if schedules_activity(kind) {
                    self.remote_activity_at
                        .insert(machine.to_owned(), Instant::now() + ACTIVITY_DEBOUNCE);
                }
                // An agent task starting there loads its
                // parent's children from that machine
                // (v1 `remoteLive.ts` `loadChildren`).
                if let Some(parent) = event.and_then(remote_agent_task_parent) {
                    self.queue_remote_child_load(machine, &parent);
                }
                // A live child event folds into that
                // machine's held children at once (v1
                // store `put`); the lists re-read excludes
                // children either way.
                if matches!(kind, "thread_created" | "thread_updated")
                    && let Some(thread) = event.and_then(|event| event.get("thread"))
                    && (thread.get("subagent").is_some_and(|v| !v.is_null())
                        || thread.get("delegation").is_some_and(|v| !v.is_null()))
                    && let Some(row) = parse_lists(&json!({}), &json!({ "threads": [thread] }))
                        .threads
                        .into_iter()
                        .next()
                    && let Some(cached) = self
                        .remote_lists
                        .iter_mut()
                        .find(|cached| cached.machine_id == machine)
                    && remote_children_put(cached, vec![row])
                {
                    let lists = self.lists_from_cache();
                    self.post(Event::Lists(Box::new(lists)))?;
                }
                if kind == "thread_archived"
                    && let Some(thread_id) = event
                        .and_then(|event| event.get("thread_id"))
                        .and_then(Value::as_str)
                    && let Some(cached) = self
                        .remote_lists
                        .iter_mut()
                        .find(|cached| cached.machine_id == machine)
                {
                    // The row, its signals and any held
                    // child copy leave at once, the child
                    // tombstoned (v1 store `remove`).
                    let mut changed =
                        fold_archived(&mut cached.threads, &mut cached.signals, thread_id);
                    changed |= remote_child_remove(cached, thread_id);
                    if changed {
                        let lists = self.lists_from_cache();
                        return self.post(Event::Lists(Box::new(lists)));
                    }
                }
                // v1 `remoteLive.ts` patches the merged
                // lists from this event, so its wake
                // marker reminds at once too.
                if let Some((thread_id, title, woke_at)) = event.and_then(snooze_wake_of) {
                    return self.post(Event::SnoozeWake {
                        thread_id,
                        title,
                        machine_id: Some(machine.to_owned()),
                        woke_at,
                    });
                }
                // A finished turn nobody is reading
                // marks its merged row unread, the same
                // rule as the local daemon (v1
                // `remoteLive.ts` `turn_completed`).
                if let Some(thread_id) = event.and_then(remote_finished_of) {
                    return self.post(Event::RemoteFinished {
                        thread_id,
                        machine_id: machine.to_owned(),
                    });
                }
                Ok(())
            }
            "threads.changed" | "projects.changed" => {
                self.remote_dirty.insert(machine.to_owned());
                Ok(())
            }
            "pals.changed" => self.post(Event::RemotePalsChanged {
                machine_id: machine.to_owned(),
            }),
            "events.lagged" => {
                // Named-subscription resync on this
                // machine's socket only: drop the
                // subscription and refetch its lists,
                // which re-subscribes from their head
                // (`fetch_remote_lists`). A lag naming
                // another/gone subscription, or the
                // local socket, touches nothing here.
                let named = lagged_named(params);
                let mine = self
                    .remotes
                    .get(machine)
                    .and_then(|remote| remote.subscription_id.as_deref());
                if lagged_resyncs(named, mine) {
                    if let Some(remote) = self.remotes.get_mut(machine) {
                        remote.subscribed = false;
                        remote.subscription_id = None;
                    }
                    self.remote_dirty.insert(machine.to_owned());
                }
                Ok(())
            }
            "terminal.activity" => match parse_activity(params) {
                Some(incoming) => self.post(Event::Terminal(incoming)),
                None => Ok(()),
            },
            _ => Ok(()),
        }
    }

    /// Connect (or reuse) the relay socket to a machine:
    /// mint a grant through the local daemon
    /// (`network.client_grant`, own device id so v1's
    /// token is never revoked), dial the relay route
    /// with both credentials, then verify the far
    /// daemon names this machine. The token is used
    /// once at upgrade and never stored or logged.
    /// `Err(String)` is a named reachability failure;
    /// the local session stands.
    fn connect_remote(&mut self, machine: &str) -> Result<Result<(), String>, End> {
        if self.remotes.contains_key(machine) {
            return Ok(Ok(()));
        }
        let grant = match self.call_rpc(
            "network.client_grant",
            json!({ "machine_id": machine, "device_id": "koko-rune-desktop" }),
        )? {
            Ok(value) => value,
            Err(reason) => return Ok(Err(reason)),
        };
        let Some(token) = grant
            .get("token")
            .and_then(Value::as_str)
            .filter(|token| !token.is_empty())
        else {
            return Ok(Err(
                "the local daemon minted no grant for that machine".to_owned()
            ));
        };
        let url = relay_url(&self.endpoint.ws_url, machine);
        let mut request = match url.as_str().into_client_request() {
            Ok(request) => request,
            Err(err) => return Ok(Err(format!("invalid relay address: {err}"))),
        };
        let auth = match format!("Bearer {token}").parse() {
            Ok(auth) => auth,
            Err(_) => return Ok(Err("the minted grant was not usable".to_owned())),
        };
        let relay_auth = match format!("Bearer {}", self.endpoint.token).parse() {
            Ok(auth) => auth,
            Err(_) => return Ok(Err("the local credential was not usable".to_owned())),
        };
        request
            .headers_mut()
            .insert(tungstenite::http::header::AUTHORIZATION, auth);
        request
            .headers_mut()
            .insert("x-koko-relay-auth", relay_auth);
        let mut config = WebSocketConfig::default();
        config.max_message_size = Some(MAX_FRAME_BYTES);
        config.max_frame_size = Some(MAX_FRAME_BYTES);
        let (mut ws, _response) =
            match tungstenite::client::connect_with_config(request, Some(config), 0) {
                Ok(pair) => pair,
                Err(tungstenite::Error::Http(response)) if response.status().as_u16() == 401 => {
                    return Ok(Err("that machine refused the grant".to_owned()));
                }
                Err(err) => return Ok(Err(format!("relay dial failed: {err}"))),
            };
        let tcp = match ws.get_mut() {
            MaybeTlsStream::Plain(stream) => stream,
            MaybeTlsStream::Rustls(stream) => &mut stream.sock,
            _ => return Ok(Err("unsupported relay transport".to_owned())),
        };
        drop(tcp.set_read_timeout(Some(Duration::from_millis(25))));
        drop(tcp.set_nodelay(true));
        self.remotes.insert(
            machine.to_owned(),
            Remote {
                subscription_id: None,
                ws,
                next_id: 1,
                subscribed: false,
            },
        );
        // Identity: the far daemon must name this machine
        // before any account call rides the socket. (v1
        // also proves a signed well-known identity on
        // direct routes; the relay route is reached only
        // through the trusted local daemon with a grant
        // minted for this machine — named deviation,
        // docs/owed-multi-machine-account.md.)
        match self.remote_call_inner(machine, "daemon.info", json!({}))? {
            Ok(info) => {
                let named = ["machine_id", "environment_id"]
                    .iter()
                    .filter_map(|key| info.get(key).and_then(Value::as_str))
                    .find(|id| !id.is_empty());
                if let Some(named) = named
                    && named != machine
                {
                    self.remotes.remove(machine);
                    return Ok(Err(
                        "the relay reached a different machine; sign-in not sent".to_owned(),
                    ));
                }
                // Feature list for move-target readiness
                // (v1 machineHub connection info).
                let features = info
                    .get("features")
                    .and_then(Value::as_array)
                    .map(|rows| {
                        rows.iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                self.post(Event::RemoteFeatures {
                    machine_id: machine.to_owned(),
                    features,
                })?;
                Ok(Ok(()))
            }
            Err(reason) => {
                self.remotes.remove(machine);
                Ok(Err(reason))
            }
        }
    }

    /// One RPC on `machine`'s relay, or the local
    /// daemon when `None` (v1 `rpc({thread})` routing
    /// for sequenced calls).
    fn call_on(
        &mut self,
        machine: Option<&str>,
        method: &str,
        params: Value,
    ) -> Result<Result<Value, String>, End> {
        match machine {
            Some(machine) => self.remote_call(machine, method, params),
            None => self.call_rpc(method, params),
        }
    }

    /// One RPC on a machine's relay socket. Transport
    /// failure drops that socket and settles named
    /// ("could not reach …"); only local-session loss
    /// ends the session.
    fn remote_call(
        &mut self,
        machine: &str,
        method: &str,
        params: Value,
    ) -> Result<Result<Value, String>, End> {
        match self.connect_remote(machine)? {
            Ok(()) => {}
            Err(reason) => {
                return Ok(Err(format!("could not reach {machine}: {reason}")));
            }
        }
        match self.remote_call_inner(machine, method, params)? {
            Ok(value) => Ok(Ok(value)),
            Err(reason) if reason.starts_with("could not reach") => Ok(Err(reason)),
            Err(reason) => Ok(Err(reason)),
        }
    }

    fn remote_call_inner(
        &mut self,
        machine: &str,
        method: &str,
        params: Value,
    ) -> Result<Result<Value, String>, End> {
        let Some(remote) = self.remotes.get_mut(machine) else {
            return Ok(Err(format!("could not reach {machine}: not connected")));
        };
        let id = remote.next_id;
        remote.next_id += 1;
        let frame = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        })
        .to_string();
        if frame.len() > MAX_FRAME_BYTES {
            return Ok(Err(format!("{method} frame too large")));
        }
        if let Err(err) = remote.ws.send(Message::Text(frame.into())) {
            self.remotes.remove(machine);
            return Ok(Err(format!(
                "could not reach {machine}: socket write failed: {err} \u{2014} the change may not have applied"
            )));
        }
        let deadline = Instant::now() + CALL_TIMEOUT;
        loop {
            if Instant::now() >= deadline {
                self.remotes.remove(machine);
                return Ok(Err(format!(
                    "could not reach {machine}: {method} timed out \u{2014} the change may not have applied"
                )));
            }
            self.poll_command()?;
            // Fold local notifications while waiting.
            match self.read_text() {
                Ok(Some(text)) => {
                    if let Frame::Notification { method, params } = parse_frame(&text) {
                        self.on_notification(&method, &params)?;
                    }
                }
                Ok(None) => {}
                Err(end) => return Err(end),
            }
            let Some(remote) = self.remotes.get_mut(machine) else {
                return Ok(Err(format!("could not reach {machine}: not connected")));
            };
            match remote.ws.read() {
                Ok(Message::Text(text)) => match parse_frame(&text) {
                    Frame::Response { id: got, result } if got == id => {
                        return Ok(result.map_err(|error| error.message));
                    }
                    Frame::Notification { method, params } => {
                        self.on_remote_notification(machine, &method, &params)?;
                    }
                    Frame::Response { .. } | Frame::Ignore => {}
                },
                Ok(Message::Close(_)) => {
                    self.remotes.remove(machine);
                    return Ok(Err(format!(
                        "could not reach {machine}: it closed the connection \u{2014} the change may not have applied"
                    )));
                }
                Ok(_) => {
                    if let Some(remote) = self.remotes.get_mut(machine) {
                        drop(remote.ws.flush());
                    }
                }
                Err(tungstenite::Error::Io(err))
                    if matches!(err.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
                Err(err) => {
                    self.remotes.remove(machine);
                    return Ok(Err(format!(
                        "could not reach {machine}: connection lost: {err} \u{2014} the change may not have applied"
                    )));
                }
            }
        }
    }

    /// Drain relay notifications between local ticks
    /// (login changed / terminal output). A dead relay
    /// drops silently; its next call re-mints and
    /// settles named if it still can't be reached.
    fn drain_remotes(&mut self) -> Result<(), End> {
        // Tighten the local tick while relays are live so
        // terminal output doesn't wait out 250ms.
        let tick = if self.remotes.is_empty() {
            READ_TICK
        } else {
            Duration::from_millis(25)
        };
        let tcp = match self.ws.get_mut() {
            MaybeTlsStream::Plain(stream) => Some(stream),
            MaybeTlsStream::Rustls(stream) => Some(&mut stream.sock),
            _ => None,
        };
        if let Some(tcp) = tcp {
            drop(tcp.set_read_timeout(Some(tick)));
        }
        let machines: Vec<String> = self.remotes.keys().cloned().collect();
        for machine in machines {
            for _ in 0..64 {
                let Some(remote) = self.remotes.get_mut(&machine) else {
                    break;
                };
                match remote.ws.read() {
                    Ok(Message::Text(text)) => {
                        if let Frame::Notification { method, params } = parse_frame(&text) {
                            self.on_remote_notification(&machine, &method, &params)?;
                        }
                    }
                    Ok(Message::Close(_)) => {
                        self.remotes.remove(&machine);
                        break;
                    }
                    Ok(_) => {
                        if let Some(remote) = self.remotes.get_mut(&machine) {
                            drop(remote.ws.flush());
                        }
                    }
                    Err(tungstenite::Error::Io(err))
                        if matches!(err.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) =>
                    {
                        break;
                    }
                    Err(_) => {
                        self.remotes.remove(&machine);
                        break;
                    }
                }
            }
        }
        Ok(())
    }

    /// `threads.get` for the open thread, folded to turns.
    fn fetch_transcript(&mut self) -> Result<(), End> {
        let Some(thread_id) = self.open_thread.clone() else {
            return Ok(());
        };
        let result = self.call_or_end("threads.get", json!({ "thread_id": thread_id }))?;
        let entries = result
            .get("transcript")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let chip = result
            .pointer("/thread/cwd")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let pending = result
            .get("pending_approvals")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        // The asking thread's harness names the agent in
        // decline copy and decides note forwarding (v1
        // `threadProvider`).
        let provider = result
            .pointer("/thread/provider/kind")
            .and_then(Value::as_str)
            .unwrap_or("");
        let requests = pending
            .iter()
            .map(|row| {
                let mut request = crate::settings::request_from_approval(row, &chip);
                crate::settings::name_request_agent(&mut request, provider);
                request
            })
            .collect();
        let approvals = crate::pals_detail::approvals_from(&pending, &entries);
        let pins = crate::pals_detail::parse_pins(&result);
        self.post(Event::Transcript {
            thread_id,
            turns: crate::transcript::fold_entries(&entries),
            requests,
            approvals,
            pins,
        })
    }

    /// `threads.target.get` for the open thread: the picker
    /// adopts the thread's resolved model/effort/permission,
    /// so an effort-only switch never targets local defaults.
    /// An RPC error settles named; the session stands.
    fn fetch_target(&mut self) -> Result<(), End> {
        let Some(thread_id) = self.open_thread.clone() else {
            return Ok(());
        };
        let result = self
            .call_rpc("threads.target.get", json!({ "thread_id": thread_id }))?
            .map(|value| parse_target_state(&value));
        self.post(Event::TargetState {
            thread_id,
            from_set: false,
            result,
        })
    }

    /// Queue one parent's child load, once (v1
    /// `ChildLoads` coalescing a burst per parent).
    fn queue_child_load(&mut self, parent: &str) {
        if !parent.is_empty() && !self.child_loads.iter().any(|held| held == parent) {
            self.child_loads.push(parent.to_owned());
        }
    }

    /// Load queued parents' children (v1
    /// `loadChildren`): `threads.list` per parent,
    /// folded into the held children, posting the
    /// lists only when a row changed. A refused read
    /// is swallowed (v1's catch); a transport loss
    /// still ends the session.
    fn load_children(&mut self) -> Result<(), End> {
        let parents = std::mem::take(&mut self.child_loads);
        let mut changed = false;
        for parent in parents {
            let answer = self.call_rpc("threads.list", json!({ "parent_thread_id": parent }))?;
            if let Ok(value) = answer {
                let rows = parse_lists(&json!({}), &value).threads;
                changed |= self.list_state.fold_children(rows);
            }
        }
        if changed {
            let lists = self.lists_from_cache();
            self.post(Event::Lists(Box::new(lists)))?;
        }
        Ok(())
    }

    /// Whether this daemon lists the thread (top-level
    /// or held child): a local row wins the
    /// open-thread child load over any machine cache
    /// naming the same id (v1 `selectedMachineId`).
    fn local_thread(&self, id: &str) -> bool {
        self.list_state
            .threads
            .iter()
            .chain(&self.list_state.children)
            .any(|row| row.id == id)
    }

    /// Queue one machine's parent child load, once
    /// (v1 `ChildLoads` keyed by machine+parent).
    fn queue_remote_child_load(&mut self, machine: &str, parent: &str) {
        if !parent.is_empty()
            && !self
                .remote_child_loads
                .iter()
                .any(|(held_machine, held)| held_machine == machine && held == parent)
        {
            self.remote_child_loads
                .push((machine.to_owned(), parent.to_owned()));
        }
    }

    /// Load queued remote parents' children (v1
    /// `RemoteLive.loadChildren`): `threads.list` per
    /// parent over that machine's relay, folded into
    /// its cached children, posting the lists only
    /// when a row changed. A refused or unreachable
    /// read is swallowed (v1's catch, and a machine
    /// that left the wanted set drops its load with
    /// its cache); the local session stands.
    fn load_remote_children(&mut self) -> Result<(), End> {
        let loads = std::mem::take(&mut self.remote_child_loads);
        let mut changed = false;
        for (machine, parent) in loads {
            if !self
                .remote_lists
                .iter()
                .any(|cached| cached.machine_id == machine)
            {
                continue;
            }
            let answer = self.remote_call(
                &machine,
                "threads.list",
                json!({ "parent_thread_id": parent }),
            )?;
            if let Ok(value) = answer {
                let rows = parse_lists(&json!({}), &value).threads;
                if let Some(cached) = self
                    .remote_lists
                    .iter_mut()
                    .find(|cached| cached.machine_id == machine)
                {
                    changed |= remote_children_put(cached, rows);
                }
            }
        }
        if changed {
            let lists = self.lists_from_cache();
            self.post(Event::Lists(Box::new(lists)))?;
        }
        Ok(())
    }

    /// Queue one parent's record read, once (v1
    /// `RemoteDelegations.load` coalescing).
    fn queue_record_load(&mut self, parent: &str) {
        if !parent.is_empty() && !self.record_loads.iter().any(|held| held == parent) {
            self.record_loads.push(parent.to_owned());
        }
    }

    /// Read a parent's records once per connection
    /// (v1 `ensure`), only while more than one
    /// machine is known — or membership is not known
    /// yet, when one read settles it. A known single
    /// machine has no children elsewhere to record.
    fn queue_record_ensure(&mut self, parent: &str) {
        if self
            .network
            .as_ref()
            .is_none_or(|status| status.machines.len() > 1)
        {
            self.queue_record_load(parent);
        }
    }

    /// Load queued parents' records (v1
    /// `delegations.remote_list` per parent): folded
    /// into the store, posting the lists only when a
    /// record changed, and re-reading a target
    /// machine whose child appeared or ended. A
    /// failed read keeps what was known and may be
    /// asked again; an unknown-method answer marks
    /// the daemon too old until reconnect/resync.
    fn load_remote_records(&mut self) -> Result<(), End> {
        let parents = std::mem::take(&mut self.record_loads);
        if self.record_unsupported {
            return Ok(());
        }
        let mut changed = false;
        for parent in parents {
            if !self.record_read.insert(parent.clone()) {
                continue;
            }
            let since = self.records.mark();
            let answer = self.call_rpc(
                "delegations.remote_list",
                json!({ "parent_thread_id": parent }),
            )?;
            match answer {
                Ok(value) => {
                    let records = value
                        .get("children")
                        .and_then(Value::as_array)
                        .map(|rows| rows.iter().filter_map(parse_remote_record).collect())
                        .unwrap_or_default();
                    let (folded, moved) = self.records.replace_parent(&parent, records, since);
                    changed |= folded;
                    for record in moved {
                        if !record.target.is_empty() {
                            self.remote_dirty.insert(record.target);
                        }
                    }
                }
                Err(reason) => {
                    self.record_read.remove(&parent);
                    let lower = reason.to_lowercase();
                    if lower.contains("-32601")
                        || lower.contains("unknown method")
                        || lower.contains("method not found")
                    {
                        self.record_unsupported = true;
                        break;
                    }
                }
            }
        }
        if changed {
            let lists = self.lists_from_cache();
            self.post(Event::Lists(Box::new(lists)))?;
        }
        Ok(())
    }

    fn fetch_lists(&mut self) -> Result<Lists, End> {
        self.fetch_lists_fallible()?.map_err(End::Retry)
    }

    /// The debounced activity re-read (v1
    /// `refreshActivity`): the lists through the
    /// cursor state, so working/monitoring and
    /// pending summaries land between CRUD reads.
    /// A refused read is swallowed — the next task
    /// or request change tries again (v1's catch);
    /// a transport loss still ends the session.
    fn refresh_activity(&mut self) -> Result<(), End> {
        if let Ok(lists) = self.fetch_lists_fallible()? {
            self.last_seq = self.last_seq.max(lists.head_seq);
            self.post(Event::Lists(Box::new(lists)))?;
        }
        Ok(())
    }

    fn fetch_lists_fallible(&mut self) -> Result<Result<Lists, String>, End> {
        let projects = match self.call_rpc("projects.list", json!({}))? {
            Ok(value) => value,
            Err(reason) => return Ok(Err(reason)),
        };
        // The first read of a connection is bounded
        // (active and pinned plus the newest settled
        // per project); later reads ask only for rows
        // changed since the cursor. Daemons without
        // cursors answer the full list either way
        // (v1 `loadLists` + `refreshParams`).
        let (params, request) = match self.list_state.head_seq {
            Some(head) => (json!({ "since_seq": head }), ListRequest::Since),
            None => (
                json!({ "settled_limit": FIRST_LIST_SETTLED_LIMIT }),
                ListRequest::Full,
            ),
        };
        let threads = match self.call_rpc("threads.list", params)? {
            Ok(value) => value,
            Err(reason) => return Ok(Err(reason)),
        };
        // Summaries with agents/children at work load
        // those parents' children (v1 `applyActivity`).
        for parent in child_parents_of(&threads) {
            self.queue_child_load(&parent);
        }
        for parent in record_parents_of(&threads) {
            self.queue_record_ensure(&parent);
        }
        let answer = parse_lists(&projects, &threads);
        self.list_state.apply(&request, &answer);
        self.last_projects = answer.projects.clone();
        self.last_archived = answer.archived_projects.clone();
        // The merged set is authoritative for the rows
        // it holds (archived changed rows already left
        // it), so it posts complete; a cursorless
        // daemon's own completeness word stands.
        self.last_complete = answer.cursor || answer.complete;
        self.last_cursor = answer.cursor;
        self.last_head = answer.head_seq;
        Ok(Ok(self.lists_from_cache()))
    }

    /// The lists the UI folds: projects and archived
    /// counts from the latest answer (cached, so an
    /// archive fold can post without a fresh read),
    /// threads/signals/omitted from the cursor state
    /// they merged into.
    fn lists_from_cache(&self) -> Lists {
        // Held children ride the lists (v1 nav
        // `children` beside the top-level rows); a
        // daemon that lists a child itself wins, so
        // no id paints twice.
        let mut threads = self.list_state.threads.clone();
        for child in &self.list_state.children {
            if !threads.iter().any(|row| row.id == child.id) {
                threads.push(child.clone());
            }
        }
        Lists {
            projects: self.last_projects.clone(),
            threads,
            archived_projects: self.last_archived.clone(),
            head_seq: self.list_state.head_seq.unwrap_or(self.last_head),
            complete: self.last_complete,
            remote: self.remote_lists.clone(),
            signals: self.list_state.signals.clone(),
            omitted: self.list_state.omitted.clone(),
            cursor: self.last_cursor,
            remote_records: self.records.list(),
        }
    }

    /// Show more on a project the bounded list cut:
    /// its next older settled page, then a list
    /// re-read (v1 `loadMoreThreads`). Nothing
    /// omitted, nothing asked; a refused page leaves
    /// the row standing for the next press, as v1's
    /// logged catch does.
    fn load_more_threads(&mut self, project_id: &str) -> Result<(), End> {
        let omitted = self
            .list_state
            .omitted
            .iter()
            .any(|(id, count)| id == project_id && *count > 0);
        if !omitted {
            return Ok(());
        }
        let offset = self
            .list_state
            .loaded_settled
            .get(project_id)
            .copied()
            .unwrap_or(0);
        let request = ListRequest::Page {
            project_id: project_id.to_owned(),
            offset,
        };
        let answer = self.call_rpc(
            "threads.list",
            json!({
                "project_id": project_id,
                "settled_limit": MORE_THREADS_PAGE,
                "settled_offset": offset,
            }),
        )?;
        if let Ok(value) = answer {
            let page = parse_lists(&json!({}), &value);
            self.list_state.apply(&request, &page);
        }
        let lists = self.fetch_lists()?;
        self.last_seq = self.last_seq.max(lists.head_seq);
        self.post(Event::Lists(Box::new(lists)))
    }

    /// Sync other machines' lists with the last known
    /// network status (v1 hub `connectOthers` + set
    /// refresh, narrowed to the relay route this client
    /// already dials): every online, unpaused other
    /// member is read over its relay (`projects.list` +
    /// `threads.list`) and subscribed for list-moving
    /// events; an offline/paused/unpaired member keeps
    /// its last cached copy marked offline; a removed
    /// member (or the network off) drops its cache. A
    /// failed read never ends the local session and
    /// never invents rows: cache-or-nothing, named by
    /// the offline mark. Posts fresh merged-input lists
    /// when anything changed.
    fn sync_remote_lists(&mut self, only: Option<&HashSet<String>>) -> Result<(), End> {
        let Some(status) = self.network.clone() else {
            return Ok(());
        };
        let wanted = wanted_machines(&status);
        let before = self.remote_lists.clone();
        // Drop caches of machines no longer wanted;
        // mark kept-but-unreadable copies offline.
        self.remote_lists
            .retain(|cached| wanted.iter().any(|(id, _)| id == &cached.machine_id));
        for (machine, readable) in &wanted {
            if only.is_some_and(|set| !set.contains(machine)) {
                continue;
            }
            if !readable {
                if let Some(cached) = self
                    .remote_lists
                    .iter_mut()
                    .find(|cached| &cached.machine_id == machine)
                {
                    cached.offline = true;
                }
                continue;
            }
            let fetched = self.fetch_remote_lists(machine)?;
            match fetched {
                Some(lists) => {
                    // Held children and their tombstones
                    // ride over a list refetch (v1 store
                    // beside the set); a machine cached
                    // for the first time with the open
                    // thread listed reads its children
                    // there (v1 open-thread subscription,
                    // selection before its cache landed).
                    let open = self.open_thread.clone();
                    let first_cache = !self
                        .remote_lists
                        .iter()
                        .any(|cached| &cached.machine_id == machine);
                    if first_cache
                        && let Some(open) = &open
                        && !self.local_thread(open)
                        && lists.threads.iter().any(|row| &row.id == open)
                    {
                        self.queue_remote_child_load(machine, open);
                    }
                    let mut entry = crate::merged::MachineLists {
                        machine_id: machine.clone(),
                        projects: lists.projects,
                        threads: lists.threads,
                        signals: lists.signals,
                        offline: false,
                        last_seen_at: Some(now_ms()),
                        ..Default::default()
                    };
                    match self
                        .remote_lists
                        .iter_mut()
                        .find(|cached| &cached.machine_id == machine)
                    {
                        Some(cached) => {
                            entry.children = std::mem::take(&mut cached.children);
                            entry.archived_children = std::mem::take(&mut cached.archived_children);
                            *cached = entry;
                        }
                        None => self.remote_lists.push(entry),
                    }
                }
                None => {
                    if let Some(cached) = self
                        .remote_lists
                        .iter_mut()
                        .find(|cached| &cached.machine_id == machine)
                    {
                        cached.offline = true;
                    }
                }
            }
        }
        // Member order, whatever order fetches landed.
        self.remote_lists.sort_by_key(|cached| {
            wanted
                .iter()
                .position(|(id, _)| id == &cached.machine_id)
                .unwrap_or(usize::MAX)
        });
        // A listed child on another machine that
        // still says it works: its parent's records
        // say whether it really does (v1 children
        // subscription in `live.ts`).
        let working: Vec<String> = self
            .remote_lists
            .iter()
            .flat_map(|cached| cached.threads.iter().chain(&cached.children))
            .filter(|row| {
                row.delegation
                    && row.child_status == "running"
                    && row
                        .delegation_task_id
                        .as_deref()
                        .is_some_and(|task| self.records.get(task).is_none())
            })
            .filter_map(|row| {
                row.origin
                    .as_ref()
                    .map(|origin| origin.thread_id.clone())
                    .or_else(|| row.parent_thread_id.clone())
            })
            .collect();
        for parent in working {
            self.queue_record_ensure(&parent);
        }
        if self.remote_lists != before {
            let lists = self.fetch_lists()?;
            self.last_seq = self.last_seq.max(lists.head_seq);
            self.post(Event::Lists(Box::new(lists)))?;
        }
        Ok(())
    }

    /// One machine's lists over its relay, then its
    /// event subscription from the lists' head (once per
    /// socket). `None` = unreachable/refused, settled
    /// by the caller's cache rule.
    fn fetch_remote_lists(&mut self, machine: &str) -> Result<Option<Lists>, End> {
        let projects = match self.remote_call(machine, "projects.list", json!({}))? {
            Ok(value) => value,
            Err(_) => return Ok(None),
        };
        let threads = match self.remote_call(machine, "threads.list", json!({}))? {
            Ok(value) => value,
            Err(_) => return Ok(None),
        };
        // Summaries with agents/children at work load
        // those parents' children from that machine
        // (v1 `readActivity`).
        for parent in child_parents_of(&threads) {
            self.queue_remote_child_load(machine, &parent);
        }
        let lists = parse_lists(&projects, &threads);
        let subscribed = self
            .remotes
            .get(machine)
            .is_some_and(|remote| remote.subscribed);
        if !subscribed {
            // A refused subscription only loses live
            // refetch; the lists just read still stand,
            // and the next sync retries.
            if let Ok(answer) = self.remote_call(
                machine,
                "events.subscribe",
                json!({ "after_seq": lists.head_seq }),
            )? && let Some(remote) = self.remotes.get_mut(machine)
            {
                remote.subscribed = true;
                remote.subscription_id = subscription_id_of(&answer);
            }
        }
        Ok(Some(lists))
    }

    /// Bootstrap/liveness call: an RPC error ends the session
    /// (the pre-existing behaviour for info/lists/subscribe).
    fn call_or_end(&mut self, method: &str, params: Value) -> Result<Value, End> {
        self.call_rpc(method, params)?.map_err(End::Retry)
    }

    /// `providers.list`: settles into the picker catalog. A
    /// `refreshing` answer is the daemon's seeded catalog
    /// while its probe runs (v1 `providerFollowUp`): re-read
    /// at most [`PROVIDER_FOLLOW_UP_MAX`] times so the fresh
    /// catalog replaces the seed in place.
    fn fetch_providers(&mut self, refresh: Refresh) -> Result<(), End> {
        let params = match refresh {
            Refresh::Force => json!({ "force_refresh": true }),
            Refresh::Cached => json!({}),
        };
        match self.call_rpc("providers.list", params)? {
            Ok(result) => {
                let refreshing = result
                    .get("refreshing")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                if refreshing && self.providers_rereads < PROVIDER_FOLLOW_UP_MAX {
                    self.providers_rereads += 1;
                    self.providers_at = Some(Instant::now() + PROVIDER_FOLLOW_UP);
                } else {
                    self.providers_rereads = 0;
                    self.providers_at = None;
                }
                self.post(Event::Providers(parse_providers(&result)))
            }
            Err(reason) => {
                self.providers_at = None;
                self.post(Event::ProvidersFailed(reason))
            }
        }
    }

    /// `settings.get` + `schedules.list`: best-effort R4
    /// surfaces; failure keeps the seeded/local state and
    /// never ends the session.
    fn fetch_r4(&mut self) -> Result<(), End> {
        if let Ok(doc) = self.call_rpc("settings.get", json!({}))? {
            self.post(Event::SettingsDoc(doc))?;
        }
        if let Ok(result) = self.call_rpc("schedules.list", json!({}))? {
            self.post(Event::Schedules {
                rows: parse_schedules(&result),
                time_zone: str_field(&result, "time_zone").to_owned(),
            })?;
        }
        Ok(())
    }

    /// `tasks.items.list` (v1 `refreshTasks`): local only,
    /// or merged (`machine: "all"`, the daemon folds the
    /// online members in and names each id's owner) when
    /// all-machines is on and more than one machine is
    /// known (v1 `machineCount > 1`; unknown membership
    /// still asks merged — the toggle only paints with
    /// two machines, and a lone daemon answers its own
    /// section). Rows + federation footer settle into the
    /// page, session stands; owners are held for write
    /// routing, cleared by a local-only read.
    fn fetch_tasks(&mut self, all_machines: crate::settings::On) -> Result<(), End> {
        let all_machines = all_machines == crate::settings::On::Yes;
        let all = all_machines
            && self
                .network
                .as_ref()
                .is_none_or(|status| status.machines.len() > 1);
        self.tasks_in_flight = Some(TaskCall::List { all_machines });
        let params = if all {
            json!({ "machine": "all" })
        } else {
            json!({})
        };
        let answered = self.call_rpc_full("tasks.items.list", params);
        self.tasks_in_flight = None;
        let result = answered?.map(|value| {
            let federation = if all {
                crate::machines_rpc::parse_federation(&value)
            } else {
                None
            };
            self.task_owners = federation
                .as_ref()
                .map(crate::machines_rpc::federation_owners)
                .unwrap_or_default();
            let footer = federation
                .as_ref()
                .and_then(|fed| crate::machines_rpc::federation_footer(fed, "tasks"));
            (parse_tasks(&value, now_secs()), footer)
        });
        self.post(Event::TasksList(result.map_err(TaskFailure::from)))
    }

    /// Runs one queued tasks call. RPC errors settle named
    /// (the page keeps its rows/draft); transport loss ends
    /// the session and `session` posts the connection-lost
    /// settle via `tasks_in_flight`.
    fn run_tasks(&mut self, call: TaskCall) -> Result<(), End> {
        if let TaskCall::List { all_machines } = call {
            return self.fetch_tasks(all_machines.into());
        }
        let (method, params) = task_call_rpc(&call);
        self.tasks_in_flight = Some(call.clone());
        // A task of another machine is written where it
        // lives (v1 `ownerClient`): update/delete/restore
        // route to the owner over the relay. Send/follow-up
        // start a run with this machine's composer picks,
        // so a foreign task refuses by name instead of
        // sending its id to the wrong daemon.
        let answered = match task_route(&call, &self.task_owners) {
            TaskRoute::Local => self
                .call_rpc_full(method, params)
                .map(|result| result.map_err(TaskFailure::from)),
            TaskRoute::Owner(machine) => self
                .remote_call(&machine, method, params)
                .map(|result| result.map_err(TaskFailure::from)),
            TaskRoute::Refuse(reason) => Ok(Err(TaskFailure::from(reason))),
        };
        self.tasks_in_flight = None;
        let mut batch = None;
        let result = answered?.and_then(|value| {
            if matches!(call, TaskCall::Delete { .. }) {
                return Ok(None);
            }
            if matches!(call, TaskCall::SendBatch { .. }) {
                // v1 result {started: [{task, thread_id}],
                // skipped: [{id, reason}]}; none started is
                // the send failure v1 throws, composer kept.
                let settle = parse_task_batch(&value, now_secs());
                if settle.started.is_empty() {
                    let lines: Vec<String> = settle
                        .skipped
                        .iter()
                        .map(|(id, reason)| format!("{id}: {reason}"))
                        .collect();
                    return Err(TaskFailure::from(if lines.is_empty() {
                        "No tasks started.".to_owned()
                    } else {
                        lines.join("\n")
                    }));
                }
                batch = Some(settle);
                return Ok(None);
            }
            // create/update/restore answer the TaskItem;
            // send/followup wrap it ({task, thread_id} /
            // {task, sent_to}, v1 types).
            let row = match call {
                TaskCall::Send { .. } | TaskCall::Followup { .. } => {
                    value.get("task").unwrap_or(&Value::Null)
                }
                _ => &value,
            };
            parse_task(row, now_secs())
                .map(Some)
                .ok_or_else(|| TaskFailure::from(format!("{method} answered without a task")))
        });
        self.post(Event::TaskSettled {
            call: Box::new(call),
            result,
            batch,
        })
    }
    /// `network.status` on connect (v1 shell fetch): the
    /// machines page paints live members/found/enabled, and a
    /// failure settles as the page problem, never a session end
    /// and never a wiped cache.
    fn fetch_machines(&mut self) -> Result<(), End> {
        self.run_machines(MachineAction::Refresh)
    }

    /// `spaces.list` on connect and on `spaces.changed`
    /// (v1 `loadSpaces`/`followSpaces`): the rail and the
    /// space filter read it. Any RPC failure is silent —
    /// a daemon without spaces leaves the filter off, and
    /// other failures retry on the next connection (v1
    /// leaves `supported` null the same way); transport
    /// loss still ends the session.
    fn fetch_spaces(&mut self) -> Result<(), End> {
        let answered = self.call_rpc("spaces.list", json!({}))?;
        if let Ok(value) = answered
            && let Ok(spaces) = parse_palette_result(&PaletteCall::ListSpaces, &value)
        {
            self.post(Event::Palette {
                call: Box::new(PaletteCall::ListSpaces),
                result: Ok(spaces),
            })?;
        }
        Ok(())
    }

    /// Runs one machines/network call, settling into
    /// [`Event::Machines`]. RPC errors settle as errors (the
    /// session stands); transport loss ends the session and
    /// `session` posts the connection-lost settle.
    fn run_machines(&mut self, action: MachineAction) -> Result<(), End> {
        if action.is_mutation() {
            self.machines_in_flight = Some(action.clone());
        }
        // Retry rides that machine's own connection (v1
        // `clientFor(id)`): this machine answers locally,
        // a member over its relay socket; an unreachable
        // member settles named, session stands.
        let answered = match &action {
            MachineAction::RetryUpdate { machine_id }
                if !self.network.as_ref().is_some_and(|status| {
                    status
                        .machines
                        .iter()
                        .any(|machine| machine.local && &machine.id == machine_id)
                }) =>
            {
                self.remote_call(machine_id, action.method(), action.params())
            }
            _ => self.call_rpc(action.method(), action.params()),
        };
        self.machines_in_flight = None;
        let result = answered?.and_then(|value| parse_outcome(&action, &value));
        if let Ok(MachineOutcome::Status(status)) = &result {
            self.network = Some((**status).clone());
            self.remote_sync = true;
        }
        self.post(Event::Machines {
            action: Box::new(action),
            result,
        })
    }

    /// Runs one queued UI command, settling its outcome.
    /// RPC/HTTP failures settle as errors; transport loss
    /// mid-send ends the session and `session` posts the
    /// connection-lost settle (never faked done).
    fn run_command(&mut self, command: Command) -> Result<(), End> {
        match command {
            Command::RefreshProviders => {
                self.providers_rereads = 0;
                self.fetch_providers(Refresh::Force)
            }
            Command::LoadMoreThreads(project_id) => self.load_more_threads(&project_id),
            Command::Send(req) => {
                let (method, params) = send_call(&req);
                self.in_flight = Some(InFlight::Send);
                let mut answered = self.call_rpc_full(method, params)?;
                // A named steer whose turn ended was refused
                // before anything was recorded: queue it
                // behind the follow-ups under its own id
                // (v1 requeueRefusedSteer). A queue failure
                // settles named — never faked queued.
                let mut requeued = false;
                if req.delivery == Delivery::Steer
                    && matches!(&answered, Err(error) if error.problem.as_ref().is_some_and(|problem| problem.kind == "conflict" && problem.subject.as_deref() == Some("steer_turn_ended")))
                    && let Some(thread_id) = &req.thread_id
                {
                    answered = self.call_rpc_full(
                        "queue.add",
                        json!({
                            "id": req.message_id,
                            "thread_id": thread_id,
                            "message": message_parts(&req),
                        }),
                    )?;
                    requeued = answered.is_ok();
                }
                self.in_flight = None;
                let result = match answered {
                    Ok(value) => {
                        let thread_id = match &req.thread_id {
                            Some(id) => id.clone(),
                            None => str_field(&value, "id").to_owned(),
                        };
                        if thread_id.is_empty() {
                            Err(format!("{method} answered without a thread id"))
                        } else {
                            Ok(SendOutcome {
                                thread_id,
                                queued: requeued
                                    || req.delivery == Delivery::Queue
                                    || value
                                        .get("queued")
                                        .and_then(Value::as_bool)
                                        .unwrap_or(false),
                            })
                        }
                    }
                    Err(error) => Err(error.message),
                };
                // A created/sent thread changes the lists and
                // the open transcript.
                if let Ok(outcome) = &result {
                    self.lists_dirty = true;
                    if self.open_thread.as_deref() == Some(outcome.thread_id.as_str()) {
                        self.transcript_dirty = true;
                    }
                }
                self.post(Event::SendSettled(result))
            }
            Command::Upload(req) => {
                // HTTP upload on its own thread: a slow asset
                // POST must not stall the WS event loop.
                let endpoint = self.endpoint.clone();
                let events = self.events.clone();
                let waker = self.waker.clone();
                std::thread::spawn(move || {
                    let key = req.key;
                    let result = upload_asset(&endpoint, &req);
                    let _ = emit(&events, &waker, Event::UploadSettled { key, result });
                });
                Ok(())
            }
            Command::ExportFetch(fetch) => {
                // Remote: mint the relay grant first (the
                // same `network.client_grant` the relay
                // socket dials with), then fetch over HTTP
                // on its own thread like an upload. A
                // refused grant settles named at once.
                let grant = match &fetch.machine {
                    None => Ok(None),
                    Some(machine) => match self.call_rpc(
                        "network.client_grant",
                        json!({ "machine_id": machine, "device_id": "koko-rune-desktop" }),
                    )? {
                        Ok(value) => value
                            .get("token")
                            .and_then(Value::as_str)
                            .filter(|token| !token.is_empty())
                            .map(|token| Some(token.to_owned()))
                            .ok_or_else(|| {
                                "the local daemon minted no grant for that machine".to_owned()
                            }),
                        Err(reason) => Err(reason),
                    },
                };
                match grant {
                    Ok(grant) => {
                        let endpoint = self.endpoint.clone();
                        let events = self.events.clone();
                        let waker = self.waker.clone();
                        std::thread::spawn(move || {
                            let result = fetch_export(&endpoint, &fetch, grant.as_deref());
                            let _ = emit(
                                &events,
                                &waker,
                                Event::ExportFetched {
                                    thread_id: fetch.thread_id.clone(),
                                    export_id: fetch.export_id.clone(),
                                    result,
                                },
                            );
                        });
                        Ok(())
                    }
                    Err(reason) => self.post(Event::ExportFetched {
                        thread_id: fetch.thread_id.clone(),
                        export_id: fetch.export_id.clone(),
                        result: Err(reason),
                    }),
                }
            }
            Command::ImageFetch(fetch) => {
                // A stored asset's permanent miss is
                // remembered for the shared window (#479,
                // v1 `assetSource`/`AttachmentImage`):
                // reopening serves the failed status
                // without re-fetching (or minting a relay
                // grant); an explicit Retry bypasses. A
                // thread-file fetch has no media key in
                // v1 and always probes.
                let media = (!fetch.asset.is_empty()).then(|| {
                    media_miss_key(fetch.machine.as_deref().unwrap_or("local"), &fetch.asset)
                });
                if let Some(key) = &media
                    && let Some(status) = remembered_media_status(
                        &self.misses.cache,
                        &self.account,
                        key,
                        fetch.explicit,
                    )
                {
                    return self.post(Event::ImageFetched {
                        fetch,
                        result: Err(status),
                    });
                }
                let probe = media
                    .as_ref()
                    .map(|_| self.misses.locked().begin(&self.account));
                // Same relay-grant + own-thread shape
                // as the export fetch: a slow image
                // must not stall the WS event loop.
                let grant = match &fetch.machine {
                    None => Ok(None),
                    Some(machine) => match self.call_rpc(
                        "network.client_grant",
                        json!({ "machine_id": machine, "device_id": "koko-rune-desktop" }),
                    )? {
                        Ok(value) => value
                            .get("token")
                            .and_then(Value::as_str)
                            .filter(|token| !token.is_empty())
                            .map(|token| Some(token.to_owned()))
                            .ok_or_else(|| {
                                "the local daemon minted no grant for that machine".to_owned()
                            }),
                        Err(reason) => Err(reason),
                    },
                };
                match grant {
                    Ok(grant) => {
                        let endpoint = self.endpoint.clone();
                        let events = self.events.clone();
                        let waker = self.waker.clone();
                        let cache = Arc::clone(&self.misses.cache);
                        let account = self.account.clone();
                        std::thread::spawn(move || {
                            let result = fetch_image(&endpoint, &fetch, grant.as_deref());
                            if let (Some(key), Some(probe)) = (&media, &probe) {
                                settle_media_miss(&cache, &account, probe, key, &result);
                            }
                            let _ = emit(&events, &waker, Event::ImageFetched { fetch, result });
                        });
                        Ok(())
                    }
                    Err(_) => self.post(Event::ImageFetched {
                        fetch,
                        result: Err(0),
                    }),
                }
            }
            Command::AssetTextHead { asset_id } => {
                // Own thread like an upload: a slow
                // asset GET must not stall the WS
                // event loop.
                let endpoint = self.endpoint.clone();
                let events = self.events.clone();
                let waker = self.waker.clone();
                std::thread::spawn(move || {
                    let result = fetch_asset_text_head(&endpoint, &asset_id);
                    let _ = emit(&events, &waker, Event::AssetTextHead { asset_id, result });
                });
                Ok(())
            }
            Command::AssetBytes { asset_id } => {
                // Own thread like the head fetch.
                let endpoint = self.endpoint.clone();
                let events = self.events.clone();
                let waker = self.waker.clone();
                std::thread::spawn(move || {
                    let result = fetch_asset_bytes(&endpoint, &asset_id);
                    let _ = emit(&events, &waker, Event::AssetBytes { asset_id, result });
                });
                Ok(())
            }
            Command::SetTarget(req) => {
                self.in_flight = Some(InFlight::Target(req.thread_id.clone()));
                let answered = self.call_rpc("threads.target.set", target_params(&req))?;
                self.in_flight = None;
                self.post(Event::TargetState {
                    thread_id: req.thread_id.clone(),
                    from_set: true,
                    result: answered.map(|value| parse_target_state(&value)),
                })
            }
            Command::PalConsultation {
                thread_id,
                consultation_id,
                retry,
            } => {
                let method = if retry {
                    "threads.pal.retry"
                } else {
                    "threads.pal.stop"
                };
                let answered = self.call_rpc(
                    method,
                    json!({
                        "thread_id": thread_id,
                        "consultation_id": consultation_id,
                    }),
                )?;
                self.transcript_dirty = true;
                self.post(Event::PalConsultationSettled {
                    consultation_id,
                    retry,
                    result: answered.map(|_| ()),
                })
            }
            Command::Interrupt { thread_id } => {
                self.in_flight = Some(InFlight::Interrupt(thread_id.clone()));
                let answered =
                    self.call_rpc("threads.interrupt", json!({ "thread_id": thread_id }))?;
                self.in_flight = None;
                // The turn-end event also refetches; marking
                // dirty here settles the header either way.
                self.transcript_dirty = true;
                self.post(Event::InterruptSettled {
                    thread_id,
                    result: answered.map(|_| ()),
                })
            }
            Command::SetPermission { thread_id, mode } => {
                self.in_flight = Some(InFlight::Permission(thread_id.clone()));
                let answered = self.call_rpc(
                    "threads.update",
                    json!({ "thread_id": thread_id, "permission_mode": mode }),
                )?;
                self.in_flight = None;
                self.post(Event::PermissionSettled {
                    thread_id,
                    result: answered.map(|_| ()),
                })
            }
            Command::SetInteraction { thread_id, mode } => {
                self.in_flight = Some(InFlight::Interaction(thread_id.clone()));
                let answered = self.call_rpc(
                    "threads.update",
                    json!({ "thread_id": thread_id, "interaction_mode": mode }),
                )?;
                self.in_flight = None;
                self.post(Event::InteractionSettled {
                    thread_id,
                    result: answered.map(|_| ()),
                })
            }
            Command::Dock(fetch) => self.run_dock(*fetch),
            Command::Search(fetch) => self.run_search(*fetch),
            Command::Terminal(out) => self.run_terminal(None, *out),
            Command::RemoteTerminal { machine_id, out } => {
                self.run_terminal(Some(&machine_id), *out)
            }
            Command::Machines(action) => self.run_machines(*action),
            Command::UpdateSettings { settings, base } => {
                // Saved document replaces the held one; an RPC
                // error keeps local state (named in the log
                // surface via patches, never faked saved).
                if let Ok(saved) = self.call_rpc(
                    "settings.update",
                    json!({"settings": settings, "base": base}),
                )? {
                    self.post(Event::SettingsDoc(saved))?;
                }
                Ok(())
            }
            Command::RespondApproval {
                id,
                decision,
                response,
                reason,
            } => {
                let decision = match (response, reason) {
                    (Some(response), _) => json!({"decision": decision, "response": response}),
                    (None, Some(reason)) => json!({"decision": decision, "reason": reason}),
                    (None, None) => json!(decision),
                };
                self.in_flight = Some(InFlight::Respond(id.clone()));
                let answered = self.call_rpc(
                    "approvals.respond",
                    json!({"approval_id": id, "decision": decision}),
                )?;
                self.in_flight = None;
                self.transcript_dirty = true;
                self.post(Event::RespondSettled {
                    id,
                    result: answered.map(|_| ()),
                })
            }
            Command::SetScheduleEnabled { id, enabled } => {
                drop(self.call_rpc(
                    "schedules.set_enabled",
                    json!({"id": id, "enabled": enabled}),
                )?);
                self.r4_dirty = true;
                Ok(())
            }
            Command::Tasks(call) => self.run_tasks(*call),
            Command::AddProject(req) => {
                self.project_in_flight = Some((*req).clone());
                // The checklist sheet's scan, a group add with
                // its ticked members, or a repository add
                // (v1 `ProjectsScanReposParams`/`ProjectsAddParams`).
                // Adding lands in the active space (v1
                // `addProjectToCurrentSpace`): `space_id`
                // rides the add when a space is active.
                let mut add = json!({ "path": req.path, "name": req.name });
                if req.group {
                    add["kind"] = json!("group");
                    add["members"] = json!(req.members);
                }
                if let Some(space_id) = &req.space_id {
                    add["space_id"] = json!(space_id);
                }
                let (method, params) = if req.scan {
                    ("projects.scan_repos", json!({ "path": req.path }))
                } else {
                    ("projects.add", add)
                };
                let answered = self.call_rpc(method, params);
                self.project_in_flight = None;
                let result = answered?.and_then(|value| {
                    if req.scan {
                        return parse_scan(&value)
                            .map(|scan| crate::projects::Outcome::Scanned(Box::new(scan)));
                    }
                    let id = str_field(&value, "id");
                    let id = if id.is_empty() {
                        value
                            .get("project")
                            .map(|p| str_field(p, "id"))
                            .unwrap_or_default()
                    } else {
                        id
                    };
                    if id.is_empty() {
                        Err("projects.add answered without a project id".to_owned())
                    } else {
                        Ok(crate::projects::Outcome::Added(id.to_owned()))
                    }
                });
                if matches!(result, Ok(crate::projects::Outcome::Added(_))) {
                    // The new card joins the lists; the
                    // project_created event also refreshes.
                    self.lists_dirty = true;
                }
                self.post(Event::ProjectAdded {
                    request: req,
                    result,
                })
            }
            Command::Clone(call) => {
                use crate::projects::CloneCall;
                self.clone_in_flight = Some((*call).clone());
                // v1 `act()`: run the mutation, name its
                // refusal, then re-read the list either way.
                let mutation = match &*call {
                    CloneCall::List => None,
                    CloneCall::Start {
                        url,
                        folder,
                        shallow,
                        space_id,
                    } => Some((
                        "projects.clone.start",
                        crate::protocol::ProjectsCloneStart {
                            url: url.clone(),
                            path: folder.clone(),
                            name: None,
                            space_id: space_id.clone(),
                            shallow: *shallow,
                        }
                        .params(),
                    )),
                    CloneCall::Cancel { clone_id } => Some((
                        "projects.clone.cancel",
                        crate::protocol::projects_clone_ref_params(clone_id),
                    )),
                    CloneCall::Retry { clone_id, shallow } => Some((
                        "projects.clone.retry",
                        crate::protocol::projects_clone_retry_params(
                            clone_id,
                            if *shallow {
                                crate::protocol::CloneDepth::Shallow
                            } else {
                                crate::protocol::CloneDepth::Full
                            },
                        ),
                    )),
                    CloneCall::Dismiss { clone_id } => Some((
                        "projects.clone.dismiss",
                        crate::protocol::projects_clone_ref_params(clone_id),
                    )),
                };
                let mut error = None;
                if let Some((method, params)) = mutation {
                    match self.call_rpc(method, params) {
                        Ok(Ok(_)) => {}
                        Ok(Err(reason)) => error = Some(reason),
                        Err(end) => return Err(end),
                    }
                }
                let listed = self.call_rpc("projects.clone.list", json!({}));
                self.clone_in_flight = None;
                let result = listed?.and_then(|value| {
                    parse_clones(&value)
                        .map(|clones| crate::projects::CloneOutcome { clones, error })
                });
                if result.as_ref().is_ok_and(|outcome| {
                    outcome
                        .clones
                        .iter()
                        .any(|c| c.status == crate::projects::CloneStatus::Done)
                }) {
                    // A finished clone added a project (v1
                    // refreshLists on the done transition);
                    // the poll stops once none is cloning,
                    // so this cannot spin.
                    self.lists_dirty = true;
                }
                self.post(Event::ProjectClone { call, result })
            }
            Command::ApplyRoots { project_id, paths } => {
                self.roots_in_flight = true;
                // v1 `applyParams`: whole list, revision the
                // draft started from (0 for a new project).
                let roots: Vec<Value> = paths
                    .iter()
                    .map(|path| {
                        json!({"id": null, "path": path, "alias": null, "access": "read_only"})
                    })
                    .collect();
                let answered = self.call_rpc(
                    "projects.roots.apply",
                    json!({
                        "project_id": project_id,
                        "expected_revision": 0,
                        "roots": roots,
                    }),
                );
                self.roots_in_flight = false;
                let result = answered?.map(|_| ());
                if result.is_ok() {
                    self.lists_dirty = true;
                }
                self.post(Event::RootsApplied { result })
            }
            Command::Palette(call) => self.run_palette(*call),
            Command::SettingsCall(call) => {
                let (method, params) = call.rpc();
                let result = self.call_rpc(method, params)?;
                self.post(Event::SettingsCall { call, result })
            }
            Command::BrowserCall(call) => {
                let (method, params) = call.rpc();
                let result = self.call_rpc(method, params)?;
                self.post(Event::BrowserCall { call, result })
            }
            Command::Feature(call) => self.run_feature(*call),
            Command::Pals(action) => {
                let result = self.call_rpc(action.method(), action.params())?;
                self.post(Event::Pals { action, result })
            }
            Command::PalDesk { parent_thread_id } => {
                let answered = self.call_rpc(
                    "threads.list",
                    json!({ "parent_thread_id": parent_thread_id }),
                )?;
                let result = answered.map(|value| parse_lists(&json!({}), &value).threads);
                self.post(Event::PalDesk {
                    parent_thread_id,
                    result,
                })
            }
            Command::PalChildren { parent_id } => {
                let answered =
                    self.call_rpc("threads.list", json!({ "parent_thread_id": parent_id }))?;
                let result = answered.map(|value| crate::pals_detail::parse_children(&value));
                self.post(Event::PalChildren { parent_id, result })
            }
            Command::UnpinMessage {
                thread_id,
                message_id,
            } => {
                let answered = self.call_rpc(
                    "threads.pins.set",
                    json!({
                        "thread_id": thread_id,
                        "message_id": message_id,
                        "pinned": false,
                    }),
                )?;
                self.post(Event::UnpinSettled {
                    message_id,
                    result: answered.map(|_| ()),
                })
            }
            Command::SkillText(call) => {
                let (method, params) = call.rpc();
                let result = match call.machine() {
                    Some(machine) => self.remote_call(machine, method, params)?,
                    None => self.call_rpc(method, params)?,
                };
                self.post(Event::SkillText { call, result })
            }
            Command::PalsRemote { machine_id, action } => {
                let answered = self.remote_call(&machine_id, action.method(), action.params());
                let result = answered?;
                self.post(Event::PalsRemote {
                    machine_id,
                    action,
                    result,
                })
            }
            Command::Sessions(call) => {
                let (method, params) = call.rpc();
                self.sessions_in_flight = Some((*call).clone());
                let answered = self.call_rpc(method, params);
                self.sessions_in_flight = None;
                let result = answered?;
                if result.is_ok() && matches!(*call, crate::sessions::Call::Resume { .. }) {
                    // The resumed thread joins the lists.
                    self.lists_dirty = true;
                }
                self.post(Event::Sessions { call, result })
            }
            // Handled in poll_command; never queued.
            Command::Reconnect | Command::OpenThread(_) => Ok(()),
        }
    }

    /// Runs one palette-command call, settling into
    /// [`Event::Palette`]: settle is `threads.update
    /// {thread_id, settle: true}` (v1 org effect), archive
    /// is `threads.archive`, rename `threads.update
    /// {title}`, space create/list are `spaces.create {name}` /
    /// `spaces.list {}`. RPC errors settle named; transport
    /// loss ends the session and `session` posts the
    /// connection-lost settle via `palette_in_flight`.
    fn run_palette(&mut self, call: PaletteCall) -> Result<(), End> {
        let (method, params) = palette_call_rpc(&call);
        self.palette_in_flight = Some(call.clone());
        let answered = self.call_rpc(method, params);
        self.palette_in_flight = None;
        let result = answered?.and_then(|value| parse_palette_result(&call, &value));
        if result.is_ok()
            && matches!(
                call,
                PaletteCall::Settle { .. }
                    | PaletteCall::Snooze { .. }
                    | PaletteCall::Wake { .. }
                    | PaletteCall::Archive { .. }
                    | PaletteCall::Rename { .. }
                    | PaletteCall::Tags { .. }
                    | PaletteCall::DeleteSpace { .. }
                    | PaletteCall::PlaceProject { .. }
            )
        {
            // The settled thread's `older_at` lands with the
            // next list refresh.
            self.lists_dirty = true;
        }
        self.post(Event::Palette {
            call: Box::new(call),
            result,
        })
    }

    /// Runs one lane-C feature call, settling into
    /// [`Event::Feature`]. Migrate is two calls sequenced
    /// here (v1 migrateThread): `threads.create` seeded in
    /// the target project, then `threads.archive` the
    /// original when asked; a refused archive rides back as
    /// `archive_error` on the Ok result (the new thread
    /// runs either way, named, never buried). RPC errors
    /// settle named; transport loss settles connection-lost
    /// via `feature_in_flight`.
    fn run_feature(&mut self, call: crate::features::Call) -> Result<(), End> {
        use crate::features::Call;
        // Migrate/HandOff are sequenced (get then
        // create), so they never take this single-call
        // remote path; their arms below route every
        // leg to the thread's machine.
        if let Some(machine) = call
            .machine()
            .filter(|_| !matches!(call, Call::Migrate { .. } | Call::HandOff { .. }))
            .map(str::to_owned)
        {
            let (method, params) = call.rpc();
            self.feature_in_flight = Some(call.clone());
            let answered = self.remote_call(&machine, method, params);
            self.feature_in_flight = None;
            let result = answered?;
            return self.post(Event::Feature {
                call: Box::new(call),
                result,
            });
        }
        self.feature_in_flight = Some(call.clone());
        let answered = match &call {
            Call::Limits { .. } => {
                // Card titles ride `providers.accounts.list`;
                // v1 ignores its failure (titles fall back to
                // the account key), transport loss still ends.
                let summaries = match self.call_rpc("providers.accounts.list", json!({})) {
                    Ok(Ok(value)) => value.get("accounts").cloned().unwrap_or_else(|| json!([])),
                    Ok(Err(_)) => json!([]),
                    Err(end) => {
                        self.feature_in_flight = None;
                        return Err(end);
                    }
                };
                let (method, params) = call.rpc();
                match self.call_rpc(method, params) {
                    Ok(Ok(mut value)) => {
                        if let Some(obj) = value.as_object_mut() {
                            obj.insert("account_summaries".into(), summaries);
                        }
                        Ok(Ok(value))
                    }
                    other => other,
                }
            }
            Call::Migrate {
                thread_id,
                machine,
                from_name,
                to_name,
                to_path,
                archive,
                ..
            } => {
                // v1 migrateThread reads the thread itself
                // (provider/permission/model/effort/title/
                // cwd + transcript), so a menu pick on an
                // unselected row seeds its own conversation,
                // never the open thread's. Every leg routes
                // to the thread's machine (v1
                // `rpc({thread})`); the target project id
                // is that machine's own.
                let fetched = self.call_on(
                    machine.as_deref(),
                    "threads.get",
                    json!({ "thread_id": thread_id }),
                );
                let created = match fetched {
                    Ok(Ok(value)) => {
                        let thread = value.get("thread").cloned().unwrap_or(Value::Null);
                        let entries = value
                            .get("transcript")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        let seed = crate::features::migration_seed(
                            from_name.as_deref(),
                            str_field(&thread, "cwd"),
                            to_name,
                            to_path,
                            &crate::features::transcript_text(&crate::transcript::fold_entries(
                                &entries,
                            )),
                        );
                        self.call_on(
                            machine.as_deref(),
                            "threads.create",
                            call.migrate_create_params(&thread, &seed),
                        )
                    }
                    other => other,
                };
                match created {
                    Ok(Ok(value)) => {
                        let new_id = str_field(&value, "id").to_owned();
                        if new_id.is_empty() {
                            Ok(Err("threads.create answered without a thread id".to_owned()))
                        } else {
                            self.lists_dirty = true;
                            let mut result = json!({ "thread_id": new_id });
                            if *archive {
                                let archived = self.call_on(
                                    machine.as_deref(),
                                    "threads.archive",
                                    json!({ "thread_id": thread_id }),
                                );
                                match archived {
                                    Ok(Ok(_)) => {}
                                    Ok(Err(reason)) => {
                                        if let Some(obj) = result.as_object_mut() {
                                            obj.insert("archive_error".into(), json!(reason));
                                        }
                                    }
                                    Err(end) => {
                                        self.feature_in_flight = None;
                                        return Err(end);
                                    }
                                }
                            }
                            Ok(Ok(result))
                        }
                    }
                    other => other,
                }
            }
            Call::HandOff {
                thread_id, machine, ..
            } => {
                // v1 handOff reads the thread itself
                // (project/permission + transcript), so a
                // menu pick on an unselected row seeds its
                // own conversation on the picked agent.
                // Both legs route to the thread's machine
                // (v1 `rpc({thread})`); the create's
                // project_id comes off that machine's own
                // `threads.get` row.
                let fetched = self.call_on(
                    machine.as_deref(),
                    "threads.get",
                    json!({ "thread_id": thread_id }),
                );
                let created = match fetched {
                    Ok(Ok(value)) => {
                        let thread = value.get("thread").cloned().unwrap_or(Value::Null);
                        let entries = value
                            .get("transcript")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        let seed =
                            crate::features::handoff_seed(&crate::features::transcript_text(
                                &crate::transcript::fold_entries(&entries),
                            ));
                        self.call_on(
                            machine.as_deref(),
                            "threads.create",
                            call.handoff_create_params(&thread, &seed),
                        )
                    }
                    other => other,
                };
                match created {
                    Ok(Ok(value)) => {
                        let new_id = str_field(&value, "id").to_owned();
                        if new_id.is_empty() {
                            Ok(Err("threads.create answered without a thread id".to_owned()))
                        } else {
                            self.lists_dirty = true;
                            Ok(Ok(json!({ "thread_id": new_id })))
                        }
                    }
                    other => other,
                }
            }
            Call::QueueSteer {
                thread_id,
                id,
                message,
            } => {
                // Leaves the queue first, so the turn's end
                // cannot deliver it too (v1 steerQueued).
                let removed =
                    self.call_rpc("queue.remove", json!({ "thread_id": thread_id, "id": id }));
                match removed {
                    Ok(Ok(_)) => self.call_rpc(
                        "threads.steer",
                        json!({
                            "thread_id": thread_id,
                            "id": id,
                            "message": serde_json::from_str::<Value>(message)
                                .unwrap_or_else(|_| json!({ "parts": [] })),
                        }),
                    ),
                    other => other,
                }
            }
            Call::BranchCurrent { project_id } => {
                // v1 `readCurrentBranch` (#479): a denied
                // or gone checkout is remembered for the
                // miss window and shows no stale branch;
                // the visibility refresh and slow tick
                // share that one deadline instead of
                // re-probing. A success forgets the miss;
                // a transient failure settles as an error
                // so the composer keeps its last branch.
                let key = branch_miss_key(project_id);
                if self
                    .misses
                    .locked()
                    .lookup(&self.account, &key, false)
                    .is_some()
                {
                    Ok(Ok(json!({ "current": Value::Null })))
                } else {
                    let probe = self.misses.locked().begin(&self.account);
                    match self.call_rpc_full("git.branches", json!({ "project_id": project_id })) {
                        Ok(Ok(value)) => {
                            self.misses.locked().forget(&self.account, &key);
                            Ok(Ok(json!({
                                "current": value
                                    .get("current")
                                    .cloned()
                                    .unwrap_or(Value::Null)
                            })))
                        }
                        Ok(Err(error)) => {
                            match permanent_miss_kind_problem(
                                error.problem.as_ref().map(|problem| problem.kind.as_str()),
                            ) {
                                Some(kind) => {
                                    self.misses.locked().record(&probe, &key, kind);
                                    Ok(Ok(json!({ "current": Value::Null })))
                                }
                                None => Ok(Err(error.message)),
                            }
                        }
                        Err(end) => Err(end),
                    }
                }
            }
            _ => {
                let (method, params) = call.rpc();
                self.call_rpc(method, params)
            }
        };
        self.feature_in_flight = None;
        let result = answered?;
        if result.is_ok()
            && let Call::Migrate {
                machine: Some(machine),
                ..
            }
            | Call::HandOff {
                machine: Some(machine),
                ..
            } = &call
        {
            // v1 inserts the created thread before
            // selecting it; here the row arrives with
            // that machine's lists, so sync them before
            // the settle posts and selection finds it
            // listed instead of waiting on a local
            // refresh that cannot name it.
            let only: HashSet<String> = [machine.clone()].into_iter().collect();
            self.sync_remote_lists(Some(&only))?;
        }
        if matches!(call, Call::WtMerge { .. }) && result.is_ok() {
            // v1 refreshLists after a merge: branch state
            // in the lists paints the new head.
            self.lists_dirty = true;
        }
        if matches!(call, Call::GoalSet { .. } | Call::GoalClear { .. }) && result.is_ok() {
            // The goal reaches the agent on the next turn;
            // lists/transcript repaint from the goal event.
            self.transcript_dirty = true;
        }
        self.post(Event::Feature {
            call: Box::new(call),
            result,
        })
    }

    /// Runs one terminal request, settling into
    /// [`Event::Terminal`]. RPC errors settle named (the
    /// session stands); transport loss ends the session and
    /// `session` posts the connection-lost settle.
    fn run_terminal(
        &mut self,
        machine: Option<&str>,
        out: crate::terminal::Out,
    ) -> Result<(), End> {
        use crate::terminal::{In, Out};
        let (method, params) = out.call();
        self.term_in_flight = Some(out.clone());
        let answered = match machine {
            Some(machine) => self.remote_call(machine, method, params),
            None => self.call_rpc(method, params),
        };
        self.term_in_flight = None;
        let answered = answered?;
        let incoming = match (&out, answered) {
            (Out::List { .. }, result) => {
                In::Listed(result.map(|value| crate::terminal::parse_list(&value)))
            }
            (Out::Create { .. }, Ok(value)) => In::Created(
                crate::terminal::parse_info(&value)
                    .ok_or_else(|| "terminals.create answered without an id".to_owned()),
            ),
            (Out::Create { .. }, Err(reason)) => In::Created(Err(reason)),
            (Out::Subscribe { terminal_id }, result) => In::Subscribed {
                terminal_id: terminal_id.clone(),
                result: result.map(|_| ()),
            },
            (
                Out::Input {
                    terminal_id,
                    restore,
                    ..
                },
                result,
            ) => In::InputSettled {
                terminal_id: terminal_id.clone(),
                restore: restore.clone(),
                result: result.map(|_| ()),
            },
            (Out::Resize { terminal_id, .. }, result) => In::Resized {
                terminal_id: terminal_id.clone(),
                result: result.map(|_| ()),
            },
            (Out::Close { terminal_id }, result) => In::Closed {
                terminal_id: terminal_id.clone(),
                result: result.map(|_| ()),
            },
            (Out::Visibility { visible }, result) => In::VisibilitySettled {
                visible: *visible,
                result: result.map(|_| ()),
            },
            (Out::ActivitySet { enabled }, result) => In::ActivitySettled {
                enabled: *enabled,
                result: result.map(|_| ()),
            },
            (Out::History { .. }, result) => {
                In::History(result.map(|value| crate::terminal::parse_history(&value)))
            }
            (Out::AskHistory { .. }, result) => {
                In::AskHistory(result.map(|value| crate::terminal::parse_history(&value)))
            }
            (Out::HistoryClear, result) => In::HistoryCleared(
                result.map(|value| crate::terminal::parse_history_cleared(&value)),
            ),
        };
        self.post(Event::Terminal(incoming))
    }

    /// Runs one dock fetch/write, settling into
    /// [`Event::Dock`]. RPC errors settle as errors (the
    /// session stands); transport loss ends the session and
    /// `session` posts the connection-lost settle.
    fn run_dock(&mut self, fetch: DockFetch) -> Result<(), End> {
        if matches!(fetch, DockFetch::DiffBlob { .. }) {
            // HTTP blob on its own thread like an image
            // fetch: a slow blob must not stall the WS
            // event loop. It settles as a dock event
            // either way (unavailable/error words inside).
            let endpoint = self.endpoint.clone();
            let events = self.events.clone();
            let waker = self.waker.clone();
            std::thread::spawn(move || {
                let result = Ok(fetch_diff_blob(&endpoint, &fetch));
                let _ = emit(
                    &events,
                    &waker,
                    Event::Dock {
                        fetch: Box::new(fetch),
                        result,
                    },
                );
            });
            return Ok(());
        }
        self.dock_in_flight = Some(fetch.clone());
        let result = self.dock_call(&fetch);
        self.dock_in_flight = None;
        let result = result?;
        self.post(Event::Dock {
            fetch: Box::new(fetch),
            result,
        })
    }

    /// Runs one search fetch, settling into
    /// [`Event::Search`]. RPC errors settle as errors (the
    /// session stands); transport loss ends the session and
    /// `session` posts the connection-lost settle. A find
    /// whose days form no range fails as v1's "Check the
    /// dates" without a call.
    fn run_search(&mut self, fetch: SearchFetch) -> Result<(), End> {
        self.search_in_flight = Some(fetch.clone());
        let result = match fetch.call() {
            Some((method, params)) => self.call_rpc(method, params)?.map(|value| match &fetch {
                SearchFetch::History { status, .. } => {
                    SearchData::History(parse_thread_history(&value, *status))
                }
                SearchFetch::Find { .. } => SearchData::Find(parse_find(&value)),
            }),
            None => Err("Check the dates".to_owned()),
        };
        self.search_in_flight = None;
        self.post(Event::Search {
            fetch: Box::new(fetch),
            result,
        })
    }

    /// The RPC leg(s) of one dock fetch (v1 pane calls,
    /// recorded in `crate::dock_rpc`).
    fn dock_call(&mut self, fetch: &DockFetch) -> Result<Result<DockData, String>, End> {
        let data = match fetch {
            DockFetch::Changes {
                thread_id,
                source,
                explicit,
            } => {
                // Git status through the negative cache
                // (#479): a deleted folder's `missing` answer
                // and a denied read are remembered for the
                // window; explicit Refresh always asks. The
                // fetch carries no machine (the daemon routes
                // the thread), so the key scopes by thread.
                let key = git_status_miss_key("local", thread_id, None);
                // Lock through a cloned Arc: a guard borrowed
                // from `self.misses` in the match scrutinee
                // would live across the whole match and block
                // the `&mut self` RPC and the `&mut` settle.
                let cache = Arc::clone(&self.misses.cache);
                let remembered = {
                    let mut cache = cache
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    self.misses
                        .git
                        .remembered(&mut cache, &self.account, &key, *explicit)
                };
                let git = match remembered {
                    Some(remembered) => remembered,
                    None => {
                        let probe = self.misses.locked().begin(&self.account);
                        let answer = self
                            .call_rpc_full("git.status", json!({ "thread_id": thread_id }))?
                            .map(|result| parse_git(&result))
                            .map_err(|error| {
                                let kind = permanent_miss_kind_problem(
                                    error.problem.as_ref().map(|problem| problem.kind.as_str()),
                                );
                                (error.message, kind)
                            });
                        let mut cache = cache
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        self.misses.git.settle(
                            &mut cache,
                            &probe,
                            &self.account,
                            &key,
                            |row| row.missing,
                            answer,
                        )
                    }
                };
                let files = self
                    .call_rpc(
                        "threads.diff",
                        json!({
                            "thread_id": thread_id,
                            "source": source.params(),
                            "include_patch": false,
                        }),
                    )?
                    .map(|result| parse_diff(&result));
                // No checkpoints yet is not an error (v1).
                let turns = match self
                    .call_rpc("threads.checkpoints", json!({ "thread_id": thread_id }))?
                {
                    Ok(result) => parse_turns(&result),
                    Err(_) => Vec::new(),
                };
                let (files, base, range) = match files {
                    Ok((files, base, range)) => (Ok(files), base, range),
                    Err(reason) => (Err(reason), None, None),
                };
                Ok(DockData::Changes(Box::new(ChangesData {
                    git,
                    files,
                    base,
                    turns,
                    range,
                })))
            }
            DockFetch::DiffBlob { .. } => Ok(fetch_diff_blob(&self.endpoint, fetch)),
            DockFetch::Branches { project_id } => self
                .call_rpc(
                    "git.branches",
                    json!({ "project_id": project_id, "include_remote": true }),
                )?
                .map(|result| DockData::Branches(parse_branches(&result))),
            DockFetch::DiffLayout {
                thread_id, layout, ..
            } => self
                .call_rpc(
                    "threads.update",
                    json!({ "thread_id": thread_id, "diff_layout": layout }),
                )?
                .map(|_| DockData::DiffLayout),
            DockFetch::CopyPatch { thread_id, source } => self
                .call_rpc(
                    "threads.diff",
                    json!({
                        "thread_id": thread_id,
                        "source": source.params(),
                        "include_patch": true,
                    }),
                )?
                .map(|result| {
                    let (patch, truncated) = parse_find_patch(&result);
                    let (files, ..) = parse_diff(&result);
                    DockData::CopyPatch {
                        patch,
                        truncated,
                        binary: files
                            .iter()
                            .filter(|file| file.binary)
                            .map(|file| file.path.clone())
                            .collect(),
                        files: files.len(),
                    }
                }),
            DockFetch::FindPatch {
                thread_id,
                source,
                path,
            } => self
                .call_rpc(
                    "threads.diff",
                    json!({
                        "thread_id": thread_id,
                        "source": source.params(),
                        "path": path,
                        "include_patch": true,
                    }),
                )?
                .map(|result| {
                    let (patch, truncated) = parse_find_patch(&result);
                    DockData::FindPatch { patch, truncated }
                }),
            DockFetch::CommentPatch {
                thread_id,
                source,
                path,
            } => self
                .call_rpc(
                    "threads.diff",
                    json!({
                        "thread_id": thread_id,
                        "source": source.params(),
                        "path": path,
                        "include_patch": true,
                    }),
                )?
                .map(|result| {
                    let (patch, truncated) = parse_find_patch(&result);
                    DockData::CommentPatch { patch, truncated }
                }),
            DockFetch::DiffPatch {
                thread_id,
                source,
                path,
            } => self
                .call_rpc(
                    "threads.diff",
                    json!({
                        "thread_id": thread_id,
                        "source": source.params(),
                        "path": path,
                        "include_patch": true,
                    }),
                )?
                .map(|result| {
                    let (patch, truncated) = parse_find_patch(&result);
                    DockData::DiffPatch { patch, truncated }
                }),
            DockFetch::History {
                thread_id,
                query,
                all_branches,
                offset,
            } => {
                let mut params = json!({
                    "thread_id": thread_id,
                    "limit": HISTORY_PAGE,
                    "offset": offset,
                    "all_branches": all_branches,
                });
                if !query.is_empty() {
                    params["query"] = json!(query);
                }
                self.call_rpc("git.log", params)?.map(|result| {
                    let (commits, has_more) = parse_history(&result);
                    DockData::History { commits, has_more }
                })
            }
            DockFetch::Tree {
                project_id,
                path,
                explicit,
            } => {
                // Directory listings remember a deleted or
                // denied folder (#479, v1 Explorer
                // `fetchDir`): remounts serve the remembered
                // error, explicit Retry always probes. The
                // fetch carries no thread/root kind, so the
                // key root is the project.
                let key = directory_miss_key("local", &format!("{project_id}/{path}"));
                if let Some(entry) = self.misses.locked().lookup(&self.account, &key, *explicit) {
                    Err(match entry.kind {
                        PermanentMissKind::Permission => "Permission denied",
                        PermanentMissKind::NotFound => "No such directory",
                    }
                    .to_owned())
                } else {
                    let probe = self.misses.locked().begin(&self.account);
                    match self.call_rpc_full(
                        "files.list",
                        json!({ "project_id": project_id, "path": path }),
                    )? {
                        Ok(result) => {
                            self.misses.locked().forget(&self.account, &key);
                            Ok(DockData::Tree(parse_tree(&result)))
                        }
                        Err(error) => {
                            if let Some(kind) = permanent_miss_kind_problem(
                                error.problem.as_ref().map(|problem| problem.kind.as_str()),
                            ) {
                                self.misses.locked().record(&probe, &key, kind);
                            }
                            Err(error.message)
                        }
                    }
                }
            }
            DockFetch::Search {
                project_id,
                query,
                explicit,
            } => {
                // Search shares the root listing's miss
                // window (#479): a timed refresh is skipped
                // while the root folder's miss is remembered;
                // typed search is explicit and always asks.
                let root_key = directory_miss_key("local", &format!("{project_id}/"));
                if !explicit
                    && self
                        .misses
                        .locked()
                        .lookup(&self.account, &root_key, false)
                        .is_some()
                {
                    Ok(DockData::SearchSkipped)
                } else {
                    self.call_rpc(
                        "files.search",
                        json!({ "project_id": project_id, "query": query, "limit": 80 }),
                    )?
                    .map(|result| DockData::Search(parse_search(&result)))
                }
            }
            DockFetch::ContentSearch {
                project_id,
                thread_id,
                query,
                case_sensitive,
                whole_word,
                cursor,
                run,
            } => {
                // v1 Explorer text mode params: batches of
                // 100 chained by cursor, the panel naming
                // the thread so the daemon can supersede a
                // stale run; `cursor` rides only when set.
                let mut params = json!({
                    "project_id": project_id,
                    "query": query,
                    "case_sensitive": case_sensitive,
                    "whole_word": whole_word,
                    "limit": 100,
                    "panel": format!("explorer-content:{thread_id}"),
                });
                if let Some(cursor) = cursor {
                    params["cursor"] = json!(cursor);
                }
                self.call_rpc("files.search_content", params)?
                    .map(|result| parse_content_search(&result, *run))
            }
            DockFetch::File {
                project_id,
                path,
                encoding,
            } => {
                // v1 `readFile` params: the reopen-as
                // encoding rides only when chosen
                // (`undefined` omits it).
                let mut params = json!({
                    "project_id": project_id,
                    "path": path,
                    "max_bytes": EDITABLE_BYTES,
                });
                if let Some(encoding) = encoding {
                    params["encoding"] = json!(encoding);
                }
                self.call_rpc("files.read", params)?
                    .map(|result| DockData::File(parse_file(&result)))
            }
            DockFetch::FileSave {
                project_id,
                path,
                content,
                expected_version,
                encoding,
                convert_to_utf8,
            } => {
                // v1 `saveBuffer` params: optional fields are
                // omitted, never null (`?? undefined`).
                let mut params = json!({
                    "project_id": project_id,
                    "path": path,
                    "content": content,
                });
                if let Some(version) = expected_version {
                    params["expected_version"] = json!(version);
                }
                if let Some(encoding) = encoding {
                    params["encoding"] = json!(encoding);
                }
                if *convert_to_utf8 {
                    params["convert_to_utf8"] = json!(true);
                }
                self.call_rpc("files.write", params)?
                    .map(|result| parse_file_saved(&result))
            }
            DockFetch::Links {
                project_id,
                kind,
                state,
                offset,
            } => match kind {
                LinksKind::Pulls => self
                    .call_rpc(
                        "github.pr.list",
                        json!({
                            "project_id": project_id,
                            "state": state,
                            "limit": LINKS_LIMIT,
                        }),
                    )?
                    .map(|result| DockData::Links(parse_pulls(&result))),
                LinksKind::Issues => self
                    .call_rpc(
                        "github.issue.list",
                        json!({
                            "project_id": project_id,
                            "state": state,
                            "limit": LINKS_LIMIT,
                            "offset": offset,
                        }),
                    )?
                    .map(|result| DockData::Links(parse_issues(&result))),
            },
            DockFetch::PullDetail {
                project_id,
                number,
                repo,
            } => {
                // v1 `prCall`: repo omitted for a plain
                // project, never null.
                let mut params = json!({
                    "project_id": project_id,
                    "number": number,
                });
                if let Some(repo) = repo {
                    params["repo"] = json!(repo);
                }
                self.call_rpc("github.pr.detail", params)?
                    .and_then(|result| {
                        crate::dock_rpc::parse_pr_detail(&result)
                            .map(|detail| DockData::PullDetail(Box::new(detail)))
                            .ok_or_else(|| "the daemon returned no pull request".to_owned())
                    })
            }
            DockFetch::IssueDetail {
                project_id,
                number,
                repo,
            } => {
                // v1 `useIssue`: repo omitted for a plain
                // project, never null.
                let mut params = json!({
                    "project_id": project_id,
                    "number": number,
                });
                if let Some(repo) = repo {
                    params["repo"] = json!(repo);
                }
                self.call_rpc("github.issue.detail", params)?
                    .and_then(|result| {
                        crate::dock_rpc::parse_issue_detail(&result)
                            .map(|detail| DockData::IssueDetail(Box::new(detail)))
                            .ok_or_else(|| "the daemon returned no issue".to_owned())
                    })
            }
            DockFetch::PullTimeline {
                project_id,
                number,
                repo,
                page,
                cursor,
            } => {
                // v1 `useTimeline`: cursor/repo omitted when
                // absent, never null; page rides beside it.
                let mut params = json!({
                    "project_id": project_id,
                    "number": number,
                    "kind": "timeline",
                    "page": page,
                });
                if let Some(cursor) = cursor {
                    params["cursor"] = json!(cursor);
                }
                if let Some(repo) = repo {
                    params["repo"] = json!(repo);
                }
                self.call_rpc("github.pr.page", params)?.map(|result| {
                    DockData::PullTimeline(crate::dock_rpc::parse_pr_timeline(&result))
                })
            }
            DockFetch::PullGuide {
                project_id,
                number,
                repo,
                head_sha,
            } => {
                // v1 Guide: repo omitted when absent,
                // never null; the current head always
                // rides so the answer can mark stale.
                let params = crate::protocol::pr_guide_get_params(
                    project_id,
                    *number,
                    repo.as_deref(),
                    Some(head_sha),
                );
                self.call_rpc("github.pr.guide.get", params)?
                    .map(|result| DockData::PullGuide(crate::protocol::parse_pr_guide(&result)))
            }
            DockFetch::PullReports {
                project_id,
                repo,
                head_sha,
                artifact_id,
            } => {
                // v1 `Reports`: repo/artifact_id omitted when
                // absent (0 lists), never null.
                let mut params = json!({
                    "project_id": project_id,
                    "head_sha": head_sha,
                });
                if let Some(repo) = repo {
                    params["repo"] = json!(repo);
                }
                if *artifact_id > 0 {
                    params["artifact_id"] = json!(artifact_id);
                }
                self.call_rpc("github.actions.artifacts", params)?
                    .map(|result| DockData::PullReports(crate::dock_rpc::parse_reports(&result)))
            }
            DockFetch::PullComment {
                project_id,
                number,
                repo,
                head_sha,
                body,
                ..
            } => {
                // v1 CommentBox: repo omitted when absent,
                // never null; inline list empty for a plain
                // conversation comment.
                let mut params = json!({
                    "project_id": project_id,
                    "number": number,
                    "body": body,
                    "action": "comment",
                    "head_sha": head_sha,
                    "inline_comments": [],
                });
                if let Some(repo) = repo {
                    params["repo"] = json!(repo);
                }
                self.call_rpc("github.pr.action", params)?
                    .map(|_| DockData::PullComment)
            }
            DockFetch::PullRename {
                project_id,
                number,
                repo,
                title,
                ..
            } => {
                // v1 `useReview.rename`: repo omitted when
                // absent, never null; no head sha rides a
                // rename.
                let mut params = json!({
                    "project_id": project_id,
                    "number": number,
                    "action": "rename",
                    "title": title,
                });
                if let Some(repo) = repo {
                    params["repo"] = json!(repo);
                }
                self.call_rpc("github.pr.action", params)?
                    .map(|_| DockData::PullRename)
            }
            DockFetch::Artifacts {
                thread_id,
                before_seq,
            } => {
                let mut params = json!({ "thread_id": thread_id });
                if let Some(before) = before_seq {
                    params["before_seq"] = json!(before);
                }
                self.call_rpc("threads.artifacts.list", params)?
                    .map(|result| {
                        let (items, next_before_seq) = parse_artifacts(&result);
                        DockData::Artifacts {
                            items,
                            next_before_seq,
                        }
                    })
            }
            DockFetch::Notes => self.call_rpc("notes.list", json!({}))?.map(|result| {
                let (rows, history_since) = parse_notes(&result);
                DockData::Notes {
                    rows,
                    history_since,
                }
            }),
            DockFetch::NoteSave { thread_id, body } => self
                .call_rpc(
                    "notes.update",
                    json!({
                        "thread_id": thread_id,
                        "expected_revision": 0,
                        "body": body,
                    }),
                )?
                .and_then(|result| {
                    parse_note(&result)
                        .map(DockData::Note)
                        .ok_or_else(|| "the daemon returned no note".to_owned())
                }),
            DockFetch::NoteCreate {
                project_id,
                title,
                body,
                ..
            } => self
                .call_rpc(
                    "notes.create",
                    json!({
                        "scope": if project_id.is_some() { "project" } else { "global" },
                        "project_id": project_id,
                        "title": title,
                        "body": body,
                    }),
                )?
                .and_then(|result| {
                    parse_note(&result)
                        .map(DockData::Note)
                        .ok_or_else(|| "the daemon returned no note".to_owned())
                }),
            DockFetch::NoteGet { id } => {
                self.call_rpc("notes.get", json!({ "id": id }))?
                    .and_then(|result| {
                        parse_note(&result)
                            .map(DockData::Note)
                            .ok_or_else(|| "This note is unavailable.".to_owned())
                    })
            }
            DockFetch::NoteUpdate {
                id,
                expected_revision,
                title,
                body,
            } => {
                let mut params = json!({
                    "id": id,
                    "expected_revision": expected_revision,
                    "body": body,
                });
                if let Some(title) = title {
                    params["title"] = json!(title);
                }
                self.call_rpc("notes.update", params)?.and_then(|result| {
                    parse_note(&result)
                        .map(DockData::Note)
                        .ok_or_else(|| "the daemon returned no note".to_owned())
                })
            }
            DockFetch::GitFiles {
                thread_id,
                verb,
                paths,
            } => {
                let verb = *verb;
                let notice = if paths.len() == 1 {
                    format!("{} {}", verb.done(), paths[0])
                } else {
                    format!("{} {} files", verb.done(), paths.len())
                };
                self.call_rpc(
                    verb.method(),
                    json!({ "thread_id": thread_id, "paths": paths }),
                )?
                .map(|_| DockData::Notice(notice))
            }
            DockFetch::GitHunk {
                thread_id,
                verb,
                path,
                patch,
                what,
                ..
            } => {
                let verb = *verb;
                let notice = format!("{} {} in {}", verb.done(), what, path);
                self.call_rpc(
                    verb.method(),
                    json!({ "thread_id": thread_id, "paths": [path], "patch": patch }),
                )?
                .map(|_| DockData::Notice(notice))
            }
            DockFetch::Git { thread_id, action } => {
                let action: GitAction = *action;
                self.call_rpc(action.method(), json!({ "thread_id": thread_id }))?
                    .map(|result| {
                        if action == GitAction::CreatePr {
                            DockData::PrCreated {
                                number: result.get("number").and_then(Value::as_u64).unwrap_or(0),
                                title: str_field(&result, "title").to_owned(),
                                url: str_field(&result, "url").to_owned(),
                                state: result
                                    .get("state")
                                    .and_then(Value::as_str)
                                    .map(str::to_owned),
                            }
                        } else {
                            DockData::Notice(git_notice(action, &result))
                        }
                    })
            }
            DockFetch::Publish {
                thread_id,
                path,
                url,
                running,
            } => {
                let message = json!({ "parts": [{
                    "type": "text",
                    "text": publish_prompt(path, url.as_deref()),
                }] });
                if *running {
                    // v1 queue.add carries a client uuid; the
                    // frame id + thread make ours unique enough
                    // for the daemon's idempotency key.
                    let id = format!("dock-publish-{}-{}", thread_id, self.next_id);
                    self.call_rpc(
                        "queue.add",
                        json!({ "id": id, "thread_id": thread_id, "message": message }),
                    )?
                    .map(|_| DockData::Notice("Publishing capability check queued.".to_owned()))
                } else {
                    self.call_rpc(
                        "threads.send",
                        json!({ "thread_id": thread_id, "message": message }),
                    )?
                    .map(|_| {
                        DockData::Notice(
                            "Claude is checking which publishing tools are available.".to_owned(),
                        )
                    })
                }
            }
        };
        Ok(data)
    }
}

/// `x-koko-filename` header value. Desktop v1 sends the
/// name raw and the daemon stores the header as-is (no
/// percent-decoding), so printable ASCII goes raw; bytes
/// a header cannot carry (control, non-ASCII) percent-encode
/// as uppercase `%XX` of the UTF-8 bytes (mobile v1 shape).
fn filename_header(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for byte in name.bytes() {
        if (0x20..=0x7e).contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Where one `POST /assets` goes, parsed off the daemon's
/// WebSocket URL: exactly one trailing `/ws` segment drops
/// (a mount prefix survives), query/fragment never ride, and
/// userinfo names neither the connect target nor `Host`.
#[derive(Debug, PartialEq, Eq)]
struct UploadTarget {
    /// `wss://` daemon: the upload is HTTPS, never plain.
    secure: bool,
    /// Connect authority, port always present.
    authority: String,
    /// `Host` header value (userinfo out, as dialled).
    host_header: String,
    /// Bare host for TLS SNI / certificate name.
    host: String,
    /// Request target, mount prefix kept.
    path: String,
}

fn upload_target(ws_url: &str) -> Result<UploadTarget, String> {
    http_target(ws_url, "/assets")
}

/// [`upload_target`] for any daemon-origin HTTP path
/// (`/assets`, `/exports/{id}`, relay HTTP routes).
fn http_target(ws_url: &str, suffix: &str) -> Result<UploadTarget, String> {
    let (secure, rest) = if let Some(rest) = ws_url.strip_prefix("wss://") {
        (true, rest)
    } else if let Some(rest) = ws_url.strip_prefix("ws://") {
        (false, rest)
    } else {
        return Err(format!("upload: unsupported daemon address {ws_url}"));
    };
    let rest = rest.split(['?', '#']).next().unwrap_or(rest);
    let (authority, path) = match rest.split_once('/') {
        Some((authority, path)) => (authority, format!("/{path}")),
        None => (rest, String::new()),
    };
    let authority = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    if authority.is_empty() {
        return Err(format!("upload: unsupported daemon address {ws_url}"));
    }
    // Bare host + whether a port already rides: `[v6]:port`,
    // `host:port`, or either without one (scheme default).
    let (host, has_port) = if let Some(bracketed) = authority.strip_prefix('[') {
        match bracketed.split_once(']') {
            Some((inside, after)) => (inside.to_owned(), after.starts_with(':')),
            None => return Err(format!("upload: unsupported daemon address {ws_url}")),
        }
    } else {
        match authority.rsplit_once(':') {
            Some((name, port))
                if !name.is_empty() && port.parse::<u16>().is_ok_and(|port| port != 0) =>
            {
                (name.to_owned(), true)
            }
            _ => (authority.to_owned(), false),
        }
    };
    let authority = if has_port {
        authority.to_owned()
    } else {
        format!("{authority}:{}", if secure { 443 } else { 80 })
    };
    let prefix = path.strip_suffix("/ws").unwrap_or(&path);
    Ok(UploadTarget {
        secure,
        host_header: authority.clone(),
        authority,
        host,
        path: format!("{prefix}{suffix}"),
    })
}

/// TLS client config for uploads, built once: webpki roots,
/// the same trust tungstenite's `wss://` leg uses, HTTP/1.1
/// ALPN only (this client speaks nothing else, and offering
/// h2 to a TLS-terminating proxy would strand the request).
fn upload_tls_config() -> Result<std::sync::Arc<rustls::ClientConfig>, String> {
    static CONFIG: std::sync::OnceLock<std::sync::Arc<rustls::ClientConfig>> =
        std::sync::OnceLock::new();
    if let Some(config) = CONFIG.get() {
        return Ok(config.clone());
    }
    let mut roots = rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    // ring is the provider already shipped for the wss://
    // leg; rustls deprecates it only for lacking
    // post-quantum groups, and aws-lc-rs would add a C
    // build to the Windows deliverable for one upload.
    #[expect(
        deprecated,
        reason = "ring already ships for wss://; aws-lc-rs adds a C build"
    )]
    let provider = rustls::crypto::ring::default_provider();
    let mut config = rustls::ClientConfig::builder_with_provider(provider.into())
        .with_safe_default_protocol_versions()
        .map_err(|e| format!("upload: TLS setup failed: {e}"))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(CONFIG.get_or_init(|| std::sync::Arc::new(config)).clone())
}

/// `POST /assets` on the daemon origin: Bearer <redacted>,
/// `Content-Type` + `x-koko-filename` headers, raw bytes
/// body (v1 `uploadAsset`).
fn upload_asset(endpoint: &Endpoint, req: &UploadRequest) -> Result<AssetRow, String> {
    let target = upload_target(&endpoint.ws_url)?;
    let head = format!(
        "POST {} HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer {}\r\nContent-Type: {}\r\nx-koko-filename: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        target.path,
        target.host_header,
        endpoint.token,
        req.media_type,
        filename_header(&req.name),
        req.bytes.len(),
    );
    let mut request = head.into_bytes();
    request.extend_from_slice(&req.bytes);
    let raw = http_exchange(&target, "upload", &request)?;
    parse_asset_response(&raw)
}

/// `GET /threads/{id}/diff-blob?rev&path[&repo][&meta]`
/// on the daemon origin (v1 `diffBlobUrl` through
/// `threadClientOrNull`): Markdown legs read the document
/// text, binary legs the meta JSON. Every failure settles
/// in v1's own words — Markdown unavailable, binary side
/// error — never a dock error line. The dock carries no
/// machine id, so like its RPC legs this rides the local
/// daemon origin; a remote thread's blob settles
/// unavailable/error until the dock learns its machine.
fn fetch_diff_blob(endpoint: &Endpoint, fetch: &DockFetch) -> DockData {
    let DockFetch::DiffBlob {
        thread_id,
        want,
        rev,
        blob_path,
        repo,
        ..
    } = fetch
    else {
        return DockData::DiffBlob {
            want: BlobWant::Markdown,
            outcome: BlobOutcome::Markdown(None),
        };
    };
    let meta = *want != BlobWant::Markdown;
    let mut route = format!(
        "/threads/{}/diff-blob?rev={}&path={}",
        percent_encode(thread_id),
        percent_encode(rev),
        percent_encode(blob_path)
    );
    if let Some(repo) = repo {
        route.push_str(&format!("&repo={}", percent_encode(repo)));
    }
    if meta {
        route.push_str("&meta=true");
    }
    let answer = http_target(&endpoint.ws_url, &route).and_then(|target| {
        let head = format!(
            "GET {} HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer {}\r\nConnection: close\r\n\r\n",
            target.path, target.host_header, endpoint.token,
        );
        let raw = http_exchange(&target, "diff-blob", head.as_bytes())?;
        parse_blob_response(&raw)
    });
    let outcome = match (want, answer) {
        (BlobWant::Markdown, Ok((status, body))) if (200..300).contains(&status) => {
            BlobOutcome::Markdown(Some(String::from_utf8_lossy(&body).into_owned()))
        }
        (BlobWant::Markdown, _) => BlobOutcome::Markdown(None),
        (_, Ok((status, body))) if (200..300).contains(&status) => {
            match serde_json::from_slice::<Value>(&body) {
                Ok(value) => BlobOutcome::Binary(parse_blob_meta(&value)),
                Err(_) => BlobOutcome::Binary(BlobSide::Error(format!(
                    "Unable to inspect binary ({status})"
                ))),
            }
        }
        (_, Ok((status, _))) => BlobOutcome::Binary(BlobSide::Error(format!(
            "Unable to inspect binary ({status})"
        ))),
        (_, Err(_)) => BlobOutcome::Binary(BlobSide::Error("Not connected to daemon".to_owned())),
    };
    DockData::DiffBlob {
        want: *want,
        outcome,
    }
}

/// Parses a diff-blob response into (status, body):
/// chunked decoded, a short body against
/// `Content-Length` refused as malformed.
fn parse_blob_response(raw: &[u8]) -> Result<(u16, Vec<u8>), String> {
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "diff-blob: malformed daemon response".to_owned())?;
    let head = String::from_utf8_lossy(&raw[..split]);
    let status: u16 = head
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .ok_or_else(|| "diff-blob: malformed daemon response".to_owned())?;
    let mut body = &raw[split + 4..];
    let chunked = head.lines().any(|line| {
        line.to_ascii_lowercase().starts_with("transfer-encoding:") && line.contains("chunked")
    });
    let decoded;
    if chunked {
        decoded = decode_chunked(body)
            .ok_or_else(|| "diff-blob: malformed daemon response".to_owned())?;
        body = &decoded;
    }
    let declared = head.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim()
            .eq_ignore_ascii_case("content-length")
            .then(|| value.trim().parse::<usize>().ok())?
    });
    if declared.is_some_and(|declared| body.len() < declared) {
        return Err("diff-blob: malformed daemon response".to_owned());
    }
    Ok((status, body.to_vec()))
}

/// `GET /exports/{id}` on the thread's machine (v1
/// ExportThread `client.fetch`): local rides the daemon
/// origin with the local credential; remote rides the
/// hub relay HTTP route (`/relay/{machine}/http/…`)
/// with the minted grant as Bearer and the local
/// credential as `x-koko-relay-auth`, as the relay
/// socket dials. Bytes arrive whole where v1 streams
/// to the chosen file (docs/misc-r46.md).
fn fetch_export(
    endpoint: &Endpoint,
    fetch: &crate::export_thread::Fetch,
    grant: Option<&str>,
) -> Result<Vec<u8>, String> {
    let suffix = match (&fetch.machine, grant) {
        (Some(machine), Some(_)) => format!(
            "/relay/{}/http/exports/{}",
            percent_encode(machine),
            percent_encode(&fetch.export_id)
        ),
        (Some(_), None) => {
            return Err("the local daemon minted no grant for that machine".to_owned());
        }
        (None, _) => format!("/exports/{}", percent_encode(&fetch.export_id)),
    };
    let target = http_target(&endpoint.ws_url, &suffix)
        .map_err(|reason| reason.replacen("upload:", "export:", 1))?;
    let mut head = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer {}\r\n",
        target.path,
        target.host_header,
        grant.unwrap_or(&endpoint.token),
    );
    if grant.is_some() {
        head.push_str(&format!("x-koko-relay-auth: Bearer {}\r\n", endpoint.token));
    }
    head.push_str("Connection: close\r\n\r\n");
    let raw = http_exchange(&target, "export", head.as_bytes())?;
    parse_export_response(&raw)
}

/// `GET /threads/{id}/image?path=…` (the original,
/// no `preview` flag: the viewer shows it whole)
/// or `GET /assets/{id}` for a stored result, on
/// the thread's machine (v1 `threadImageUrl` /
/// asset source; relay shape as the export fetch).
/// Failure is the HTTP status alone (0 = transport)
/// so the viewer paints v1 `imageFailure` words.
fn fetch_image(
    endpoint: &Endpoint,
    fetch: &crate::image_viewer::Fetch,
    grant: Option<&str>,
) -> Result<Vec<u8>, u16> {
    let route = if fetch.asset.is_empty() {
        // v1 reference(): <…> destinations unwrapped.
        let path = fetch
            .path
            .strip_prefix('<')
            .and_then(|rest| rest.strip_suffix('>'))
            .unwrap_or(&fetch.path);
        format!(
            "/threads/{}/image?path={}",
            percent_encode(&fetch.thread_id),
            percent_encode(path)
        )
    } else {
        format!("/assets/{}", percent_encode(&fetch.asset))
    };
    let suffix = match (&fetch.machine, grant) {
        (Some(machine), Some(_)) => {
            format!("/relay/{}/http{route}", percent_encode(machine))
        }
        (Some(_), None) => return Err(0),
        (None, _) => route,
    };
    let target = http_target(&endpoint.ws_url, &suffix).map_err(|_| 0u16)?;
    let mut head = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer {}\r\n",
        target.path,
        target.host_header,
        grant.unwrap_or(&endpoint.token),
    );
    if grant.is_some() {
        head.push_str(&format!("x-koko-relay-auth: Bearer {}\r\n", endpoint.token));
    }
    head.push_str("Connection: close\r\n\r\n");
    let raw = http_exchange(&target, "image", head.as_bytes()).map_err(|_| 0u16)?;
    parse_image_response(&raw)
}

/// Parses the image response: 2xx with an `image/*`
/// body is the picture (chunked decoded, short
/// body refused); anything else is its status,
/// a non-image 2xx is v1's 415.
fn parse_image_response(raw: &[u8]) -> Result<Vec<u8>, u16> {
    let split = raw.windows(4).position(|w| w == b"\r\n\r\n").ok_or(0u16)?;
    let head = String::from_utf8_lossy(&raw[..split]);
    let status: u16 = head
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .ok_or(0u16)?;
    if !(200..300).contains(&status) {
        return Err(status);
    }
    let media = head.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim()
            .eq_ignore_ascii_case("content-type")
            .then(|| value.trim().split(';').next().unwrap_or_default().trim())
    });
    if !media.is_some_and(|media| media.to_ascii_lowercase().starts_with("image/")) {
        return Err(415);
    }
    let mut body = &raw[split + 4..];
    let chunked = head.lines().any(|line| {
        line.to_ascii_lowercase().starts_with("transfer-encoding:") && line.contains("chunked")
    });
    let decoded;
    if chunked {
        decoded = decode_chunked(body).ok_or(0u16)?;
        body = &decoded;
    }
    let declared = head.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim()
            .eq_ignore_ascii_case("content-length")
            .then(|| value.trim().parse::<usize>().ok())?
    });
    if let Some(declared) = declared {
        if body.len() < declared {
            return Err(0);
        }
        body = &body[..declared];
    }
    if body.is_empty() {
        return Err(415);
    }
    Ok(body.to_vec())
}

/// A bounded head of an upload for a text preview
/// (v1 `assetTextHead`): at most
/// `TEXT_PREVIEW_BYTES`, with the file's full size
/// from `Content-Range` so the preview can say
/// when it shows only the first part. `None` when
/// the upload cannot be read.
fn fetch_asset_text_head(endpoint: &Endpoint, asset_id: &str) -> Option<(Vec<u8>, u64)> {
    let suffix = format!("/assets/{}", percent_encode(asset_id));
    let target = http_target(&endpoint.ws_url, &suffix).ok()?;
    let head = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer {}\r\nRange: {}\r\nConnection: close\r\n\r\n",
        target.path,
        target.host_header,
        endpoint.token,
        crate::pasted_text::text_preview_range(),
    );
    let raw = http_exchange(&target, "preview", head.as_bytes()).ok()?;
    parse_asset_text_head_response(&raw)
}

/// An upload's full bytes (v1 `assetBytes`): the
/// whole `GET /assets/{id}` body, no Range, or
/// `None` when the upload cannot be read.
fn fetch_asset_bytes(endpoint: &Endpoint, asset_id: &str) -> Option<Vec<u8>> {
    let suffix = format!("/assets/{}", percent_encode(asset_id));
    let target = http_target(&endpoint.ws_url, &suffix).ok()?;
    let head = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer {}\r\nConnection: close\r\n\r\n",
        target.path, target.host_header, endpoint.token,
    );
    let raw = http_exchange(&target, "asset", head.as_bytes()).ok()?;
    parse_asset_bytes_response(&raw)
}

/// The body of a 2xx asset response (chunked
/// decoded, short body against `Content-Length`
/// refused), with its head for `Content-Range`.
fn asset_response_body(raw: &[u8]) -> Option<(String, Vec<u8>)> {
    let split = raw.windows(4).position(|w| w == b"\r\n\r\n")?;
    let head = String::from_utf8_lossy(&raw[..split]).into_owned();
    let status: u16 = head.split_whitespace().nth(1)?.parse().ok()?;
    if !(200..300).contains(&status) {
        return None;
    }
    let mut body = &raw[split + 4..];
    let chunked = head.lines().any(|line| {
        line.to_ascii_lowercase().starts_with("transfer-encoding:") && line.contains("chunked")
    });
    let decoded;
    if chunked {
        decoded = decode_chunked(body)?;
        body = &decoded;
    }
    let declared = head.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim()
            .eq_ignore_ascii_case("content-length")
            .then(|| value.trim().parse::<usize>().ok())?
    });
    if let Some(declared) = declared {
        if body.len() < declared {
            return None;
        }
        body = &body[..declared];
    }
    Some((head, body.to_vec()))
}

/// Parses the full-bytes response: any 2xx body
/// whole (v1 `assetBytes`).
fn parse_asset_bytes_response(raw: &[u8]) -> Option<Vec<u8>> {
    asset_response_body(raw).map(|(_, body)| body)
}

/// Parses the preview-head response: the body
/// capped at the preview bound; the full size is
/// the `Content-Range` total when it names one,
/// else the bytes in hand (v1).
fn parse_asset_text_head_response(raw: &[u8]) -> Option<(Vec<u8>, u64)> {
    let (head, body) = asset_response_body(raw)?;
    let range_total = head.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim()
            .eq_ignore_ascii_case("content-range")
            .then(|| value.rsplit('/').next()?.trim().parse::<u64>().ok())?
    });
    let bytes = body[..body.len().min(crate::pasted_text::TEXT_PREVIEW_BYTES)].to_vec();
    let total = match range_total {
        Some(total) if total > 0 => total,
        _ => u64::try_from(bytes.len()).unwrap_or(u64::MAX),
    };
    Some((bytes, total))
}

/// One HTTP/1.1 request/response on the daemon origin.
/// A `wss://` daemon gets the same request over HTTPS
/// (rustls + webpki roots, as the WS leg); the handshake
/// completes — certificate verified — before any header
/// (token included) is written, and any TLS failure is
/// named, never downgraded to plain HTTP.
fn http_exchange(target: &UploadTarget, what: &str, request: &[u8]) -> Result<Vec<u8>, String> {
    let mut tcp = TcpStream::connect(&target.authority)
        .map_err(|e| format!("{what}: daemon unreachable at {}: {e}", target.authority))?;
    let timeout = Some(Duration::from_secs(30));
    drop(tcp.set_read_timeout(timeout));
    drop(tcp.set_write_timeout(timeout));
    if target.secure {
        let name = rustls_pki_types::ServerName::try_from(target.host.as_str())
            .map_err(|_| format!("{what}: invalid TLS server name {}", target.host))?
            .to_owned();
        let conn = rustls::ClientConnection::new(upload_tls_config()?, name)
            .map_err(|e| format!("{what}: TLS setup failed for {}: {e}", target.host))?;
        let mut stream = rustls::StreamOwned::new(conn, tcp);
        // Drive the handshake to completion first: a bad
        // certificate or a plain-HTTP answer fails here,
        // before any header (token included) is sent.
        while stream.conn.is_handshaking() {
            stream
                .conn
                .complete_io(&mut stream.sock)
                .map_err(|e| format!("{what}: TLS handshake failed for {}: {e}", target.host))?;
        }
        http_over(&mut stream, what, request)
    } else {
        http_over(&mut tcp, what, request)
    }
}

/// The request/response over an established stream,
/// plain or TLS.
fn http_over<S: Read + Write>(
    stream: &mut S,
    what: &str,
    request: &[u8],
) -> Result<Vec<u8>, String> {
    stream
        .write_all(request)
        .and_then(|()| stream.flush())
        .map_err(|e| format!("{what}: write failed: {e}"))?;
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .map_err(|e| format!("{what}: read failed: {e}"))?;
    Ok(raw)
}

/// Parses the `GET /exports/{id}` response: 2xx is the
/// ZIP bytes (chunked decoded, a short body against
/// `Content-Length` refused); 404 and other statuses
/// carry v1's exact failure words.
fn parse_export_response(raw: &[u8]) -> Result<Vec<u8>, String> {
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "export: malformed daemon response".to_owned())?;
    let head = String::from_utf8_lossy(&raw[..split]);
    let status: u16 = head
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .ok_or_else(|| "export: malformed daemon response".to_owned())?;
    if status == 404 {
        return Err("The export expired. Build it again.".to_owned());
    }
    if !(200..300).contains(&status) {
        return Err(format!("The export could not be fetched ({status})."));
    }
    let mut body = &raw[split + 4..];
    let chunked = head.lines().any(|line| {
        line.to_ascii_lowercase().starts_with("transfer-encoding:") && line.contains("chunked")
    });
    let decoded;
    if chunked {
        decoded =
            decode_chunked(body).ok_or_else(|| "export: malformed chunked response".to_owned())?;
        body = &decoded;
    }
    let declared = head.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim()
            .eq_ignore_ascii_case("content-length")
            .then(|| value.trim().parse::<usize>().ok())?
    });
    if let Some(declared) = declared {
        if body.len() < declared {
            return Err("export: daemon sent a truncated archive".to_owned());
        }
        body = &body[..declared];
    }
    Ok(body.to_vec())
}

/// Parses the `POST /assets` HTTP response: any 2xx with an
/// `AssetInfo` JSON body (blank id is no upload), anything
/// else is the daemon's status line as the failure.
fn parse_asset_response(raw: &[u8]) -> Result<AssetRow, String> {
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "upload: malformed daemon response".to_owned())?;
    let head = String::from_utf8_lossy(&raw[..split]);
    let status: u16 = head
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .ok_or_else(|| "upload: malformed daemon response".to_owned())?;
    let mut body = &raw[split + 4..];
    let chunked = head.lines().any(|line| {
        line.to_ascii_lowercase().starts_with("transfer-encoding:") && line.contains("chunked")
    });
    let decoded;
    if chunked {
        decoded =
            decode_chunked(body).ok_or_else(|| "upload: malformed chunked response".to_owned())?;
        body = &decoded;
    }
    if !(200..300).contains(&status) {
        let detail = String::from_utf8_lossy(body);
        let detail = detail.trim();
        return Err(if detail.is_empty() {
            format!("upload failed (HTTP {status})")
        } else {
            format!("upload failed (HTTP {status}): {detail}")
        });
    }
    let value: Value =
        serde_json::from_slice(body).map_err(|_| "upload: daemon answered non-JSON".to_owned())?;
    let id = str_field(&value, "id").trim().to_owned();
    if id.is_empty() {
        return Err("upload: daemon answered without an asset id".to_owned());
    }
    Ok(AssetRow {
        id,
        name: str_field(&value, "name").to_owned(),
        media_type: str_field(&value, "media_type").to_owned(),
        size: value.get("size").and_then(Value::as_u64).unwrap_or(0),
    })
}

/// Minimal `Transfer-Encoding: chunked` body decoder.
fn decode_chunked(body: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut rest = body;
    loop {
        let line_end = rest.windows(2).position(|w| w == b"\r\n")?;
        let size =
            usize::from_str_radix(std::str::from_utf8(&rest[..line_end]).ok()?.trim(), 16).ok()?;
        rest = &rest[line_end + 2..];
        if size == 0 {
            return Some(out);
        }
        if rest.len() < size + 2 {
            return None;
        }
        out.extend_from_slice(&rest[..size]);
        rest = &rest[size + 2..];
    }
}

/// Epoch seconds now, for `relative_when` at fold time.
fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

/// Where one queued tasks call runs under a merged read.
enum TaskRoute {
    /// This machine's daemon (local tasks, creates).
    Local,
    /// The owning machine, over the relay (v1
    /// `ownerClient` for update/delete/restore).
    Owner(String),
    /// Named refusal: a run-starting call on another
    /// machine's task never sends its id to this daemon.
    Refuse(String),
}

/// Routes a tasks call by the last merged read's owners
/// (`(task id, machine id, machine name)`).
fn task_route(call: &TaskCall, owners: &[(String, String, String)]) -> TaskRoute {
    let owner_of = |id: &str| owners.iter().find(|(task, _, _)| task == id);
    match call {
        TaskCall::SetStatus { id, .. }
        | TaskCall::SetPriority { id, .. }
        | TaskCall::Move { id, .. }
        | TaskCall::SetTitle { id, .. }
        | TaskCall::SetBody { id, .. }
        | TaskCall::Delete { id }
        | TaskCall::Restore { id } => match owner_of(id) {
            Some((_, machine, _)) => TaskRoute::Owner(machine.clone()),
            None => TaskRoute::Local,
        },
        TaskCall::Send { id, .. } | TaskCall::Followup { id, .. } => match owner_of(id) {
            Some((_, _, name)) => TaskRoute::Refuse(format!(
                "This task lives on {name}; sending it to an agent from here isn't wired yet."
            )),
            None => TaskRoute::Local,
        },
        TaskCall::SendBatch { ids, .. } => match ids.iter().find_map(|id| owner_of(id)) {
            Some((_, _, name)) => TaskRoute::Refuse(format!(
                "Some of these tasks live on {name}; sending them to an agent from here isn't wired yet."
            )),
            None => TaskRoute::Local,
        },
        TaskCall::List { .. } | TaskCall::Create { .. } => TaskRoute::Local,
    }
}

/// Wire call for one queued tasks mutation (v1
/// `tasks/store.ts` params; list is `fetch_tasks`).
fn task_call_rpc(call: &TaskCall) -> (&'static str, Value) {
    match call {
        TaskCall::List { .. } => ("tasks.items.list", json!({})),
        TaskCall::Create { title, project_id } => (
            "tasks.items.create",
            json!({
                "scope": if project_id.is_some() { "project" } else { "global" },
                "project_id": project_id,
                "title": title,
                "status": "inbox",
            }),
        ),
        TaskCall::SetStatus { id, status } => (
            "tasks.items.update",
            json!({ "id": id, "status": status.wire() }),
        ),
        TaskCall::SetPriority { id, priority } => (
            "tasks.items.update",
            json!({ "id": id, "priority": priority }),
        ),
        TaskCall::Move {
            id,
            status,
            before_id,
        } => (
            "tasks.items.update",
            json!({ "id": id, "status": status.wire(), "before_id": before_id }),
        ),
        TaskCall::SetTitle {
            id,
            title,
            expected_revision,
        } => (
            "tasks.items.update",
            json!({
                "id": id,
                "title": title,
                "expected_revision": expected_revision,
            }),
        ),
        TaskCall::SetBody {
            id,
            body,
            expected_revision,
        } => (
            "tasks.items.update",
            json!({
                "id": id,
                "body": body,
                "expected_revision": expected_revision,
            }),
        ),
        TaskCall::Delete { id } => ("tasks.items.delete", json!({ "id": id })),
        TaskCall::Restore { id } => ("tasks.items.restore", json!({ "id": id })),
        TaskCall::Send {
            id,
            provider_kind,
            provider_instance,
            model,
            effort,
            permission_mode,
            use_worktree,
            base_branch,
            project_id,
            prompt,
            note_ids,
            ..
        } => {
            let mut params = task_send_common(&TaskSendCommon {
                provider_kind,
                provider_instance,
                model,
                effort,
                permission_mode,
                use_worktree: *use_worktree,
                base_branch,
                project_id,
                prompt,
                note_ids,
            });
            if let Some(object) = params.as_object_mut() {
                object.insert("id".into(), json!(id));
            }
            ("tasks.items.send", params)
        }
        TaskCall::SendBatch {
            ids,
            combined,
            provider_kind,
            provider_instance,
            model,
            effort,
            permission_mode,
            use_worktree,
            base_branch,
            project_id,
            prompt,
            note_ids,
            ..
        } => {
            let mut params = task_send_common(&TaskSendCommon {
                provider_kind,
                provider_instance,
                model,
                effort,
                permission_mode,
                use_worktree: *use_worktree,
                base_branch,
                project_id,
                prompt,
                note_ids,
            });
            if let Some(object) = params.as_object_mut() {
                object.insert("ids".into(), json!(ids));
                object.insert(
                    "mode".into(),
                    json!(if *combined { "combined" } else { "separate" }),
                );
            }
            ("tasks.items.send_batch", params)
        }
        TaskCall::Followup { id, text, .. } => {
            ("tasks.items.followup", json!({ "id": id, "text": text }))
        }
    }
}

/// v1 `RunComposer.send` common params, shared by the
/// single and batch sends; unset model/effort omitted,
/// never null. `message` (not `prompt`) so the daemon
/// adds the task mention + saved follow-up, as for v1
/// desktop. `use_worktree` always rides (v1 sends the
/// bool); `base_branch` only with a worktree pick (v1
/// null/undefined otherwise, dropped here).
struct TaskSendCommon<'a> {
    provider_kind: &'a str,
    provider_instance: &'a str,
    model: &'a Option<String>,
    effort: &'a Option<String>,
    permission_mode: &'a str,
    use_worktree: bool,
    base_branch: &'a Option<String>,
    project_id: &'a Option<String>,
    prompt: &'a str,
    note_ids: &'a [String],
}

fn task_send_common(common: &TaskSendCommon<'_>) -> Value {
    let mut params = json!({
        "provider": {
            "kind": common.provider_kind,
            "instance": common.provider_instance,
        },
        "permission_mode": common.permission_mode,
        "use_worktree": common.use_worktree,
        "project_id": common.project_id,
        "message": { "parts": [{ "type": "text", "text": common.prompt }] },
        "note_ids": common.note_ids,
    });
    if let Some(object) = params.as_object_mut() {
        if let Some(model) = common.model {
            object.insert("model".into(), json!(model));
        }
        if let Some(effort) = common.effort {
            object.insert("effort".into(), json!(effort));
        }
        if common.use_worktree
            && let Some(branch) = common.base_branch
        {
            object.insert("base_branch".into(), json!(branch));
        }
    }
    params
}

/// `tasks.items.send_batch` result (v1 types): started
/// rows (unparseable rows dropped, never painted wrong)
/// and skipped `(id, reason)` pairs.
fn parse_task_batch(value: &Value, now: i64) -> TaskBatchSettle {
    let started = value
        .get("started")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| parse_task(row.get("task").unwrap_or(&Value::Null), now))
                .collect()
        })
        .unwrap_or_default();
    let skipped = value
        .get("skipped")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let id = str_field(row, "id").trim().to_owned();
                    (!id.is_empty()).then(|| (id, str_field(row, "reason").to_owned()))
                })
                .collect()
        })
        .unwrap_or_default();
    TaskBatchSettle { started, skipped }
}

/// One `TaskItem` row. A row without an id, or with a
/// status this client predates, is skipped (`None`), never
/// painted wrong. `project` is named by the UI from the
/// project lists; global rows paint "Global" (v1).
fn parse_task(value: &Value, now: i64) -> Option<Task> {
    let id = str_field(value, "id").trim().to_owned();
    if id.is_empty() {
        return None;
    }
    let status = TaskStatus::from_wire(str_field(value, "status"))?;
    let project_id = str_field(value, "project_id").trim().to_owned();
    let body = str_field(value, "body").to_owned();
    let created_at = str_field(value, "created_at").to_owned();
    Some(Task {
        id,
        key: str_field(value, "key").to_owned(),
        title: str_field(value, "title").to_owned(),
        status,
        priority: usize::try_from(value.get("priority").and_then(Value::as_u64).unwrap_or(0))
            .unwrap_or(0)
            .min(4),
        project: if project_id.is_empty() {
            "Global".to_owned()
        } else {
            String::new()
        },
        project_id,
        when: relative_when(&created_at, now),
        criteria: split_criteria(&body).1,
        body,
        revision: value.get("revision").and_then(Value::as_i64).unwrap_or(0),
        rank: value.get("rank").and_then(Value::as_f64).unwrap_or(0.0),
        created_at,
        updated_at: str_field(value, "updated_at").to_owned(),
        status_changed_at: str_field(value, "status_changed_at").to_owned(),
        note_ids: value
            .get("note_ids")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(Value::as_str)
                    .map(str::trim)
                    .filter(|id| !id.is_empty())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
        source_note_id: opt_str(value, "source_note_id"),
        pending_followup: opt_str(value, "pending_followup"),
        run: parse_task_run(value),
    })
}

/// Latest run of a `TaskItem` (v1 `latestRun`: highest
/// `number`); rows without a number/state name no run.
fn parse_task_run(value: &Value) -> Option<TaskRun> {
    value
        .get("runs")
        .and_then(Value::as_array)?
        .iter()
        .filter_map(|run| {
            let number = run.get("number").and_then(Value::as_u64)?;
            let state = str_field(run, "state").trim().to_owned();
            if state.is_empty() {
                return None;
            }
            Some(TaskRun {
                number,
                state,
                thread_id: str_field(run, "thread_id").trim().to_owned(),
                provider_kind: run
                    .get("provider")
                    .map(|provider| str_field(provider, "kind").trim().to_owned())
                    .unwrap_or_default(),
                model: opt_str(run, "model"),
            })
        })
        .max_by_key(|run| run.number)
}

/// `tasks.items.list` result rows, daemon order kept (the
/// page groups by status; rank order inside a group is the
/// daemon's, as v1's manual ordering reads it).
fn parse_tasks(result: &Value, now: i64) -> Vec<Task> {
    result
        .get("tasks")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().filter_map(|row| parse_task(row, now)).collect())
        .unwrap_or_default()
}

/// `schedules.list` rows: name, listLine timing (project
/// named by the UI once lists land), enabled, project id.
fn parse_schedules(result: &Value) -> Vec<crate::settings::ScheduleRow> {
    let Some(rows) = result.get("schedules").and_then(Value::as_array) else {
        return Vec::new();
    };
    rows.iter()
        .map(|row| {
            let enabled = row.get("enabled").and_then(Value::as_bool).unwrap_or(false);
            crate::settings::ScheduleRow {
                id: str_field(row, "id").to_owned(),
                name: str_field(row, "name").to_owned(),
                line: if enabled {
                    timing_line(row.get("timing"))
                } else {
                    "Paused".to_owned()
                },
                enabled,
                project_id: str_field(row, "project_id").to_owned(),
                raw: row.to_string(),
                last_run_key: crate::settings::last_run_key(row),
                next_run_at: str_field(row, "next_run_at").to_owned(),
            }
        })
        .collect()
}

/// timingShort subset (schedules/format.ts): weekly/daily/
/// every-hours/once words for the list's second line.
fn timing_line(timing: Option<&Value>) -> String {
    let Some(timing) = timing else {
        return String::new();
    };
    let clock = |time: &str| {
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
    };
    match str_field(timing, "kind") {
        "daily" => format!("Every day at {}", clock(str_field(timing, "time"))),
        "weekly" => {
            let days: Vec<u64> = timing
                .get("days")
                .and_then(Value::as_array)
                .map(|d| d.iter().filter_map(Value::as_u64).collect())
                .unwrap_or_default();
            let at = clock(str_field(timing, "time"));
            const NAMES: [&str; 7] = [
                "Sunday",
                "Monday",
                "Tuesday",
                "Wednesday",
                "Thursday",
                "Friday",
                "Saturday",
            ];
            if days.len() == 7 {
                format!("Every day at {at}")
            } else if days == [1, 2, 3, 4, 5] {
                format!("Weekdays at {at}")
            } else if days == [0, 6] {
                format!("Weekends at {at}")
            } else if days.len() == 1 {
                format!(
                    "{}s at {at}",
                    NAMES[usize::try_from(days[0]).unwrap_or(0) % 7]
                )
            } else {
                let short: Vec<&str> = days
                    .iter()
                    .map(|d| &NAMES[usize::try_from(*d).unwrap_or(0) % 7][..3])
                    .collect();
                format!("{} at {at}", short.join(", "))
            }
        }
        "every_hours" => {
            let hours = timing.get("hours").and_then(Value::as_u64).unwrap_or(1);
            if hours == 1 {
                "Every hour".to_owned()
            } else {
                format!("Every {hours} hours")
            }
        }
        "once" => "Once".to_owned(),
        _ => "Custom timing".to_owned(),
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "session loop state; a struct would only rename it"
)]
fn session(
    events: &Sender<Event>,
    commands: &Receiver<Command>,
    waker: &rune::Waker,
    misses: &mut Misses,
    fixed: Option<&Endpoint>,
    ever_connected: &mut bool,
    open_thread: &mut Option<String>,
    pending: &mut VecDeque<Command>,
    records: &mut RemoteRecordStore,
) -> End {
    let endpoint = match fixed {
        Some(endpoint) => endpoint.clone(),
        None => match resolve() {
            Ok(endpoint) => endpoint,
            Err(reason) => return End::Retry(reason),
        },
    };
    let mut request = match endpoint.ws_url.as_str().into_client_request() {
        Ok(request) => request,
        Err(err) => return End::Retry(format!("invalid daemon address: {err}")),
    };
    let auth = match format!("Bearer {}", endpoint.token).parse() {
        Ok(auth) => auth,
        Err(_) => return End::Pairing,
    };
    request
        .headers_mut()
        .insert(tungstenite::http::header::AUTHORIZATION, auth);
    let mut config = WebSocketConfig::default();
    config.max_message_size = Some(MAX_FRAME_BYTES);
    config.max_frame_size = Some(MAX_FRAME_BYTES);
    let (mut ws, _response) =
        match tungstenite::client::connect_with_config(request, Some(config), 0) {
            Ok(pair) => pair,
            Err(tungstenite::Error::Http(response)) if response.status().as_u16() == 401 => {
                return End::Pairing;
            }
            Err(err) => {
                return End::Retry(format!("daemon unreachable at {}: {err}", endpoint.ws_url));
            }
        };
    // Read ticks keep commands/heartbeat responsive on the
    // blocking socket.
    let tcp = match ws.get_mut() {
        MaybeTlsStream::Plain(stream) => stream,
        MaybeTlsStream::Rustls(stream) => &mut stream.sock,
        _ => return End::Retry("unsupported daemon transport".into()),
    };
    drop(tcp.set_read_timeout(Some(READ_TICK)));
    drop(tcp.set_nodelay(true));

    // Connected or reconnected: what the daemon
    // records may have changed while this app did
    // not hear it (v1 `reread` on open, the open
    // thread included).
    let mut record_loads = records.parents();
    if let Some(open) = open_thread
        && !record_loads.contains(open)
    {
        record_loads.push(open.clone());
    }
    let account = account_of(&endpoint);
    let mut client = Client {
        ws,
        endpoint,
        misses,
        account,
        pending: std::mem::take(pending),
        providers_at: None,
        providers_rereads: 0,
        in_flight: None,
        target_dirty: open_thread.is_some(),
        dock_in_flight: None,
        tasks_in_flight: None,
        search_in_flight: None,
        term_in_flight: None,
        machines_in_flight: None,
        project_in_flight: None,
        clone_in_flight: None,
        roots_in_flight: false,
        palette_in_flight: None,
        feature_in_flight: None,
        sessions_in_flight: None,
        next_id: 1,
        events,
        commands,
        waker,
        last_seq: 0,
        subscription_id: None,
        lists_dirty: false,
        activity_at: None,
        // The open thread reads its children on connect
        // (v1 `loadSelectedChildren` at mount).
        child_loads: open_thread.iter().cloned().collect(),
        last_projects: Vec::new(),
        last_archived: Vec::new(),
        last_complete: true,
        last_cursor: false,
        last_head: 0,
        list_state: ThreadListState::default(),
        spaces_dirty: false,
        last_refresh: Instant::now(),
        open_thread: open_thread.clone(),
        transcript_dirty: open_thread.is_some(),
        r4_dirty: false,
        remotes: HashMap::new(),
        network: None,
        remote_lists: Vec::new(),
        remote_sync: false,
        network_reread: false,
        remote_dirty: HashSet::new(),
        remote_activity_at: HashMap::new(),
        remote_child_loads: Vec::new(),
        remote_idle_turns: Vec::new(),
        task_owners: Vec::new(),
        records: std::mem::take(records),
        record_loads,
        record_read: HashSet::new(),
        record_unsupported: false,
    };
    let end = serve_session(&mut client, ever_connected);
    // The busy-waited RPC never answered: it may or may not
    // have landed, so the settle says exactly that and the
    // draft/pick stays for the user to decide.
    let lost = match client.in_flight.take() {
        Some(InFlight::Send) => Some(Event::SendSettled(Err(
            "connection lost while sending \u{2014} message may not have been sent".to_owned(),
        ))),
        Some(InFlight::Target(thread_id)) => Some(Event::TargetState {
            thread_id,
            from_set: true,
            result: Err(
                "connection lost while switching model \u{2014} switch may not have applied"
                    .to_owned(),
            ),
        }),
        Some(InFlight::Permission(thread_id)) => Some(Event::PermissionSettled {
            thread_id,
            result: Err(
                "connection lost while switching permission \u{2014} switch may not have applied"
                    .to_owned(),
            ),
        }),
        Some(InFlight::Interaction(thread_id)) => Some(Event::InteractionSettled {
            thread_id,
            result: Err(
                "connection lost while switching interaction mode \u{2014} switch may not have applied"
                    .to_owned(),
            ),
        }),
        Some(InFlight::Respond(id)) => Some(Event::RespondSettled {
            id,
            result: Err(
                "connection lost while sending your choice \u{2014} it may not have landed"
                    .to_owned(),
            ),
        }),
        Some(InFlight::Interrupt(thread_id)) => Some(Event::InterruptSettled {
            thread_id,
            result: Err(
                "connection lost while stopping \u{2014} the turn may still be running".to_owned(),
            ),
        }),
        None => None,
    };
    if let Some(event) = lost {
        let _ = emit(events, waker, event);
    }
    if let Some(call) = client.tasks_in_flight.take() {
        // May or may not have landed; the settle says so and
        // the draft/row stays for the user to decide.
        let event = match call {
            TaskCall::List { .. } => Event::TasksList(Err("connection lost while loading".into())),
            call => Event::TaskSettled {
                call: Box::new(call),
                result: Err("connection lost \u{2014} the change may not have applied".into()),
                batch: None,
            },
        };
        let _ = emit(events, waker, event);
    }
    if let Some(out) = client.term_in_flight.take() {
        let _ = emit(events, waker, Event::Terminal(out.lost()));
    }
    if let Some(request) = client.project_in_flight.take() {
        let reason = if request.scan {
            "connection lost while looking for repositories".to_owned()
        } else {
            "connection lost while adding the project \u{2014} it may not have been added"
                .to_owned()
        };
        let _ = emit(
            events,
            waker,
            Event::ProjectAdded {
                request: Box::new(request),
                result: Err(reason),
            },
        );
    }
    if let Some(call) = client.clone_in_flight.take() {
        let _ = emit(
            events,
            waker,
            Event::ProjectClone {
                call: Box::new(call),
                result: Err(
                    "connection lost while talking to kokod \u{2014} the clone may still be running"
                        .to_owned(),
                ),
            },
        );
    }
    if client.roots_in_flight {
        client.roots_in_flight = false;
        let _ = emit(
            events,
            waker,
            Event::RootsApplied {
                result: Err(
                    "connection lost while saving the folders \u{2014} they may not have been saved"
                        .to_owned(),
                ),
            },
        );
    }
    if let Some(action) = client.machines_in_flight.take() {
        let _ = emit(
            events,
            waker,
            Event::Machines {
                action: Box::new(action),
                result: Err(
                    "connection lost while updating machines \u{2014} change may not have applied"
                        .to_owned(),
                ),
            },
        );
    }
    if let Some(call) = client.palette_in_flight.take() {
        let _ = emit(
            events,
            waker,
            Event::Palette {
                call: Box::new(call),
                result: Err("connection lost \u{2014} the change may not have applied".to_owned()),
            },
        );
    }
    if let Some(call) = client.sessions_in_flight.take() {
        let _ = emit(
            events,
            waker,
            Event::Sessions {
                call: Box::new(call),
                result: Err("connection lost \u{2014} the change may not have applied".to_owned()),
            },
        );
    }
    if let Some(call) = client.feature_in_flight.take() {
        let _ = emit(
            events,
            waker,
            Event::Feature {
                call: Box::new(call),
                result: Err("connection lost \u{2014} the change may not have applied".to_owned()),
            },
        );
    }
    if let Some(fetch) = client.dock_in_flight.take() {
        let _ = emit(
            events,
            waker,
            Event::Dock {
                fetch: Box::new(fetch),
                result: Err("connection lost while loading".to_owned()),
            },
        );
    }
    if let Some(fetch) = client.search_in_flight.take() {
        let _ = emit(
            events,
            waker,
            Event::Search {
                fetch: Box::new(fetch),
                result: Err("connection lost while searching".to_owned()),
            },
        );
    }
    *open_thread = client.open_thread.clone();
    *pending = std::mem::take(&mut client.pending);
    *records = std::mem::take(&mut client.records);
    match end {
        Ok(()) => End::Shutdown,
        Err(end) => end,
    }
}

fn serve_session(client: &mut Client<'_>, ever_connected: &mut bool) -> Result<(), End> {
    let info = client.call_or_end("daemon.info", json!({}))?;
    let version = info
        .get("protocol_version")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if version != PROTOCOL_VERSION {
        return Err(End::Retry(format!(
            "daemon protocol version {version}, expected {PROTOCOL_VERSION}"
        )));
    }
    client.post(Event::Info {
        hostname: str_field(&info, "hostname").to_owned(),
        features: info
            .get("features")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
        environment_id: str_field(&info, "environment_id").to_owned(),
        scopes: info
            .get("scopes")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
        version: str_field(&info, "version").to_owned(),
        protocol_version: version,
        os: str_field(&info, "os").to_owned(),
        arch: str_field(&info, "arch").to_owned(),
        data_dir: str_field(&info, "data_dir").to_owned(),
    })?;
    let lists = client.fetch_lists()?;
    client.last_seq = lists.head_seq;
    let head_seq = lists.head_seq;
    client.post(Event::Lists(Box::new(lists)))?;
    let subscribed = client.call_or_end("events.subscribe", json!({ "after_seq": head_seq }))?;
    client.subscription_id = subscription_id_of(&subscribed);
    *ever_connected = true;
    client.post(Event::Conn(Conn::Connected))?;
    // Live picker catalog; failure keeps the seeded catalog
    // and never ends the session.
    client.fetch_providers(Refresh::Cached)?;
    client.fetch_r4()?;
    // Tasks feed (v1 useTasksFeed at workspace mount): the
    // page and palette read it; failure settles into the
    // page's LoadFailure state, never ends the session.
    client.fetch_tasks(crate::settings::On::No)?;
    // Before machines: bootstrap event order stays stable
    // for the fake-daemon sessions that drain to Machines.
    client.fetch_spaces()?;
    client.fetch_machines()?;

    let mut heartbeat_at = Instant::now() + HEARTBEAT;
    loop {
        client.poll_command()?;
        if client.target_dirty {
            // Before queued picks, so the get settles first
            // and a switch never races the adopt.
            client.target_dirty = false;
            client.fetch_target()?;
            continue;
        }
        if let Some(command) = client.pending.pop_front() {
            client.run_command(command)?;
            continue;
        }
        if client.providers_at.is_some_and(|at| Instant::now() >= at) {
            client.providers_at = None;
            client.fetch_providers(Refresh::Cached)?;
            client.fetch_r4()?;
            continue;
        }
        if client.transcript_dirty && client.last_refresh.elapsed() >= REFRESH_MIN_GAP {
            client.transcript_dirty = false;
            client.last_refresh = Instant::now();
            client.fetch_transcript()?;
            continue;
        }
        if client.r4_dirty && client.last_refresh.elapsed() >= REFRESH_MIN_GAP {
            client.r4_dirty = false;
            client.last_refresh = Instant::now();
            client.fetch_r4()?;
            continue;
        }
        if client.network_reread {
            client.network_reread = false;
            client.fetch_machines()?;
            continue;
        }
        if client.remote_sync || !client.remote_dirty.is_empty() {
            let only = if client.remote_sync {
                None
            } else {
                Some(std::mem::take(&mut client.remote_dirty))
            };
            client.remote_sync = false;
            client.remote_dirty.clear();
            client.sync_remote_lists(only.as_ref())?;
            continue;
        }
        if client.spaces_dirty {
            client.spaces_dirty = false;
            client.fetch_spaces()?;
            continue;
        }
        if client.activity_at.is_some_and(|at| Instant::now() >= at) {
            client.activity_at = None;
            client.refresh_activity()?;
            continue;
        }
        let remote_due: Vec<String> = client
            .remote_activity_at
            .iter()
            .filter(|(_, at)| Instant::now() >= **at)
            .map(|(machine, _)| machine.clone())
            .collect();
        if !remote_due.is_empty() {
            for machine in remote_due {
                client.remote_activity_at.remove(&machine);
                client.remote_dirty.insert(machine);
            }
            continue;
        }
        if !client.child_loads.is_empty() {
            client.load_children()?;
            continue;
        }
        if !client.remote_child_loads.is_empty() {
            client.load_remote_children()?;
            continue;
        }
        if !client.record_loads.is_empty() {
            client.load_remote_records()?;
            continue;
        }
        if client.lists_dirty && client.last_refresh.elapsed() >= REFRESH_MIN_GAP {
            client.lists_dirty = false;
            client.last_refresh = Instant::now();
            let lists = client.fetch_lists()?;
            client.last_seq = client.last_seq.max(lists.head_seq);
            client.post(Event::Lists(Box::new(lists)))?;
            continue;
        }
        if Instant::now() >= heartbeat_at {
            // The daemon sends no pings; liveness is ours.
            client.call_or_end("daemon.info", json!({}))?;
            heartbeat_at = Instant::now() + HEARTBEAT;
            continue;
        }
        client.drain_remotes()?;
        let Some(text) = client.read_text()? else {
            continue;
        };
        if let Frame::Notification { method, params } = parse_frame(&text) {
            client.on_notification(&method, &params)?;
        }
    }
}

#[cfg(test)]
mod tests {
    /// `projects.clone.list` parse: daemon order, progress
    /// and problem hint kept, id-less rows dropped, unknown
    /// status reads as cloning, missing list is an error.
    #[test]
    fn parse_clones_keeps_rows_progress_and_hint() {
        let clones = super::parse_clones(&serde_json::json!({"clones": [
            {"id": "c1", "name": "delta", "path": "/home/grope/delta",
             "shallow": true, "status": "cloning",
             "progress": {"phase": "fetching", "percent": 42,
                          "bytes_done": 18400000, "bytes_per_sec": null}},
            {"id": "", "name": "ghost", "status": "done"},
            {"id": "c2", "name": "legacy", "path": "/home/grope/legacy",
             "status": "failed",
             "problem": {"title": "Clone failed", "hint": "Too large."}},
            {"id": "c3", "name": "odd", "status": "from_the_future"},
        ]}))
        .expect("list parses");
        assert_eq!(clones.len(), 3);
        assert_eq!(clones[0].status, crate::projects::CloneStatus::Cloning);
        assert!(clones[0].shallow);
        assert_eq!(clones[0].progress.as_ref().map(|p| p.percent), Some(42));
        assert_eq!(
            clones[0].progress.as_ref().and_then(|p| p.bytes_per_sec),
            None
        );
        assert_eq!(clones[1].problem.as_deref(), Some("Too large."));
        assert_eq!(clones[2].status, crate::projects::CloneStatus::Cloning);
        assert!(super::parse_clones(&serde_json::json!({})).is_err());
    }

    use super::*;

    #[test]
    fn normalize_tags_matches_v1_bounds() {
        assert_eq!(
            normalize_tags(vec!["  Urgent  now ", "urgent now", "", "beta"]),
            vec!["Urgent now", "beta"]
        );
        assert_eq!(normalize_tags(vec!["x".repeat(30).as_str()])[0].len(), 24);
        assert_eq!(
            normalize_tags(
                (0..10)
                    .map(|i| ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"][i])
                    .collect()
            )
            .len(),
            8
        );
    }

    #[test]
    fn normalizes_addresses() {
        assert_eq!(normalize_ws_url("127.0.0.1:4174"), "ws://127.0.0.1:4174/ws");
        assert_eq!(normalize_ws_url("http://host:4173"), "ws://host:4173/ws");
        assert_eq!(normalize_ws_url("https://host"), "wss://host:4173/ws");
        assert_eq!(normalize_ws_url("ws://host:9/ws"), "ws://host:9/ws");
        assert_eq!(normalize_ws_url("host:9/ws/"), "ws://host:9/ws");
        assert_eq!(normalize_ws_url("HTTP://host"), "ws://host:4173/ws");
        assert_eq!(normalize_ws_url("[::1]"), "ws://[::1]:4173/ws");
        assert_eq!(normalize_ws_url("::1"), "ws://[::1]:4173/ws");
        assert_eq!(normalize_ws_url("host:"), "ws://host:4173/ws");
        assert_eq!(
            normalize_ws_url("host:9?token=abc"),
            "ws://host:9/ws?token=abc"
        );
        assert_eq!(normalize_ws_url("  host  "), "ws://host:4173/ws");
        assert_eq!(normalize_ws_url(""), "");
        // Port zero names no daemon (v1 address.ts).
        assert!(!usable_authority(&normalize_ws_url("host:0")));
        assert!(!usable_authority(&normalize_ws_url("https://host:0")));
        assert!(usable_authority(&normalize_ws_url("host:4173")));
    }

    struct ScratchDir(PathBuf);

    impl ScratchDir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir()
                .join(format!("koko-rune-discovery-{name}-{}", std::process::id()));
            drop(std::fs::remove_dir_all(&dir));
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn write(&self, name: &str, contents: &str) {
            std::fs::write(self.0.join(name), contents).unwrap();
        }
    }

    impl Drop for ScratchDir {
        fn drop(&mut self) {
            drop(std::fs::remove_dir_all(&self.0));
        }
    }

    #[test]
    fn resolve_env_pair_wins_and_partial_env_falls_through() {
        let dir = ScratchDir::new("env");
        dir.write("daemon.token", "file-token");
        dir.write("daemon.port", "9999");
        let ep = resolve_with(
            Some(" https://example.test ".into()),
            Some(" env-token ".into()),
            Some(&dir.0),
        )
        .unwrap();
        assert_eq!(ep.ws_url, "wss://example.test:4173/ws");
        assert_eq!(ep.token, "env-token");
        // Lone/blank/hostless env never produces an
        // unauthenticated or undialable endpoint.
        for (url, token) in [
            (Some("host:1".into()), None),
            (None, Some("tok".into())),
            (Some("ws://".into()), Some("tok".into())),
            (Some("ws://daemon.test:abc".into()), Some("tok".into())),
            (Some("host:1".into()), Some(String::new())),
        ] {
            let ep = resolve_with(url, token, Some(&dir.0)).unwrap();
            assert_eq!(ep.ws_url, "ws://127.0.0.1:9999/ws");
            assert_eq!(ep.token, "file-token");
        }
    }

    #[test]
    fn resolve_files_listen_beats_port_and_garbage_errors() {
        let dir = ScratchDir::new("files");
        let err = resolve_with(None, None, Some(&dir.0)).unwrap_err();
        assert!(err.contains("no daemon.token"), "{err}");
        dir.write("daemon.token", " tok\n");
        let err = resolve_with(None, None, Some(&dir.0)).unwrap_err();
        assert!(err.contains("no daemon.port"), "{err}");
        dir.write("daemon.port", "4321");
        dir.write("daemon.listen", "192.168.1.5:5000\n");
        let ep = resolve_with(None, None, Some(&dir.0)).unwrap();
        assert_eq!(ep.ws_url, "ws://192.168.1.5:5000/ws");
        assert_eq!(ep.token, "tok");
        // Garbage listen outranks the port file: error, no
        // silent dial of a different address.
        dir.write("daemon.listen", "daemon.test:abc");
        let err = resolve_with(None, None, Some(&dir.0)).unwrap_err();
        assert!(err.contains("invalid daemon.listen"), "{err}");
        std::fs::remove_file(dir.0.join("daemon.listen")).unwrap();
        for port in ["abc", "0", "65536", "+4321"] {
            dir.write("daemon.port", port);
            let err = resolve_with(None, None, Some(&dir.0)).unwrap_err();
            assert!(err.contains("invalid daemon.port"), "{port}: {err}");
        }
    }

    #[test]
    fn backoff_doubles_to_cap_and_resets() {
        let mut b = Backoff::default();
        let ceilings: Vec<_> = (0..7)
            .map(|_| {
                let ceiling = b.ceiling();
                b.next_delay(0.0);
                ceiling
            })
            .collect();
        assert_eq!(
            ceilings,
            [500, 1_000, 2_000, 4_000, 8_000, 15_000, 15_000].map(Duration::from_millis)
        );
        b.reset();
        assert_eq!(b.ceiling(), Duration::from_millis(500));
    }

    #[test]
    fn backoff_jitter_scales_clamps_and_nan_is_ceiling() {
        let mut b = Backoff::default();
        assert_eq!(b.next_delay(0.25), Duration::from_millis(125));
        assert_eq!(b.next_delay(-3.0), Duration::ZERO);
        assert_eq!(b.next_delay(7.5), Duration::from_secs(2));
        assert_eq!(b.next_delay(f64::NAN), Duration::from_secs(4));
        for _ in 0..100 {
            assert!(b.next_delay(1.0) <= Duration::from_secs(15));
        }
    }

    #[test]
    fn parse_frame_classifies_responses_and_notifications() {
        assert_eq!(
            parse_frame(r#"{"id":3,"result":{"head_seq":41}}"#),
            Frame::Response {
                id: 3,
                result: Ok(json!({"head_seq": 41})),
            }
        );
        // Error wins over a result in the same frame.
        assert_eq!(
            parse_frame(r#"{"id":3,"result":1,"error":{"message":"busy"}}"#),
            Frame::Response {
                id: 3,
                result: Err(RpcError {
                    message: "busy".into(),
                    code: None,
                    problem: None,
                }),
            }
        );
        // Server-initiated even with an id: never resolves a call.
        assert_eq!(
            parse_frame(r#"{"id":3,"method":"event","params":{"event":{"seq":1}}}"#),
            Frame::Notification {
                method: "event".into(),
                params: json!({"event": {"seq": 1}}),
            }
        );
        // Structured `data.problem` + code survive (v1
        // `problemOf`); an unknown kind drops to legacy.
        assert_eq!(
            parse_frame(
                r#"{"id":4,"error":{"code":-32014,"message":"Too many calls in flight","data":{"problem":{"kind":"conflict","subject":"busy","retryable":true}}}}"#
            ),
            Frame::Response {
                id: 4,
                result: Err(RpcError {
                    message: "Too many calls in flight".into(),
                    code: Some(-32014),
                    problem: Some(Box::new(TaskProblem {
                        kind: "conflict".into(),
                        subject: Some("busy".into()),
                        title: None,
                        hint: None,
                    })),
                }),
            }
        );
        assert_eq!(
            parse_frame(
                r#"{"id":5,"error":{"code":-32603,"message":"boom","data":{"problem":{"kind":"wat"}}}}"#
            ),
            Frame::Response {
                id: 5,
                result: Err(RpcError {
                    message: "boom".into(),
                    code: Some(-32603),
                    problem: None,
                }),
            }
        );
        for junk in ["", "nope", "[]", r#"{"id":"3","result":1}"#, "{}"] {
            assert_eq!(parse_frame(junk), Frame::Ignore, "{junk}");
        }
    }

    #[test]
    fn thread_list_cursor_matches_v1() {
        // Bounded first list (v1 `applyThreadList`
        // full): omitted counts ride, settled rows
        // already loaded seed the page offset, the
        // running row and the summary row do not.
        let mut state = ThreadListState::default();
        let answer = |threads: Value| parse_lists(&json!({}), &threads);
        state.apply(
            &ListRequest::Full,
            &answer(json!({
                "threads": [
                    {"id": "run", "project_id": "p1", "status": "running"},
                    {"id": "s1", "project_id": "p1", "older_at": "2026-11-01T00:00:00Z"},
                    {"id": "s2", "project_id": "p1", "older_at": "2026-10-31T00:00:00Z"},
                    {"id": "pin", "project_id": "p1", "pinned": true},
                ],
                "activity": [{"thread_id": "run", "state": "working"}],
                "omitted": [{"project_id": "p1", "count": 40},
                            {"project_id": "p2", "count": 0},
                            {"project_id": "", "count": 3}],
                "head_seq": 10,
            })),
        );
        assert_eq!(state.head_seq, Some(10));
        assert_eq!(state.omitted, [("p1".to_owned(), 40)]);
        assert_eq!(state.loaded_settled.get("p1"), Some(&2));
        // A page adds its rows first, updates the
        // left count and offset, and keeps the cursor.
        state.apply(
            &ListRequest::Page {
                project_id: "p1".to_owned(),
                offset: 2,
            },
            &answer(json!({
                "threads": [
                    {"id": "s3", "project_id": "p1", "older_at": "2026-10-30T00:00:00Z"},
                    {"id": "s4", "project_id": "p1", "older_at": "2026-10-29T00:00:00Z"},
                ],
                "omitted": [{"project_id": "p1", "count": 38}],
                "head_seq": 99,
            })),
        );
        let ids: Vec<&str> = state.threads.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(ids, ["s3", "s4", "run", "s1", "s2", "pin"]);
        assert_eq!(state.omitted, [("p1".to_owned(), 38)]);
        assert_eq!(state.loaded_settled.get("p1"), Some(&4));
        assert_eq!(state.head_seq, Some(10), "a page keeps the cursor");
        // Changed rows since the cursor: archived
        // leaves, new rows go first, a changed row
        // with no summary clears its signals, and
        // the cursor only moves forward.
        state.apply(
            &ListRequest::Since,
            &answer(json!({
                "threads": [
                    {"id": "s1", "project_id": "p1", "status": "archived"},
                    {"id": "run", "project_id": "p1", "status": "idle"},
                    {"id": "new", "project_id": "p1"},
                ],
                "head_seq": 12,
            })),
        );
        let ids: Vec<&str> = state.threads.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(ids, ["new", "s3", "s4", "run", "s2", "pin"]);
        assert!(state.signals.is_empty(), "changed row cleared");
        assert_eq!(state.head_seq, Some(12));
        assert_eq!(state.omitted, [("p1".to_owned(), 38)]);
        // A daemon without cursors answers the full
        // list: no cursor, no omitted, no offset.
        state.apply(
            &ListRequest::Full,
            &answer(json!({
                "threads": [{"id": "only", "project_id": "p1"}],
                "omitted": [{"project_id": "p1", "count": 5}],
            })),
        );
        assert_eq!(state.head_seq, None);
        assert!(state.omitted.is_empty());
        assert!(state.loaded_settled.is_empty());
        assert_eq!(state.threads.len(), 1);
    }

    #[test]
    fn parse_lists_decodes_sidebar_rows_and_head() {
        let lists = parse_lists(
            &json!({"projects": [
                {"id": "p1", "name": "Alpha", "space_id": "sp-work",
                 "repo": {"root_commit": "r1", "root_commits": ["r2", "r1"],
                          "remote": "github.com/a/alpha"}},
                {"id": "g1", "name": "Group", "kind": "group",
                 "members": [{"path": "api", "name": "api", "status": "ok"},
                             {"path": "web", "name": "web", "status": "missing"},
                             {"path": "docs", "name": "docs", "status": "ok"}],
                 "repos": [{"root_commit": "api"}, {"remote": "github.com/a/web"}, {}]},
                {"id": "p2", "name": "Beta", "space_id": null},
                {"id": "", "name": "junk"},
            ]}),
            &json!({
                "threads": [
                    {"id": "t1", "project_id": "p1", "title": "Pin me", "pinned": true,
                     "provider": {"kind": "claude-code", "instance": "work"},
                     "keep_out_of_older": true,
                     "worktree": {"path": "/wt/t1", "branch": "koko/t1"},
                     "updated_at": "2026-11-02T09:00:00Z"},
                    {"id": "t2", "project_id": "p1", "title": "Broke", "status": "failed",
                     "older_at": "2026-11-01T08:00:00Z",
                     "coordinator_project_id": "p1"},
                    {"id": "t3", "project_id": FREE_CHAT_PROJECT_ID, "title": "Free"},
                    {"id": "t4", "project_id": "p1", "title": "Kid",
                     "subagent": {"started_at": "2026-11-02T09:02:00Z",
                                  "status": "stopped",
                                  "completed_at": "2026-11-02T09:05:00Z"},
                     "created_at": "2026-11-02T09:03:00Z",
                     "parent_thread_id": "pal-thread",
                     "delegation": {"started_at": "2026-11-02T09:01:00Z",
                                    "status": "completed"}},
                    {"id": "t5", "project_id": "p1", "title": "Old", "status": "archived"},
                    {"id": "t6", "project_id": "p1", "title": "Remote kid",
                     "delegation": {"status": "cancelled",
                                    "completed_at": "2026-11-02T09:07:00Z"},
                     "created_at": "2026-11-02T09:04:00Z",
                     "origin": {"machine_id": "m-mac", "thread_id": "parent-1"},
                     "inbound": {"machine_id": "m-mac"}},
                ],
                "archived": [{"project_id": "p1", "count": 2}, {"project_id": "p2", "count": 0}],
                "activity": [
                    {"thread_id": "t1", "state": "monitoring", "active_agents": 0,
                     "active_processes": 0, "active_monitors": 1},
                    {"thread_id": "t2", "state": "working", "active_agents": 1,
                     "active_processes": 0, "active_monitors": 0,
                     "pending_child_request": "question"},
                    {"thread_id": "t3", "pending_request": "approval"},
                    {"thread_id": "", "state": "working"},
                    {"thread_id": "t4", "state": "from_the_future",
                     "pending_request": "from_the_future"},
                    {"thread_id": "t5", "active_agents": 0, "active_processes": 0,
                     "active_monitors": 0},
                ],
                "head_seq": 41,
            }),
        );
        assert_eq!(lists.projects.len(), 3);
        // Group members ride the row whole (v1
        // `Project.members`): the count is the wire
        // length, not the identity list's, and a
        // non-ok member marks the badge's dot.
        assert_eq!(lists.projects[1].members, 3);
        assert!(lists.projects[1].member_missing);
        assert_eq!(lists.projects[0].members, 0);
        assert!(!lists.projects[0].member_missing);
        assert_eq!(lists.projects[0].space_id.as_deref(), Some("sp-work"));
        assert_eq!(lists.projects[2].space_id, None);
        assert_eq!(lists.threads.len(), 6);
        assert!(lists.threads[0].pinned);
        assert_eq!(lists.threads[0].worktree_branch.as_deref(), Some("koko/t1"));
        assert_eq!(lists.threads[0].worktree_path.as_deref(), Some("/wt/t1"));
        assert_eq!(lists.threads[1].worktree_path, None);
        assert_eq!(lists.threads[0].updated_at, "2026-11-02T09:00:00Z");
        // Provider kind + instance ride the row (v1
        // `thread.provider`); absent stays empty.
        assert_eq!(lists.threads[0].provider_kind, "claude-code");
        assert_eq!(lists.threads[0].provider_instance, "work");
        assert_eq!(lists.threads[1].provider_instance, "");
        assert_eq!(lists.threads[1].worktree_branch, None);
        assert!(lists.threads[1].failed);
        // Coordinator identity rides the row; plain rows
        // carry none (v1 `coordinator_project_id`).
        assert_eq!(
            lists.threads[1].coordinator_project_id.as_deref(),
            Some("p1")
        );
        assert_eq!(lists.threads[0].coordinator_project_id, None);
        // Never auto-settle rides the row; absent = false.
        assert!(lists.threads[0].keep_out_of_older);
        assert!(!lists.threads[1].keep_out_of_older);
        // The settled stamp rides beside the flag (v1
        // Activity `settledAt`); absent stays empty.
        assert!(lists.threads[1].settled);
        assert_eq!(lists.threads[1].older_at, "2026-11-01T08:00:00Z");
        assert_eq!(lists.threads[0].older_at, "");
        assert!(lists.threads[3].child);
        assert_eq!(
            lists.threads[3].parent_thread_id.as_deref(),
            Some("pal-thread")
        );
        assert!(lists.threads[3].delegation && lists.threads[3].subagent);
        // Child launch stamp (v1 `childStartedAt`):
        // delegation clock over subagent clock over
        // creation; no clock at all stays empty.
        assert_eq!(lists.threads[3].child_started_at, "2026-11-02T09:01:00Z");
        assert_eq!(lists.threads[5].child_started_at, "2026-11-02T09:04:00Z");
        assert_eq!(lists.threads[0].child_started_at, "");
        // Child phase word (v1 `rowPhase`): the
        // subagent word wins over the delegation's,
        // a delegation-only child keeps its own, and
        // a plain row carries none.
        assert_eq!(lists.threads[3].child_status, "stopped");
        assert_eq!(lists.threads[5].child_status, "cancelled");
        assert_eq!(lists.threads[0].child_status, "");
        // Child settle stamp (v1 `childClock`): the
        // subagent record owns it over the
        // delegation's, a delegation-only child keeps
        // its own, and a plain row carries none.
        assert_eq!(lists.threads[3].child_completed_at, "2026-11-02T09:05:00Z");
        assert_eq!(lists.threads[5].child_completed_at, "2026-11-02T09:07:00Z");
        assert_eq!(lists.threads[0].child_completed_at, "");
        assert_eq!(lists.threads[0].parent_thread_id, None);
        assert!(lists.threads[4].archived);
        assert_eq!(lists.archived_projects, ["p1"]);
        // No wire machine_id/checkout machines in v1 rows:
        // threads are local-owned, projects record none.
        assert!(lists.threads.iter().all(|t| t.machine_id.is_none()));
        assert_eq!(lists.projects[0].checkout_machines, Some(Vec::new()));
        // Repo identity rides the row for the merged-list
        // grouping; blank group members drop.
        let repo = lists.projects[0].repo.as_ref().expect("repo identity");
        assert_eq!(repo.roots(), ["r1", "r2"]);
        assert_eq!(repo.remote.as_deref(), Some("github.com/a/alpha"));
        assert!(lists.projects[1].group);
        assert_eq!(lists.projects[1].repos.len(), 2);
        // Origin + inbound-object presence parse (v1
        // isRemoteChildThread / isInboundThread).
        let remote_kid = &lists.threads[5];
        assert!(remote_kid.inbound);
        assert_eq!(
            remote_kid.origin.as_ref().map(|o| o.thread_id.as_str()),
            Some("parent-1")
        );
        // Live signals (v1 `activityMaps`): state and
        // waiting kinds ride by thread id; blank ids,
        // unknown words and empty summaries drop.
        assert_eq!(
            lists.signals,
            [
                (
                    "t1".to_owned(),
                    crate::projects::Signals {
                        activity: Some(crate::projects::ActivityState::Monitoring),
                        pending: None,
                    },
                ),
                (
                    "t2".to_owned(),
                    crate::projects::Signals {
                        activity: Some(crate::projects::ActivityState::Working),
                        pending: Some(crate::projects::Pending {
                            own: None,
                            child: Some(crate::projects::PendingKind::Question),
                        }),
                    },
                ),
                (
                    "t3".to_owned(),
                    crate::projects::Signals {
                        activity: None,
                        pending: Some(crate::projects::Pending {
                            own: Some(crate::projects::PendingKind::Approval),
                            child: None,
                        }),
                    },
                ),
            ]
        );
        assert_eq!(lists.head_seq, 41);
        // Absent `complete` (pre-9f61367 kokod) is
        // authoritative; explicit false is honoured.
        assert!(lists.complete);
        let partial = parse_lists(
            &json!({}),
            &json!({"threads": [], "head_seq": 1, "complete": false}),
        );
        assert!(!partial.complete);
        // Thread problem (v1 9f61367): known word parses,
        // absent/unknown reads as no problem.
        let damaged = parse_lists(
            &json!({}),
            &json!({"threads": [
                {"id": "d1", "project_id": "p1", "status": "failed",
                 "problem": "stored_event_unreadable"},
                {"id": "d2", "project_id": "p1", "status": "archived",
                 "problem": "stored_event_unreadable"},
                {"id": "d3", "project_id": "p1", "status": "idle",
                 "problem": "from_the_future"},
                {"id": "d4", "project_id": "p1", "status": "idle"},
            ], "head_seq": 1}),
        );
        assert_eq!(
            damaged.threads[0].problem,
            Some(ThreadProblem::StoredEventUnreadable)
        );
        assert!(damaged.threads[0].failed);
        assert!(damaged.threads[1].archived);
        assert_eq!(damaged.threads[2].problem, None);
        assert_eq!(damaged.threads[3].problem, None);
        let problem = ThreadProblem::StoredEventUnreadable;
        assert_eq!(problem.label(), "Damaged");
        assert_eq!(problem.title(), "This thread cannot be read");
        assert!(problem.body(Archived::No).contains("Archive or delete it"));
        assert!(problem.body(Archived::Yes).contains("Delete it, or update"));
        // Malformed heads clamp/saturate, never replay blindly.
        assert_eq!(head_seq_of(&json!({"head_seq": -3})), 0);
        assert_eq!(head_seq_of(&json!({"head_seq": "41"})), 0);
        assert_eq!(head_seq_of(&json!({"head_seq": u64::MAX})), i64::MAX);
    }

    #[test]
    fn comparison_labels_number_live_runs_oldest_first() {
        // v1 #1888 test shape: live runs numbered oldest
        // first; archived, inbound, and lone runs unlabelled.
        let run = |id: &str, at: &str, extra: Value| {
            let mut row = json!({
                "id": id, "project_id": "p1", "title": "Same prompt",
                "status": "idle", "created_at": at,
                "comparison_group_id": "g1",
            });
            row.as_object_mut()
                .expect("row object")
                .extend(extra.as_object().expect("extra object").clone());
            row
        };
        let lists = parse_lists(
            &json!({}),
            &json!({"threads": [
                run("third", "2026-10-20T00:00:03Z", json!({})),
                run("first", "2026-10-20T00:00:01Z", json!({})),
                run("second", "2026-10-20T00:00:02Z", json!({})),
                run("gone", "2026-10-20T00:00:04Z", json!({"status": "archived"})),
                run("in", "2026-10-20T00:00:05Z", json!({"inbound": true})),
                run("lone", "2026-10-20T00:00:06Z",
                    json!({"comparison_group_id": "g2"})),
                {"id": "plain", "project_id": "p1", "title": "Ordinary"},
            ]}),
        );
        let labels = comparison_labels(&lists.threads);
        assert_eq!(labels.len(), 3, "{labels:?}");
        assert_eq!(labels["first"], "Compare 1 of 3");
        assert_eq!(labels["second"], "Compare 2 of 3");
        assert_eq!(labels["third"], "Compare 3 of 3");
        // Archiving one run renumbers the rest.
        let mut threads = lists.threads;
        for thread in &mut threads {
            if thread.id == "first" {
                thread.archived = true;
            }
        }
        let labels = comparison_labels(&threads);
        assert_eq!(labels.len(), 2, "{labels:?}");
        assert_eq!(labels["second"], "Compare 1 of 2");
        assert_eq!(labels["third"], "Compare 2 of 2");
    }

    #[test]
    fn next_turn_label_names_the_pending_pick_and_clears_once_it_runs() {
        // v1 #496/#2323 list cases, through the wire:
        // only the changed part names itself, and a
        // kept target the thread already runs (the
        // consuming send) reads as no pending pick.
        let listed = |id: &str, target: Value| {
            let mut row = json!({
                "id": id, "project_id": "p1", "title": id,
                "provider": {"kind": "claude-code", "instance": "default"},
                "model": "opus", "effort": "high",
            });
            if !target.is_null() {
                row["next_turn_target"] = target;
            }
            row
        };
        let same = json!({"kind": "claude-code", "instance": "default"});
        let lists = parse_lists(
            &json!({}),
            &json!({"threads": [
                listed("none", Value::Null),
                listed("model", json!({"provider": same, "model": "sonnet", "effort": "high"})),
                listed("harness", json!({"provider": {"kind": "codex", "instance": "default"}, "model": "gpt-x"})),
                listed("effort", json!({"provider": same, "model": "opus", "effort": "low"})),
                listed("account", json!({"provider": {"kind": "claude-code", "instance": "work"}, "model": "opus", "effort": "high"})),
                listed("consumed", json!({"provider": same, "model": "opus", "effort": "high"})),
                listed("cleared", json!({"provider": same, "model": null, "effort": "high"})),
            ]}),
        );
        let label = |id: &str| {
            lists
                .threads
                .iter()
                .find(|t| t.id == id)
                .and_then(|t| t.next_turn_label.as_deref())
        };
        assert_eq!(label("none"), None);
        assert_eq!(label("model"), Some("Next: sonnet"));
        assert_eq!(label("harness"), Some("Next: Codex"));
        assert_eq!(label("effort"), Some("Next: low effort"));
        assert_eq!(label("account"), Some("Next: another account"));
        assert_eq!(label("consumed"), None);
        // Back to the agent default names nothing (v1).
        assert_eq!(label("cleared"), None);
    }

    #[test]
    fn list_refresh_kinds_are_the_sidebar_ones() {
        assert!(refreshes_lists("thread_updated"));
        assert!(!refreshes_lists("message_delta"));
    }

    #[test]
    fn activity_reread_kinds_match_v1() {
        // v1 `scheduleActivity`/`scheduleRead` kinds:
        // requests raised/answered, runtime tasks, and
        // the archive confirmation read.
        for kind in [
            "approval_requested",
            "user_input_requested",
            "approval_resolved",
            "runtime_task_started",
            "runtime_task_updated",
            "runtime_task_completed",
            "thread_archived",
        ] {
            assert!(schedules_activity(kind), "{kind}");
        }
        // CRUD kinds re-read whole lists already;
        // steady ticks and text deltas schedule nothing.
        for kind in [
            "thread_updated",
            "thread_created",
            "message_delta",
            "turn_started",
        ] {
            assert!(!schedules_activity(kind), "{kind}");
        }
        assert_eq!(ACTIVITY_DEBOUNCE, Duration::from_millis(600));
        // The archive fold: row and signals leave at
        // once, neighbours stand, a repeat is a no-op
        // (so nothing posts twice).
        let row = |id: &str| {
            parse_lists(
                &json!({}),
                &json!({"threads": [{"id": id, "project_id": "p1", "title": id}]}),
            )
            .threads
            .remove(0)
        };
        let signal = |id: &str| {
            (
                id.to_owned(),
                crate::projects::Signals {
                    activity: Some(crate::projects::ActivityState::Working),
                    pending: None,
                },
            )
        };
        let mut threads = vec![row("t1"), row("t2")];
        let mut signals = vec![signal("t1"), signal("t2")];
        assert!(fold_archived(&mut threads, &mut signals, "t1"));
        assert_eq!(threads.len(), 1);
        assert_eq!(threads[0].id, "t2");
        assert_eq!(signals.len(), 1);
        assert_eq!(signals[0].0, "t2");
        assert!(!fold_archived(&mut threads, &mut signals, "t1"));
        // A signal-only row (delegated child summary)
        // still clears and reports the change.
        signals.push(signal("kid"));
        assert!(fold_archived(&mut threads, &mut signals, "kid"));
        assert_eq!(signals.len(), 1);
    }

    #[test]
    fn child_loads_match_v1() {
        // Triggers: an agent task starting/finishing
        // names its parent; an update, a process task
        // and other kinds load nothing.
        let task = |kind: &str, task_kind: &str| json!({"kind": kind, "thread_id": "t1", "task": {"kind": task_kind}});
        assert_eq!(
            agent_task_parent(&task("runtime_task_started", "agent")).as_deref(),
            Some("t1")
        );
        assert_eq!(
            agent_task_parent(&task("runtime_task_completed", "agent")).as_deref(),
            Some("t1")
        );
        assert!(agent_task_parent(&task("runtime_task_updated", "agent")).is_none());
        assert!(agent_task_parent(&task("runtime_task_started", "process")).is_none());
        // Activity summaries: agents or delegated
        // children at work name the parent.
        let parents = child_parents_of(&json!({"activity": [
            {"thread_id": "a", "active_agents": 1},
            {"thread_id": "b", "active_agents": 0, "active_children": 2},
            {"thread_id": "c", "active_agents": 0, "active_children": 0},
            {"thread_id": "", "active_agents": 3},
        ]}));
        assert_eq!(parents, ["a", "b"]);
        // The fold: child rows land, top-level and
        // archived rows do not, a stale copy never
        // winds a held row back, absence removes
        // nothing, and an archived live upsert leaves.
        let rows = |threads: Value| parse_lists(&json!({}), &json!({ "threads": threads })).threads;
        let mut state = ThreadListState::default();
        assert!(state.fold_children(rows(json!([
            {"id": "kid", "project_id": "p1", "title": "Kid", "status": "running",
             "parent_thread_id": "t1", "subagent": {"started_at": "2027-01-01T00:00:00Z"},
             "last_seq": 5},
            {"id": "top", "project_id": "p1", "title": "Top"},
            {"id": "gone", "project_id": "p1", "title": "Gone", "status": "archived",
             "parent_thread_id": "t1", "delegation": {}},
        ]))));
        assert_eq!(state.children.len(), 1);
        assert_eq!(state.children[0].id, "kid");
        assert!(!state.fold_children(rows(json!([
            {"id": "kid", "project_id": "p1", "title": "Stale", "status": "idle",
             "parent_thread_id": "t1", "subagent": {}, "last_seq": 3},
        ]))));
        assert_eq!(state.children[0].title, "Kid");
        assert!(state.fold_children(rows(json!([
            {"id": "kid", "project_id": "p1", "title": "Done", "status": "idle",
             "parent_thread_id": "t1", "subagent": {}, "last_seq": 9},
        ]))));
        assert_eq!(state.children[0].title, "Done");
        let archived = rows(json!([
            {"id": "kid", "project_id": "p1", "title": "Done", "status": "archived",
             "parent_thread_id": "t1", "subagent": {}, "last_seq": 10},
        ]))
        .remove(0);
        assert!(state.upsert_child(archived));
        assert!(state.children.is_empty());
    }

    #[test]
    fn remote_record_store_matches_v1() {
        // Parse: task/parent required, info clocks and
        // the target-clock flag ride the record.
        let record = |task: &str, state: &str, updated: &str| {
            parse_remote_record(&json!({
                "task_id": task, "parent_thread_id": "t1",
                "target": "vps", "remote_thread_id": "kid",
                "state": state, "title": "Kid",
                "info": {"started_at": "2026-11-02T09:00:00Z",
                         "completed_at": "2026-11-02T10:00:00Z"},
                "completed_at_from_target": true,
                "created_at": "2026-11-02T09:00:00Z",
                "updated_at": updated,
            }))
            .expect("record parses")
        };
        assert!(parse_remote_record(&json!({"parent_thread_id": "t1"})).is_none());
        let mut store = RemoteRecordStore::default();
        // A notification writes; an older or unchanged
        // copy changes nothing.
        assert_eq!(
            store.put(record("a", "running", "2026-11-02T09:05:00Z")),
            Some(None)
        );
        assert!(
            store
                .put(record("a", "completed", "2026-11-02T09:01:00Z"))
                .is_none()
        );
        assert!(
            store
                .put(record("a", "running", "2026-11-02T09:05:00Z"))
                .is_none()
        );
        // A read sent before a notification cannot drop
        // its record; one the daemon no longer has
        // leaves on a later read, and an ended record
        // asks for its target's lists again.
        let since = store.mark();
        assert!(
            store
                .put(record("b", "running", "2026-11-02T09:06:00Z"))
                .is_some()
        );
        let (changed, moved) = store.replace_parent(
            "t1",
            vec![record("a", "completed", "2026-11-02T10:00:00Z")],
            since,
        );
        assert!(changed);
        assert_eq!(moved.len(), 1);
        assert_eq!(store.list().len(), 2);
        let (changed, _) = store.replace_parent(
            "t1",
            vec![record("a", "completed", "2026-11-02T10:00:00Z")],
            store.mark(),
        );
        assert!(changed);
        assert_eq!(store.parents(), ["t1"]);
        assert_eq!(store.list().len(), 1);
        assert!(store.list()[0].settled());
        assert_eq!(store.list()[0].status_word(), "completed");
    }

    #[test]
    fn remote_child_loads_match_v1() {
        // Trigger: an agent task starting there loads
        // children; finishing (unlike local), an update
        // and a process task load nothing.
        let task = |kind: &str, task_kind: &str| json!({"kind": kind, "thread_id": "t1", "task": {"kind": task_kind}});
        assert_eq!(
            remote_agent_task_parent(&task("runtime_task_started", "agent")).as_deref(),
            Some("t1")
        );
        assert!(remote_agent_task_parent(&task("runtime_task_completed", "agent")).is_none());
        assert!(remote_agent_task_parent(&task("runtime_task_updated", "agent")).is_none());
        assert!(remote_agent_task_parent(&task("runtime_task_started", "process")).is_none());
        // The store fold: parented child rows land,
        // top-level/parentless rows do not, a stale
        // copy never winds a held row back, absence
        // removes nothing, and an archived row removes
        // + tombstones against late copies.
        let rows = |threads: Value| parse_lists(&json!({}), &json!({ "threads": threads })).threads;
        let mut cached = crate::merged::MachineLists {
            machine_id: "vps".to_owned(),
            ..Default::default()
        };
        assert!(remote_children_put(
            &mut cached,
            rows(json!([
                {"id": "kid", "project_id": "p1", "title": "Kid", "status": "running",
                 "parent_thread_id": "t1", "subagent": {}, "last_seq": 5},
                {"id": "top", "project_id": "p1", "title": "Top"},
                {"id": "orphan", "project_id": "p1", "title": "Orphan",
                 "delegation": {}, "last_seq": 5},
            ]))
        ));
        assert_eq!(cached.children.len(), 1);
        assert!(!remote_children_put(
            &mut cached,
            rows(json!([
                {"id": "kid", "project_id": "p1", "title": "Stale", "status": "idle",
                 "parent_thread_id": "t1", "subagent": {}, "last_seq": 3},
            ]))
        ));
        assert_eq!(cached.children[0].title, "Kid");
        assert!(remote_children_put(
            &mut cached,
            rows(json!([
                {"id": "kid", "project_id": "p1", "title": "Kid", "status": "archived",
                 "parent_thread_id": "t1", "subagent": {}, "last_seq": 9},
            ]))
        ));
        assert!(cached.children.is_empty());
        // Tombstoned: a late live copy stays out, and
        // removing an unheld id still tombstones it.
        assert!(!remote_children_put(
            &mut cached,
            rows(json!([
                {"id": "kid", "project_id": "p1", "title": "Back", "status": "running",
                 "parent_thread_id": "t1", "subagent": {}, "last_seq": 10},
            ]))
        ));
        assert!(cached.children.is_empty());
        assert!(!remote_child_remove(&mut cached, "never-held"));
        assert_eq!(cached.archived_children, ["kid", "never-held"]);
    }

    #[test]
    fn snooze_wake_event_names_only_listed_threads() {
        // v1 `upsertThread`: the wake notes from the
        // event's thread, but inbound records and
        // children return before it.
        let wake =
            |kind: &str, thread: Value| snooze_wake_of(&json!({"kind": kind, "thread": thread}));
        let thread = json!({"id": "t1", "title": "Nap", "snooze_woke_at": "2027-01-01T09:00:00Z"});
        assert_eq!(
            wake("thread_updated", thread.clone()),
            Some((
                "t1".to_owned(),
                "Nap".to_owned(),
                "2027-01-01T09:00:00Z".to_owned()
            ))
        );
        assert!(wake("thread_created", thread.clone()).is_some());
        assert!(wake("turn_completed", thread.clone()).is_none());
        for key in ["inbound", "subagent", "delegation"] {
            let mut child = thread.clone();
            child[key] = json!({});
            assert!(
                wake("thread_updated", child).is_none(),
                "{key} stays silent"
            );
        }
        let mut blank = thread;
        blank["snooze_woke_at"] = json!("  ");
        assert!(wake("thread_updated", blank).is_none());
    }

    #[test]
    fn remote_finished_names_only_completed_non_quiet_turns() {
        // v1 `remoteLive.ts`: a remote turn that
        // completes marks unread; an interrupted stop,
        // a quiet scheduled check, and an idle
        // compaction's end leave no mark.
        let done = json!({"kind": "turn_completed", "thread_id": "r1",
            "stop_reason": "completed", "turn_id": "turn-1"});
        assert_eq!(remote_finished_of(&done), Some("r1".to_owned()));
        for mut event in [
            done.clone(),
            json!({"kind": "turn_completed", "thread_id": "  ",
                "stop_reason": "completed"}),
            json!({"kind": "turn_failed", "thread_id": "r1",
                "stop_reason": "completed"}),
        ] {
            if event["thread_id"] == "r1" && event["kind"] == "turn_completed" {
                event["stop_reason"] = json!("interrupted");
            }
            assert!(remote_finished_of(&event).is_none(), "{event}");
        }
        let mut quiet = done.clone();
        quiet["quiet"] = json!(true);
        assert!(remote_finished_of(&quiet).is_none());
        // The idle start is remembered and its end
        // consumed silently; an ordinary end is not.
        let mut turns = Vec::new();
        assert!(idle_compaction_silent(
            &mut turns,
            &json!({"kind": "idle_compaction_started", "turn_id": "turn-1"})
        ));
        assert!(idle_compaction_silent(&mut turns, &done));
        assert!(turns.is_empty());
        assert!(!idle_compaction_silent(&mut turns, &done));
    }

    #[test]
    fn parse_providers_and_send_shapes() {
        let rows = parse_providers(&json!({"providers": [
            {"kind": "claude-code", "display_name": "   ", "available": true, "models": [
                {"id": "opus", "display_name": "  ", "description": "deep"},
                {"id": "", "display_name": "junk"},
            ]},
            {"display_name": "no kind"},
        ]}));
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].display_name, "claude-code",
            "blank name falls back to kind"
        );
        assert_eq!(rows[0].models.len(), 1);
        assert_eq!(rows[0].models[0].display_name, "opus");
        let req = SendRequest {
            thread_id: Some("t1".to_owned()),
            project_id: None,
            provider_kind: "codex".to_owned(),
            provider_instance: "default".to_owned(),
            model: None,
            effort: None,
            permission_mode: None,
            interaction_mode: None,
            text: String::new(),
            attachments: vec![AttachmentPart {
                asset_id: "a1".to_owned(),
                name: "x.png".to_owned(),
                media_type: "image/png".to_owned(),
                size: 3,
            }],
            delivery: Delivery::Send,
            message_id: "m-1".to_owned(),
            expected_turn_id: None,
            structured_parts: Vec::new(),
            pal_mentions: Vec::new(),
        };
        let (method, params) = send_call(&req);
        assert_eq!(method, "threads.send");
        assert_eq!(params["message_id"], "m-1", "idempotency id rides");
        assert_eq!(
            params["message"]["parts"],
            json!([{"type": "attachment", "asset_id": "a1", "name": "x.png",
                    "media_type": "image/png", "size": 3}]),
            "attachment-only send has no empty text part"
        );
        // Busy-thread deliveries (v1 store.ts shapes).
        let queued = SendRequest {
            delivery: Delivery::Queue,
            ..req.clone()
        };
        let (method, params) = send_call(&queued);
        assert_eq!(method, "queue.add");
        assert_eq!(params["id"], "m-1");
        assert_eq!(params["thread_id"], "t1");
        let steer = SendRequest {
            delivery: Delivery::Steer,
            expected_turn_id: Some("turn-9".to_owned()),
            ..req.clone()
        };
        let (method, params) = send_call(&steer);
        assert_eq!(method, "threads.steer");
        assert_eq!(params["id"], "m-1");
        assert_eq!(params["expected_turn_id"], "turn-9");
        let create = SendRequest {
            thread_id: None,
            interaction_mode: Some("plan".to_owned()),
            ..req.clone()
        };
        let (method, params) = send_call(&create);
        assert_eq!(method, "threads.create");
        assert_eq!(params["message_id"], "m-1");
        assert_eq!(
            params["interaction_mode"], "plan",
            "new chat starts in the picked mode (#111)"
        );
        // Default omits the field; queue/steer have no
        // such field in v1 and omit it even when set.
        let plain = SendRequest {
            thread_id: None,
            ..req.clone()
        };
        let (_, params) = send_call(&plain);
        assert!(params.get("interaction_mode").is_none());
        let queued_mode = SendRequest {
            delivery: Delivery::Queue,
            interaction_mode: Some("debug".to_owned()),
            ..req
        };
        let (method, params) = send_call(&queued_mode);
        assert_eq!(method, "queue.add");
        assert!(params.get("interaction_mode").is_none());
        // Tagged Pal send (#2266): the mention part
        // rides in place and `pal_mentions` names the
        // consultation; queue/create omit the field.
        let pal_id = "01950000-0000-7000-8000-000000000042";
        let reference = crate::pal_mentions::create_reference(pal_id, "Reviewer", &[]);
        let parts = crate::pal_mentions::structured_parts(
            &format!("{} review", reference.token),
            &[reference],
        );
        let tagged = SendRequest {
            text: "@\"Reviewer\" review".to_owned(),
            pal_mentions: crate::pal_mentions::sendable_mentions(&parts),
            structured_parts: parts,
            ..plain
        };
        let tagged = SendRequest {
            thread_id: Some("t1".to_owned()),
            ..tagged
        };
        let (method, params) = send_call(&tagged);
        assert_eq!(method, "threads.send");
        assert_eq!(
            params["pal_mentions"],
            json!([{ "pal_id": pal_id, "display_name": "Reviewer" }])
        );
        assert_eq!(params["message"]["parts"][1]["type"], "mention");
        assert_eq!(
            params["message"]["parts"][1]["path"],
            format!("koko://pal/{pal_id}")
        );
        let queued_tagged = SendRequest {
            delivery: Delivery::Queue,
            ..tagged
        };
        let (_, params) = send_call(&queued_tagged);
        assert!(params.get("pal_mentions").is_none());
        // A failed turn's resend (v1 `resend`): exact
        // parts verbatim, no message id, no pal field.
        let resend = SendRequest {
            delivery: Delivery::Resend,
            structured_parts: vec![
                json!({"type": "attachment", "asset_id": "a1"}),
                json!({"type": "text", "text": "again"}),
            ],
            attachments: Vec::new(),
            pal_mentions: Vec::new(),
            message_id: String::new(),
            ..queued_tagged
        };
        let (method, params) = send_call(&resend);
        assert_eq!(method, "threads.send");
        assert!(params.get("message_id").is_none());
        assert!(params.get("pal_mentions").is_none());
        assert_eq!(
            params["message"]["parts"],
            json!([
                {"type": "attachment", "asset_id": "a1"},
                {"type": "text", "text": "again"}
            ])
        );
    }

    #[test]
    fn target_params_and_state_canonicalise_blanks() {
        let params = target_params(&TargetRequest {
            thread_id: "t1".to_owned(),
            provider_kind: " codex ".to_owned(),
            provider_instance: " default ".to_owned(),
            model: Some(" gpt-x ".to_owned()),
            effort: Some(" ".to_owned()),
        });
        assert_eq!(params["thread_id"], "t1");
        assert_eq!(params["target"]["provider"]["kind"], "codex");
        assert_eq!(params["target"]["model"], "gpt-x");
        assert!(
            params["target"].get("effort").is_none(),
            "blank effort omitted, never an empty selector"
        );
        let state = parse_target_state(&json!({
            "target": {"provider": {"kind": "codex", "instance": " "},
                       "model": " ", "effort": "high"},
            "effective_permission_mode": "auto",
        }));
        assert_eq!(state.provider_instance, "default");
        assert_eq!(state.model, None);
        assert_eq!(state.effort.as_deref(), Some("high"));
        assert_eq!(state.effective_permission_mode.as_deref(), Some("auto"));
        assert_eq!(state.pending_permission_mode, None);
    }

    #[test]
    fn upload_posts_assets_with_v1_headers() {
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut raw = Vec::new();
            let mut buf = [0u8; 4096];
            loop {
                let n = stream.read(&mut buf).unwrap();
                if n == 0 {
                    break;
                }
                raw.extend_from_slice(&buf[..n]);
                if raw.windows(4).any(|w| w == b"\r\n\r\n")
                    && raw.len() >= raw.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4 + 5
                {
                    break;
                }
            }
            let text = String::from_utf8_lossy(&raw).into_owned();
            assert!(text.starts_with("POST /assets HTTP/1.1"), "{text}");
            assert!(text.contains("Authorization: Bearer test-token"), "{text}");
            assert!(text.contains("Content-Type: image/png"), "{text}");
            // Desktop v1 raw name; the daemon stores it as-is.
            assert!(text.contains("x-koko-filename: my shot #1.png"), "{text}");
            assert!(text.contains("Content-Length: 5"), "{text}");
            assert!(raw.ends_with(b"PNG12"), "raw bytes body");
            stream
                .write_all(
                    b"HTTP/1.1 201 Created\r\nContent-Type: application/json\r\nContent-Length: 74\r\nConnection: close\r\n\r\n{\"id\":\"asset-9\",\"name\":\"my shot #1.png\",\"media_type\":\"image/png\",\"size\":5}",
                )
                .unwrap();
        });
        let endpoint = Endpoint {
            ws_url: format!("ws://{addr}/ws"),
            token: "test-token".to_owned(),
        };
        let asset = upload_asset(
            &endpoint,
            &UploadRequest {
                key: 1,
                name: "my shot #1.png".to_owned(),
                media_type: "image/png".to_owned(),
                bytes: b"PNG12".to_vec(),
            },
        )
        .unwrap();
        assert_eq!(asset.id, "asset-9");
        assert_eq!(asset.size, 5);
        server.join().unwrap();
        // Error statuses and blank ids fail named.
        assert!(
            parse_asset_response(b"HTTP/1.1 413 Too Large\r\n\r\nnope")
                .unwrap_err()
                .contains("413")
        );
        assert!(parse_asset_response(b"HTTP/1.1 200 OK\r\n\r\n{\"id\":\" \"}").is_err());
        // Header-unsafe bytes encode; printable ASCII stays raw.
        assert_eq!(filename_header("caf\u{e9}.png"), "caf%C3%A9.png");
        assert_eq!(filename_header("a\r\nb.png"), "a%0D%0Ab.png");
    }

    #[test]
    fn export_fetch_local_and_relay_paths() {
        use std::net::TcpListener;
        // Two fetches against one fake origin: local
        // `/exports/{id}`, then the relay HTTP route
        // with grant + relay-auth headers.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let mut seen = Vec::new();
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                drop(stream.set_read_timeout(Some(Duration::from_secs(5))));
                let mut raw = Vec::new();
                let mut buf = [0u8; 4096];
                if let Ok(n) = stream.read(&mut buf) {
                    raw.extend_from_slice(&buf[..n]);
                }
                seen.push(String::from_utf8_lossy(&raw).into_owned());
                drop(stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nPK\x03\x04",
                ));
            }
            seen
        });
        let endpoint = Endpoint {
            ws_url: format!("ws://{addr}/ws"),
            token: "tok-local".to_owned(),
        };
        let local = crate::export_thread::Fetch {
            thread_id: "t1".into(),
            machine: None,
            export_id: "exp 1".into(),
        };
        assert_eq!(
            fetch_export(&endpoint, &local, None).unwrap(),
            b"PK\x03\x04"
        );
        let remote = crate::export_thread::Fetch {
            machine: Some("m 2".into()),
            ..local
        };
        assert_eq!(
            fetch_export(&endpoint, &remote, Some("grant-9")).unwrap(),
            b"PK\x03\x04"
        );
        // Remote without a grant never dials.
        assert!(fetch_export(&endpoint, &remote, None).is_err());
        let seen = server.join().unwrap();
        assert!(
            seen[0].starts_with("GET /exports/exp%201 HTTP/1.1"),
            "{}",
            seen[0]
        );
        assert!(
            seen[0].contains("Authorization: Bearer tok-local"),
            "{}",
            seen[0]
        );
        assert!(
            seen[1].starts_with("GET /relay/m%202/http/exports/exp%201 HTTP/1.1"),
            "{}",
            seen[1]
        );
        assert!(
            seen[1].contains("Authorization: Bearer grant-9"),
            "{}",
            seen[1]
        );
        assert!(
            seen[1].contains("x-koko-relay-auth: Bearer tok-local"),
            "{}",
            seen[1]
        );
        // v1 failure words + truncated body refused.
        assert_eq!(
            parse_export_response(b"HTTP/1.1 404 Not Found\r\n\r\n").unwrap_err(),
            "The export expired. Build it again."
        );
        assert_eq!(
            parse_export_response(b"HTTP/1.1 500 No\r\n\r\n").unwrap_err(),
            "The export could not be fetched (500)."
        );
        assert!(parse_export_response(b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nPK").is_err());
        assert_eq!(
            parse_export_response(
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nPK\r\n0\r\n\r\n"
            )
            .unwrap(),
            b"PK"
        );
    }

    #[test]
    fn image_fetch_route_and_status_parse() {
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let mut seen = Vec::new();
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                drop(stream.set_read_timeout(Some(Duration::from_secs(5))));
                let mut raw = Vec::new();
                let mut buf = [0u8; 4096];
                if let Ok(n) = stream.read(&mut buf) {
                    raw.extend_from_slice(&buf[..n]);
                }
                seen.push(String::from_utf8_lossy(&raw).into_owned());
                drop(stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: 3\r\nConnection: close\r\n\r\nPNG",
                ));
            }
            seen
        });
        let endpoint = Endpoint {
            ws_url: format!("ws://{addr}/ws"),
            token: "tok".into(),
        };
        let file = crate::image_viewer::Fetch {
            thread_id: "t 1".into(),
            machine: None,
            path: "/w/my shot.png".into(),
            asset: String::new(),
            explicit: false,
        };
        assert_eq!(fetch_image(&endpoint, &file, None).unwrap(), b"PNG");
        let asset = crate::image_viewer::Fetch {
            path: "/w/my shot.png".into(),
            asset: "abc123".into(),
            ..file
        };
        assert_eq!(fetch_image(&endpoint, &asset, None).unwrap(), b"PNG");
        let seen = server.join().unwrap();
        assert!(
            seen[0].starts_with("GET /threads/t%201/image?path=%2Fw%2Fmy%20shot.png HTTP/1.1"),
            "{}",
            seen[0]
        );
        assert!(
            seen[1].starts_with("GET /assets/abc123 HTTP/1.1"),
            "{}",
            seen[1]
        );
        // Status passthrough for v1 failure words;
        // non-image and truncated bodies refused.
        assert_eq!(parse_image_response(b"HTTP/1.1 404 No\r\n\r\n"), Err(404));
        assert_eq!(
            parse_image_response(b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\nx"),
            Err(415)
        );
        assert_eq!(
            parse_image_response(
                b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: 9\r\n\r\nPNG"
            ),
            Err(0)
        );
        assert_eq!(
            parse_image_response(
                b"HTTP/1.1 200 OK\r\nContent-Type: image/jpeg; charset=binary\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nJPG\r\n0\r\n\r\n"
            )
            .unwrap(),
            b"JPG"
        );
    }

    #[test]
    fn media_miss_serves_reopen_and_retry_bypasses() {
        // v1 `assetSource` (#479): a confirmed 404/403
        // asset fetch is remembered and served on the
        // next non-explicit read; Retry (explicit)
        // probes; success forgets; a transient 401
        // records nothing.
        let cache = Mutex::new(NegativeCache::new());
        let key = media_miss_key("local", "asset-1");
        assert_eq!(remembered_media_status(&cache, "acct", &key, false), None);
        let probe = cache.lock().unwrap().begin("acct");
        settle_media_miss(&cache, "acct", &probe, &key, &Err(404));
        assert_eq!(
            remembered_media_status(&cache, "acct", &key, false),
            Some(404)
        );
        assert_eq!(remembered_media_status(&cache, "acct", &key, true), None);
        // Another account never sees the miss.
        assert_eq!(remembered_media_status(&cache, "other", &key, false), None);
        let probe = cache.lock().unwrap().begin("other");
        settle_media_miss(&cache, "other", &probe, &key, &Err(401));
        assert_eq!(remembered_media_status(&cache, "other", &key, false), None);
        let probe = cache.lock().unwrap().begin("other");
        settle_media_miss(&cache, "other", &probe, &key, &Err(403));
        assert_eq!(
            remembered_media_status(&cache, "other", &key, false),
            Some(403)
        );
        let probe = cache.lock().unwrap().begin("other");
        settle_media_miss(&cache, "other", &probe, &key, &Ok(vec![1]));
        assert_eq!(remembered_media_status(&cache, "other", &key, false), None);
    }

    #[test]
    fn asset_text_head_parse_reads_range_total() {
        // v1 `assetTextHead`: the Content-Range total
        // is the full size; without one the bytes in
        // hand are the whole file. A refusal or a
        // short body is no preview at all.
        assert_eq!(
            parse_asset_text_head_response(
                b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-4/9000\r\nContent-Length: 5\r\n\r\nhello"
            ),
            Some((b"hello".to_vec(), 9000))
        );
        assert_eq!(
            parse_asset_text_head_response(
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\n\r\n"
            ),
            Some((b"hello".to_vec(), 5))
        );
        assert_eq!(
            parse_asset_text_head_response(b"HTTP/1.1 404 No\r\n\r\n"),
            None
        );
        assert_eq!(
            parse_asset_text_head_response(b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nshort"),
            None
        );
    }

    #[test]
    fn asset_bytes_parse_reads_whole_body() {
        // v1 `assetBytes`: the full body uncapped
        // (past the preview bound included); a
        // refusal or short body is no bytes at all.
        let big = vec![b'x'; crate::pasted_text::TEXT_PREVIEW_BYTES + 7];
        let mut raw =
            format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", big.len()).into_bytes();
        raw.extend_from_slice(&big);
        assert_eq!(parse_asset_bytes_response(&raw), Some(big));
        assert_eq!(
            parse_asset_bytes_response(
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\n\r\n"
            ),
            Some(b"hello".to_vec())
        );
        assert_eq!(parse_asset_bytes_response(b"HTTP/1.1 404 No\r\n\r\n"), None);
        assert_eq!(
            parse_asset_bytes_response(b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nshort"),
            None
        );
    }

    #[test]
    fn upload_target_parses_ws_and_wss_origins() {
        let plain = upload_target("ws://127.0.0.1:4173/ws").unwrap();
        assert!(!plain.secure);
        assert_eq!(plain.authority, "127.0.0.1:4173");
        assert_eq!(plain.host, "127.0.0.1");
        assert_eq!(plain.path, "/assets");
        // Mount prefix survives, query never rides, userinfo
        // names neither target nor Host, bare wss host takes
        // the HTTPS port (normalize_ws_url normally adds one).
        let secure = upload_target("wss://user@daemon.example/koko/ws?x=1").unwrap();
        assert!(secure.secure);
        assert_eq!(secure.authority, "daemon.example:443");
        assert_eq!(secure.host_header, "daemon.example:443");
        assert_eq!(secure.host, "daemon.example");
        assert_eq!(secure.path, "/koko/assets");
        let v6 = upload_target("wss://[2001:db8::1]/ws").unwrap();
        assert_eq!(v6.authority, "[2001:db8::1]:443");
        assert_eq!(v6.host, "2001:db8::1");
        assert!(upload_target("https://daemon.example/ws").is_err());
        assert!(upload_target("wss:///ws").is_err());
    }

    /// A `wss://` upload to a plain-HTTP socket fails the TLS
    /// handshake named, and the token never reaches the wire:
    /// what the server sees is a ClientHello, not headers.
    #[test]
    fn wss_upload_never_downgrades_or_leaks_token() {
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            drop(stream.set_read_timeout(Some(Duration::from_secs(5))));
            let mut raw = Vec::new();
            let mut buf = [0u8; 4096];
            // Read the ClientHello, then answer plain HTTP:
            // the client must refuse, not fall back.
            if let Ok(n) = stream.read(&mut buf) {
                raw.extend_from_slice(&buf[..n]);
            }
            drop(stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}"));
            raw
        });
        let endpoint = Endpoint {
            ws_url: format!("wss://{addr}/ws"),
            token: "tok-secret".to_owned(),
        };
        let err = upload_asset(
            &endpoint,
            &UploadRequest {
                key: 3,
                name: "x.png".to_owned(),
                media_type: "image/png".to_owned(),
                bytes: b"PNG".to_vec(),
            },
        )
        .unwrap_err();
        assert!(err.contains("TLS handshake failed"), "{err}");
        let seen = server.join().unwrap();
        assert_eq!(seen.first(), Some(&0x16), "TLS record, not HTTP");
        assert!(
            !String::from_utf8_lossy(&seen).contains("tok-secret"),
            "token never sent before the handshake verifies"
        );
    }

    /// Dock fetches over a real socket: v1 method/params per
    /// pane, parsed settles, an RPC error settling without
    /// dropping the session, workspace/notes notifications.
    #[test]
    fn dock_session_against_fake_daemon() {
        use std::net::TcpListener;
        use std::sync::Arc;

        use crate::dock_rpc::{DiffSource, DockData, DockFetch, GitAction, LinksKind};

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            loop {
                let Ok(Message::Text(text)) = ws.read() else {
                    return;
                };
                let req: Value = serde_json::from_str(&text).unwrap();
                let id = req["id"].as_i64().unwrap();
                let params = &req["params"];
                let result = match req["method"].as_str().unwrap() {
                    "daemon.info" => json!({"protocol_version": 1, "hostname": "fake"}),
                    "projects.list" => json!({"projects": [{"id": "p1", "name": "Live"}]}),
                    "threads.list" => json!({
                        "threads": [{"id": "t1", "project_id": "p1", "title": "Hi"}],
                        "head_seq": 7,
                    }),
                    "events.subscribe" => json!({"subscription_id": "s1", "head_seq": 7}),
                    "providers.list" => json!({"providers": []}),
                    "git.status" => {
                        assert_eq!(params, &json!({"thread_id": "t1"}));
                        json!({"is_git": true, "branch": "main", "dirty_files": 3,
                               "ahead": 1, "behind": 0, "remote": "origin",
                               "remote_url": "https://github.com/efrizalde/alpha-service",
                               "pull_request": null})
                    }
                    "threads.diff" if params["include_patch"] == true => {
                        // Find-in-diff per-file patch load (v1).
                        assert_eq!(params["thread_id"], "t1");
                        assert_eq!(params["path"], "src/payments/webhook.rs");
                        assert_eq!(params["source"], json!({"kind": "thread"}));
                        json!({"patch": "@@ -1,2 +1,2 @@\n-old needle\n+new needle\n",
                               "patch_truncated": true, "files": []})
                    }
                    "threads.diff" => {
                        assert_eq!(params["thread_id"], "t1");
                        assert_eq!(params["include_patch"], false);
                        assert_eq!(
                            params["source"],
                            json!({"kind": "commit", "commit": "a41f9c2"})
                        );
                        json!({"from": "9f31c2a", "to": "a41f9c2", "patch": "",
                               "files": [{"path": "src/payments/webhook.rs",
                                          "additions": 42, "deletions": 18}]})
                    }
                    "threads.checkpoints" => {
                        assert_eq!(params, &json!({"thread_id": "t1"}));
                        json!({"checkpoints": [{"thread_id": "t1", "turn_id": "turn-1",
                                "before": "9f31c2a", "created_at": "2026-12-09T09:15:00Z"}]})
                    }
                    "git.log" => {
                        assert_eq!(params["thread_id"], "t1");
                        assert_eq!(params["limit"], 100);
                        assert_eq!(params["offset"], 0);
                        assert_eq!(params["all_branches"], false);
                        assert!(params.get("query").is_none(), "empty query omitted");
                        json!({"commits": [{"hash": "a41f9c2e", "author": "Grope",
                                "date": "2026-12-09T08:42:00Z", "subject": "Retry",
                                "refs": ["main"], "is_head": true,
                                "parents": ["9f31c2a"]}], "has_more": false})
                    }
                    "files.list" => {
                        assert_eq!(params, &json!({"project_id": "p1", "path": "src"}));
                        json!({"entries": [
                            {"name": "payments", "path": "src/payments", "kind": "directory"},
                            {"name": "lib.rs", "path": "src/lib.rs", "kind": "file"}]})
                    }
                    "files.read" => {
                        assert_eq!(params["project_id"], "p1");
                        assert_eq!(params["path"], "src/lib.rs");
                        assert_eq!(params["max_bytes"], 2 * 1024 * 1024);
                        // Reopen-as rides as v1 `encoding`.
                        assert_eq!(params["encoding"], "GBK");
                        json!({"content": "fn main() {}\n", "truncated": false,
                               "binary": false, "size": 12, "version": "v1"})
                    }
                    "files.write" => {
                        // v1 saveBuffer: expected_version rides
                        // along, absent optionals stay absent; a
                        // stale version conflicts, never writes.
                        if params["expected_version"] != "v1" {
                            let frame = json!({"id": id, "error": {
                                "code": -32004,
                                "message": "src/lib.rs changed on disk since it was read"}})
                            .to_string();
                            ws.send(Message::Text(frame.into())).unwrap();
                            continue;
                        }
                        assert_eq!(
                            params,
                            &json!({"project_id": "p1", "path": "src/lib.rs",
                                    "content": "fn main() { println!(\"hi\"); }\n",
                                    "expected_version": "v1"})
                        );
                        json!({"version": "v2", "size": 31})
                    }
                    "github.pr.list" => {
                        assert_eq!(
                            params,
                            &json!({"project_id": "p1", "state": "open", "limit": 100})
                        );
                        json!({"pull_requests": [{"number": 128, "title": "Retry",
                                "url": "https://github.com/x/y/pull/128", "state": "OPEN",
                                "review_decision": "REVIEW_REQUIRED",
                                "additions": 193, "deletions": 24}]})
                    }
                    "github.issue.list" => {
                        assert_eq!(params["offset"], 0);
                        let frame = json!({"id": id, "error": {
                            "code": -32000, "message": "gh is not authenticated"}})
                        .to_string();
                        ws.send(Message::Text(frame.into())).unwrap();
                        continue;
                    }
                    "threads.artifacts.list" => {
                        assert_eq!(params, &json!({"thread_id": "t1"}));
                        json!({"artifacts": [{"seq": 41,
                                "call": {"id": "a", "name": "Artifact",
                                         "input": {"title": "Dash",
                                                   "file_path": "artifacts/d.html"}},
                                "output": {"url": "https://claude.ai/artifacts/dash"},
                                "is_error": false}],
                               "next_before_seq": null})
                    }
                    "notes.list" => {
                        assert_eq!(params, &json!({}));
                        json!({"notes": [{"id": "n1", "scope": "project",
                                "project_id": "p1", "thread_id": null,
                                "title": "Rollout order", "preview": "First",
                                "checklist": {"done": 0, "total": 0},
                                "pinned": true, "revision": 1,
                                "updated_at": "2026-12-09T09:20:00Z"}]})
                    }
                    "notes.update" => {
                        assert_eq!(
                            params,
                            &json!({"thread_id": "t1", "expected_revision": 0,
                                    "body": "remember this"})
                        );
                        json!({"id": "n2", "revision": 1, "body": "remember this"})
                    }
                    "notes.get" => {
                        assert_eq!(params, &json!({"id": "n1"}));
                        json!({"note": {"id": "n1", "scope": "project",
                                "project_id": "p1", "thread_id": null,
                                "title": "Rollout order", "body": "First\n",
                                "revision": 1,
                                "updated_at": "2026-12-09T09:20:00Z"}})
                    }
                    "notes.create" => {
                        assert_eq!(params["scope"], "global");
                        json!({"id": "n3", "scope": "global",
                                "project_id": null, "thread_id": null,
                                "title": params["title"], "body": params["body"],
                                "revision": 1,
                                "updated_at": "2026-12-09T09:20:00Z"})
                    }
                    "settings.get" => json!({}),
                    "schedules.list" => json!({"schedules": []}),
                    "tasks.items.list" => json!({"tasks": []}),
                    "network.status" => json!({"enabled": false, "members": [
                        {"machine_id": "m-self", "name": "fake", "is_self": true,
                         "status": "online"}]}),
                    "git.commit" => {
                        assert_eq!(params, &json!({"thread_id": "t1"}));
                        json!({"commit": "b2c3d4e", "message": "Add retry", "ahead": 2})
                    }
                    "spaces.list" => json!({"spaces": []}),
                    other => {
                        assert_eq!(other, "<known method>", "unexpected method");
                        json!(null)
                    }
                };
                let frame = json!({"id": id, "result": result}).to_string();
                ws.send(Message::Text(frame.into())).unwrap();
                if req["method"] == "events.subscribe" {
                    for note in [
                        json!({"method": "event", "params": {
                            "subscription_id": "s1",
                            "event": {"seq": 8, "kind": "turn_completed",
                                      "thread_id": "t1"}}}),
                        json!({"method": "notes.changed", "params": {}}),
                    ] {
                        ws.send(Message::Text(note.to_string().into())).unwrap();
                    }
                }
            }
        });

        let waker: rune::Waker = Arc::new(|| {});
        let handle = start_at(
            waker,
            Some(Endpoint {
                ws_url: format!("ws://{addr}/ws"),
                token: "sekret".into(),
            }),
        );
        let next = |handle: &Handle| {
            handle
                .events
                .recv_timeout(Duration::from_secs(10))
                .expect("client event within 10s")
        };
        // Bootstrap: connecting, info, lists, connected,
        // then the turn_completed fold (seq, workspace,
        // queue, agent toast) and notes.changed interleave
        // with the providers/R4/tasks/spaces/machines
        // settles, so drain past the old fixed count.
        let mut saw_workspace = false;
        let mut saw_notes = false;
        for _ in 0..16 {
            match next(&handle) {
                Event::WorkspaceChanged { thread_id } => {
                    assert_eq!(thread_id, "t1");
                    saw_workspace = true;
                }
                Event::NotesChanged => saw_notes = true,
                _ => {}
            }
            if saw_workspace && saw_notes {
                break;
            }
        }
        assert!(saw_workspace && saw_notes, "dock notifications posted");
        // Drain the providers settle if it trails the notes.
        let dock = |handle: &Handle, fetch: DockFetch| {
            handle
                .commands
                .send(Command::Dock(Box::new(fetch)))
                .unwrap();
            loop {
                match next(handle) {
                    Event::Dock { result, .. } => return result,
                    Event::Providers(_)
                    | Event::DaemonSeq { .. }
                    | Event::Lists(_)
                    | Event::SettingsDoc(_)
                    | Event::Machines { .. }
                    | Event::Schedules { .. }
                    | Event::Palette { .. }
                    | Event::TasksList(_) => {}
                    other => unreachable!("expected dock settle, got {other:?}"),
                }
            }
        };
        let changes = dock(
            &handle,
            DockFetch::Changes {
                thread_id: "t1".into(),
                source: DiffSource::Commit {
                    commit: "a41f9c2".into(),
                },
                explicit: false,
            },
        )
        .unwrap();
        let DockData::Changes(data) = changes else {
            unreachable!("expected changes payload");
        };
        assert_eq!(data.git.unwrap().branch.as_deref(), Some("main"));
        assert_eq!(data.files.unwrap()[0].additions, 42);
        assert_eq!(data.turns[0].turn_id, "turn-1");
        // Find in diff: one file's patch, truncation carried.
        let found = dock(
            &handle,
            DockFetch::FindPatch {
                thread_id: "t1".into(),
                source: DiffSource::Thread,
                path: "src/payments/webhook.rs".into(),
            },
        )
        .unwrap();
        let DockData::FindPatch { patch, truncated } = found else {
            unreachable!("expected find patch payload");
        };
        assert!(patch.contains("new needle"));
        assert_eq!(truncated, crate::dock_rpc::Truncated::Yes);
        let history = dock(
            &handle,
            DockFetch::History {
                thread_id: "t1".into(),
                query: String::new(),
                all_branches: false,
                offset: 0,
            },
        )
        .unwrap();
        assert!(matches!(history, DockData::History { .. }));
        let tree = dock(
            &handle,
            DockFetch::Tree {
                project_id: "p1".into(),
                path: "src".into(),
                explicit: false,
            },
        )
        .unwrap();
        let DockData::Tree(entries) = tree else {
            unreachable!("expected tree payload");
        };
        assert!(entries[0].is_dir, "directories first");
        let file = dock(
            &handle,
            DockFetch::File {
                project_id: "p1".into(),
                path: "src/lib.rs".into(),
                encoding: Some("GBK".into()),
            },
        )
        .unwrap();
        assert!(matches!(file, DockData::File(_)));
        // Editor save: exact v1 frame, new version settles;
        // a stale expected_version conflicts as a named Err
        // and the session stands.
        let saved_file = dock(
            &handle,
            DockFetch::FileSave {
                project_id: "p1".into(),
                path: "src/lib.rs".into(),
                content: "fn main() { println!(\"hi\"); }\n".into(),
                expected_version: Some("v1".into()),
                encoding: None,
                convert_to_utf8: false,
            },
        )
        .unwrap();
        assert_eq!(
            saved_file,
            DockData::FileSaved {
                version: "v2".into(),
                size: 31,
            }
        );
        let conflict = dock(
            &handle,
            DockFetch::FileSave {
                project_id: "p1".into(),
                path: "src/lib.rs".into(),
                content: "fn main() {}\n".into(),
                expected_version: Some("v0".into()),
                encoding: None,
                convert_to_utf8: false,
            },
        );
        assert!(
            conflict.unwrap_err().contains("changed on disk"),
            "stale save conflicts"
        );
        let pulls = dock(
            &handle,
            DockFetch::Links {
                project_id: "p1".into(),
                kind: LinksKind::Pulls,
                state: "open".into(),
                offset: 0,
            },
        )
        .unwrap();
        let DockData::Links(data) = pulls else {
            unreachable!("expected links payload");
        };
        assert_eq!(data.pulls[0].reason, "Needs review");
        // RPC error settles as Err; the session stands.
        let issues = dock(
            &handle,
            DockFetch::Links {
                project_id: "p1".into(),
                kind: LinksKind::Issues,
                state: "open".into(),
                offset: 0,
            },
        );
        assert_eq!(issues.unwrap_err(), "gh is not authenticated");
        let artifacts = dock(
            &handle,
            DockFetch::Artifacts {
                thread_id: "t1".into(),
                before_seq: None,
            },
        )
        .unwrap();
        assert!(matches!(artifacts, DockData::Artifacts { .. }));
        let notes = dock(&handle, DockFetch::Notes).unwrap();
        assert!(matches!(notes, DockData::Notes { .. }));
        let saved = dock(
            &handle,
            DockFetch::NoteSave {
                thread_id: "t1".into(),
                body: "remember this".into(),
            },
        )
        .unwrap();
        assert!(matches!(saved, DockData::Note(_)));
        let got = dock(&handle, DockFetch::NoteGet { id: "n1".into() }).unwrap();
        let DockData::Note(detail) = got else {
            unreachable!("expected note payload");
        };
        assert_eq!(detail.body, "First\n");
        let created = dock(
            &handle,
            DockFetch::NoteCreate {
                project_id: None,
                title: "Quick".into(),
                body: "jot".into(),
                open: false,
            },
        )
        .unwrap();
        assert!(matches!(created, DockData::Note(_)));
        let notice = dock(
            &handle,
            DockFetch::Git {
                thread_id: "t1".into(),
                action: GitAction::Commit,
            },
        )
        .unwrap();
        let DockData::Notice(text) = notice else {
            unreachable!("expected notice payload");
        };
        assert_eq!(text, "Committed \u{b7} Add retry \u{b7} \u{2191}2");
        drop(handle);
        server.join().unwrap();
    }

    /// Terminal PTY over a real socket: list/create/subscribe
    /// replay, base64 input, resize, output + exited
    /// notifications, history, close, and an RPC error
    /// settling named without dropping the session.
    #[test]
    fn terminal_session_against_fake_daemon() {
        use std::net::TcpListener;
        use std::sync::Arc;

        use crate::terminal::{In, Out};

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            loop {
                let Ok(Message::Text(text)) = ws.read() else {
                    return;
                };
                let req: Value = serde_json::from_str(&text).unwrap();
                let id = req["id"].as_i64().unwrap();
                let params = &req["params"];
                let result = match req["method"].as_str().unwrap() {
                    "daemon.info" => json!({"protocol_version": 1, "hostname": "fake"}),
                    "projects.list" => json!({"projects": []}),
                    "threads.list" => json!({"threads": [], "head_seq": 0}),
                    "events.subscribe" => json!({"subscription_id": "s1", "head_seq": 0}),
                    "providers.list" => json!({"providers": []}),
                    "settings.get" => json!({}),
                    "schedules.list" => json!({"schedules": []}),
                    // R5 bootstrap feeds (tasks + machines)
                    // settle alongside this lane's calls.
                    "tasks.items.list" => json!({"tasks": []}),
                    "network.status" => json!({"enabled": false, "members": [
                        {"machine_id": "m-self", "name": "fake", "is_self": true,
                         "status": "online"}]}),
                    "terminals.list" => {
                        assert_eq!(params, &json!({"thread_id": "t1"}));
                        json!({"terminals": [{
                            "id": "term-1", "thread_id": "t1", "cwd": "/w/app",
                            "cols": 120, "rows": 32, "title": "zsh",
                            "alive": true, "exit_code": null,
                        }]})
                    }
                    "terminals.create" => {
                        assert_eq!(params["thread_id"], "t1");
                        assert_eq!(params["cols"], crate::terminal::COLS);
                        assert_eq!(params["rows"], crate::terminal::ROWS);
                        json!({"id": "term-2", "thread_id": "t1", "cwd": "/w/app",
                               "cols": crate::terminal::COLS,
                               "rows": crate::terminal::ROWS,
                               "title": "", "alive": true})
                    }
                    "terminals.subscribe" => {
                        assert_eq!(params["replay"], true);
                        json!({"subscribed": true})
                    }
                    "terminals.input" => {
                        assert_eq!(params["terminal_id"], "term-2");
                        let data = crate::terminal::base64_decode(params["data"].as_str().unwrap())
                            .unwrap();
                        // Typed line, or the raw-key frame
                        // (Ctrl-C + Up) from the R5 raw lane.
                        assert!(
                            data == b"echo hi\r" || data == b"\x03\x1b[A",
                            "input frame {data:?}"
                        );
                        json!({})
                    }
                    "terminals.resize" => {
                        assert_eq!(
                            params,
                            &json!({"terminal_id": "term-1",
                                    "cols": crate::terminal::COLS,
                                    "rows": crate::terminal::ROWS})
                        );
                        json!({})
                    }
                    "terminals.history.list" => {
                        // Panel ask, then the search ask.
                        assert!(
                            params
                                == &json!({"thread_id": "t1",
                                               "failures_only": false,
                                               "limit": 100})
                                || params
                                    == &json!({"query": "git",
                                                      "failures_only": true,
                                                      "limit": 100}),
                            "history params {params}"
                        );
                        json!({"entries": [{"command": "echo hi",
                                             "display_command": "echo hi",
                                             "exit_code": 0}],
                               "total": 1, "cap": 500})
                    }
                    "terminals.history.clear" => {
                        assert_eq!(params, &json!({}));
                        json!({"cleared": 1})
                    }
                    "terminals.close" => {
                        assert_eq!(params, &json!({"terminal_id": "term-2"}));
                        let frame = json!({"id": id, "error": {
                            "code": -32000, "message": "already closed"}})
                        .to_string();
                        ws.send(Message::Text(frame.into())).unwrap();
                        continue;
                    }
                    "spaces.list" => json!({"spaces": []}),
                    other => {
                        assert_eq!(other, "<known method>", "unexpected method");
                        json!(null)
                    }
                };
                let frame = json!({"id": id, "result": result}).to_string();
                ws.send(Message::Text(frame.into())).unwrap();
                // PTY stream after subscribe/input answers:
                // replayed output, live output, then exit.
                match req["method"].as_str().unwrap() {
                    "terminals.subscribe" if params["terminal_id"] == "term-1" => {
                        let note = json!({"method": "terminal.output", "params": {
                            "terminal_id": "term-1",
                            "data": crate::terminal::base64_encode(b"replayed\r\n"),
                            "replay": true,
                        }});
                        ws.send(Message::Text(note.to_string().into())).unwrap();
                    }
                    "terminals.input"
                        if crate::terminal::base64_decode(
                            params["data"].as_str().unwrap_or_default(),
                        )
                        .is_some_and(|data| data == b"echo hi\r") =>
                    {
                        for note in [
                            json!({"method": "terminal.output", "params": {
                                "terminal_id": "term-2",
                                "data": crate::terminal::base64_encode(b"hi\r\n"),
                            }}),
                            json!({"method": "terminal.exited", "params": {
                                "terminal_id": "term-2", "exit_code": 0,
                            }}),
                        ] {
                            ws.send(Message::Text(note.to_string().into())).unwrap();
                        }
                    }
                    _ => {}
                }
            }
        });

        let waker: rune::Waker = Arc::new(|| {});
        let handle = start_at(
            waker,
            Some(Endpoint {
                ws_url: format!("ws://{addr}/ws"),
                token: "tok".to_owned(),
            }),
        );
        let next_term = |handle: &Handle| loop {
            if let Event::Terminal(incoming) = handle
                .events
                .recv_timeout(Duration::from_secs(10))
                .expect("client event within 10s")
            {
                return incoming;
            }
        };
        let send = |handle: &Handle, out: Out| {
            handle
                .commands
                .send(Command::Terminal(Box::new(out)))
                .unwrap();
        };
        send(
            &handle,
            Out::List {
                thread_id: Some("t1".into()),
            },
        );
        let In::Listed(Ok(infos)) = next_term(&handle) else {
            unreachable!("expected terminal list");
        };
        assert_eq!(infos[0].id, "term-1");
        assert_eq!(infos[0].cols, 120);
        send(
            &handle,
            Out::Subscribe {
                terminal_id: "term-1".into(),
            },
        );
        assert!(matches!(
            next_term(&handle),
            In::Subscribed { result: Ok(()), .. }
        ));
        assert_eq!(
            next_term(&handle),
            In::Output {
                terminal_id: "term-1".into(),
                bytes: b"replayed\r\n".to_vec(),
                replay: true,
            }
        );
        send(
            &handle,
            Out::Resize {
                terminal_id: "term-1".into(),
                cols: crate::terminal::COLS,
                rows: crate::terminal::ROWS,
            },
        );
        assert!(matches!(
            next_term(&handle),
            In::Resized { result: Ok(()), .. }
        ));
        send(
            &handle,
            Out::Create {
                thread_id: Some("t1".into()),
                cols: crate::terminal::COLS,
                rows: crate::terminal::ROWS,
                command: None,
            },
        );
        let In::Created(Ok(created)) = next_term(&handle) else {
            unreachable!("expected created terminal");
        };
        assert_eq!(created.id, "term-2");
        // Raw keys first: Ctrl-C + Up as one frame.
        send(
            &handle,
            Out::Input {
                terminal_id: "term-2".into(),
                bytes: b"\x03\x1b[A".to_vec(),
                restore: None,
            },
        );
        assert!(matches!(
            next_term(&handle),
            In::InputSettled {
                restore: None,
                result: Ok(()),
                ..
            }
        ));
        send(
            &handle,
            Out::Input {
                terminal_id: "term-2".into(),
                bytes: b"echo hi\r".to_vec(),
                restore: Some("echo hi".into()),
            },
        );
        assert!(matches!(
            next_term(&handle),
            In::InputSettled { result: Ok(()), .. }
        ));
        assert_eq!(
            next_term(&handle),
            In::Output {
                terminal_id: "term-2".into(),
                bytes: b"hi\r\n".to_vec(),
                replay: false,
            }
        );
        assert_eq!(
            next_term(&handle),
            In::Exited {
                terminal_id: "term-2".into(),
                exit_code: Some(0),
            }
        );
        send(
            &handle,
            Out::History {
                thread_id: Some("t1".into()),
                query: None,
                failures_only: false,
            },
        );
        let In::History(Ok(page)) = next_term(&handle) else {
            unreachable!("expected history");
        };
        assert_eq!(page.entries[0].display_command, "echo hi");
        assert_eq!((page.total, page.cap), (1, 500));
        // Search ask (all projects, failures) + clear.
        send(
            &handle,
            Out::History {
                thread_id: None,
                query: Some("git".into()),
                failures_only: true,
            },
        );
        assert!(matches!(next_term(&handle), In::History(Ok(_))));
        send(&handle, Out::HistoryClear);
        assert_eq!(next_term(&handle), In::HistoryCleared(Ok(1)));
        // RPC error settles named; the session stands.
        send(
            &handle,
            Out::Close {
                terminal_id: "term-2".into(),
            },
        );
        assert_eq!(
            next_term(&handle),
            In::Closed {
                terminal_id: "term-2".into(),
                result: Err("already closed".into()),
            }
        );
        drop(handle);
        server.join().unwrap();
    }

    /// End-to-end over a real socket: auth at upgrade, info
    /// probe, lists, subscribe, live event, list refresh on a
    /// list-affecting kind, reconnect state after the drop.
    #[test]
    fn live_session_against_fake_daemon() {
        use std::net::TcpListener;
        use std::sync::Arc;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut ws = tungstenite::accept_hdr(
                stream,
                |req: &tungstenite::handshake::server::Request,
                 resp: tungstenite::handshake::server::Response| {
                    let auth = req
                        .headers()
                        .get("authorization")
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or_default()
                        .to_owned();
                    assert_eq!(auth, "Bearer test-token");
                    Ok(resp)
                },
            )
            .unwrap();
            let mut lists_served = 0;
            loop {
                let Ok(Message::Text(text)) = ws.read() else {
                    return;
                };
                let req: Value = serde_json::from_str(&text).unwrap();
                let id = req["id"].as_i64().unwrap();
                let result = match req["method"].as_str().unwrap() {
                    "daemon.info" => json!({"protocol_version": 1, "hostname": "fake"}),
                    "projects.list" => {
                        lists_served += 1;
                        json!({"projects": [{"id": "p1", "name": "Live"}]})
                    }
                    "threads.list" => json!({
                        "threads": [{"id": "t1", "project_id": "p1", "title": "Hi"}],
                        "head_seq": 7,
                    }),
                    "events.subscribe" => {
                        assert_eq!(req["params"]["after_seq"], 7);
                        json!({"subscription_id": "s1", "head_seq": 7})
                    }
                    "providers.list" => {
                        assert_eq!(req["params"], json!({}));
                        json!({"providers": [{
                            "kind": "codex", "display_name": "Codex",
                            "available": true, "supported_efforts": ["low"],
                            "models": [{"id": "gpt-x", "display_name": "GPT-X",
                                        "description": "live", "efforts": ["low", "high"],
                                        "default_effort": "high", "is_default": true}],
                            "instances": ["default"],
                        }]})
                    }
                    "threads.create" => {
                        assert_eq!(
                            req["params"]["provider"],
                            json!({"kind": "codex", "instance": "default"})
                        );
                        assert_eq!(req["params"]["model"], "gpt-x");
                        assert_eq!(req["params"]["effort"], "high");
                        assert_eq!(req["params"]["permission_mode"], "supervised");
                        assert!(
                            req["params"].get("project_id").is_none(),
                            "free chat omits project_id"
                        );
                        assert_eq!(
                            req["params"]["message"]["parts"],
                            json!([
                                {"type": "attachment", "asset_id": "a1", "name": "x.png",
                                 "media_type": "image/png", "size": 3},
                                {"type": "text", "text": "hi there"},
                            ])
                        );
                        json!({"id": "t-new", "title": "hi there"})
                    }
                    "queue.add" => {
                        assert_eq!(req["params"]["thread_id"], "t1");
                        assert_eq!(req["params"]["id"], "m-q");
                        if req["params"]["message"]["parts"]
                            == json!([{"type": "text", "text": "queue boom"}])
                        {
                            let frame = json!({"id": id, "error": {
                                "code": -32000, "message": "queue is full"}})
                            .to_string();
                            ws.send(Message::Text(frame.into())).unwrap();
                            continue;
                        }
                        json!({})
                    }
                    "threads.steer" => {
                        assert_eq!(req["params"]["thread_id"], "t1");
                        assert_eq!(req["params"]["id"], "m-q");
                        assert_eq!(req["params"]["expected_turn_id"], "turn-9");
                        // Named turn ended: conflict refusal,
                        // nothing recorded (v1 steer_turn_ended).
                        let frame = json!({"id": id, "error": {
                            "code": -32000, "message": "that turn ended",
                            "data": {"problem": {
                                "kind": "conflict",
                                "subject": "steer_turn_ended"}}}})
                        .to_string();
                        ws.send(Message::Text(frame.into())).unwrap();
                        continue;
                    }
                    "threads.send" => {
                        assert_eq!(req["params"]["thread_id"], "t1");
                        assert_eq!(req["params"]["message_id"], "m-1");
                        if req["params"]["message"]["parts"]
                            == json!([{"type": "text", "text": "drop me"}])
                        {
                            // Transport dies mid-send, no answer.
                            return;
                        }
                        assert_eq!(
                            req["params"]["message"]["parts"],
                            json!([{"type": "text", "text": "again"}])
                        );
                        // Busy thread: RPC error settles, session stands.
                        let frame = json!({"id": id, "error": {
                            "code": -32000, "message": "thread is busy"}})
                        .to_string();
                        ws.send(Message::Text(frame.into())).unwrap();
                        continue;
                    }
                    "threads.target.get" => {
                        assert_eq!(req["params"]["thread_id"], "t1");
                        json!({
                            "target": {"provider": {"kind": "codex", "instance": "work"},
                                       "model": "gpt-x", "effort": "high"},
                            "effective_permission_mode": "supervised",
                            "pending_permission_mode": "auto",
                        })
                    }
                    "threads.target.set" => {
                        assert_eq!(req["params"]["thread_id"], "t1");
                        if req["params"]["target"]["model"] == "boom" {
                            // Busy thread: RPC error settles,
                            // session stands.
                            let frame = json!({"id": id, "error": {
                                "code": -32000, "message": "thread is busy"}})
                            .to_string();
                            ws.send(Message::Text(frame.into())).unwrap();
                            continue;
                        }
                        assert_eq!(
                            req["params"]["target"],
                            json!({"provider": {"kind": "claude-code", "instance": "default"},
                                   "model": "opus", "effort": "low"})
                        );
                        json!({
                            "target": {"provider": {"kind": "claude-code", "instance": "default"},
                                       "model": "opus", "effort": "low"},
                            "effective_permission_mode": "supervised",
                        })
                    }
                    "threads.update" => {
                        // Permission switch, then interaction
                        // switch (#111): both exact shapes.
                        assert!(
                            req["params"]
                                == json!({"thread_id": "t1", "permission_mode": "full-access"})
                                || req["params"]
                                    == json!({"thread_id": "t1", "interaction_mode": "plan"}),
                            "unexpected threads.update params: {}",
                            req["params"]
                        );
                        json!({"id": "t1", "title": "Hi",
                               "permission_mode": "full-access"})
                    }
                    "settings.get" => json!({"default_provider": "codex",
                        "worktrees_default": true}),
                    "settings.update" => {
                        assert_eq!(req["params"]["settings"]["worktrees_default"], true);
                        assert!(req["params"].get("base").is_some());
                        req["params"]["settings"].clone()
                    }
                    "schedules.list" => json!({"schedules": [{
                        "id": "s1", "name": "Morning triage",
                        "project_id": "p1", "enabled": true,
                        "timing": {"kind": "weekly", "days": [1,2,3,4,5], "time": "09:00"},
                    }]}),
                    "tasks.items.list" => json!({"tasks": []}),
                    "network.status" => json!({"enabled": true, "members": [
                        {"machine_id": "m-self", "name": "fake", "is_self": true,
                         "status": "online"},
                        {"machine_id": "m-studio", "name": "Studio Mac",
                         "status": "offline"}]}),
                    "schedules.set_enabled" => {
                        assert_eq!(req["params"], json!({"id": "s1", "enabled": false}));
                        json!({"id": "s1"})
                    }
                    "threads.interrupt" => {
                        assert_eq!(req["params"], json!({"thread_id": "t1"}));
                        json!({})
                    }
                    "approvals.respond" => {
                        assert_eq!(
                            req["params"],
                            json!({"approval_id": "a1", "decision": "allow_once"})
                        );
                        json!({})
                    }
                    "threads.get" => {
                        assert_eq!(req["params"]["thread_id"], "t1");
                        json!({"thread": {"id": "t1", "cwd": "/seed"},
                          "pending_approvals": [{
                            "id": "a1", "tool_name": "Bash",
                            "input": {"command": "cargo test"},
                            "summary": "bash", "suggestions": [],
                          }],
                          "pins": [
                            {"message_id": "m2", "turn_id": "turn2", "seq": 9,
                             "role": "assistant", "preview": "second",
                             "pinned_at": "2026-12-09T09:20:00Z"},
                            {"message_id": "m1", "turn_id": "turn1", "seq": 4,
                             "role": "user", "preview": "first",
                             "pinned_at": "2026-12-09T09:18:00Z", "reverted": true},
                          ],
                          "transcript": [
                            {"role": "user", "at": "2026-12-09T09:15:00Z",
                             "message": {"parts": [{"type": "text", "text": "hi"}]}},
                            {"role": "assistant", "at": "2026-12-09T09:16:00Z",
                             "text": "hello", "complete": true},
                        ]})
                    }
                    "threads.pins.set" => {
                        assert_eq!(req["params"]["thread_id"], "t1");
                        assert_eq!(req["params"]["message_id"], "m1");
                        assert_eq!(req["params"]["pinned"], false);
                        json!([])
                    }
                    // Opening t1 with two machines known
                    // reads its remote delegation records
                    // (v1 `loadSelectedChildren`); t1 has
                    // no children elsewhere.
                    "delegations.remote_list" => {
                        assert_eq!(req["params"], json!({"parent_thread_id": "t1"}));
                        json!({"children": []})
                    }
                    "spaces.list" => json!({"spaces": []}),
                    other => {
                        assert_eq!(other, "<known method>", "unexpected method");
                        json!(null)
                    }
                };
                let frame = json!({"id": id, "result": result}).to_string();
                ws.send(Message::Text(frame.into())).unwrap();
                if req["method"] == "events.subscribe" {
                    let event = json!({
                        "method": "event",
                        "params": {"subscription_id": "s1", "event": {
                            "seq": 8, "kind": "thread_updated", "thread_id": "t1",
                        }},
                    })
                    .to_string();
                    ws.send(Message::Text(event.into())).unwrap();
                }
                let _ = req["method"].as_str();
                let _ = lists_served;
            }
        });

        let waker: rune::Waker = Arc::new(|| {});
        let handle = start_at(
            waker,
            Some(Endpoint {
                ws_url: format!("ws://{addr}/ws"),
                token: "test-token".to_owned(),
            }),
        );
        let next = |handle: &Handle| {
            handle
                .events
                .recv_timeout(Duration::from_secs(10))
                .expect("client event within 10s")
        };
        assert!(matches!(next(&handle), Event::Conn(Conn::Connecting)));
        assert!(matches!(next(&handle), Event::Info { hostname, .. } if hostname == "fake"));
        let Event::Lists(lists) = next(&handle) else {
            assert!(matches!(next(&handle), Event::Lists(_)), "expected lists");
            return;
        };
        assert_eq!(lists.projects[0].name, "Live");
        assert_eq!(lists.head_seq, 7);
        assert!(matches!(next(&handle), Event::Conn(Conn::Connected)));
        assert!(matches!(next(&handle), Event::DaemonSeq { seq: 8 }));
        let Event::Providers(rows) = next(&handle) else {
            unreachable!("expected providers catalog");
        };
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].kind, "codex");
        assert_eq!(rows[0].models[0].id, "gpt-x");
        assert_eq!(rows[0].models[0].default_effort.as_deref(), Some("high"));
        // R4 bootstrap: settings document + schedules rows.
        let Event::SettingsDoc(doc) = next(&handle) else {
            unreachable!("expected settings doc");
        };
        assert_eq!(doc["default_provider"], "codex");
        let Event::Schedules {
            rows: schedules, ..
        } = next(&handle)
        else {
            unreachable!("expected schedules");
        };
        assert_eq!(schedules.len(), 1);
        assert_eq!(schedules[0].line, "Weekdays at 9:00 AM");
        // Tasks feed bootstrap settles after R4 docs.
        let Event::TasksList(tasks) = next(&handle) else {
            unreachable!("expected tasks list");
        };
        assert!(tasks.unwrap().0.is_empty());
        // Spaces bootstrap: spaces.list settles (empty
        // here) before machines.
        let Event::Palette { call, result } = next(&handle) else {
            unreachable!("expected spaces list");
        };
        assert_eq!(*call, PaletteCall::ListSpaces);
        assert!(result.unwrap().spaces.is_empty());
        // Machines bootstrap: network.status members fold.
        let Event::Machines { action, result } = next(&handle) else {
            unreachable!("expected machines status");
        };
        assert_eq!(*action, MachineAction::Refresh);
        let MachineOutcome::Status(status) = result.unwrap() else {
            unreachable!("expected status outcome");
        };
        assert!(status.enabled);
        assert_eq!(status.machines.len(), 2);
        assert!(status.machines[0].local);
        assert_eq!(status.machines[1].status, "Offline");
        assert!(
            matches!(next(&handle), Event::Lists(_)),
            "refresh after event"
        );
        // R4 writes round-trip through the fake daemon.
        handle
            .commands
            .send(Command::UpdateSettings {
                settings: json!({"worktrees_default": true}),
                base: json!({"worktrees_default": false}),
            })
            .unwrap();
        assert!(matches!(next(&handle), Event::SettingsDoc(_)));
        handle
            .commands
            .send(Command::RespondApproval {
                id: "a1".to_owned(),
                decision: "allow_once".to_owned(),
                response: None,
                reason: None,
            })
            .unwrap();
        handle
            .commands
            .send(Command::SetScheduleEnabled {
                id: "s1".to_owned(),
                enabled: false,
            })
            .unwrap();
        // The respond settles for the card's send claim.
        assert!(matches!(
            next(&handle),
            Event::RespondSettled { ref id, result: Ok(()) } if id == "a1"
        ));
        // set_enabled marks r4 dirty: settings + schedules re-read.
        assert!(matches!(next(&handle), Event::SettingsDoc(_)));
        assert!(matches!(next(&handle), Event::Schedules { .. }));
        // Create-with-message, then a busy threads.send whose
        // RPC error settles without dropping the session.
        handle
            .commands
            .send(Command::Send(Box::new(SendRequest {
                thread_id: None,
                project_id: None,
                provider_kind: "codex".to_owned(),
                provider_instance: "default".to_owned(),
                model: Some("gpt-x".to_owned()),
                effort: Some("high".to_owned()),
                permission_mode: Some("supervised".to_owned()),
                interaction_mode: Some("plan".to_owned()),
                text: "hi there".to_owned(),
                attachments: vec![AttachmentPart {
                    asset_id: "a1".to_owned(),
                    name: "x.png".to_owned(),
                    media_type: "image/png".to_owned(),
                    size: 3,
                }],
                delivery: Delivery::Send,
                message_id: "m-1".to_owned(),
                expected_turn_id: None,
                structured_parts: Vec::new(),
                pal_mentions: Vec::new(),
            })))
            .unwrap();
        let Event::SendSettled(created) = next(&handle) else {
            unreachable!("expected create settle");
        };
        assert_eq!(created.unwrap().thread_id, "t-new");
        // List refresh follows the create.
        assert!(
            matches!(next(&handle), Event::Lists(_)),
            "refresh after create"
        );
        handle
            .commands
            .send(Command::Send(Box::new(SendRequest {
                thread_id: Some("t1".to_owned()),
                project_id: None,
                provider_kind: "codex".to_owned(),
                provider_instance: "default".to_owned(),
                model: None,
                effort: None,
                permission_mode: None,
                interaction_mode: None,
                text: "again".to_owned(),
                attachments: Vec::new(),
                delivery: Delivery::Send,
                message_id: "m-1".to_owned(),
                expected_turn_id: None,
                structured_parts: Vec::new(),
                pal_mentions: Vec::new(),
            })))
            .unwrap();
        let Event::SendSettled(busy) = next(&handle) else {
            unreachable!("expected busy settle");
        };
        assert_eq!(busy.unwrap_err(), "thread is busy");
        // Busy-thread follow-ups queue (v1 queue.add): the
        // settle is queued, a queue refusal settles named,
        // and a steer whose named turn ended requeues under
        // its own id instead of failing.
        let follow_up = |delivery: Delivery, text: &str| {
            Command::Send(Box::new(SendRequest {
                thread_id: Some("t1".to_owned()),
                project_id: None,
                provider_kind: "codex".to_owned(),
                provider_instance: "default".to_owned(),
                model: None,
                effort: None,
                permission_mode: None,
                interaction_mode: None,
                text: text.to_owned(),
                attachments: Vec::new(),
                delivery,
                message_id: "m-q".to_owned(),
                expected_turn_id: (delivery == Delivery::Steer).then(|| "turn-9".to_owned()),
                structured_parts: Vec::new(),
                pal_mentions: Vec::new(),
            }))
        };
        handle
            .commands
            .send(follow_up(Delivery::Queue, "later"))
            .unwrap();
        let Event::SendSettled(queued) = next(&handle) else {
            unreachable!("expected queue settle");
        };
        let queued = queued.unwrap();
        assert_eq!(queued.thread_id, "t1");
        assert!(queued.queued, "queue.add settles queued");
        assert!(
            matches!(next(&handle), Event::Lists(_)),
            "refresh after queue"
        );
        handle
            .commands
            .send(follow_up(Delivery::Queue, "queue boom"))
            .unwrap();
        let Event::SendSettled(refused) = next(&handle) else {
            unreachable!("expected queue refusal settle");
        };
        assert_eq!(refused.unwrap_err(), "queue is full");
        handle
            .commands
            .send(follow_up(Delivery::Steer, "join in"))
            .unwrap();
        let Event::SendSettled(requeued) = next(&handle) else {
            unreachable!("expected requeue settle");
        };
        assert!(requeued.unwrap().queued, "refused steer queues in line");
        assert!(
            matches!(next(&handle), Event::Lists(_)),
            "refresh after requeue"
        );
        handle
            .commands
            .send(Command::OpenThread("t1".to_owned()))
            .unwrap();
        // Opening fetches the resolved target first, so the
        // picker adopts the thread's model/effort/permission.
        let Event::TargetState {
            thread_id,
            from_set,
            result,
        } = next(&handle)
        else {
            unreachable!("expected target.get state");
        };
        assert_eq!(thread_id, "t1");
        assert!(!from_set);
        let target = result.unwrap();
        assert_eq!(target.provider_kind, "codex");
        assert_eq!(target.provider_instance, "work");
        assert_eq!(target.model.as_deref(), Some("gpt-x"));
        assert_eq!(target.effort.as_deref(), Some("high"));
        assert_eq!(
            target.pending_permission_mode.as_deref(),
            Some("auto"),
            "pending mode rides the state"
        );
        let Event::Transcript {
            thread_id,
            turns,
            requests,
            approvals,
            pins,
        } = next(&handle)
        else {
            assert!(
                matches!(next(&handle), Event::Transcript { .. }),
                "expected transcript"
            );
            return;
        };
        assert_eq!(thread_id, "t1");
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].assistant, "hello");
        assert_eq!(approvals.len(), 1, "pending approval folds to the ledger");
        assert!(approvals[0].pending);
        assert_eq!(approvals[0].title, "Run command");
        // Pins fold in transcript order (seq), reverted kept.
        assert_eq!(pins.len(), 2);
        assert_eq!(pins[0].message_id, "m1");
        assert!(pins[0].reverted);
        assert_eq!(pins[1].preview, "second");
        // Unpin rides threads.pins.set pinned:false.
        handle
            .commands
            .send(Command::UnpinMessage {
                thread_id: "t1".to_owned(),
                message_id: "m1".to_owned(),
            })
            .unwrap();
        let Event::UnpinSettled { message_id, result } = next(&handle) else {
            unreachable!("expected unpin settle");
        };
        assert_eq!(message_id, "m1");
        assert!(result.is_ok());
        // Model/effort switch inside the thread settles with
        // the resolved target; a busy error settles named
        // without dropping the session; permission rides
        // threads.update.
        handle
            .commands
            .send(Command::SetTarget(Box::new(TargetRequest {
                thread_id: "t1".to_owned(),
                provider_kind: "claude-code".to_owned(),
                provider_instance: "default".to_owned(),
                model: Some("opus".to_owned()),
                effort: Some("low".to_owned()),
            })))
            .unwrap();
        let Event::TargetState {
            from_set, result, ..
        } = next(&handle)
        else {
            unreachable!("expected target.set settle");
        };
        assert!(from_set);
        assert_eq!(result.unwrap().model.as_deref(), Some("opus"));
        handle
            .commands
            .send(Command::SetTarget(Box::new(TargetRequest {
                thread_id: "t1".to_owned(),
                provider_kind: "codex".to_owned(),
                provider_instance: "default".to_owned(),
                model: Some("boom".to_owned()),
                effort: None,
            })))
            .unwrap();
        let Event::TargetState { result, .. } = next(&handle) else {
            unreachable!("expected busy target settle");
        };
        assert_eq!(result.unwrap_err(), "thread is busy");
        handle
            .commands
            .send(Command::SetPermission {
                thread_id: "t1".to_owned(),
                mode: "full-access".to_owned(),
            })
            .unwrap();
        let Event::PermissionSettled { thread_id, result } = next(&handle) else {
            unreachable!("expected permission settle");
        };
        assert_eq!(thread_id, "t1");
        assert!(result.is_ok());
        handle
            .commands
            .send(Command::SetInteraction {
                thread_id: "t1".to_owned(),
                mode: "plan".to_owned(),
            })
            .unwrap();
        let Event::InteractionSettled { thread_id, result } = next(&handle) else {
            unreachable!("expected interaction settle");
        };
        assert_eq!(thread_id, "t1");
        assert!(result.is_ok());
        // Silence-notice Stop: threads.interrupt settles,
        // then the dirty transcript refetches.
        handle
            .commands
            .send(Command::Interrupt {
                thread_id: "t1".to_owned(),
            })
            .unwrap();
        let Event::InterruptSettled { thread_id, result } = next(&handle) else {
            unreachable!("expected interrupt settle");
        };
        assert_eq!(thread_id, "t1");
        assert!(result.is_ok());
        assert!(
            matches!(next(&handle), Event::Transcript { .. }),
            "interrupt refetches the transcript"
        );
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].title, "Run this command?");
        assert_eq!(requests[0].chip, "/seed");
        // Transport dies mid-send: the settle names the loss
        // (busy never sticks, success never faked), then the
        // reconnecting surface, not unavailable.
        handle
            .commands
            .send(Command::Send(Box::new(SendRequest {
                thread_id: Some("t1".to_owned()),
                project_id: None,
                provider_kind: "codex".to_owned(),
                provider_instance: "default".to_owned(),
                model: None,
                effort: None,
                permission_mode: None,
                interaction_mode: None,
                text: "drop me".to_owned(),
                attachments: Vec::new(),
                delivery: Delivery::Send,
                message_id: "m-1".to_owned(),
                expected_turn_id: None,
                structured_parts: Vec::new(),
                pal_mentions: Vec::new(),
            })))
            .unwrap();
        let Event::SendSettled(lost) = next(&handle) else {
            unreachable!("expected connection-lost settle");
        };
        assert!(
            lost.unwrap_err().contains("connection lost"),
            "mid-send drop settles as lost"
        );
        assert!(
            matches!(next(&handle), Event::Conn(Conn::Reconnecting { .. })),
            "expected reconnecting after drop"
        );
        drop(handle);
        server.join().unwrap();
    }

    /// Transport dies mid-`threads.target.set`: the settle
    /// names the loss (busy never sticks, switch never
    /// faked applied), then the reconnecting surface.
    #[test]
    fn target_set_drop_settles_connection_lost() {
        use std::net::TcpListener;
        use std::sync::Arc;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            loop {
                let Ok(Message::Text(text)) = ws.read() else {
                    return;
                };
                let req: Value = serde_json::from_str(&text).unwrap();
                let id = req["id"].as_i64().unwrap();
                let result = match req["method"].as_str().unwrap() {
                    "daemon.info" => json!({"protocol_version": 1, "hostname": "fake"}),
                    "projects.list" => json!({"projects": []}),
                    "threads.list" => json!({"threads": [], "head_seq": 0}),
                    "events.subscribe" => json!({"subscription_id": "s1", "head_seq": 0}),
                    "providers.list" => json!({"providers": []}),
                    "settings.get" => json!({}),
                    "schedules.list" => json!({"schedules": []}),
                    "tasks.items.list" => json!({"tasks": []}),
                    "network.status" => json!({"enabled": false, "members": [
                        {"machine_id": "m-self", "name": "fake", "is_self": true,
                         "status": "online"}]}),
                    // No answer: the socket just dies.
                    "threads.target.set" => return,
                    "spaces.list" => json!({"spaces": []}),
                    other => {
                        assert_eq!(other, "<known method>", "unexpected method");
                        json!(null)
                    }
                };
                let frame = json!({"id": id, "result": result}).to_string();
                ws.send(Message::Text(frame.into())).unwrap();
            }
        });
        let waker: rune::Waker = Arc::new(|| {});
        let handle = start_at(
            waker,
            Some(Endpoint {
                ws_url: format!("ws://{addr}/ws"),
                token: "test-token".to_owned(),
            }),
        );
        let next = |handle: &Handle| {
            handle
                .events
                .recv_timeout(Duration::from_secs(10))
                .expect("client event within 10s")
        };
        // Drain bootstrap to Connected + catalog + R4 docs
        // (tasks list, then machines status settles last).
        loop {
            if matches!(next(&handle), Event::Machines { .. }) {
                break;
            }
        }
        handle
            .commands
            .send(Command::SetTarget(Box::new(TargetRequest {
                thread_id: "t1".to_owned(),
                provider_kind: "codex".to_owned(),
                provider_instance: "default".to_owned(),
                model: Some("gpt-x".to_owned()),
                effort: None,
            })))
            .unwrap();
        let Event::TargetState {
            thread_id,
            from_set,
            result,
        } = next(&handle)
        else {
            unreachable!("expected connection-lost target settle");
        };
        assert_eq!(thread_id, "t1");
        assert!(from_set);
        assert!(
            result.unwrap_err().contains("connection lost"),
            "mid-switch drop settles as lost"
        );
        assert!(
            matches!(next(&handle), Event::Conn(Conn::Reconnecting { .. })),
            "expected reconnecting after drop"
        );
        drop(handle);
        server.join().unwrap();
    }
    /// Tasks CRUD over a real socket: bootstrap list, create/
    /// update/delete/restore params + settles, an RPC error
    /// settling without dropping the session, and the
    /// `tasks.items.changed` fold.
    #[test]
    fn tasks_session_against_fake_daemon() {
        use std::net::TcpListener;
        use std::sync::Arc;

        let task = |status: &str, revision: i64| {
            json!({
                "id": "k1", "key": "ALP-1", "scope": "project",
                "project_id": "p1", "title": "Ship it",
                "body": "Prose.\n\n- [ ] First\n- [x] Second",
                "status": status, "priority": 2, "rank": 1.5,
                "revision": revision,
                "created_at": "2026-12-09T09:00:00Z",
                "updated_at": "2026-12-09T10:00:00Z",
            })
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            let mut lists = 0;
            loop {
                let Ok(Message::Text(text)) = ws.read() else {
                    return;
                };
                let req: Value = serde_json::from_str(&text).unwrap();
                let id = req["id"].as_i64().unwrap();
                let params = &req["params"];
                let frame = match req["method"].as_str().unwrap() {
                    "daemon.info" => json!({"id": id, "result":
                        {"protocol_version": 1, "hostname": "fake"}}),
                    "projects.list" => json!({"id": id, "result":
                        {"projects": [{"id": "p1", "name": "Live"}]}}),
                    "threads.list" => json!({"id": id, "result":
                        {"threads": [], "head_seq": 0}}),
                    "events.subscribe" => json!({"id": id, "result":
                        {"subscription_id": "s1", "head_seq": 0}}),
                    "providers.list" => json!({"id": id, "result": {"providers": []}}),
                    "settings.get" => json!({"id": id, "result": {}}),
                    "schedules.list" => json!({"id": id, "result": {"schedules": []}}),
                    "network.status" => json!({"id": id, "result":
                        {"enabled": false, "members": [
                            {"machine_id": "m-self", "name": "fake",
                             "is_self": true, "status": "online"}]}}),
                    "tasks.items.list" => {
                        assert_eq!(params, &json!({}));
                        lists += 1;
                        if lists == 1 {
                            // Bootstrap fails: LoadFailure settle,
                            // session stands for the retry.
                            json!({"id": id, "error": {"message": "busy"}})
                        } else {
                            json!({"id": id, "result": {"tasks": [task("todo", 3)]}})
                        }
                    }
                    "tasks.items.create" => {
                        assert_eq!(
                            params,
                            &json!({"scope": "project", "project_id": "p1",
                                    "title": "Ship it", "status": "inbox"})
                        );
                        json!({"id": id, "result": task("inbox", 1)})
                    }
                    "tasks.items.update" => {
                        if params.get("status").is_some() {
                            assert_eq!(params, &json!({"id": "k1", "status": "done"}));
                            json!({"id": id, "result": task("done", 4)})
                        } else if params.get("priority").is_some() {
                            assert_eq!(params, &json!({"id": "k1", "priority": 1}));
                            json!({"id": id, "error": {"message": "nope"}})
                        } else {
                            assert_eq!(params["expected_revision"], 4);
                            assert!(params["body"].as_str().unwrap().contains("- [x] First"));
                            json!({"id": id, "result": task("done", 5)})
                        }
                    }
                    "tasks.items.delete" => {
                        assert_eq!(params, &json!({"id": "k1"}));
                        json!({"id": id, "result": {"id": "k1"}})
                    }
                    "tasks.items.restore" => {
                        assert_eq!(params, &json!({"id": "k1"}));
                        json!({"id": id, "result": task("done", 6)})
                    }
                    "tasks.items.send" => {
                        assert_eq!(
                            params,
                            &json!({
                                "id": "k1",
                                "provider": {"kind": "codex", "instance": "default"},
                                "permission_mode": "supervised",
                                "use_worktree": true,
                                "project_id": "p1",
                                "message": {"parts": [
                                    {"type": "text", "text": "do it"}]},
                                "note_ids": ["n1"],
                                "model": "gpt-x",
                            }),
                            "v1 RunComposer params; effort omitted, never null"
                        );
                        let mut started = task("running", 7);
                        started["note_ids"] = json!(["n1"]);
                        started["pending_followup"] = json!(null);
                        started["runs"] = json!([
                            {"thread_id": "t0", "number": 1,
                             "provider": {"kind": "claude-code"},
                             "state": "completed"},
                            {"thread_id": "t1", "number": 2,
                             "provider": {"kind": "codex"},
                             "model": "gpt-x", "state": "running"},
                        ]);
                        json!({"id": id, "result":
                            {"task": started, "thread_id": "t1"}})
                    }
                    "tasks.items.followup" => {
                        assert_eq!(params, &json!({"id": "k1", "text": "also this"}));
                        json!({"id": id, "result":
                            {"task": task("running", 8), "sent_to": "t1"}})
                    }
                    "spaces.list" => json!({"id": id, "result": {"spaces": []}}),
                    other => {
                        assert_eq!(other, "<known method>", "unexpected method");
                        json!({"id": id, "result": null})
                    }
                };
                ws.send(Message::Text(frame.to_string().into())).unwrap();
                if req["method"] == "tasks.items.restore" {
                    let note = json!({"method": "tasks.items.changed",
                        "params": {"deleted_id": " k9 "}});
                    ws.send(Message::Text(note.to_string().into())).unwrap();
                }
            }
        });
        let waker: rune::Waker = Arc::new(|| {});
        let handle = start_at(
            waker,
            Some(Endpoint {
                ws_url: format!("ws://{addr}/ws"),
                token: "test-token".to_owned(),
            }),
        );
        let next = |handle: &Handle| {
            handle
                .events
                .recv_timeout(Duration::from_secs(10))
                .expect("client event within 10s")
        };
        // Bootstrap list failure settles named; retry lists.
        loop {
            if let Event::TasksList(result) = next(&handle) {
                assert_eq!(result.unwrap_err().message, "busy");
                break;
            }
        }
        let settle = |handle: &Handle, call: TaskCall| {
            handle
                .commands
                .send(Command::Tasks(Box::new(call)))
                .unwrap();
            loop {
                match next(handle) {
                    Event::TaskSettled { call, result, .. } => return (*call, result),
                    Event::TasksList(result) => {
                        return (
                            TaskCall::List {
                                all_machines: false,
                            },
                            result.map(|_| None),
                        );
                    }
                    _ => {}
                }
            }
        };
        handle
            .commands
            .send(Command::Tasks(Box::new(TaskCall::List {
                all_machines: false,
            })))
            .unwrap();
        loop {
            if let Event::TasksList(result) = next(&handle) {
                let (tasks, _) = result.unwrap();
                assert_eq!(tasks.len(), 1);
                assert_eq!(tasks[0].key, "ALP-1");
                assert_eq!(tasks[0].status, TaskStatus::Todo);
                assert_eq!(tasks[0].criteria.len(), 2);
                assert_eq!(tasks[0].project_id, "p1");
                break;
            }
        }
        let (_, created) = settle(
            &handle,
            TaskCall::Create {
                title: "Ship it".to_owned(),
                project_id: Some("p1".to_owned()),
            },
        );
        assert_eq!(created.unwrap().unwrap().status, TaskStatus::Inbox);
        let (_, updated) = settle(
            &handle,
            TaskCall::SetStatus {
                id: "k1".to_owned(),
                status: TaskStatus::Done,
            },
        );
        assert_eq!(updated.unwrap().unwrap().revision, 4);
        // RPC error settles; the session stands for the next call.
        let (_, failed) = settle(
            &handle,
            TaskCall::SetPriority {
                id: "k1".to_owned(),
                priority: 1,
            },
        );
        assert_eq!(failed.unwrap_err().message, "nope");
        let (_, bodied) = settle(
            &handle,
            TaskCall::SetBody {
                id: "k1".to_owned(),
                body: "Prose.\n\n- [x] First\n- [x] Second".to_owned(),
                expected_revision: 4,
            },
        );
        assert_eq!(bodied.unwrap().unwrap().revision, 5);
        let (_, deleted) = settle(
            &handle,
            TaskCall::Delete {
                id: "k1".to_owned(),
            },
        );
        assert_eq!(deleted.unwrap(), None);
        let (_, restored) = settle(
            &handle,
            TaskCall::Restore {
                id: "k1".to_owned(),
            },
        );
        assert_eq!(restored.unwrap().unwrap().revision, 6);
        // Changed notification folds (id trimmed).
        loop {
            if let Event::TasksChanged { task, deleted_id } = next(&handle) {
                assert!(task.is_none());
                assert_eq!(deleted_id.as_deref(), Some("k9"));
                break;
            }
        }
        // Send wraps the task ({task, thread_id}); the latest
        // run/notes fold for the follow-up default.
        let (_, sent) = settle(
            &handle,
            TaskCall::Send {
                id: "k1".to_owned(),
                key: "ALP-1".to_owned(),
                provider_kind: "codex".to_owned(),
                provider_instance: "default".to_owned(),
                model: Some("gpt-x".to_owned()),
                effort: None,
                permission_mode: "supervised".to_owned(),
                use_worktree: true,
                base_branch: None,
                project_id: Some("p1".to_owned()),
                prompt: "do it".to_owned(),
                note_ids: vec!["n1".to_owned()],
                prefs_key: "p1".to_owned(),
                prefs: crate::rest::TaskSendPrefs::default(),
            },
        );
        let sent = sent.unwrap().unwrap();
        assert_eq!(sent.status, TaskStatus::Running);
        assert_eq!(sent.note_ids, vec!["n1"]);
        let run = sent.run.as_ref().expect("latest run folded");
        assert_eq!(run.number, 2, "highest number wins (v1 latestRun)");
        assert!(run.live());
        assert_eq!(run.thread_id, "t1");
        assert!(sent.followup_default());
        // Follow-up wraps too ({task, sent_to}).
        let (_, followed) = settle(
            &handle,
            TaskCall::Followup {
                id: "k1".to_owned(),
                run_number: 2,
                live: true,
                pending_before: None,
                text: "also this".to_owned(),
            },
        );
        assert_eq!(followed.unwrap().unwrap().revision, 8);
        drop(handle);
        server.join().unwrap();
    }

    #[test]
    fn parse_task_skips_unpaintable_rows() {
        let now = 1_766_000_000;
        assert!(
            parse_task(&json!({"status": "todo"}), now).is_none(),
            "no id"
        );
        assert!(
            parse_task(&json!({"id": "k1", "status": "blocked"}), now).is_none(),
            "future status"
        );
        let global = parse_task(
            &json!({"id": "k2", "key": "TSK-1", "scope": "global",
                    "title": "Loose", "status": "inbox", "priority": 9}),
            now,
        )
        .unwrap();
        assert_eq!(global.project, "Global");
        assert_eq!(global.priority, 4, "priority clamps to v1 range");
        assert_eq!(global.when, "", "no created_at paints empty");
        let (method, params) = task_call_rpc(&TaskCall::Create {
            title: "Loose".to_owned(),
            project_id: None,
        });
        assert_eq!(method, "tasks.items.create");
        assert_eq!(params["scope"], "global");
        assert_eq!(params["project_id"], Value::Null);
        // In-place title edit wire (v1 autosave patch).
        let (method, params) = task_call_rpc(&TaskCall::SetTitle {
            id: "k1".to_owned(),
            title: "Ship it".to_owned(),
            expected_revision: 3,
        });
        assert_eq!(method, "tasks.items.update");
        assert_eq!(
            params,
            json!({ "id": "k1", "title": "Ship it", "expected_revision": 3 })
        );
        // Drag drop wire (v1 updateTask {status, before_id};
        // end-of-group sends before_id null, never omitted).
        let (method, params) = task_call_rpc(&TaskCall::Move {
            id: "k1".to_owned(),
            status: TaskStatus::Todo,
            before_id: Some("k2".to_owned()),
        });
        assert_eq!(method, "tasks.items.update");
        assert_eq!(
            params,
            json!({ "id": "k1", "status": "todo", "before_id": "k2" })
        );
        let (_, params) = task_call_rpc(&TaskCall::Move {
            id: "k1".to_owned(),
            status: TaskStatus::Done,
            before_id: None,
        });
        assert_eq!(params["before_id"], Value::Null);
        // Batch send wire: ids + mode ride the single-send
        // common params (v1 RunComposer batch arm).
        let (method, params) = task_call_rpc(&TaskCall::SendBatch {
            ids: vec!["k1".to_owned(), "k2".to_owned()],
            combined: true,
            provider_kind: "codex".to_owned(),
            provider_instance: "default".to_owned(),
            model: None,
            effort: Some("high".to_owned()),
            permission_mode: "supervised".to_owned(),
            use_worktree: true,
            base_branch: Some("main".to_owned()),
            project_id: Some("p1".to_owned()),
            prompt: "do both".to_owned(),
            note_ids: vec!["n1".to_owned()],
            prefs_key: "p1".to_owned(),
            prefs: crate::rest::TaskSendPrefs::default(),
        });
        assert_eq!(method, "tasks.items.send_batch");
        assert_eq!(
            params,
            json!({
                "ids": ["k1", "k2"],
                "mode": "combined",
                "provider": {"kind": "codex", "instance": "default"},
                "permission_mode": "supervised",
                "use_worktree": true,
                "base_branch": "main",
                "project_id": "p1",
                "message": {"parts": [{"type": "text", "text": "do both"}]},
                "note_ids": ["n1"],
                "effort": "high",
            }),
            "model omitted, never null"
        );
        // Batch result parse: started rows upsert-ready,
        // skipped pairs kept, junk rows dropped.
        let settle = parse_task_batch(
            &json!({
                "started": [
                    {"task": {"id": "k1", "key": "TSK-1", "title": "A",
                              "status": "running", "priority": 0},
                     "thread_id": "t1"},
                    {"task": {"id": "", "status": "running"}, "thread_id": "t2"},
                ],
                "skipped": [{"id": "k2", "reason": "already running"}, {"id": ""}],
            }),
            0,
        );
        assert_eq!(settle.started.len(), 1);
        assert_eq!(settle.started[0].id, "k1");
        assert_eq!(
            settle.skipped,
            vec![("k2".to_owned(), "already running".to_owned())]
        );
    }

    /// Search fetches against the fake daemon: v1 params
    /// asserted server-side, archived merge + find page
    /// parsed, an RPC error settles named with the session
    /// standing, and a drop mid-find settles
    /// connection-lost.
    #[test]
    fn search_against_fake_daemon() {
        use std::net::TcpListener;
        use std::sync::Arc;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            loop {
                let Ok(Message::Text(text)) = ws.read() else {
                    return;
                };
                let req: Value = serde_json::from_str(&text).unwrap();
                let id = req["id"].as_i64().unwrap();
                let params = &req["params"];
                let result = match req["method"].as_str().unwrap() {
                    "daemon.info" => json!({"protocol_version": 1, "hostname": "fake"}),
                    "projects.list" => json!({"projects": []}),
                    "threads.list" => json!({"threads": [], "head_seq": 0}),
                    "events.subscribe" => json!({"subscription_id": "s1", "head_seq": 0}),
                    "providers.list" => json!({"providers": []}),
                    "settings.get" => json!({}),
                    "schedules.list" => json!({"schedules": []}),
                    // R5 bootstrap feeds (tasks + machines)
                    // settle alongside this lane's calls.
                    "tasks.items.list" => json!({"tasks": []}),
                    "network.status" => json!({"enabled": false, "members": [
                        {"machine_id": "m-self", "name": "fake", "is_self": true,
                         "status": "online"}]}),
                    "threads.search" => {
                        assert_eq!(
                            params,
                            &json!({"all_projects": true, "query": "webhook",
                                    "include_archived": true,
                                    "archived_only": true, "limit": 40})
                        );
                        json!({"threads": [
                            {"thread": {"id": "t-old", "project_id": "p1",
                                        "title": "Webhook retries",
                                        "status": "archived",
                                        "updated_at": "2026-12-08T00:00:00Z"},
                             "snippet": "webhook", "matched_seq": 41,
                             "matched_item_id": "m1"},
                            {"thread": {"id": "t-live", "project_id": "p1",
                                        "title": "Live", "status": "idle",
                                        "updated_at": "2026-12-09T00:00:00Z"}},
                        ]})
                    }
                    "threads.find" => {
                        if params["query"] == "drop" {
                            // Transport dies mid-find, no answer.
                            return;
                        }
                        if params["query"] == "boom" {
                            let frame = json!({"id": id, "error": {
                                "code": -32000, "message": "thread not found"}})
                            .to_string();
                            ws.send(Message::Text(frame.into())).unwrap();
                            continue;
                        }
                        assert_eq!(
                            params,
                            &json!({"thread_id": "t1", "query": "swap",
                                    "limit": 500,
                                    "from_at": "2026-12-01T00:00:00.000Z",
                                    "to_at": "2026-12-10T00:00:00.000Z"})
                        );
                        json!({"hits": [
                                   {"seq": 3, "part": "message",
                                    "item_id": "m1", "offset": 2,
                                    "length": 4, "snippet": "a swap b",
                                    "role": "user",
                                    "at": "2026-12-09T09:15:00Z"}],
                               "truncated": true, "total": 41,
                               "through_seq": 99})
                    }
                    "spaces.list" => json!({"spaces": []}),
                    other => {
                        assert_eq!(other, "<known method>", "unexpected method");
                        json!(null)
                    }
                };
                let frame = json!({"id": id, "result": result}).to_string();
                ws.send(Message::Text(frame.into())).unwrap();
            }
        });
        let waker: rune::Waker = Arc::new(|| {});
        let handle = start_at(
            waker,
            Some(Endpoint {
                ws_url: format!("ws://{addr}/ws"),
                token: "test-token".to_owned(),
            }),
        );
        let next = |handle: &Handle| {
            handle
                .events
                .recv_timeout(Duration::from_secs(10))
                .expect("client event within 10s")
        };
        loop {
            // Bootstrap settles last with machines status.
            if matches!(next(&handle), Event::Machines { .. }) {
                break;
            }
        }
        let search = |handle: &Handle, fetch: SearchFetch| {
            handle
                .commands
                .send(Command::Search(Box::new(fetch)))
                .unwrap();
            let Event::Search { result, .. } = next(handle) else {
                unreachable!("expected search settle");
            };
            result
        };
        let archived = search(
            &handle,
            SearchFetch::History {
                query: "webhook".into(),
                status: crate::search_rpc::HistoryStatus::Archived,
            },
        )
        .unwrap();
        let SearchData::History(rows) = archived else {
            unreachable!("expected archived rows");
        };
        assert_eq!(rows.len(), 1, "archived only");
        assert_eq!(rows[0].id, "t-old");
        assert_eq!(rows[0].matched_seq, Some(41));
        assert_eq!(rows[0].snippet.as_deref(), Some("webhook"));
        let find = search(
            &handle,
            SearchFetch::Find {
                thread_id: "t1".into(),
                query: "swap".into(),
                from: "2026-12-01".into(),
                to: "2026-12-09".into(),
                offset: 0,
            },
        )
        .unwrap();
        let SearchData::Find(page) = find else {
            unreachable!("expected find page");
        };
        assert_eq!(page.total, Some(41));
        assert_eq!(page.hits[0].role_label(), "You");
        // RPC error settles named; the session stands.
        let boom = search(
            &handle,
            SearchFetch::Find {
                thread_id: "t1".into(),
                query: "boom".into(),
                from: String::new(),
                to: String::new(),
                offset: 0,
            },
        );
        assert_eq!(boom.unwrap_err(), "thread not found");
        // Backwards days fail locally, no daemon call.
        let dates = search(
            &handle,
            SearchFetch::Find {
                thread_id: "t1".into(),
                query: "swap".into(),
                from: "2026-12-09".into(),
                to: "2026-12-01".into(),
                offset: 0,
            },
        );
        assert_eq!(dates.unwrap_err(), "Check the dates");
        // Transport dies mid-find: named loss, then
        // reconnecting (busy never sticks, success never
        // faked).
        let lost = search(
            &handle,
            SearchFetch::Find {
                thread_id: "t1".into(),
                query: "drop".into(),
                from: String::new(),
                to: String::new(),
                offset: 0,
            },
        );
        assert!(
            lost.unwrap_err().contains("connection lost"),
            "mid-find drop settles as lost"
        );
        assert!(
            matches!(next(&handle), Event::Conn(Conn::Reconnecting { .. })),
            "expected reconnecting after drop"
        );
        drop(handle);
        server.join().unwrap();
    }

    /// Machines pairing over a real socket: bootstrap
    /// `network.status`, join/enable/rename/remove/pause/
    /// add-found answer with fresh status, show-code answers
    /// code+endpoints, an RPC error settles without dropping
    /// the session. Params asserted per v1/v2 shapes.
    #[test]
    fn machines_session_against_fake_daemon() {
        use std::net::TcpListener;
        use std::sync::Arc;

        let status = |enabled: bool| {
            json!({"enabled": enabled, "follow_updates": true, "members": [
                {"machine_id": "m-self", "name": "fake", "is_self": true,
                 "os": "Windows", "version": "0.3.2", "status": "online"},
                {"machine_id": "m-studio", "name": "Studio Mac",
                 "os": "macOS", "version": "0.3.2", "status": "offline"}],
                "found": [{"found_id": "f1", "name": "Laptop", "os": "Linux"}],
                "tailscale": {"installed": true, "running": true}})
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            let mut doctor_calls = 0;
            loop {
                let Ok(Message::Text(text)) = ws.read() else {
                    return;
                };
                let req: Value = serde_json::from_str(&text).unwrap();
                let id = req["id"].as_i64().unwrap();
                let params = &req["params"];
                let result = match req["method"].as_str().unwrap() {
                    "daemon.info" => json!({"protocol_version": 1, "hostname": "fake"}),
                    "projects.list" => json!({"projects": []}),
                    "threads.list" => json!({"threads": [], "head_seq": 0}),
                    "events.subscribe" => json!({"subscription_id": "s1", "head_seq": 0}),
                    "providers.list" => json!({"providers": []}),
                    "settings.get" => json!({}),
                    "schedules.list" => json!({"schedules": []}),
                    "tasks.items.list" => json!({"tasks": []}),
                    "network.status" => {
                        assert_eq!(params, &json!({}));
                        status(false)
                    }
                    "network.set_enabled" => {
                        assert_eq!(
                            params,
                            &json!({"enabled": true, "only_if_unconfigured": false})
                        );
                        status(true)
                    }
                    "network.join" => {
                        assert_eq!(
                            params,
                            &json!({"code": "KOKO-1234", "address": "100.64.0.2:4173"})
                        );
                        status(true)
                    }
                    "network.follow_updates.set" => {
                        assert_eq!(params, &json!({"enabled": false}));
                        let mut next = status(true);
                        next["follow_updates"] = json!(false);
                        next
                    }
                    "network.code.create" => {
                        assert_eq!(params, &json!({}));
                        json!({"code": "KOKO-9876",
                               "endpoints": ["100.64.0.9:4173"]})
                    }
                    "network.rename" => {
                        assert_eq!(
                            params,
                            &json!({"machine_id": "m-studio", "name": "Studio Mac Pro"})
                        );
                        status(true)
                    }
                    "network.pause" => {
                        assert_eq!(params, &json!({"machine_id": "m-studio", "paused": true}));
                        status(true)
                    }
                    "network.add" => {
                        assert_eq!(params, &json!({"found_id": "f1"}));
                        status(true)
                    }
                    "network.update_all" => {
                        assert_eq!(params, &json!({}));
                        json!({"started": ["m-studio"],
                               "skipped": [{"machine_id": "m-off",
                                            "reason": "Offline"}]})
                    }
                    "daemon_update.run" => {
                        assert_eq!(params, &json!({}));
                        json!({"update_id": "attempt-1",
                               "target_version": "0.3.3",
                               "status": "restarting", "message": "",
                               "current_version": "0.3.2",
                               "latest_version": "0.3.3"})
                    }
                    "network.doctor" => {
                        assert_eq!(params, &json!({"machine_id": null}));
                        doctor_calls += 1;
                        if doctor_calls == 2 {
                            // Push following (v1 useNetwork):
                            // whole status, older-daemon {},
                            // machine-changed, outbox-changed,
                            // all before this call answers.
                            let mut pushed = status(true);
                            pushed["self_machine"] = json!({"machine_id": "m-self"});
                            for note in [
                                json!({"method": "network.changed",
                                       "params": pushed}),
                                json!({"method": "network.changed",
                                       "params": {}}),
                                json!({"method": "network.machine.changed",
                                       "params": {"machine_id": "m-studio"}}),
                                json!({"method": "outbox.changed",
                                       "params": {"id": "o1"}}),
                            ] {
                                ws.send(Message::Text(note.to_string().into())).unwrap();
                            }
                        }
                        json!({"checks": [
                            {"id": "tailscale.running", "status": "pass",
                             "title": "Tailscale is running"},
                        ], "generated_at": "2026-12-26T00:00:00Z"})
                    }
                    "outbox.list" => {
                        assert_eq!(params, &json!({}));
                        json!({"items": [
                            {"id": "o1", "target": "m-studio",
                             "kind": "thread_send", "state": "queued",
                             "attempts": 1},
                        ]})
                    }
                    "outbox.retry" => {
                        assert_eq!(params, &json!({"id": "o1"}));
                        json!({"id": "o1", "target": "m-studio",
                               "kind": "thread_send", "state": "sending"})
                    }
                    "network.remove" => {
                        assert_eq!(
                            params,
                            &json!({"machine_id": "m-studio", "stolen": true,
                                    "also_remove": ["m-self"]})
                        );
                        let frame = json!({"id": id, "error": {
                            "code": -32000, "message": "machine is busy"}})
                        .to_string();
                        ws.send(Message::Text(frame.into())).unwrap();
                        continue;
                    }
                    "clipboard.status" => {
                        assert_eq!(params, &json!({}));
                        json!({"backend": "native", "auto": true, "skipped": 0})
                    }
                    "clipboard.set" => {
                        assert_eq!(params, &json!({"machine": "m-studio", "text": "hello"}));
                        json!({"stored": "system", "bytes": 5})
                    }
                    "clipboard.get" => {
                        assert_eq!(params, &json!({"machine": "m-studio"}));
                        json!({"text": "from studio", "source": "system"})
                    }
                    "network.allow.set" => {
                        assert_eq!(
                            params,
                            &json!({"machine_id": "m-self",
                                    "capability": "clipboard_auto",
                                    "allowed": false})
                        );
                        json!({"machine_id": "m-self"})
                    }
                    "spaces.list" => json!({"spaces": []}),
                    other => {
                        assert_eq!(other, "<known method>", "unexpected method");
                        json!(null)
                    }
                };
                let frame = json!({"id": id, "result": result}).to_string();
                ws.send(Message::Text(frame.into())).unwrap();
            }
        });
        let waker: rune::Waker = Arc::new(|| {});
        let handle = start_at(
            waker,
            Some(Endpoint {
                ws_url: format!("ws://{addr}/ws"),
                token: "test-token".to_owned(),
            }),
        );
        let next_machines = |handle: &Handle| loop {
            if let Event::Machines { action, result } = handle
                .events
                .recv_timeout(Duration::from_secs(10))
                .expect("client event within 10s")
            {
                return (action, result);
            }
        };
        // Bootstrap status: network off, self + offline member,
        // one found machine.
        let (action, result) = next_machines(&handle);
        assert_eq!(*action, MachineAction::Refresh);
        let MachineOutcome::Status(boot) = result.unwrap() else {
            unreachable!("expected status outcome");
        };
        assert!(!boot.enabled);
        assert_eq!(boot.follow_updates, Some(true));
        assert_eq!(boot.machines.len(), 2);
        assert_eq!(boot.found.len(), 1);
        let run = |handle: &Handle, action: MachineAction| {
            handle
                .commands
                .send(Command::Machines(Box::new(action)))
                .unwrap();
            next_machines(handle).1
        };
        let MachineOutcome::Status(on) = run(&handle, MachineAction::SetEnabled(true)).unwrap()
        else {
            unreachable!("expected status outcome");
        };
        assert!(on.enabled);
        // Follow-updates toggle answers the fresh status
        // carrying the new value (v1 types map).
        let MachineOutcome::Status(follow) =
            run(&handle, MachineAction::SetFollowUpdates(false)).unwrap()
        else {
            unreachable!("expected status outcome");
        };
        assert_eq!(follow.follow_updates, Some(false));
        assert!(matches!(
            run(
                &handle,
                MachineAction::Join {
                    code: "KOKO-1234".into(),
                    address: "100.64.0.2:4173".into(),
                },
            )
            .unwrap(),
            MachineOutcome::Status(_)
        ));
        let MachineOutcome::Code { code, endpoints } =
            run(&handle, MachineAction::ShowCode).unwrap()
        else {
            unreachable!("expected code outcome");
        };
        assert_eq!(code, "KOKO-9876");
        assert_eq!(endpoints, vec!["100.64.0.9:4173"]);
        for action in [
            MachineAction::Rename {
                machine_id: "m-studio".into(),
                name: "Studio Mac Pro".into(),
            },
            MachineAction::Pause {
                machine_id: "m-studio".into(),
                paused: true,
            },
            MachineAction::AddFound {
                found_id: "f1".into(),
            },
        ] {
            assert!(matches!(
                run(&handle, action).unwrap(),
                MachineOutcome::Status(_)
            ));
        }
        // RPC error settles named; the session stands (a
        // refresh still answers after it).
        let err = run(
            &handle,
            MachineAction::Remove {
                machine_id: "m-studio".into(),
                stolen: true,
                also_remove: vec!["m-self".into()],
            },
        )
        .unwrap_err();
        assert!(err.contains("machine is busy"), "{err}");
        assert!(run(&handle, MachineAction::Refresh).is_ok());
        // Doctor/outbox answers are not a status; each
        // settles in its own outcome arm.
        let MachineOutcome::UpdateAll(updated) = run(&handle, MachineAction::UpdateAll).unwrap()
        else {
            unreachable!("expected update outcome");
        };
        assert_eq!(updated.started, ["m-studio"]);
        assert_eq!(updated.skipped[0].reason, "Offline");
        // Retry of this machine rides the local socket
        // (v1 clientFor(local)); the answer is its report.
        let MachineOutcome::RetryUpdate(report) = run(
            &handle,
            MachineAction::RetryUpdate {
                machine_id: "m-self".into(),
            },
        )
        .unwrap() else {
            unreachable!("expected retry outcome");
        };
        assert_eq!(report.status, "restarting");
        assert_eq!(report.target_version.as_deref(), Some("0.3.3"));
        let MachineOutcome::Doctor(report) = run(&handle, MachineAction::Doctor).unwrap() else {
            unreachable!("expected doctor outcome");
        };
        assert_eq!(report.checks.len(), 1);
        let MachineOutcome::Outbox(items) = run(&handle, MachineAction::OutboxList).unwrap() else {
            unreachable!("expected outbox outcome");
        };
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].attempts, 1);
        assert!(matches!(
            run(&handle, MachineAction::OutboxRetry { id: "o1".into() },).unwrap(),
            MachineOutcome::OutboxSettled(_)
        ));
        // Clipboard auto: status read + allow.set toggle
        // settle in their own arms (v1 clipboard.ts).
        assert_eq!(
            run(&handle, MachineAction::ClipboardStatus).unwrap(),
            MachineOutcome::ClipboardAuto(true)
        );
        assert_eq!(
            run(
                &handle,
                MachineAction::SetClipboardAuto {
                    machine_id: "m-self".into(),
                    allowed: false,
                },
            )
            .unwrap(),
            MachineOutcome::ClipboardAutoSettled
        );
        // Explicit clipboard send/paste ride the local
        // daemon, which relays (v1 clipboard.ts).
        assert_eq!(
            run(
                &handle,
                MachineAction::ClipboardSend {
                    machine_id: "m-studio".into(),
                    name: "Studio Mac".into(),
                    text: "hello".into(),
                },
            )
            .unwrap(),
            MachineOutcome::ClipboardSent {
                stored: "system".into(),
                bytes: 5
            }
        );
        assert_eq!(
            run(
                &handle,
                MachineAction::ClipboardPaste {
                    machine_id: "m-studio".into(),
                    name: "Studio Mac".into(),
                    terminal_id: None,
                },
            )
            .unwrap(),
            MachineOutcome::ClipboardText("from studio".into())
        );
        // Pushes fold in wire order ahead of the settle:
        // whole status parsed, {} + machine-changed as
        // re-reads, outbox as its own event.
        handle
            .commands
            .send(Command::Machines(Box::new(MachineAction::Doctor)))
            .unwrap();
        let mut pushes = Vec::new();
        loop {
            match handle
                .events
                .recv_timeout(Duration::from_secs(10))
                .expect("client event within 10s")
            {
                Event::NetworkChanged(Some(status)) => {
                    assert!(status.enabled);
                    assert_eq!(status.machines.len(), 2);
                    pushes.push("status");
                }
                Event::NetworkChanged(None) => pushes.push("reread"),
                Event::OutboxChanged => pushes.push("outbox"),
                Event::Machines { action, result } => {
                    assert_eq!(*action, MachineAction::Doctor);
                    assert!(result.is_ok());
                    break;
                }
                _ => {}
            }
        }
        assert_eq!(pushes, ["status", "reread", "reread", "outbox"]);
        drop(handle);
        server.join().unwrap();
    }

    /// Palette commands over a real socket: settle is
    /// `threads.update {settle:true}`, rename is
    /// `threads.update {title}`, archive is
    /// `threads.archive`, space create/list round-trip.
    #[test]
    fn space_calls_carry_v1_rpc_shapes() {
        let update = PaletteCall::UpdateSpace {
            space_id: "sp1".into(),
            name: "Job".into(),
            color: "pink".into(),
        };
        assert_eq!(
            palette_call_rpc(&update),
            (
                "spaces.update",
                json!({"space_id": "sp1", "name": "Job", "color": "pink"})
            )
        );
        let parsed = parse_palette_result(
            &update,
            &json!({"id": "sp1", "name": "Job", "color": "pink", "is_default": false}),
        )
        .unwrap();
        assert_eq!(parsed.spaces[0].color, "pink");
        let delete = PaletteCall::DeleteSpace {
            space_id: "sp1".into(),
            name: "Job".into(),
        };
        assert_eq!(
            palette_call_rpc(&delete),
            ("spaces.delete", json!({"space_id": "sp1"}))
        );
        let parsed =
            parse_palette_result(&delete, &json!({"moved_to": "sp0", "moved_projects": 2}))
                .unwrap();
        assert_eq!(parsed.moved_to.as_deref(), Some("sp0"));
        assert!(parse_palette_result(&delete, &json!({})).is_err());
        // Known self machine: spaces.place descriptor;
        // unknown: v1's projects.update fallback.
        let place = PaletteCall::PlaceProject {
            project_id: "p1".into(),
            project_name: "Alpha".into(),
            group: true,
            machine_id: Some("m-self".into()),
            space_id: "sp0".into(),
            space_name: "Personal".into(),
            previous: Some("sp1".into()),
            offer_undo: true,
        };
        assert_eq!(
            palette_call_rpc(&place),
            (
                "spaces.place",
                json!({
                    "project": {"machine_id": "m-self", "project_id": "p1", "kind": "group"},
                    "space_id": "sp0",
                })
            )
        );
        let fallback = PaletteCall::PlaceProject {
            project_id: "p1".into(),
            project_name: "Alpha".into(),
            group: true,
            machine_id: None,
            space_id: "sp0".into(),
            space_name: "Personal".into(),
            previous: Some("sp1".into()),
            offer_undo: true,
        };
        assert_eq!(
            palette_call_rpc(&fallback),
            (
                "projects.update",
                json!({"project_id": "p1", "space_id": "sp0"})
            )
        );
        // place answers the list; fallback answers a project.
        let parsed = parse_palette_result(
            &place,
            &json!({"spaces": [{"id": "sp0", "name": "Personal", "color": "blue",
                                 "is_default": true, "position": 0}]}),
        )
        .unwrap();
        assert!(parsed.spaces[0].is_default);
        let parsed =
            parse_palette_result(&fallback, &json!({"id": "p1", "space_id": "sp0"})).unwrap();
        assert!(parsed.spaces.is_empty());
        // v1 moveSpace: spaces.reorder {space_ids},
        // answers the whole list by position.
        let reorder = PaletteCall::ReorderSpaces {
            space_ids: vec!["sp1".into(), "sp0".into()],
            previous: vec!["sp0".into(), "sp1".into()],
        };
        assert_eq!(
            palette_call_rpc(&reorder),
            ("spaces.reorder", json!({"space_ids": ["sp1", "sp0"]}))
        );
        let parsed = parse_palette_result(
            &reorder,
            &json!({"spaces": [
                {"id": "sp0", "name": "Personal", "color": "blue", "position": 1},
                {"id": "sp1", "name": "Job", "color": "pink", "position": 0},
            ]}),
        )
        .unwrap();
        assert_eq!(
            parsed
                .spaces
                .iter()
                .map(|sp| sp.id.as_str())
                .collect::<Vec<_>>(),
            ["sp1", "sp0"]
        );
    }

    /// Add-secret calls carry v1 shapes: target checks
    /// without a value, add writes it; exactly one
    /// workspace id rides either call.
    #[test]
    fn secret_calls_carry_v1_rpc_shapes() {
        use crate::rest::SecretValue;
        let target = PaletteCall::SecretTarget {
            thread_id: Some("t1".into()),
            project_id: None,
            env_key: "STRIPE_SECRET_KEY".into(),
            file: ".env".into(),
        };
        assert_eq!(
            palette_call_rpc(&target),
            (
                "secrets.target",
                json!({"thread_id": "t1", "env_key": "STRIPE_SECRET_KEY", "file": ".env"})
            )
        );
        let parsed = parse_palette_result(
            &target,
            &json!({"file": ".env", "replaces": true, "ignored": true,
                    "tracked": false, "exists": true}),
        )
        .unwrap();
        let answered = parsed.secret_target.unwrap();
        assert!(answered.replaces && answered.ignored && !answered.tracked);
        assert!(parse_palette_result(&target, &json!({})).is_err());
        let add = PaletteCall::SecretAdd {
            thread_id: None,
            project_id: Some("p1".into()),
            env_key: "STRIPE_SECRET_KEY".into(),
            value: SecretValue("sk-test".into()),
            file: ".env.local".into(),
        };
        assert_eq!(
            palette_call_rpc(&add),
            (
                "secrets.add",
                json!({"project_id": "p1", "env_key": "STRIPE_SECRET_KEY",
                       "value": "sk-test", "file": ".env.local"})
            )
        );
        // The value never Debug-prints.
        assert!(!format!("{add:?}").contains("sk-test"));
        let parsed = parse_palette_result(
            &add,
            &json!({"env_key": "STRIPE_SECRET_KEY", "file": ".env.local", "replaced": true}),
        )
        .unwrap();
        assert_eq!(
            parsed.secret_saved,
            Some(("STRIPE_SECRET_KEY".into(), ".env.local".into(), true))
        );
        assert!(parse_palette_result(&add, &json!({"env_key": "K"})).is_err());
        // Paste catcher: store carries the gitignore
        // offer; its answer names the update.
        let store = PaletteCall::SecretStore {
            thread_id: Some("t1".into()),
            project_id: None,
            env_key: "OPENAI_API_KEY".into(),
            value: SecretValue("sk-test".into()),
            file: ".env.local".into(),
            add_to_gitignore: true,
        };
        assert_eq!(
            palette_call_rpc(&store),
            (
                "secrets.store",
                json!({"thread_id": "t1", "env_key": "OPENAI_API_KEY",
                       "value": "sk-test", "file": ".env.local",
                       "add_to_gitignore": true})
            )
        );
        assert!(!format!("{store:?}").contains("sk-test"));
        let parsed = parse_palette_result(
            &store,
            &json!({"env_key": "OPENAI_API_KEY", "file": ".env.local",
                    "replaced": false, "gitignore_updated": true}),
        )
        .unwrap();
        assert_eq!(
            parsed.secret_stored,
            Some(("OPENAI_API_KEY".into(), ".env.local".into(), false, true))
        );
        assert!(parse_palette_result(&store, &json!({})).is_err());
    }

    #[test]
    fn lagged_resyncs_only_the_named_subscription() {
        // v1 client.ts: named = that one alone,
        // gone = nothing, unnamed = all.
        assert!(lagged_resyncs(Some("s1"), Some("s1")));
        assert!(!lagged_resyncs(Some("s2"), Some("s1")));
        assert!(!lagged_resyncs(Some("s1"), None));
        assert!(lagged_resyncs(None, Some("s1")));
        assert!(lagged_resyncs(None, None));
        // Decode is exact (v1 string compare):
        // ids keep their spelling, empty/non-string
        // answers name no subscription to store.
        assert_eq!(
            subscription_id_of(&json!({"subscription_id": " s1 "})).as_deref(),
            Some(" s1 ")
        );
        assert_eq!(subscription_id_of(&json!({})), None);
        assert_eq!(subscription_id_of(&json!({"subscription_id": ""})), None);
        assert_eq!(subscription_id_of(&json!({"subscription_id": 7})), None);
        // Lagged decode: absent/null = unnamed (all),
        // a string names exactly that one (empty =
        // gone, not all), junk names a gone one.
        assert_eq!(lagged_named(&json!({"dropped": 1})), None);
        assert_eq!(lagged_named(&json!({"subscription_id": null})), None);
        assert_eq!(lagged_named(&json!({"subscription_id": "s1"})), Some("s1"));
        assert_eq!(lagged_named(&json!({"subscription_id": ""})), Some(""));
        assert!(!lagged_resyncs(
            lagged_named(&json!({"subscription_id": ""})),
            Some("s1")
        ));
        assert!(!lagged_resyncs(
            lagged_named(&json!({"subscription_id": 7})),
            Some("s1")
        ));
        assert!(lagged_resyncs(
            lagged_named(&json!({"dropped": 1})),
            Some("s1")
        ));
    }

    #[test]
    fn snooze_patch_carries_client_now_only_when_timed() {
        // v1 `snoozePatch`: timed carries the client
        // clock; indefinite and Wake send none.
        let timed = PaletteCall::Snooze {
            thread_id: "t1".into(),
            until: Some("2026-12-29T01:00:00Z".into()),
            client_now: Some("2026-12-29T00:30:00Z".into()),
        };
        assert_eq!(
            palette_call_rpc(&timed),
            (
                "threads.update",
                json!({
                    "thread_id": "t1",
                    "snoozed_until": "2026-12-29T01:00:00Z",
                    "snooze_client_now": "2026-12-29T00:30:00Z",
                })
            )
        );
        let indefinite = PaletteCall::Snooze {
            thread_id: "t1".into(),
            until: None,
            client_now: None,
        };
        assert_eq!(
            palette_call_rpc(&indefinite).1,
            json!({"thread_id": "t1", "snooze_indefinitely": true})
        );
        // Even a stray clock reading never rides an
        // indefinite snooze (v1 sends it timed-only).
        let indefinite_clocked = PaletteCall::Snooze {
            thread_id: "t1".into(),
            until: None,
            client_now: Some("2026-12-29T00:30:00Z".into()),
        };
        assert_eq!(
            palette_call_rpc(&indefinite_clocked).1,
            json!({"thread_id": "t1", "snooze_indefinitely": true})
        );
        let wake = PaletteCall::Wake {
            thread_id: "t1".into(),
        };
        assert!(palette_call_rpc(&wake).1.get("snooze_client_now").is_none());
        assert!(palette_call_rpc(&wake).1.get("snoozed_until").is_some());
    }

    #[test]
    fn palette_session_against_fake_daemon() {
        use std::net::TcpListener;
        use std::sync::Arc;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            loop {
                let Ok(Message::Text(text)) = ws.read() else {
                    return;
                };
                let req: Value = serde_json::from_str(&text).unwrap();
                let id = req["id"].as_i64().unwrap();
                let params = &req["params"];
                let result = match req["method"].as_str().unwrap() {
                    "daemon.info" => json!({"protocol_version": 1, "hostname": "fake"}),
                    "projects.list" => json!({"projects": []}),
                    "threads.list" => json!({"threads": [], "head_seq": 0}),
                    "events.subscribe" => json!({"subscription_id": "s1", "head_seq": 0}),
                    "providers.list" => json!({"providers": []}),
                    "settings.get" => json!({}),
                    "schedules.list" => json!({"schedules": []}),
                    "tasks.items.list" => json!({"tasks": []}),
                    "network.status" => json!({"enabled": false, "members": [
                        {"machine_id": "m-self", "name": "fake", "is_self": true,
                         "status": "online"}]}),
                    "threads.update" => {
                        assert!(
                            params == &json!({"thread_id": "t1", "settle": true})
                                || params == &json!({"thread_id": "t1", "title": "Renamed"}),
                            "threads.update params: {params}"
                        );
                        json!({"id": "t1", "older_at": "2026-12-23T00:00:00Z"})
                    }
                    "threads.archive" => {
                        assert_eq!(params, &json!({"thread_id": "t1"}));
                        json!({"archived_child_thread_ids": []})
                    }
                    "spaces.create" => {
                        assert_eq!(params, &json!({"name": "Work"}));
                        json!({"id": "sp1", "name": "Work", "position": 1})
                    }
                    "spaces.list" => {
                        assert_eq!(params, &json!({}));
                        json!({"spaces": [
                            {"id": "sp1", "name": "Work", "position": 1},
                            {"id": "sp0", "name": "Default", "position": 0,
                             "is_default": true}]})
                    }
                    other => {
                        assert_eq!(other, "<known method>", "unexpected method");
                        json!(null)
                    }
                };
                let frame = json!({"id": id, "result": result}).to_string();
                ws.send(Message::Text(frame.into())).unwrap();
            }
        });
        let waker: rune::Waker = Arc::new(|| {});
        let handle = start_at(
            waker,
            Some(Endpoint {
                ws_url: format!("ws://{addr}/ws"),
                token: "test".into(),
            }),
        );
        let next = |handle: &Handle| {
            handle
                .events
                .recv_timeout(Duration::from_secs(10))
                .expect("client event within 10s")
        };
        loop {
            if matches!(next(&handle), Event::Machines { .. }) {
                break;
            }
        }
        let run = |handle: &Handle, call: PaletteCall| {
            handle
                .commands
                .send(Command::Palette(Box::new(call)))
                .unwrap();
            loop {
                match next(handle) {
                    Event::Palette { result, .. } => return result,
                    // Settle marks lists dirty; its refresh may
                    // land before the next palette settle.
                    Event::Lists(_) => {}
                    other => unreachable!("expected palette settle, got {other:?}"),
                }
            }
        };
        assert!(
            run(
                &handle,
                PaletteCall::Settle {
                    thread_id: "t1".into()
                }
            )
            .unwrap()
            .spaces
            .is_empty()
        );
        assert!(
            run(
                &handle,
                PaletteCall::Rename {
                    thread_id: "t1".into(),
                    title: "Renamed".into(),
                    previous: "Before".into(),
                }
            )
            .unwrap()
            .spaces
            .is_empty()
        );
        assert!(
            run(
                &handle,
                PaletteCall::Archive {
                    thread_id: "t1".into()
                }
            )
            .unwrap()
            .spaces
            .is_empty()
        );
        let created = run(
            &handle,
            PaletteCall::CreateSpace {
                name: "Work".into(),
                move_project: None,
            },
        )
        .unwrap();
        assert_eq!(created.spaces[0].id, "sp1");
        let listed = run(&handle, PaletteCall::ListSpaces).unwrap();
        assert_eq!(
            listed
                .spaces
                .iter()
                .map(|sp| sp.id.as_str())
                .collect::<Vec<_>>(),
            ["sp0", "sp1"],
            "position order"
        );
        drop(handle);
        server.join().unwrap();
    }

    /// Lane-C feature calls against a fake daemon: aside,
    /// goal set, usage summary, and migrate's create+archive
    /// sequence carry v1 method/params and settle named.
    #[test]
    fn feature_calls_against_fake_daemon() {
        use std::net::TcpListener;
        use std::sync::Arc;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            loop {
                let Ok(Message::Text(text)) = ws.read() else {
                    return;
                };
                let req: Value = serde_json::from_str(&text).unwrap();
                let id = req["id"].as_i64().unwrap();
                let params = &req["params"];
                let result = match req["method"].as_str().unwrap() {
                    "daemon.info" => json!({"protocol_version": 1, "hostname": "fake"}),
                    "projects.list" => json!({"projects": []}),
                    "threads.list" => json!({"threads": [], "head_seq": 0}),
                    "events.subscribe" => json!({"subscription_id": "s1", "head_seq": 0}),
                    "providers.list" => json!({"providers": []}),
                    "settings.get" => json!({}),
                    "schedules.list" => json!({"schedules": []}),
                    "tasks.items.list" => json!({"tasks": []}),
                    "network.status" => json!({"enabled": false, "members": [
                        {"machine_id": "m-self", "name": "fake", "is_self": true,
                         "status": "online"}]}),
                    "threads.aside" => {
                        assert_eq!(params, &json!({"thread_id": "t1", "question": "why?"}));
                        json!({"answer": "because", "through_seq": 7, "running": true})
                    }
                    "threads.goal.set" => {
                        assert_eq!(params["expected_revision"], json!(2));
                        json!({"text": "ship", "paused": false, "revision": 3,
                               "updated_at": "2026-12-23T00:00:00Z"})
                    }
                    "providers.accounts.list" => {
                        assert_eq!(params, &json!({}));
                        json!({"accounts": [{ "key": "codex:a@example.com",
                            "provider": { "kind": "codex", "instance": "default" },
                            "name": "Work", "is_default": true }]})
                    }
                    "usage.limits" => {
                        assert_eq!(params["cached"], json!(true));
                        assert_eq!(params["all_accounts"], json!(true));
                        assert_eq!(params["pooled"], json!(true));
                        assert!(params.get("refresh").is_none());
                        assert_eq!(params["untracked_providers"], json!(["pi"]));
                        json!({"providers": [{ "provider": "codex",
                            "limits": [{ "name": "primary",
                                "used_percent": 38.0,
                                "window_minutes": 300,
                                "resets_at": 1800000000 }] }]})
                    }
                    "usage.reset_credit.redeem" => {
                        assert_eq!(
                            params,
                            &json!({
                            "provider": { "kind": "codex", "instance": "default" },
                            "window": "primary", "confirm": true })
                        );
                        json!({"message": "Reset applied."})
                    }
                    "settings.update" => {
                        assert_eq!(
                            params["settings"]["usage"]["model_prices"][0]["model"],
                            json!("m1")
                        );
                        assert_eq!(
                            params["base"]["usage"]["untracked_providers"],
                            json!(["pi"])
                        );
                        params["settings"].clone()
                    }
                    "usage.quota_sources.get" => {
                        assert_eq!(params, &json!({}));
                        json!({"sources": [{"id": "q1", "name": "Team",
                            "url": "https://example.com/quota",
                            "provider": "codex", "has_bearer": true}],
                            "status": [{"id": "q1", "ok": true}]})
                    }
                    "usage.quota_sources.set" => {
                        assert_eq!(params["sources"][0]["name"], json!("Team"));
                        assert!(
                            params["sources"][0].get("bearer").is_none(),
                            "untouched bearer stays off the wire"
                        );
                        json!({"ok": true})
                    }
                    "usage.summary" => {
                        assert_eq!(params["group_by"], json!("provider"));
                        assert_eq!(params["pooled"], json!(true));
                        json!({"rows": [], "total": {"key": "", "turns": 0,
                                "usage": {}, "cost_usd": 0.0}})
                    }
                    "threads.worktree.merge_preview" => {
                        // Default target omitted; picked target sent.
                        assert!(
                            params == &json!({"thread_id": "t1"})
                                || params == &json!({"thread_id": "t1", "target_branch": "dev"}),
                            "preview params {params}"
                        );
                        json!({"source_branch": "koko/t1", "targets": ["main", "dev"],
                               "target_branch": "main", "commits": [],
                               "commit_count": 0, "verdict": "fast_forward",
                               "message": "ok", "source_head": "aaa1111",
                               "target_head": "bbb2222"})
                    }
                    "threads.worktree.merge" => {
                        assert_eq!(
                            params,
                            &json!({"thread_id": "t1", "target_branch": "main",
                                    "expected_source_head": "aaa1111",
                                    "expected_target_head": "bbb2222"})
                        );
                        json!({"target_branch": "main", "head": "aaa1111",
                               "already_merged": false,
                               "inspect": {"path": "/wt", "branch": "koko/t1",
                                           "exists": true, "clean": true,
                                           "merged": true, "ignored_files": 0,
                                           "blockers": [], "eligible": true}})
                    }
                    "github.pr.detail" => {
                        assert_eq!(params, &json!({"project_id": "p1", "number": 7}));
                        json!({"pull_request": {"title": "T", "url": "u",
                                "state": "OPEN", "is_draft": false},
                            "head_sha": "abc", "checks": [], "comment_count": 0})
                    }
                    "threads.get" => {
                        assert_eq!(params, &json!({"thread_id": "t1"}));
                        json!({"thread": {"id": "t1", "project_id": "p1",
                                "title": "Fix it",
                                "provider": {"kind": "codex", "instance": "work"},
                                "permission_mode": "auto", "model": "gpt-x",
                                "effort": "high", "cwd": "/old"},
                               "transcript": [
                                {"role": "user", "message": {"parts": [
                                    {"type": "text", "text": "hello old"}]}},
                                {"role": "assistant", "parts": [
                                    {"type": "text", "text": "hi there"}]}]})
                    }
                    "threads.create" if params["project_id"] == json!("p1") => {
                        // Hand-off: same project, picked agent
                        // on its default instance + model, the
                        // original's permission, no title.
                        assert_eq!(
                            params["provider"],
                            json!({"kind": "claude-code", "instance": "default"})
                        );
                        assert_eq!(params["permission_mode"], json!("auto"));
                        assert_eq!(params["model"], json!("opus"));
                        assert!(params.get("title").is_none());
                        let seed = params["message"]["parts"][0]["text"].as_str().unwrap();
                        assert!(seed.contains("taking over a coding session"), "{seed}");
                        assert!(seed.contains("hello old"), "{seed}");
                        json!({"id": "t3"})
                    }
                    "threads.create" => {
                        assert_eq!(params["project_id"], json!("p2"));
                        // The original thread's own settings,
                        // not the composer's (v1 migrateThread).
                        assert_eq!(
                            params["provider"],
                            json!({"kind": "codex", "instance": "work"})
                        );
                        assert_eq!(params["permission_mode"], json!("auto"));
                        assert_eq!(params["model"], json!("gpt-x"));
                        assert_eq!(params["effort"], json!("high"));
                        assert_eq!(params["title"], json!("Fix it"));
                        let seed = params["message"]["parts"][0]["text"].as_str().unwrap();
                        assert!(seed.contains("Alpha (`/old`)"), "{seed}");
                        assert!(seed.contains("continues in Beta (`/new`)"), "{seed}");
                        assert!(seed.contains("hello old"), "{seed}");
                        json!({"id": "t2"})
                    }
                    "threads.archive" => {
                        assert_eq!(params, &json!({"thread_id": "t1"}));
                        json!({"archived_child_thread_ids": []})
                    }
                    "spaces.list" => json!({"spaces": []}),
                    other => {
                        assert_eq!(other, "<known method>", "unexpected method");
                        json!(null)
                    }
                };
                let frame = json!({"id": id, "result": result}).to_string();
                ws.send(Message::Text(frame.into())).unwrap();
            }
        });
        let waker: rune::Waker = Arc::new(|| {});
        let handle = start_at(
            waker,
            Some(Endpoint {
                ws_url: format!("ws://{addr}/ws"),
                token: "test-token".to_owned(),
            }),
        );
        let next = |handle: &Handle| {
            handle
                .events
                .recv_timeout(Duration::from_secs(10))
                .expect("client event within 10s")
        };
        loop {
            if matches!(next(&handle), Event::Machines { .. }) {
                break;
            }
        }
        let run = |handle: &Handle, call: crate::features::Call| {
            handle
                .commands
                .send(Command::Feature(Box::new(call)))
                .unwrap();
            loop {
                match next(handle) {
                    Event::Feature { result, .. } => return result,
                    Event::Lists(_) => {}
                    other => unreachable!("expected feature settle, got {other:?}"),
                }
            }
        };
        let aside = run(
            &handle,
            crate::features::Call::Aside {
                card: 1,
                thread_id: "t1".into(),
                question: "why?".into(),
            },
        )
        .unwrap();
        assert_eq!(aside["answer"], json!("because"));
        let goal = run(
            &handle,
            crate::features::Call::GoalSet {
                thread_id: "t1".into(),
                text: "ship".into(),
                paused: None,
                expected_revision: 2,
            },
        )
        .unwrap();
        assert_eq!(goal["revision"], json!(3));
        run(
            &handle,
            crate::features::Call::Usage {
                period: 2,
                group: 0,
                since: Some("2026-11-23T00:00:00Z".into()),
                timeline: false,
            },
        )
        .unwrap();
        let limits = run(
            &handle,
            crate::features::Call::Limits {
                refresh: false,
                untracked: vec!["pi".into()],
                at_defaults: 0,
            },
        )
        .unwrap();
        assert_eq!(limits["providers"][0]["provider"], json!("codex"));
        assert_eq!(
            limits["account_summaries"][0]["name"],
            json!("Work"),
            "accounts sequenced into the settle"
        );
        let redeemed = run(
            &handle,
            crate::features::Call::RedeemReset {
                provider: "codex".into(),
                instance: "default".into(),
                window: "primary".into(),
            },
        )
        .unwrap();
        assert_eq!(redeemed["message"], json!("Reset applied."));
        let pricing = run(&handle, crate::features::Call::PricingLoad).unwrap();
        assert_eq!(pricing, json!({}));
        let saved = run(
            &handle,
            crate::features::Call::PricingSave {
                settings: crate::features::DocValue(json!({"usage": {
                    "model_prices": [{"model": "m1", "input_per_million": 1.0,
                        "output_per_million": 2.0}],
                    "model_mappings": [], "untracked_providers": ["pi"]}})),
                base: crate::features::DocValue(json!({"usage": {
                    "untracked_providers": ["pi"]}})),
            },
        )
        .unwrap();
        assert_eq!(saved["usage"]["model_prices"][0]["model"], json!("m1"));
        let quota = run(&handle, crate::features::Call::QuotaLoad).unwrap();
        assert_eq!(quota["sources"][0]["id"], json!("q1"));
        run(
            &handle,
            crate::features::Call::QuotaSave {
                sources: vec![crate::features::QuotaSourceInput {
                    id: Some("q1".into()),
                    name: "Team".into(),
                    url: "https://example.com/quota".into(),
                    provider: "codex".into(),
                    instance: None,
                    bearer: None,
                }],
            },
        )
        .unwrap();
        let migrated = run(
            &handle,
            crate::features::Call::Migrate {
                thread_id: "t1".into(),
                machine: None,
                project_id: "p2".into(),
                from_name: Some("Alpha".into()),
                to_name: "Beta".into(),
                to_path: "/new".into(),
                archive: true,
            },
        )
        .unwrap();
        let detail = run(
            &handle,
            crate::features::Call::PullDetail {
                target: crate::pull_follow::Target {
                    project_id: "p1".into(),
                    number: 7,
                    repo: None,
                },
            },
        )
        .unwrap();
        assert_eq!(detail["pull_request"]["state"], json!("OPEN"));
        let preview = run(
            &handle,
            crate::features::Call::WtMergePreview {
                machine: None,
                thread_id: "t1".into(),
                target_branch: None,
                request: 1,
            },
        )
        .unwrap();
        assert_eq!(preview["verdict"], json!("fast_forward"));
        run(
            &handle,
            crate::features::Call::WtMergePreview {
                machine: None,
                thread_id: "t1".into(),
                target_branch: Some("dev".into()),
                request: 2,
            },
        )
        .unwrap();
        let merged = run(
            &handle,
            crate::features::Call::WtMerge {
                machine: None,
                thread_id: "t1".into(),
                target_branch: "main".into(),
                expected_source_head: "aaa1111".into(),
                expected_target_head: "bbb2222".into(),
            },
        )
        .unwrap();
        assert_eq!(merged["head"], json!("aaa1111"));
        assert_eq!(migrated["thread_id"], json!("t2"));
        assert!(migrated.get("archive_error").is_none());
        let handed_off = run(
            &handle,
            crate::features::Call::HandOff {
                thread_id: "t1".into(),
                machine: None,
                kind: "claude-code".into(),
                instance: "default".into(),
                model: Some("opus".into()),
            },
        )
        .unwrap();
        assert_eq!(handed_off["thread_id"], json!("t3"));
        drop(handle);
        server.join().unwrap();
    }

    /// Group add against a fake daemon: scan_repos parses
    /// candidates (`.` first, submodule/detached/existing
    /// kept), projects.add carries kind=group + members,
    /// and both error settles name the daemon's line.
    #[test]
    fn group_scan_and_add_against_fake_daemon() {
        use std::net::TcpListener;
        use std::sync::Arc;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            loop {
                let Ok(Message::Text(text)) = ws.read() else {
                    return;
                };
                let req: Value = serde_json::from_str(&text).unwrap();
                let id = req["id"].as_i64().unwrap();
                let params = &req["params"];
                let result = match req["method"].as_str().unwrap() {
                    "daemon.info" => json!({"protocol_version": 1, "hostname": "fake"}),
                    "projects.list" => json!({"projects": []}),
                    "threads.list" => json!({"threads": [], "head_seq": 0}),
                    "events.subscribe" => json!({"subscription_id": "s1", "head_seq": 0}),
                    "providers.list" => json!({"providers": []}),
                    "settings.get" => json!({}),
                    "schedules.list" => json!({"schedules": []}),
                    "tasks.items.list" => json!({"tasks": []}),
                    "network.status" => json!({"enabled": false, "members": [
                        {"machine_id": "m-self", "name": "fake", "is_self": true,
                         "status": "online"}]}),
                    "projects.scan_repos" => {
                        assert_eq!(params, &json!({"path": "/home/grope/acme"}));
                        json!({"path": "/home/grope/acme", "name": "acme", "is_git": true,
                            "candidates": [
                                {"path": "web", "name": "web", "branch": "main"},
                                {"path": ".", "name": "acme", "branch": "a1b2c3d",
                                 "detached": true},
                                {"path": "api", "name": "api", "branch": "dev"},
                                {"path": "api/vendor", "name": "vendor",
                                 "submodule_of": "api"}],
                            "existing_project_id": null})
                    }
                    "projects.add" => {
                        if params["path"] == "/home/grope/broken" {
                            let frame = json!({"id": id, "error": {
                                "code": -32000,
                                "message": "api is not a git repository"}})
                            .to_string();
                            ws.send(Message::Text(frame.into())).unwrap();
                            continue;
                        }
                        assert_eq!(
                            params,
                            &json!({"path": "/home/grope/acme", "name": "acme",
                                    "kind": "group", "members": ["api", "web"],
                                    "space_id": "sp-work"})
                        );
                        json!({"id": "p-acme", "name": "acme", "kind": "group"})
                    }
                    "projects.roots.apply" => {
                        assert_eq!(
                            params,
                            &json!({"project_id": "p-acme", "expected_revision": 0,
                                    "roots": [{"id": null, "path": "/home/grope/docs",
                                               "alias": null, "access": "read_only"}]})
                        );
                        json!({"revision": 1})
                    }
                    "spaces.list" => json!({"spaces": []}),
                    other => {
                        assert_eq!(other, "<known method>", "unexpected method");
                        json!(null)
                    }
                };
                let frame = json!({"id": id, "result": result}).to_string();
                ws.send(Message::Text(frame.into())).unwrap();
            }
        });
        let waker: rune::Waker = Arc::new(|| {});
        let handle = start_at(
            waker,
            Some(Endpoint {
                ws_url: format!("ws://{addr}/ws"),
                token: "test-token".to_owned(),
            }),
        );
        let next = |handle: &Handle| {
            handle
                .events
                .recv_timeout(Duration::from_secs(10))
                .expect("client event within 10s")
        };
        loop {
            if matches!(next(&handle), Event::Machines { .. }) {
                break;
            }
        }
        let run = |handle: &Handle, req: crate::projects::AddRequest| {
            handle
                .commands
                .send(Command::AddProject(Box::new(req)))
                .unwrap();
            loop {
                match next(handle) {
                    Event::ProjectAdded { result, .. } => return result,
                    // A landed add marks lists dirty; its
                    // refresh may land before the next settle.
                    Event::Lists(_) => {}
                    other => unreachable!("expected project settle, got {other:?}"),
                }
            }
        };
        let scan_req = crate::projects::AddRequest {
            path: "/home/grope/acme".to_owned(),
            name: "acme".to_owned(),
            group: true,
            space_id: None,
            members: Vec::new(),
            scan: true,
            extra_folders: Vec::new(),
        };
        let crate::projects::Outcome::Scanned(scan) = run(&handle, scan_req).expect("scan settles")
        else {
            unreachable!("expected scanned outcome");
        };
        assert_eq!(scan.name, "acme");
        assert_eq!(
            scan.candidates
                .iter()
                .map(|c| c.path.as_str())
                .collect::<Vec<_>>(),
            [".", "api", "api/vendor", "web"],
            "daemon member order"
        );
        assert!(scan.candidates[0].detached);
        assert!(!scan.candidates[2].selectable(), "submodule not selectable");
        assert!(scan.existing_project_id.is_none());
        let add_req = crate::projects::AddRequest {
            path: "/home/grope/acme".to_owned(),
            name: "acme".to_owned(),
            group: true,
            space_id: Some("sp-work".to_owned()),
            members: vec!["api".to_owned(), "web".to_owned()],
            scan: false,
            extra_folders: Vec::new(),
        };
        assert_eq!(
            run(&handle, add_req).expect("group add settles"),
            crate::projects::Outcome::Added("p-acme".to_owned())
        );
        let broken_req = crate::projects::AddRequest {
            path: "/home/grope/broken".to_owned(),
            name: "broken".to_owned(),
            group: true,
            space_id: None,
            members: vec!["api".to_owned(), "web".to_owned()],
            scan: false,
            extra_folders: Vec::new(),
        };
        assert_eq!(
            run(&handle, broken_req).expect_err("add error settles named"),
            "api is not a git repository"
        );
        // Folders review Save rides roots.apply whole-list.
        handle
            .commands
            .send(Command::ApplyRoots {
                project_id: "p-acme".to_owned(),
                paths: vec!["/home/grope/docs".to_owned()],
            })
            .unwrap();
        loop {
            match next(&handle) {
                Event::RootsApplied { result } => {
                    assert_eq!(result, Ok(()));
                    break;
                }
                Event::Lists(_) => {}
                other => unreachable!("expected roots settle, got {other:?}"),
            }
        }
        drop(handle);
        server.join().unwrap();
    }

    #[test]
    fn wanted_machines_reads_online_others_only() {
        let member = |id: &str, local: bool, online: bool, paused: bool, status: &str| {
            crate::machines_rpc::MachineRow {
                id: id.to_owned(),
                name: id.to_owned(),
                detail: String::new(),
                status: status.to_owned(),
                online,
                local,
                paused,
                version: None,
                ts_name: None,
                update: None,
                update_progress: false,
                online_ratio_7d: None,
                ssh_route: None,
            }
        };
        let status = NetworkStatus {
            enabled: true,
            machines: vec![
                member("m-self", true, true, false, "Online"),
                member("m-on", false, true, false, "Online"),
                member("m-off", false, false, false, "Offline"),
                member("m-paused", false, false, true, "Paused"),
                member("m-unpaired", false, false, false, "Unpaired"),
            ],
            found: Vec::new(),
            tailscale_note: None,
            tailscale_missing: false,
            follow_updates: None,
            tailscale: None,
            outbox_queued: 0,
        };
        assert_eq!(
            wanted_machines(&status),
            vec![
                ("m-on".to_owned(), true),
                ("m-off".to_owned(), false),
                ("m-paused".to_owned(), false),
                ("m-unpaired".to_owned(), false),
            ]
        );
        let off = NetworkStatus {
            enabled: false,
            ..status
        };
        assert!(wanted_machines(&off).is_empty());
    }

    #[test]
    fn relay_url_encodes_machine() {
        assert_eq!(
            relay_url("ws://127.0.0.1:9999/ws", "m-remote"),
            "ws://127.0.0.1:9999/relay/m-remote/ws"
        );
        assert_eq!(
            relay_url("wss://host:4173/ws", "a/b c"),
            "wss://host:4173/relay/a%2Fb%20c/ws"
        );
    }

    /// Account-lane relay against a fake local daemon +
    /// fake remote: grant minted locally (own device
    /// id), relay dial carries both credentials to
    /// `/relay/{machine}/ws`, identity verified, remote
    /// account call + terminal subscribe settle, remote
    /// notifications forward, and a refused grant
    /// settles named while the local session stands.
    #[test]
    fn remote_account_relay_against_fake_daemons() {
        use std::net::TcpListener;
        use std::sync::{Arc, Mutex};

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let seen_remote = seen.clone();
        let server = std::thread::spawn(move || {
            // Local daemon connection.
            let (stream, _) = listener.accept().unwrap();
            let local = std::thread::spawn(move || {
                let mut ws = tungstenite::accept(stream).unwrap();
                loop {
                    let Ok(Message::Text(text)) = ws.read() else {
                        return;
                    };
                    let req: Value = serde_json::from_str(&text).unwrap();
                    let id = req["id"].as_i64().unwrap();
                    let params = &req["params"];
                    let frame = match req["method"].as_str().unwrap() {
                        "daemon.info" => json!({"id": id, "result":
                            {"protocol_version": 1, "hostname": "fake"}}),
                        "projects.list" => json!({"id": id, "result": {"projects": []}}),
                        "threads.list" => {
                            json!({"id": id, "result": {"threads": [], "head_seq": 0}})
                        }
                        "events.subscribe" => {
                            json!({"id": id, "result": {"subscription_id": "s1", "head_seq": 0}})
                        }
                        "providers.list" => json!({"id": id, "result": {"providers": []}}),
                        "settings.get" => json!({"id": id, "result": {}}),
                        "schedules.list" => json!({"id": id, "result": {"schedules": []}}),
                        "tasks.items.list" => json!({"id": id, "result": {"tasks": []}}),
                        "spaces.list" => json!({"id": id, "result": {"spaces": []}}),
                        "network.status" => json!({"id": id, "result":
                            {"enabled": true, "members": [
                                {"machine_id": "m-self", "name": "fake",
                                 "is_self": true, "status": "online"},
                                {"machine_id": "m-remote", "name": "There",
                                 "is_self": false, "status": "online"}]}}),
                        "network.client_grant" => {
                            assert_eq!(params["device_id"], "koko-rune-desktop");
                            if params["machine_id"] == "m-remote" {
                                json!({"id": id, "result": {"token": "grant-token"}})
                            } else {
                                json!({"id": id, "error":
                                    {"message": "no such machine"}})
                            }
                        }
                        "providers.accounts.list" => {
                            json!({"id": id, "result": {"accounts": []}})
                        }
                        other => {
                            assert_eq!(other, "<known method>", "unexpected local method");
                            json!({"id": id, "result": null})
                        }
                    };
                    ws.send(Message::Text(frame.to_string().into())).unwrap();
                }
            });
            // Relay connection to the remote daemon.
            let (stream, _) = listener.accept().unwrap();
            let seen = seen_remote;
            let mut ws = tungstenite::accept_hdr(
                stream,
                |request: &tungstenite::handshake::server::Request,
                 response: tungstenite::handshake::server::Response| {
                    let mut seen = seen.lock().unwrap();
                    seen.push(request.uri().path().to_owned());
                    for (name, value) in request.headers() {
                        seen.push(format!(
                            "{}: {}",
                            name.as_str(),
                            value.to_str().unwrap_or("<binary>")
                        ));
                    }
                    Ok(response)
                },
            )
            .unwrap();
            loop {
                let Ok(Message::Text(text)) = ws.read() else {
                    break;
                };
                let req: Value = serde_json::from_str(&text).unwrap();
                let id = req["id"].as_i64().unwrap();
                let result = match req["method"].as_str().unwrap() {
                    "daemon.info" => json!({"protocol_version": 1,
                        "machine_id": "m-remote", "hostname": "there",
                        "features": ["accounts.write.v1"]}),
                    "projects.list" => json!({"projects": [
                        {"id": "p-remote", "name": "There Repo",
                         "path": "/there/repo",
                         "repo": {"root_commit": "root-1"}}]}),
                    "threads.list" => json!({"threads": [
                        {"id": "t-remote", "project_id": "p-remote",
                         "title": "Remote thread",
                         "updated_at": "2026-12-27T00:00:00Z"}],
                        "head_seq": 9}),
                    "events.subscribe" => {
                        assert_eq!(req["params"]["after_seq"], 9);
                        json!({"subscription_id": "sr", "head_seq": 9})
                    }
                    "providers.accounts.list" => json!({"accounts": [
                        {"key": "codex:a@example.com",
                         "provider": {"kind": "codex", "instance": "work"},
                         "name": "Work"}]}),
                    "terminals.subscribe" => {
                        assert_eq!(req["params"]["terminal_id"], "t1");
                        json!({"ok": true})
                    }
                    other => {
                        assert_eq!(other, "<known method>", "unexpected remote method");
                        json!(null)
                    }
                };
                let frame = json!({"id": id, "result": result}).to_string();
                ws.send(Message::Text(frame.into())).unwrap();
                if req["method"] == "terminals.subscribe" {
                    // Remote notifications forward to the UI.
                    let note = json!({"method": "terminal.output",
                        "params": {"terminal_id": "t1", "data": "aGk="}})
                    .to_string();
                    ws.send(Message::Text(note.into())).unwrap();
                    let note = json!({"method": "providers.accounts.login.changed",
                        "params": {"id": "l9", "kind": "codex",
                                   "mode": "device_code", "phase": "waiting"}})
                    .to_string();
                    ws.send(Message::Text(note.into())).unwrap();
                }
            }
            local.join().unwrap();
        });
        let waker: rune::Waker = Arc::new(|| {});
        let handle = start_at(
            waker,
            Some(Endpoint {
                ws_url: format!("ws://{addr}/ws"),
                token: "local-token".to_owned(),
            }),
        );
        let next = |handle: &Handle| {
            handle
                .events
                .recv_timeout(Duration::from_secs(10))
                .expect("client event within 10s")
        };
        loop {
            if matches!(next(&handle), Event::Machines { .. }) {
                break;
            }
        }
        // Federation: the online other member's lists are
        // read over its relay and ride the next Lists.
        loop {
            match next(&handle) {
                Event::Lists(lists) if !lists.remote.is_empty() => {
                    assert_eq!(lists.remote.len(), 1);
                    assert_eq!(lists.remote[0].machine_id, "m-remote");
                    assert!(!lists.remote[0].offline);
                    assert_eq!(lists.remote[0].projects[0].id, "p-remote");
                    assert_eq!(lists.remote[0].threads[0].id, "t-remote");
                    break;
                }
                Event::Lists(_) | Event::RemoteFeatures { .. } => {}
                other => unreachable!("expected merged lists, got {other:?}"),
            }
        }
        // Remote account list over the relay.
        handle
            .commands
            .send(Command::Feature(Box::new(
                crate::features::Call::AccountList {
                    machine: Some("m-remote".into()),
                    at_defaults: 0,
                },
            )))
            .unwrap();
        loop {
            match next(&handle) {
                Event::Feature { result, .. } => {
                    let value = result.expect("remote accounts");
                    assert_eq!(value["accounts"][0]["name"], "Work");
                    break;
                }
                Event::Lists(_) | Event::RemoteFeatures { .. } => {}
                other => unreachable!("expected feature settle, got {other:?}"),
            }
        }
        // Relay upgrade carried both credentials, named route.
        {
            let seen = seen.lock().unwrap();
            assert!(
                seen.iter().any(|line| line == "/relay/m-remote/ws"),
                "{seen:?}"
            );
            assert!(
                seen.iter()
                    .any(|line| line == "authorization: Bearer grant-token"),
                "{seen:?}"
            );
            assert!(
                seen.iter()
                    .any(|line| line == "x-koko-relay-auth: Bearer local-token"),
                "{seen:?}"
            );
        }
        // Remote terminal subscribe + forwarded output/login.
        handle
            .commands
            .send(Command::RemoteTerminal {
                machine_id: "m-remote".into(),
                out: Box::new(crate::terminal::Out::Subscribe {
                    terminal_id: "t1".into(),
                }),
            })
            .unwrap();
        let mut subscribed = false;
        let mut output = false;
        let mut login = false;
        while !(subscribed && output && login) {
            match next(&handle) {
                Event::Terminal(crate::terminal::In::Subscribed { result, .. }) => {
                    assert!(result.is_ok());
                    subscribed = true;
                }
                Event::Terminal(crate::terminal::In::Output { bytes, .. }) => {
                    assert_eq!(bytes, b"hi");
                    output = true;
                }
                Event::AccountLogin(value) => {
                    assert_eq!(value["id"], "l9");
                    login = true;
                }
                Event::Lists(_) => {}
                other => unreachable!("expected terminal/login event, got {other:?}"),
            }
        }
        // Refused grant: named failure, local session stands.
        handle
            .commands
            .send(Command::Feature(Box::new(
                crate::features::Call::AccountList {
                    machine: Some("m-gone".into()),
                    at_defaults: 0,
                },
            )))
            .unwrap();
        loop {
            match next(&handle) {
                Event::Feature { result, .. } => {
                    let reason = result.expect_err("refused grant settles named");
                    assert!(reason.contains("could not reach m-gone"), "{reason}");
                    break;
                }
                Event::Lists(_) => {}
                other => unreachable!("expected feature settle, got {other:?}"),
            }
        }
        handle
            .commands
            .send(Command::Feature(Box::new(
                crate::features::Call::AccountList {
                    machine: None,
                    at_defaults: 0,
                },
            )))
            .unwrap();
        loop {
            match next(&handle) {
                Event::Feature { result, .. } => {
                    assert!(result.is_ok(), "local session stands");
                    break;
                }
                Event::Lists(_) => {}
                other => unreachable!("expected feature settle, got {other:?}"),
            }
        }
        drop(handle);
        server.join().unwrap();
    }

    #[test]
    fn foreign_tasks_route_to_owner_and_refuse_send() {
        let owners = vec![("k9".to_owned(), "vps".to_owned(), "VPS".to_owned())];
        let delete = TaskCall::Delete {
            id: "k9".to_owned(),
        };
        assert!(matches!(
            task_route(&delete, &owners),
            TaskRoute::Owner(machine) if machine == "vps"
        ));
        let local = TaskCall::Delete {
            id: "k1".to_owned(),
        };
        assert!(matches!(task_route(&local, &owners), TaskRoute::Local));
        let send = TaskCall::Send {
            id: "k9".to_owned(),
            key: "K-9".to_owned(),
            provider_kind: "claude-code".to_owned(),
            provider_instance: String::new(),
            model: None,
            effort: None,
            permission_mode: "auto".to_owned(),
            use_worktree: false,
            base_branch: None,
            project_id: None,
            prompt: "go".to_owned(),
            note_ids: Vec::new(),
            prefs_key: "global".to_owned(),
            prefs: crate::rest::TaskSendPrefs::default(),
        };
        assert!(matches!(
            task_route(&send, &owners),
            TaskRoute::Refuse(reason) if reason.contains("lives on VPS")
        ));
        let batch = TaskCall::SendBatch {
            ids: vec!["k1".to_owned(), "k9".to_owned()],
            combined: false,
            provider_kind: "claude-code".to_owned(),
            provider_instance: String::new(),
            model: None,
            effort: None,
            permission_mode: "auto".to_owned(),
            use_worktree: false,
            base_branch: None,
            project_id: None,
            prompt: "go".to_owned(),
            note_ids: Vec::new(),
            prefs_key: "global".to_owned(),
            prefs: crate::rest::TaskSendPrefs::default(),
        };
        assert!(matches!(
            task_route(&batch, &owners),
            TaskRoute::Refuse(reason) if reason.contains("live on VPS")
        ));
    }
}
