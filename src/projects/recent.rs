//! New chat starts in the last-used project (v1
//! `draft/recentProjects.ts` + `draft/projectPicker.ts`
//! + `draft/Headline.tsx` at 2f5f43a, delta P1.1):
//! opening a thread or sending in one records the
//! project use, persisted as `recentProjects` in the
//! sidebar prefs, keyed by logical project across
//! machines, capped at 100, free chat excluded; agent
//! activity never writes it. The headline preselects
//! the most recently used project, else the project
//! with the newest thread (creation time, subagent
//! and delegation threads excluded), else name order.
//! The picker lists in that order under a search
//! field, Free chat and Add project kept at the
//! bottom; Enter picks the highlighted/first match
//! (highlighted while a query is present), Escape
//! closes the picker only. Same-name projects get a
//! disambiguating hint: parent folder, then machine.

use super::Ui;
use crate::daemon::{FREE_CHAT_PROJECT_ID, ProjectRow};
use crate::{Project, State};

/// v1 recent-projects cap.
pub const CAP: usize = 100;

/// The logical key for a daemon project row: the
/// smallest root commit across its identities, else
/// the first remote, else its own id — the same
/// strength order the merged list groups by, so a
/// checkout on another machine records and reads
/// back as the same project.
pub fn logical_key_for(row: &ProjectRow) -> String {
    let identities = row.repo.iter().chain(row.repos.iter());
    let mut roots: Vec<String> = identities.clone().flat_map(|id| id.roots()).collect();
    roots.sort();
    roots.dedup();
    if let Some(root) = roots.first() {
        return format!("root:{root}");
    }
    let mut remotes: Vec<&str> = identities
        .filter_map(|identity| identity.remote.as_deref())
        .collect();
    remotes.sort_unstable();
    if let Some(remote) = remotes.first() {
        return format!("remote:{remote}");
    }
    if row.id.is_empty() {
        String::new()
    } else {
        format!("project:{}", row.id)
    }
}

/// A listed project's recent key, or `None` when it
/// can never be recorded or preselected: free chat
/// or an id-less seed/optimistic card.
pub fn key_of(project: &Project) -> Option<String> {
    if project.id.is_empty() || project.id == FREE_CHAT_PROJECT_ID {
        return None;
    }
    if project.logical_key.is_empty() {
        Some(format!("project:{}", project.id))
    } else {
        Some(project.logical_key.clone())
    }
}

/// Record one project use, most recent first (v1
/// `noteProjectUse`): blanks and free chat never
/// land, a repeat moves to the front, the tail
/// past the cap drops.
pub fn record(ui: &mut Ui, key: &str) {
    let key = key.trim();
    if key.is_empty() || key == FREE_CHAT_PROJECT_ID {
        return;
    }
    ui.recent_projects.retain(|kept| kept != key);
    ui.recent_projects.insert(0, key.to_owned());
    ui.recent_projects.truncate(CAP);
}

/// Record the use of the project `project_id` names,
/// when it is a recordable one.
pub fn record_project(s: &mut State, project_id: &str) {
    let key = s
        .projects
        .iter()
        .find(|p| p.id == project_id)
        .and_then(key_of);
    if let Some(key) = key {
        record(&mut s.projects_ui, &key);
    }
}

/// Record opening the thread at flat sidebar index
/// `idx` (projects, then recents): its project's
/// use; a free chat records nothing.
pub fn record_thread_at(s: &mut State, idx: usize) {
    let mut at = 0;
    for project in &s.projects {
        if idx < at + project.threads.len() {
            if let Some(key) = key_of(project) {
                record(&mut s.projects_ui, &key);
            }
            return;
        }
        at += project.threads.len();
    }
}

/// Record sending in a thread (v1): the draft's
/// project for a new chat, the thread's own project
/// for a follow-up; free chat records nothing.
pub fn record_send(s: &mut State, thread_id: &str) {
    if thread_id.is_empty() {
        if let Some(project_id) = s.draft_project.clone() {
            record_project(s, &project_id);
        }
        return;
    }
    let key = s
        .projects
        .iter()
        .find(|p| p.threads.iter().any(|th| th.id == thread_id))
        .and_then(key_of);
    if let Some(key) = key {
        record(&mut s.projects_ui, &key);
    }
}

/// Newest eligible thread creation in a project:
/// subagent and delegation threads never count
/// (v1), so a project only an agent has worked in
/// does not win the fallback.
fn newest_thread(project: &Project) -> &str {
    project
        .threads
        .iter()
        .filter(|th| !th.subagent && !th.delegation && th.parent_thread_id.is_none())
        .map(|th| th.created_at.as_str())
        .max()
        .unwrap_or_default()
}

/// Picker/preselect order (v1): recently used first
/// in recency order, then the rest by newest
/// eligible thread creation, then name order.
/// Unrecordable projects never list.
pub fn ordered<'a>(projects: &'a [Project], recent: &[String]) -> Vec<&'a Project> {
    let mut listed: Vec<&Project> = projects.iter().filter(|p| key_of(p).is_some()).collect();
    listed.sort_by(|a, b| {
        let rank =
            |p: &Project| key_of(p).and_then(|key| recent.iter().position(|kept| *kept == key));
        match (rank(a), rank(b)) {
            (Some(ra), Some(rb)) => ra.cmp(&rb),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => newest_thread(b)
                .cmp(newest_thread(a))
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                .then_with(|| a.id.cmp(&b.id)),
        }
    });
    listed
}

/// The project a plain new chat preselects, if any.
pub fn preselected(s: &State) -> Option<String> {
    ordered(&s.projects, &s.projects_ui.recent_projects)
        .first()
        .map(|p| p.id.clone())
}

/// Parent folder name of a project path (`/work/acme`
/// reads `work`); both separators, trailing ones
/// ignored. Empty when the path names no parent.
fn parent_folder(path: &str) -> &str {
    let trimmed = path.trim_end_matches(['/', '\\']);
    let Some(at) = trimmed.rfind(['/', '\\']) else {
        return "";
    };
    let parent = &trimmed[..at];
    let parent = parent.trim_end_matches(['/', '\\']);
    match parent.rfind(['/', '\\']) {
        Some(at) => &parent[at + 1..],
        None => parent,
    }
}

/// Machine words for a project: its checkout
/// machines named through `machines` (id, name,
/// local), the local machine when none is recorded.
fn machine_hint(project: &Project, machines: &[(&str, &str, bool)]) -> String {
    let names: Vec<&str> = project
        .checkout_machines
        .iter()
        .flatten()
        .filter_map(|id| {
            machines
                .iter()
                .find(|(machine_id, _, _)| machine_id == id)
                .map(|(_, name, _)| *name)
        })
        .collect();
    if !names.is_empty() {
        return names.join(", ");
    }
    machines
        .iter()
        .find(|(_, _, local)| *local)
        .map_or_else(String::new, |(_, name, _)| (*name).to_owned())
}

/// Same-name disambiguation (v1): only projects
/// sharing a name (case-insensitive) among `listed`
/// carry a hint — the parent folder when that tells
/// them apart, else the machine, else both.
pub fn hint(
    project: &Project,
    listed: &[&Project],
    machines: &[(&str, &str, bool)],
) -> Option<String> {
    let twins: Vec<&&Project> = listed
        .iter()
        .filter(|other| other.name.eq_ignore_ascii_case(&project.name))
        .collect();
    if twins.len() < 2 {
        return None;
    }
    let parent = parent_folder(&project.path);
    let parents_differ = !parent.is_empty()
        && twins
            .iter()
            .all(|other| other.id == project.id || parent_folder(&other.path) != parent);
    if parents_differ {
        return Some(parent.to_owned());
    }
    let machine = machine_hint(project, machines);
    match (parent.is_empty(), machine.is_empty()) {
        (false, false) => Some(format!("{parent} \u{b7} {machine}")),
        (false, true) => Some(parent.to_owned()),
        (true, false) => Some(machine),
        (true, true) => None,
    }
}

/// One picker row the keyboard can land on: a listed
/// project, then Free chat and Add project at the
/// bottom (v1), whatever the search leaves above.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    Project(String),
    Free,
    Add,
}

/// Projects the search leaves, in picker order, with
/// their same-name hints. The query matches the name
/// or the hint, case-insensitive.
pub fn matches<'a>(
    s: &'a State,
    machines: &[(&str, &str, bool)],
) -> Vec<(&'a Project, Option<String>)> {
    let listed = ordered(&s.projects, &s.projects_ui.recent_projects);
    let query = s.projects_ui.draft_picker_query.text.trim().to_lowercase();
    listed
        .iter()
        .filter_map(|project| {
            let hint = hint(project, &listed, machines);
            let hit = query.is_empty()
                || project.name.to_lowercase().contains(&query)
                || hint
                    .as_deref()
                    .is_some_and(|hint| hint.to_lowercase().contains(&query));
            hit.then_some((*project, hint))
        })
        .collect()
}

/// Every keyboard entry in paint order.
fn entries(s: &State, machines: &[(&str, &str, bool)]) -> Vec<Entry> {
    matches(s, machines)
        .into_iter()
        .map(|(project, _)| Entry::Project(project.id.clone()))
        .chain([Entry::Free, Entry::Add])
        .collect()
}

/// Machine (id, name, local) triples off the state.
pub fn machines_of(s: &State) -> Vec<(&str, &str, bool)> {
    s.rest
        .machines
        .iter()
        .map(|m| (m.id.as_str(), m.name.as_str(), m.local))
        .collect()
}

/// The highlighted entry Enter would pick: an
/// explicit arrow pick for the current query, else
/// the first match while a query is present (v1
/// search-Enter highlight), else the current draft
/// scope when it lists, else the first entry.
pub fn highlighted(s: &State) -> Option<Entry> {
    let machines = machines_of(s);
    let entries = entries(s, &machines);
    let ui = &s.projects_ui;
    if ui.draft_picker_highlight_query == ui.draft_picker_query.text
        && let Some(picked) = &ui.draft_picker_highlight
        && entries.contains(picked)
    {
        return Some(picked.clone());
    }
    if !ui.draft_picker_query.text.trim().is_empty() {
        return entries.first().cloned();
    }
    if let Some(current) = &s.draft_project
        && entries.contains(&Entry::Project(current.clone()))
    {
        return Some(Entry::Project(current.clone()));
    }
    if s.draft_project.is_none() && s.new_chat {
        return Some(Entry::Free);
    }
    entries.first().cloned()
}

/// Move the highlight by `step` entries, wrapping;
/// the pick is remembered against the current query
/// so typing re-highlights the first match.
pub fn move_highlight(s: &mut State, step: isize) {
    let machines = machines_of(s);
    let entries = entries(s, &machines);
    if entries.is_empty() {
        return;
    }
    let at = highlighted(s)
        .and_then(|current| entries.iter().position(|entry| *entry == current))
        .unwrap_or(0);
    let len = isize::try_from(entries.len()).unwrap_or(isize::MAX);
    let at = isize::try_from(at).unwrap_or(0);
    let next = usize::try_from((at + step).rem_euclid(len)).unwrap_or(0);
    s.projects_ui.draft_picker_highlight = entries.get(next).cloned();
    s.projects_ui.draft_picker_highlight_query = s.projects_ui.draft_picker_query.text.clone();
}

/// Open the picker fresh: search cleared, no arrow
/// pick carried over.
pub fn open(s: &mut State) {
    s.projects_ui.draft_picker_open = true;
    s.projects_ui.draft_picker_query = rune::TextEdit::default();
    s.projects_ui.draft_picker_highlight = None;
    s.projects_ui.draft_picker_highlight_query.clear();
}

/// Close the picker only (v1 Escape): the draft and
/// its scope stay exactly as they were.
pub fn close(s: &mut State) {
    s.projects_ui.draft_picker_open = false;
}

/// Pick an entry: a project scopes the draft there,
/// Free chat opens the free draft, Add project is
/// the caller's folder panel (it needs the window
/// transaction), so it only closes here and reports
/// itself.
pub fn pick(s: &mut State, entry: &Entry) -> bool {
    close(s);
    match entry {
        Entry::Project(id) => {
            crate::enter_project_new_chat(s, Some(id.clone()));
            false
        }
        Entry::Free => {
            crate::enter_free_chat(s);
            false
        }
        Entry::Add => true,
    }
}

/// Parse a persisted `recentProjects` value: our
/// MRU-first array, or a key-to-stamp object read
/// newest first. Blanks, free chat and repeats
/// drop; the cap holds.
pub fn parse(value: &serde_json::Value) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    let mut push = |keys: &mut Vec<String>, key: &str| {
        let key = key.trim();
        if !key.is_empty() && key != FREE_CHAT_PROJECT_ID && !keys.iter().any(|kept| kept == key) {
            keys.push(key.to_owned());
        }
    };
    match value {
        serde_json::Value::Array(items) => {
            for key in items.iter().filter_map(serde_json::Value::as_str) {
                push(&mut keys, key);
            }
        }
        serde_json::Value::Object(map) => {
            let mut stamped: Vec<(&String, i64)> = map
                .iter()
                .map(|(key, stamp)| (key, stamp.as_i64().unwrap_or_default()))
                .collect();
            stamped.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
            for (key, _) in stamped {
                push(&mut keys, key);
            }
        }
        _ => {}
    }
    keys.truncate(CAP);
    keys
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Thread;

    fn project(id: &str, name: &str, path: &str) -> Project {
        Project {
            id: id.to_owned(),
            name: name.to_owned(),
            path: path.to_owned(),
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
        }
    }

    fn thread(created_at: &str) -> Thread {
        let mut th = Thread::from(&crate::thread("t", crate::Status::Idle));
        th.created_at = created_at.to_owned();
        th
    }

    #[test]
    fn record_moves_to_front_caps_and_excludes_free() {
        let mut ui = Ui::default();
        record(&mut ui, "project:a");
        record(&mut ui, "project:b");
        record(&mut ui, "project:a");
        record(&mut ui, FREE_CHAT_PROJECT_ID);
        record(&mut ui, "  ");
        assert_eq!(ui.recent_projects, ["project:a", "project:b"]);
        for i in 0..150 {
            record(&mut ui, &format!("project:p{i}"));
        }
        assert_eq!(ui.recent_projects.len(), CAP);
        assert_eq!(ui.recent_projects[0], "project:p149");
    }

    #[test]
    fn order_is_recent_then_newest_thread_then_name() {
        let mut alpha = project("a", "alpha", "/work/alpha");
        alpha.threads = vec![thread("2027-01-01T00:00:00Z")];
        let mut beta = project("b", "beta", "/work/beta");
        beta.threads = vec![thread("2027-01-02T00:00:00Z")];
        // A delegation/subagent child newer than both
        // never wins the fallback for gamma.
        let mut gamma = project("g", "gamma", "/work/gamma");
        let mut child = thread("2027-01-03T00:00:00Z");
        child.delegation = true;
        let mut sub = thread("2027-01-04T00:00:00Z");
        sub.subagent = true;
        gamma.threads = vec![child, sub];
        let free = project(FREE_CHAT_PROJECT_ID, "Chats", "");
        let projects = vec![alpha, beta, gamma, free];
        let ids = |recent: &[String]| {
            ordered(&projects, recent)
                .iter()
                .map(|p| p.id.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&[]), ["b", "a", "g"], "newest thread, then name");
        assert_eq!(
            ids(&["project:g".into(), "project:a".into()]),
            ["g", "a", "b"],
            "recent first in recency order"
        );
    }

    #[test]
    fn same_name_hints_use_parent_then_machine() {
        let one = project("1", "api", "/work/acme/api");
        let two = project("2", "api", "/work/globex/api");
        let solo = project("3", "web", "/work/acme/web");
        let listed = vec![&one, &two, &solo];
        assert_eq!(hint(&one, &listed, &[]).as_deref(), Some("acme"));
        assert_eq!(hint(&two, &listed, &[]).as_deref(), Some("globex"));
        assert_eq!(hint(&solo, &listed, &[]), None, "unique name, no hint");
        // Same parent folder: the machine tells them apart.
        let mut here = project("4", "api", "/work/acme/api");
        here.checkout_machines = Some(vec!["m1".into()]);
        let mut there = project("5", "api", "/elsewhere/acme/api");
        there.checkout_machines = Some(vec!["m2".into()]);
        let listed = vec![&here, &there];
        let machines = [("m1", "laptop", true), ("m2", "studio", false)];
        assert_eq!(
            hint(&here, &listed, &machines).as_deref(),
            Some("acme \u{b7} laptop")
        );
        assert_eq!(
            hint(&there, &listed, &machines).as_deref(),
            Some("acme \u{b7} studio")
        );
        // Windows separators read the same.
        assert_eq!(parent_folder(r"C:\work\acme\api"), "acme");
    }

    #[test]
    fn parse_reads_array_and_stamped_object() {
        let value = serde_json::json!(["project:b", "", "project:b", FREE_CHAT_PROJECT_ID]);
        assert_eq!(parse(&value), ["project:b"]);
        let value = serde_json::json!({"project:a": 10, "project:b": 20});
        assert_eq!(parse(&value), ["project:b", "project:a"]);
        assert!(parse(&serde_json::json!("junk")).is_empty());
    }
}
