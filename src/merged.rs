//! Merged multi-machine lists (v1 `machineMerge.ts` +
//! `machines/merged.ts`, design §5.1/§5.2 step 2 at
//! 7d6028d): every machine's `projects.list` /
//! `threads.list` folded into the one list the sidebar
//! shows. Pure over plain rows; ids are unique per
//! machine, never assumed unique across machines, so
//! every index is keyed by (machine, id). Nothing here
//! is ever sent back: each machine stays the only
//! writer of its own rows.
//!
//! The local machine keeps its own project rows; other
//! machines add to them:
//!
//! - A project on several machines is one row: the
//!   local checkout when there is one, else the first
//!   machine's. Its `checkout_machines` names every
//!   machine with a copy (v1 `machinesOf`), which is
//!   what the sidebar machine filter reads.
//! - A remote thread is listed under that row: its
//!   `project_id` becomes the row's, `own_project_id`
//!   keeps its own, `machine_id` names its owner.
//! - Remote-only projects are listed after the local
//!   ones in the default space (v1 replicated space
//!   placements are not ported yet; the caller passes
//!   the default and a placement would override it).
//!
//! Identity memoization (v1 WeakMap rows keeping object
//! identity across refreshes) has no Rust analogue and
//! no consumer here yet: rows are values, rebuilt per
//! merge. Gone-group copies (v1 `goneOf`) need group
//! member status, which `ProjectRow` does not carry.

use std::collections::{HashMap, HashSet};

use crate::daemon::{FREE_CHAT_PROJECT_ID, ProjectRow, RemoteChildRecord, RepoIdentity, ThreadRow};

/// One other machine's lists, as its daemon listed them
/// (or the last cached copy while it is unreachable).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MachineLists {
    /// Owning machine id.
    pub machine_id: String,
    /// Its `projects.list` rows, daemon order.
    pub projects: Vec<ProjectRow>,
    /// Its `threads.list` rows, daemon order.
    pub threads: Vec<ThreadRow>,
    /// Its threads' subagent/delegated children, held
    /// beside the lists (v1 `RemoteChildStore`):
    /// `threads.list` leaves them out, so they load
    /// per parent over the relay and follow that
    /// machine's events; list reads never replace them.
    pub children: Vec<ThreadRow>,
    /// Child ids archived on that machine (v1 store
    /// tombstones): a late update or stale read must
    /// not bring the row back.
    pub archived_children: Vec<String>,
    /// Its live signals by thread id (v1 remote
    /// activity maps, `nav/remoteLive.ts`).
    pub signals: Vec<(String, crate::projects::Signals)>,
    /// Unreachable: these are the last cached copies.
    pub offline: bool,
    /// When the cached copy was last read, ms; only
    /// meaningful while `offline`.
    pub last_seen_at: Option<i64>,
}

/// The merged lists as the sidebar shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergedLists {
    /// Local projects in local order, then remote-only
    /// projects; `checkout_machines` filled on every
    /// non-free-chat row.
    pub projects: Vec<ProjectRow>,
    /// Other machines' listed threads, remapped under
    /// their merged project row, newest first (v1
    /// `mergeThreads` order; the sidebar re-sorts pinned
    /// first within a project).
    pub threads: Vec<ThreadRow>,
    /// Delegated children other machines run for a
    /// thread (v1 `children`): `parent_thread_id` names
    /// the delegating thread, so they nest under it
    /// wherever it lives.
    pub children: Vec<ThreadRow>,
    /// Other machines' live signals, machine order;
    /// the caller folds them under the local read's
    /// (v1 `withRemote`: a local id wins).
    pub signals: Vec<(String, crate::projects::Signals)>,
    /// Per listed project id, every machine's own copy
    /// (v1 `LogicalProject.instances`): the move sheet
    /// names the target machine's project id, which
    /// `checkout_machines` alone cannot. Free chat has
    /// no entry.
    pub instances: Vec<(String, Vec<ProjectInstance>)>,
}

/// One machine's copy of a listed project, owned
/// (v1 fork/move `ForkInstance` minus name/online,
/// which the machine list carries).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectInstance {
    /// Machine holding this copy.
    pub machine_id: String,
    /// That machine's own project id.
    pub project_id: String,
}

/// One machine's copy of a logical project.
struct Instance<'a> {
    machine_id: &'a str,
    project: &'a ProjectRow,
}

/// A project as the user sees it: every machine's
/// checkout of the same repository (v1 `LogicalProject`
/// minus name/space/colorSeed, which the listed row
/// already carries).
struct Logical<'a> {
    key: String,
    instances: Vec<Instance<'a>>,
}

/// Whether a repository identity names a key at all
/// (v1 `identityKey` presence).
fn identity_named(identity: &RepoIdentity) -> bool {
    identity.named()
}

/// Group every machine's projects by repository
/// identity (v1 `mergeProjects`): the key is the root
/// commit when there is one, else the remote, else the
/// project stays local to its machine. Two clones with
/// the same root commit but different remotes merge:
/// the root commit is the stronger signal. A project
/// known by remote only joins the root-commit group
/// with the same remote when exactly one exists. A
/// group merges only with a group of the same
/// repositories; free chat never merges.
fn logical_projects<'a>(
    local_machine: &'a str,
    local: &'a [ProjectRow],
    remotes: &'a [MachineLists],
) -> Vec<Logical<'a>> {
    struct Entry<'a> {
        machine_id: &'a str,
        project: &'a ProjectRow,
        roots: Vec<String>,
        remote: Option<String>,
        group: Option<Vec<RepoIdentity>>,
        key: Option<String>,
    }
    let mut entries: Vec<Entry<'_>> = Vec::new();
    let mut push = |machine_id: &'a str, projects: &'a [ProjectRow]| {
        for project in projects {
            let mut entry = Entry {
                machine_id,
                project,
                roots: Vec::new(),
                remote: None,
                group: None,
                key: None,
            };
            if project.id == FREE_CHAT_PROJECT_ID {
                entry.key = Some(format!("local:{machine_id}:{}", project.id));
            } else if project.group {
                let members: Vec<RepoIdentity> = project
                    .repos
                    .iter()
                    .filter(|repo| identity_named(repo))
                    .cloned()
                    .collect();
                if members.is_empty() {
                    entry.key = Some(format!("local:{machine_id}:{}", project.id));
                } else {
                    entry.group = Some(members);
                }
            } else if let Some(repo) = &project.repo {
                entry.roots = repo.roots();
                entry.remote = repo.remote.clone();
            }
            entries.push(entry);
        }
    };
    push(local_machine, local);
    for remote in remotes {
        push(&remote.machine_id, &remote.projects);
    }

    // Checkouts sharing any root commit are one
    // repository (merged histories have several roots);
    // the group's key root is its smallest. A group
    // member's roots join the same sets.
    let mut parent: HashMap<String, String> = HashMap::new();
    fn find(parent: &mut HashMap<String, String>, root: &str) -> String {
        let mut top = root.to_owned();
        while parent.get(&top).is_some_and(|next| next != &top) {
            top = parent.get(&top).cloned().unwrap_or_else(|| top.clone());
        }
        parent.insert(root.to_owned(), top.clone());
        top
    }
    for entry in &entries {
        let mut sets: Vec<&Vec<String>> = vec![&entry.roots];
        let member_roots: Vec<Vec<String>> = entry
            .group
            .iter()
            .flatten()
            .map(RepoIdentity::roots)
            .collect();
        sets.extend(member_roots.iter());
        for roots in sets {
            for root in roots {
                parent.entry(root.clone()).or_insert_with(|| root.clone());
            }
            for root in roots.iter().skip(1) {
                let a = find(&mut parent, &roots[0]);
                let b = find(&mut parent, root);
                if a != b {
                    let (lo, hi) = if a < b { (a, b) } else { (b, a) };
                    parent.insert(hi, lo);
                }
            }
        }
    }
    let root_key = |parent: &mut HashMap<String, String>, root: &str| find(parent, root);

    // Which root groups each remote is known under.
    let mut roots_of_remote: HashMap<String, HashSet<String>> = HashMap::new();
    for entry in &entries {
        let mut learn =
            |roots: &[String], remote: Option<&str>, parent: &mut HashMap<String, String>| {
                if let (Some(first), Some(remote)) = (roots.first(), remote) {
                    let key = root_key(parent, first);
                    roots_of_remote
                        .entry(remote.to_owned())
                        .or_default()
                        .insert(key);
                }
            };
        learn(&entry.roots, entry.remote.as_deref(), &mut parent);
        for repo in entry.group.iter().flatten() {
            learn(&repo.roots(), repo.remote.as_deref(), &mut parent);
        }
    }

    for entry in &mut entries {
        if entry.key.is_none()
            && let Some(members) = &entry.group
        {
            let mut keys: Vec<String> = members
                .iter()
                .map(|repo| {
                    let roots = repo.roots();
                    if let Some(first) = roots.first() {
                        format!("root:{}", root_key(&mut parent, first))
                    } else {
                        let known = repo
                            .remote
                            .as_ref()
                            .and_then(|remote| roots_of_remote.get(remote));
                        match known {
                            Some(set) if set.len() == 1 => {
                                format!("root:{}", set.iter().next().map_or("", String::as_str))
                            }
                            _ => {
                                format!("remote:{}", repo.remote.as_deref().unwrap_or_default())
                            }
                        }
                    }
                })
                .collect();
            keys.sort();
            keys.dedup();
            entry.key = Some(format!("group:{}", keys.join("+")));
        }
        if entry.key.is_none() {
            entry.key = Some(if let Some(first) = entry.roots.first() {
                format!("root:{}", root_key(&mut parent, first))
            } else if let Some(remote) = &entry.remote {
                match roots_of_remote.get(remote) {
                    Some(set) if set.len() == 1 => {
                        format!("root:{}", set.iter().next().map_or("", String::as_str))
                    }
                    _ => format!("remote:{remote}"),
                }
            } else {
                format!("local:{}:{}", entry.machine_id, entry.project.id)
            });
        }
    }

    // First-appearance order, instances in machine order
    // (v1 Map insertion over ordered machines).
    let mut logical: Vec<Logical<'_>> = Vec::new();
    for entry in entries {
        let key = entry.key.unwrap_or_default();
        let instance = Instance {
            machine_id: entry.machine_id,
            project: entry.project,
        };
        match logical.iter_mut().find(|group| group.key == key) {
            Some(group) => group.instances.push(instance),
            None => logical.push(Logical {
                key,
                instances: vec![instance],
            }),
        }
    }
    logical
}

/// Whether a thread is a delegated child another
/// machine started (v1 `isRemoteChildThread`): nothing
/// on its own machine is its parent; `origin` names
/// the delegating thread.
fn is_remote_child(thread: &ThreadRow) -> bool {
    thread.delegation
        && !thread.subagent
        && thread.parent_thread_id.is_none()
        && thread.origin.is_some()
}

/// Fold other machines' lists into the local ones (v1
/// `ListMerger.merge` over `mergeProjects` /
/// `mergeThreads`). `remotes` is in the order the app
/// lists machines. `default_space` is where remote-only
/// projects are listed; `None` keeps their own space.
pub fn merge_lists(
    local_machine: &str,
    local: &[ProjectRow],
    remotes: &[MachineLists],
    default_space: Option<&str>,
) -> MergedLists {
    let logical = logical_projects(local_machine, local, remotes);
    let local_ids: HashSet<&str> = local.iter().map(|project| project.id.as_str()).collect();

    let mut projects: Vec<ProjectRow> = local.to_vec();
    // Logical key -> listed project id, and the checkout
    // machines for each listed row.
    let mut shown: HashMap<&str, String> = HashMap::new();
    let mut checkouts: HashMap<String, Vec<String>> = HashMap::new();
    let mut instances: Vec<(String, Vec<ProjectInstance>)> = Vec::new();
    for group in &logical {
        let machines: Vec<String> = group
            .instances
            .iter()
            .map(|instance| instance.machine_id.to_owned())
            .collect();
        let copies: Vec<ProjectInstance> = group
            .instances
            .iter()
            .map(|instance| ProjectInstance {
                machine_id: instance.machine_id.to_owned(),
                project_id: instance.project.id.clone(),
            })
            .collect();
        let here = group.instances.iter().find(|instance| {
            instance.machine_id == local_machine && local_ids.contains(instance.project.id.as_str())
        });
        if let Some(here) = here {
            shown.insert(&group.key, here.project.id.clone());
            checkouts.insert(here.project.id.clone(), machines);
            instances.push((here.project.id.clone(), copies));
            continue;
        }
        // Free chat is every machine's; a remote one is
        // listed with the local Chats.
        if group
            .instances
            .iter()
            .all(|instance| instance.project.id == FREE_CHAT_PROJECT_ID)
        {
            shown.insert(&group.key, FREE_CHAT_PROJECT_ID.to_owned());
            continue;
        }
        let primary = group.instances[0].project;
        let mut row = primary.clone();
        if let Some(space) = default_space {
            row.space_id = Some(space.to_owned());
        }
        shown.insert(&group.key, primary.id.clone());
        checkouts.insert(primary.id.clone(), machines);
        instances.push((primary.id.clone(), copies));
        projects.push(row);
    }
    for project in &mut projects {
        if project.id == FREE_CHAT_PROJECT_ID {
            project.checkout_machines = None;
        } else if let Some(machines) = checkouts.get(&project.id) {
            project.checkout_machines = Some(machines.clone());
        }
    }

    // (machine, own project id) -> logical key, and the
    // listed rows' names for own-name comparison.
    let mut project_key: HashMap<(&str, &str), &str> = HashMap::new();
    let mut own_name: HashMap<(&str, &str), &str> = HashMap::new();
    for group in &logical {
        for instance in &group.instances {
            project_key.insert(
                (instance.machine_id, instance.project.id.as_str()),
                &group.key,
            );
            own_name.insert(
                (instance.machine_id, instance.project.id.as_str()),
                &instance.project.name,
            );
        }
    }
    let shown_name: HashMap<&str, &str> = projects
        .iter()
        .map(|project| (project.id.as_str(), project.name.as_str()))
        .collect();

    let mut threads: Vec<ThreadRow> = Vec::new();
    let mut children: Vec<ThreadRow> = Vec::new();
    for remote in remotes {
        // One row of this machine as the merged lists
        // show it: listed project remapped (own kept),
        // machine tagged, offline copy marked.
        let listed_row = |thread: &ThreadRow| {
            let listed = project_key
                .get(&(remote.machine_id.as_str(), thread.project_id.as_str()))
                .and_then(|key| shown.get(key))
                .cloned()
                .unwrap_or_else(|| thread.project_id.clone());
            let mut row = thread.clone();
            if listed != thread.project_id {
                row.own_project_id = Some(thread.project_id.clone());
            }
            row.project_id = listed;
            row.own_project_name = own_name
                .get(&(remote.machine_id.as_str(), thread.project_id.as_str()))
                .filter(|name| shown_name.get(row.project_id.as_str()) != Some(name))
                .map(|name| (*name).to_owned());
            row.machine_id = Some(remote.machine_id.clone());
            row.machine_offline = remote.offline;
            row.last_seen_at = if remote.offline {
                remote.last_seen_at
            } else {
                None
            };
            row
        };
        for thread in &remote.threads {
            // Hidden inbound records and archived threads
            // of other machines are never listed.
            if thread.inbound || thread.archived {
                continue;
            }
            let mut row = listed_row(thread);
            if is_remote_child(thread) {
                if let Some(origin) = &thread.origin {
                    row.parent_thread_id = Some(origin.thread_id.clone());
                }
                children.push(row);
            } else if !thread.child {
                threads.push(row);
            }
        }
        // Held same-machine children list with that
        // machine's threads, as local children ride
        // the local lists (v1 nav `children`): nesting,
        // folds and dismissal then read them alike. A
        // child the machine lists itself wins, so no
        // id paints twice; parentless, archived and
        // tombstoned rows name no branch.
        for child in &remote.children {
            if child.inbound
                || child.archived
                || !child.child
                || child.parent_thread_id.is_none()
                || remote.threads.iter().any(|row| row.id == child.id)
                || remote.archived_children.contains(&child.id)
            {
                continue;
            }
            threads.push(listed_row(child));
        }
    }
    // Newest first across machines, scoped key breaking
    // ties (v1 `mergeThreads` sort).
    let by_newest = |a: &ThreadRow, b: &ThreadRow| {
        b.updated_at.cmp(&a.updated_at).then_with(|| {
            let key = |row: &ThreadRow| {
                format!(
                    "{}\u{1}{}",
                    row.machine_id.as_deref().unwrap_or_default(),
                    row.id
                )
            };
            key(a).cmp(&key(b))
        })
    };
    threads.sort_by(by_newest);
    children.sort_by(by_newest);
    MergedLists {
        projects,
        threads,
        children,
        signals: remotes
            .iter()
            .flat_map(|remote| remote.signals.iter().cloned())
            .collect(),
        instances,
    }
}

/// Nest delegated remote children under the thread that
/// started them (v1 `nav/remoteChildren.ts`
/// `underParents` + `sidebar/model.ts` child rows): the
/// child takes its parent's listed project row
/// (`own_project_id` keeps its own), keeps its own
/// machine, and lands directly after the parent in list
/// order. Only a working child, or the one being viewed,
/// is listed (v1 `visibleSubagentThreads`); a child
/// whose parent is not listed, or whose id a listed row
/// already carries (the local copy wins, v1
/// `withRemoteChildren`), stays out. Deviations, named:
/// working reads the thread's running status (the
/// delegation clock is not parsed), so the
/// settled-a-moment-ago hold and dismissal have no row
/// to hold yet, and siblings keep merge order (newest
/// first) instead of v1's started-at order.
pub fn nest_children(
    threads: Vec<ThreadRow>,
    children: Vec<ThreadRow>,
    selected_id: Option<&str>,
) -> Vec<ThreadRow> {
    let listed: HashSet<&str> = threads.iter().map(|row| row.id.as_str()).collect();
    let mut by_parent: HashMap<String, Vec<ThreadRow>> = HashMap::new();
    for mut child in children {
        let Some(parent_id) = child.parent_thread_id.clone() else {
            continue;
        };
        if !listed.contains(parent_id.as_str())
            || listed.contains(child.id.as_str())
            || !(child.running || selected_id == Some(child.id.as_str()))
        {
            continue;
        }
        let parent_project = threads
            .iter()
            .find(|row| row.id == parent_id)
            .map(|row| row.project_id.clone())
            .unwrap_or_default();
        let own = child
            .own_project_id
            .clone()
            .unwrap_or_else(|| child.project_id.clone());
        child.own_project_id = (own != parent_project).then_some(own);
        child.project_id = parent_project;
        by_parent.entry(parent_id).or_default().push(child);
    }
    if by_parent.is_empty() {
        return threads;
    }
    let mut out: Vec<ThreadRow> = Vec::with_capacity(threads.len());
    for row in threads {
        let nested = by_parent.remove(&row.id);
        out.push(row);
        if let Some(nested) = nested {
            out.extend(nested);
        }
    }
    out
}

/// Lay this daemon's records of children on other
/// machines over the listed rows (v1
/// `withRemoteRecords`/`RemoteRecordOverlay`): a
/// listed child whose copy still says it works
/// takes the record's end, and a recorded child
/// the lists lack gets a stand-in row under its
/// local parent, opening on its own machine.
/// Records whose parent is not listed locally, not
/// yet acknowledged there, or already listed under
/// their thread id get no second row.
pub fn apply_remote_records(
    mut threads: Vec<ThreadRow>,
    records: &[RemoteChildRecord],
) -> Vec<ThreadRow> {
    if records.is_empty() {
        return threads;
    }
    let mut seen: HashSet<&str> = HashSet::new();
    for row in &mut threads {
        let Some(record) = row
            .delegation_task_id
            .as_deref()
            .and_then(|task| records.iter().find(|record| record.task_id == task))
        else {
            continue;
        };
        seen.insert(record.task_id.as_str());
        if record_wins(row, record) {
            row.running = false;
            row.pending = false;
            row.child_status = record.status_word().to_owned();
        }
    }
    let listed: HashSet<String> = threads.iter().map(|row| row.id.clone()).collect();
    for record in records {
        if seen.contains(record.task_id.as_str()) {
            continue;
        }
        let Some(remote_id) = &record.remote_thread_id else {
            continue;
        };
        if listed.contains(remote_id) {
            continue;
        }
        let Some(at) = threads
            .iter()
            .position(|row| row.id == record.parent_thread_id && row.machine_id.is_none())
        else {
            continue;
        };
        let parent = threads[at].clone();
        threads.insert(at + 1, stand_in(record, &parent));
    }
    threads
}

/// Whether the record decides over the listed copy
/// (v1 `remoteRecordWins`): a settled record beats
/// a copy still working, unless the copy changed
/// after the target's own end stamp — a child woken
/// again, which the record does not follow. An end
/// stamped by the delegating machine's clock cannot
/// be compared and the settled record wins.
fn record_wins(row: &ThreadRow, record: &RemoteChildRecord) -> bool {
    let working = row.running
        || row.pending
        || matches!(
            row.child_status.as_str(),
            "pending" | "running" | "waiting" | "stopping"
        );
    if !record.settled() || !working {
        return false;
    }
    if !record.completed_at_from_target {
        return true;
    }
    match &record.completed_at {
        Some(ended) => !crate::daemon::stamp_after(&row.updated_at, ended),
        None => true,
    }
}

/// A row for a recorded child whose machine's list
/// this app does not have (v1 `remoteChildStandIn`):
/// the parent's project and folder, the record's
/// title, harness and clocks, tagged with the
/// child's own machine so it opens there.
fn stand_in(record: &RemoteChildRecord, parent: &ThreadRow) -> ThreadRow {
    let mut row = parent.clone();
    row.id = record
        .remote_thread_id
        .clone()
        .unwrap_or_else(|| record.task_id.clone());
    row.title = record.title.clone();
    row.pinned = false;
    row.failed = false;
    row.pending = false;
    row.running = !record.settled();
    row.settled = false;
    row.snoozed = false;
    row.snoozed_until = None;
    row.snoozed_indefinitely = false;
    row.snooze_woke_at = None;
    row.model = record.model.clone().unwrap_or_default();
    row.archived = false;
    row.child = true;
    row.parent_thread_id = Some(record.parent_thread_id.clone());
    row.delegation = true;
    row.delegation_task_id = Some(record.task_id.clone());
    row.subagent = false;
    row.machine_id = Some(record.target.clone());
    row.own_project_id = None;
    row.own_project_name = None;
    row.machine_offline = false;
    row.last_seen_at = None;
    row.origin = None;
    row.worktree_branch = None;
    row.worktree_path = None;
    row.updated_at = record.updated_at.clone();
    row.provider_kind = record
        .provider
        .clone()
        .unwrap_or_else(|| "claude-code".to_owned());
    row.provider_instance = String::new();
    row.problem = None;
    row.comparison_group_id = None;
    row.created_at = record.created_at.clone();
    row.child_started_at = if record.started_at.is_empty() {
        record.created_at.clone()
    } else {
        record.started_at.clone()
    };
    row.child_status = record.status_word().to_owned();
    row.inbound = false;
    row.last_seq = 0;
    row.group_members = false;
    row.tags = Vec::new();
    row.recap = None;
    row.next_turn_label = None;
    row.coordinator_project_id = None;
    row.keep_out_of_older = false;
    row.older_at = String::new();
    row.branch = None;
    row
}

// ---- the machine glyph (v1 machineMerge.ts) ----

/// The glyph is for networks of more than one machine,
/// and not on the threads of the machine the user is
/// at (v1 `showMachineGlyph`).
pub fn show_machine_glyph(machine_count: usize, machine_id: &str, local: Option<&str>) -> bool {
    machine_count > 1 && Some(machine_id) != local
}

/// A machine's monogram badge (v1 `MachineGlyph`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineGlyph {
    /// One or two characters of the machine's name,
    /// upper case first. Stable once assigned.
    pub letter: String,
    /// 0-359, derived from the machine id so it is the
    /// same on every client.
    pub hue: u16,
}

/// FNV-1a over UTF-16 code units, as v1 `hueOf` hashes
/// the id string.
fn hue_of(machine_id: &str) -> u16 {
    let mut hash: u32 = 2_166_136_261;
    for unit in machine_id.encode_utf16() {
        hash ^= u32::from(unit);
        hash = hash.wrapping_mul(16_777_619);
    }
    (hash % 360) as u16
}

/// "SatyaMas" -> Satya, Mas; "srv1544252" -> srv,
/// 1544252; "VM-3-60-ubuntu" -> VM, 3, 60, ubuntu (v1
/// `nameSegments`).
fn name_segments(name: &str) -> Vec<Vec<char>> {
    let chars: Vec<char> = name.chars().collect();
    let mut spaced = String::new();
    for (index, ch) in chars.iter().enumerate() {
        if index > 0 {
            let prev = chars[index - 1];
            let boundary = (prev.is_lowercase() && ch.is_uppercase())
                || (prev.is_alphabetic() && ch.is_numeric())
                || (prev.is_numeric() && ch.is_alphabetic());
            if boundary {
                spaced.push(' ');
            }
        }
        spaced.push(*ch);
    }
    spaced
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|segment| !segment.is_empty())
        .map(|segment| segment.chars().collect())
        .collect()
}

/// The letters a machine may take, best first: its
/// first letter, the first letter of each later word,
/// then two letters ("Sa") (v1 `glyphCandidates`).
pub fn glyph_candidates(name: &str) -> Vec<String> {
    let segments = name_segments(name);
    let mut out: Vec<String> = Vec::new();
    let mut add = |letter: Option<String>| {
        if let Some(letter) = letter
            && !out.contains(&letter)
        {
            out.push(letter);
        }
    };
    let upper = |ch: char| ch.to_uppercase().collect::<String>();
    let pair = |first: char, second: char| {
        format!(
            "{}{}",
            upper(first),
            second.to_lowercase().collect::<String>()
        )
    };
    let letters: Vec<&Vec<char>> = segments
        .iter()
        .filter(|segment| segment.first().is_some_and(|ch| ch.is_alphabetic()))
        .collect();
    for segment in &letters {
        add(segment.first().map(|ch| upper(*ch)));
    }
    if let Some(lead) = letters.first().copied().or_else(|| segments.first())
        && let Some(first) = lead.first()
    {
        for ch in lead.iter().skip(1) {
            add(Some(pair(*first, *ch)));
        }
        for segment in segments.iter().skip(1) {
            if let Some(ch) = segment.first() {
                add(Some(pair(*first, *ch)));
            }
        }
    }
    for segment in &segments {
        add(segment.first().map(|ch| upper(*ch)));
    }
    out
}

/// The glyphs of a machine set, with distinct letters
/// that never change once a machine has one (v1
/// `machineGlyphs`): `assigned` letters are kept even
/// after a rename; a new machine takes the first free
/// candidate of its name, in id order so every client
/// agrees. Returns the glyphs and the freshly assigned
/// letters for the caller to save.
pub fn machine_glyphs(
    machines: &[(&str, &str)],
    assigned: &HashMap<String, String>,
) -> (HashMap<String, MachineGlyph>, HashMap<String, String>) {
    let mut ordered: Vec<(&str, &str)> = machines.to_vec();
    ordered.sort_by(|a, b| a.0.cmp(b.0));
    let mut taken: HashSet<String> = HashSet::new();
    let mut glyphs: HashMap<String, MachineGlyph> = HashMap::new();
    let mut fresh: HashMap<String, String> = HashMap::new();
    for (id, _) in &ordered {
        if let Some(letter) = assigned.get(*id) {
            taken.insert(letter.clone());
            glyphs.insert(
                (*id).to_owned(),
                MachineGlyph {
                    letter: letter.clone(),
                    hue: hue_of(id),
                },
            );
        }
    }
    for (id, name) in &ordered {
        if glyphs.contains_key(*id) {
            continue;
        }
        let source = if name.trim().is_empty() {
            id
        } else {
            name.trim()
        };
        let candidates = glyph_candidates(source);
        let letter = candidates
            .iter()
            .find(|candidate| !taken.contains(*candidate))
            .cloned()
            .or_else(|| candidates.first().cloned())
            .unwrap_or_else(|| "?".to_owned());
        taken.insert(letter.clone());
        fresh.insert((*id).to_owned(), letter.clone());
        glyphs.insert(
            (*id).to_owned(),
            MachineGlyph {
                letter,
                hue: hue_of(id),
            },
        );
    }
    (glyphs, fresh)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::daemon::ThreadOrigin;

    fn project(id: &str, name: &str, root: Option<&str>) -> ProjectRow {
        ProjectRow {
            id: id.to_owned(),
            name: name.to_owned(),
            path: format!("/w/{name}"),
            checkout_machines: Some(Vec::new()),
            repo: root.map(|root| RepoIdentity {
                root_commit: Some(root.to_owned()),
                root_commits: Vec::new(),
                remote: None,
            }),
            repos: Vec::new(),
            members: 0,
            member_missing: false,
            space_id: Some("s-mac".to_owned()),
            group: false,
            is_git: false,
        }
    }

    fn thread(id: &str, project_id: &str, updated_at: &str) -> ThreadRow {
        ThreadRow {
            id: id.to_owned(),
            project_id: project_id.to_owned(),
            title: id.to_owned(),
            pinned: false,
            failed: false,
            pending: false,
            running: false,
            settled: false,
            snoozed: false,
            snoozed_until: None,
            snoozed_indefinitely: false,
            snooze_woke_at: None,
            cwd: String::new(),
            model: String::new(),
            archived: false,
            child: false,
            parent_thread_id: None,
            delegation: false,
            delegation_task_id: None,
            subagent: false,
            machine_id: None,
            own_project_id: None,
            own_project_name: None,
            machine_offline: false,
            last_seen_at: None,
            origin: None,
            worktree_branch: None,
            worktree_path: None,
            updated_at: updated_at.to_owned(),
            provider_kind: String::new(),
            provider_instance: String::new(),
            interaction_mode: String::new(),
            problem: None,
            comparison_group_id: None,
            created_at: String::new(),
            child_started_at: String::new(),
            child_status: String::new(),
            child_completed_at: String::new(),
            inbound: false,
            last_seq: 0,
            group_members: false,
            tags: Vec::new(),
            recap: None,
            next_turn_label: None,
            coordinator_project_id: None,
            keep_out_of_older: false,
            older_at: String::new(),
            branch: None,
        }
    }

    fn remote(projects: Vec<ProjectRow>, threads: Vec<ThreadRow>) -> MachineLists {
        MachineLists {
            machine_id: "vps".to_owned(),
            projects,
            threads,
            ..Default::default()
        }
    }

    // v1 merged.test.ts: the same repository on two
    // machines is one row, remote threads under it.
    #[test]
    fn same_repository_is_one_row_with_remote_threads_under_it() {
        let local = vec![project("p-mac", "koko", Some("r1"))];
        let lists = merge_lists(
            "mac",
            &local,
            &[remote(
                vec![project("p-vps", "koko", Some("r1"))],
                vec![thread("t2", "p-vps", "2026-10-03T00:00:00Z")],
            )],
            Some("s-default"),
        );
        assert_eq!(lists.projects.len(), 1);
        assert_eq!(
            lists.projects[0].checkout_machines,
            Some(vec!["mac".to_owned(), "vps".to_owned()])
        );
        // Each machine's own project id rides along
        // (the move sheet names the target's).
        assert_eq!(
            lists.instances,
            [(
                "p-mac".to_owned(),
                vec![
                    ProjectInstance {
                        machine_id: "mac".to_owned(),
                        project_id: "p-mac".to_owned(),
                    },
                    ProjectInstance {
                        machine_id: "vps".to_owned(),
                        project_id: "p-vps".to_owned(),
                    },
                ],
            )]
        );
        assert_eq!(lists.threads.len(), 1);
        let row = &lists.threads[0];
        assert_eq!(row.id, "t2");
        assert_eq!(row.project_id, "p-mac");
        assert_eq!(row.machine_id.as_deref(), Some("vps"));
        assert_eq!(row.own_project_id.as_deref(), Some("p-vps"));
        assert_eq!(row.own_project_name, None);
    }

    // v1 merged.test.ts: remote-only project listed
    // after local ones, in the default space, own id.
    #[test]
    fn remote_only_project_lists_after_local_in_default_space() {
        let mut site = project("p-site", "site", Some("r2"));
        site.space_id = Some("s-vps".to_owned());
        let local = vec![project("p-mac", "koko", Some("r1"))];
        let lists = merge_lists(
            "mac",
            &local,
            &[remote(
                vec![site],
                vec![thread("t3", "p-site", "2026-10-03T00:00:00Z")],
            )],
            Some("s-default"),
        );
        let rows: Vec<(&str, Option<&str>)> = lists
            .projects
            .iter()
            .map(|p| (p.id.as_str(), p.space_id.as_deref()))
            .collect();
        assert_eq!(
            rows,
            [("p-mac", Some("s-mac")), ("p-site", Some("s-default"))]
        );
        assert_eq!(
            lists.projects[1].checkout_machines,
            Some(vec!["vps".to_owned()])
        );
        assert_eq!(lists.threads[0].project_id, "p-site");
        assert_eq!(lists.threads[0].own_project_id, None);
    }

    // v1 merged.test.ts: remote free chat joins Chats;
    // subagent/archived/inbound remote threads unlisted.
    #[test]
    fn free_chat_merges_and_hidden_remote_threads_stay_hidden() {
        let mut chats = project(FREE_CHAT_PROJECT_ID, "Chats", None);
        chats.checkout_machines = None;
        let mut child = thread("child", "p-vps", "2026-10-03T00:00:00Z");
        child.child = true;
        child.subagent = true;
        let mut old = thread("old", "p-vps", "2026-10-03T00:00:00Z");
        old.archived = true;
        let mut inbound = thread("in", "p-vps", "2026-10-03T00:00:00Z");
        inbound.inbound = true;
        let local = vec![chats.clone(), project("p-mac", "koko", Some("r1"))];
        let lists = merge_lists(
            "mac",
            &local,
            &[remote(
                vec![chats, project("p-vps", "koko", Some("r1"))],
                vec![
                    thread("c1", FREE_CHAT_PROJECT_ID, "2026-10-03T00:00:00Z"),
                    thread("keep", "p-vps", "2026-10-03T00:00:00Z"),
                    child,
                    old,
                    inbound,
                ],
            )],
            Some("s-default"),
        );
        assert_eq!(lists.projects.len(), 2);
        assert_eq!(lists.projects[0].checkout_machines, None);
        let ids: Vec<&str> = lists.threads.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, ["c1", "keep"]);
        assert_eq!(lists.threads[0].project_id, FREE_CHAT_PROJECT_ID);
    }

    // v1 merged.test.ts: offline marking + last seen;
    // remote child nests under its delegating thread;
    // subfolder project keeps its own name.
    #[test]
    fn offline_remote_child_and_subfolder_name() {
        let local = vec![project("p-mac", "repo", Some("r1"))];
        let mut child = thread("c1", "p-vps", "2026-10-03T00:00:00Z");
        child.child = true;
        child.delegation = true;
        child.origin = Some(ThreadOrigin {
            machine_id: "mac".to_owned(),
            thread_id: "parent-1".to_owned(),
        });
        let mut machine = remote(
            vec![
                project("p-vps", "repo", Some("r1")),
                project("p-vps-sub", "packages-web", Some("r1")),
            ],
            vec![thread("t-sub", "p-vps-sub", "2026-10-03T00:00:00Z"), child],
        );
        machine.offline = true;
        machine.last_seen_at = Some(1000);
        let lists = merge_lists("mac", &local, &[machine], Some("s-default"));
        assert_eq!(lists.projects.len(), 1);
        let row = &lists.threads[0];
        assert_eq!(row.project_id, "p-mac");
        assert_eq!(row.own_project_name.as_deref(), Some("packages-web"));
        assert!(row.machine_offline);
        assert_eq!(row.last_seen_at, Some(1000));
        assert_eq!(lists.children.len(), 1);
        assert_eq!(
            lists.children[0].parent_thread_id.as_deref(),
            Some("parent-1")
        );
        assert_eq!(lists.children[0].machine_id.as_deref(), Some("vps"));
    }

    // v1 RemoteChildStore + nav children: a held
    // same-machine child lists with its machine's
    // threads (machine tag, listed project, parent
    // kept) even idle; a listed copy of the same id
    // wins, and parentless/tombstoned rows stay out.
    #[test]
    fn remote_same_machine_child_lists_with_its_machine() {
        let local = vec![project("p-mac", "repo", Some("r1"))];
        let child = |id: &str, parent: Option<&str>| {
            let mut row = thread(id, "p-vps", "2026-10-03T00:00:00Z");
            row.child = true;
            row.subagent = true;
            row.parent_thread_id = parent.map(str::to_owned);
            row
        };
        let mut machine = remote(
            vec![project("p-vps", "repo", Some("r1"))],
            vec![
                thread("parent-1", "p-vps", "2026-10-03T00:00:00Z"),
                thread("listed", "p-vps", "2026-10-03T00:00:00Z"),
            ],
        );
        machine.children = vec![
            child("kid", Some("parent-1")),
            child("listed", Some("parent-1")),
            child("orphan", None),
            child("gone", Some("parent-1")),
        ];
        machine.archived_children = vec!["gone".to_owned()];
        let lists = merge_lists("mac", &local, &[machine], Some("s-default"));
        let ids: Vec<&str> = lists.threads.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids.len(), 3, "parent, listed once, kid: {ids:?}");
        let kid = lists
            .threads
            .iter()
            .find(|t| t.id == "kid")
            .expect("kid lists");
        assert_eq!(kid.parent_thread_id.as_deref(), Some("parent-1"));
        assert_eq!(kid.machine_id.as_deref(), Some("vps"));
        assert_eq!(kid.project_id, "p-mac");
        assert_eq!(kid.own_project_id.as_deref(), Some("p-vps"));
        assert!(lists.children.is_empty());
    }

    // v1 underParents + visibleSubagentThreads: a
    // working remote child nests after its parent in the
    // parent's project row, own project kept; idle,
    // parentless and already-listed children stay out;
    // the viewed child stays listed while idle.
    #[test]
    fn nest_children_under_parent_project_row() {
        let parent = thread("parent-1", "p-mac", "2026-10-03T00:00:00Z");
        let after = thread("t-after", "p-mac", "2026-10-03T00:00:00Z");
        let child = |id: &str, parent_id: &str, running: bool| {
            let mut row = thread(id, "p-vps", "2026-10-03T00:00:00Z");
            row.child = true;
            row.delegation = true;
            row.running = running;
            row.parent_thread_id = Some(parent_id.to_owned());
            row.machine_id = Some("vps".to_owned());
            row
        };
        let nested = nest_children(
            vec![parent.clone(), after.clone()],
            vec![
                child("c-run", "parent-1", true),
                child("c-idle", "parent-1", false),
                child("c-orphan", "gone", true),
                child("t-after", "parent-1", true),
            ],
            None,
        );
        let ids: Vec<&str> = nested.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(ids, ["parent-1", "c-run", "t-after"]);
        assert_eq!(nested[1].project_id, "p-mac");
        assert_eq!(nested[1].own_project_id.as_deref(), Some("p-vps"));
        assert_eq!(nested[1].machine_id.as_deref(), Some("vps"));
        let viewed = nest_children(
            vec![parent, after],
            vec![child("c-idle", "parent-1", false)],
            Some("c-idle"),
        );
        assert_eq!(viewed.len(), 3);
        assert_eq!(viewed[1].id, "c-idle");
    }

    // v1 machineMerge: remote-only identity joins the
    // single root group with that remote; two root
    // groups with it stay split; shared root among
    // several roots merges; groups merge by member set.
    #[test]
    fn identity_grouping_remote_join_roots_and_groups() {
        let identity = |roots: &[&str], remote: Option<&str>| RepoIdentity {
            root_commit: roots.first().map(|root| (*root).to_owned()),
            root_commits: roots.iter().map(|root| (*root).to_owned()).collect(),
            remote: remote.map(str::to_owned),
        };
        let mut local = project("p-mac", "koko", None);
        local.repo = Some(identity(&["r1", "r2"], Some("github.com/a/koko")));
        let mut shallow = project("p-vps", "koko", None);
        shallow.repo = Some(identity(&[], Some("github.com/a/koko")));
        let mut other_root = project("p-vps2", "koko2", None);
        other_root.repo = Some(identity(&["r2"], Some("github.com/b/koko")));
        let lists = merge_lists(
            "mac",
            &[local],
            &[remote(vec![shallow, other_root], Vec::new())],
            None,
        );
        assert_eq!(lists.projects.len(), 1);
        assert_eq!(
            lists.projects[0].checkout_machines,
            Some(vec!["mac".to_owned(), "vps".to_owned(), "vps".to_owned()])
        );

        let group = |id: &str, repos: Vec<RepoIdentity>| {
            let mut row = project(id, "group", None);
            row.group = true;
            row.repos = repos;
            row
        };
        let repos = vec![identity(&["api"], None), identity(&["web"], None)];
        let lists = merge_lists(
            "mac",
            &[group("g-mac", repos.clone())],
            &[remote(vec![group("g-vps", repos)], Vec::new())],
            None,
        );
        assert_eq!(lists.projects.len(), 1);
        assert_eq!(lists.projects[0].id, "g-mac");
    }

    // v1 withRemoteRecords: a stale Working copy
    // takes the record's end, a copy woken after the
    // target's end stamp keeps working, and a
    // recorded child the lists lack gets a stand-in
    // under its local parent — never a second row
    // for a listed or unacknowledged child.
    #[test]
    fn remote_records_overlay_and_stand_in() {
        let record = |task: &str, remote_id: Option<&str>, state: &str| RemoteChildRecord {
            task_id: task.to_owned(),
            parent_thread_id: "t1".to_owned(),
            target: "vps".to_owned(),
            remote_thread_id: remote_id.map(str::to_owned),
            state: state.to_owned(),
            stop_requested: false,
            title: format!("Kid {task}"),
            provider: None,
            model: None,
            started_at: "2026-11-02T09:00:00Z".to_owned(),
            completed_at: Some("2026-11-02T10:00:00Z".to_owned()),
            completed_at_from_target: true,
            created_at: "2026-11-02T09:00:00Z".to_owned(),
            updated_at: "2026-11-02T10:00:00Z".to_owned(),
        };
        let parent = thread("t1", "p1", "2026-11-02T09:00:00Z");
        let mut stale = thread("kid-a", "p1", "2026-11-02T09:30:00Z");
        stale.child = true;
        stale.delegation = true;
        stale.delegation_task_id = Some("a".to_owned());
        stale.parent_thread_id = Some("t1".to_owned());
        stale.running = true;
        stale.child_status = "running".to_owned();
        stale.machine_id = Some("vps".to_owned());
        let mut woken = stale.clone();
        woken.id = "kid-b".to_owned();
        woken.delegation_task_id = Some("b".to_owned());
        woken.updated_at = "2026-11-02T11:00:00Z".to_owned();
        let out = apply_remote_records(
            vec![parent, stale, woken],
            &[
                record("a", Some("kid-a"), "completed"),
                record("b", Some("kid-b"), "completed"),
                record("c", Some("kid-c"), "running"),
                record("d", None, "pending"),
                record("e", Some("kid-a"), "failed"),
            ],
        );
        let ids: Vec<&str> = out.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(ids, ["t1", "kid-c", "kid-a", "kid-b"]);
        assert!(!out[2].running);
        assert_eq!(out[2].child_status, "completed");
        assert!(out[3].running, "woken after the end: copy wins");
        let stand_in = &out[1];
        assert_eq!(stand_in.title, "Kid c");
        assert_eq!(stand_in.machine_id.as_deref(), Some("vps"));
        assert_eq!(stand_in.parent_thread_id.as_deref(), Some("t1"));
        assert_eq!(stand_in.project_id, "p1");
        assert!(stand_in.running && stand_in.child && stand_in.delegation);
    }

    // v1 machineGlyphs comment cases: satyamas and
    // srv1544252 show S and Sr; assigned letters stick.
    #[test]
    fn glyphs_distinct_stable_and_hue_from_id() {
        let (glyphs, fresh) =
            machine_glyphs(&[("m2", "srv1544252"), ("m1", "satyamas")], &HashMap::new());
        assert_eq!(glyphs["m1"].letter, "S");
        assert_eq!(glyphs["m2"].letter, "Sr");
        assert_eq!(fresh.len(), 2);
        let assigned: HashMap<String, String> =
            [("m1".to_owned(), "S".to_owned())].into_iter().collect();
        let (glyphs, fresh) = machine_glyphs(&[("m1", "renamed")], &assigned);
        assert_eq!(glyphs["m1"].letter, "S");
        assert!(fresh.is_empty());
        assert_eq!(glyph_candidates("SatyaMas")[..2], ["S", "M"]);
        assert!(show_machine_glyph(2, "vps", Some("mac")));
        assert!(!show_machine_glyph(2, "mac", Some("mac")));
        assert!(!show_machine_glyph(1, "vps", Some("mac")));
    }
}
