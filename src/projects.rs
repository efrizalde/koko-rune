//! R3 projects: sidebar org controls + create/search.
//! v1 record: docs/projects-r3.md (b482d8f `sidebar/rows.tsx`
//! SectionLabel/AddProjectButton, `sidebar/model.ts` filter,
//! `sidebar/activity.ts` sections, `groups/add.ts` create).
//! Create appends an optimistic card and queues the
//! `projects.add { path, name }` request; the daemon client
//! delivers it and [`settle_add`] adopts the daemon id or
//! removes the card naming the failure. Group creates stay
//! recorded only: v1 needs `projects.scan_repos` members
//! from the repo checklist, not ported yet. Menus, the
//! create dialog, and the search palette live in `overlay`.

mod overlay;

pub use overlay::overlay;
pub(crate) use overlay::{FOLDER_FILLED, FOLDERS_FILLED};

use rune::{Color, El, TextEdit, col, el, icon, row};

use crate::{MARK, State, Status, Tokens, label};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Menu {
    #[default]
    None,
    View,
    Filter,
    Add,
}

/// Daemon-shaped create request (`projects.add` params).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddRequest {
    pub path: String,
    pub name: String,
    pub group: bool,
}

#[derive(Debug, Default)]
pub struct Create {
    pub group: bool,
    pub path: TextEdit,
    pub name: TextEdit,
}

#[derive(Debug, Default)]
pub struct Ui {
    pub view: View,
    pub filter: Filter,
    pub hide_empty: bool,
    pub menu: Menu,
    pub search_open: bool,
    pub query: TextEdit,
    pub create: Option<Create>,
    /// Queued `projects.add` requests; poll drains the
    /// repository ones to the daemon client when one exists
    /// (group ones stay recorded, checklist owed).
    pub pending_adds: Vec<AddRequest>,
    /// Last failed add, painted under the section header
    /// until the next create attempt.
    pub add_error: Option<String>,
}

impl Ui {
    pub fn filtering(&self) -> bool {
        self.filter != Filter::All
    }

    /// Header summary while filtering (v1 `filterSummary`).
    pub fn summary(&self) -> Option<&'static str> {
        match self.filter {
            Filter::All => None,
            Filter::Pinned => Some("Pinned"),
            Filter::Working => Some("Working"),
        }
    }
}

/// v1 filter semantics over local statuses: Pinned keeps
/// pinned threads; Working keeps running ones.
pub fn thread_visible(status: Status, filter: Filter) -> bool {
    match filter {
        Filter::All => true,
        Filter::Pinned => status == Status::Pinned,
        Filter::Working => status == Status::Running,
    }
}

/// A project card paints when it has a visible thread, or
/// (unfiltered, hide-empty off) even when empty. The Archived
/// row keeps Alpha visible under filters it matches nothing in
/// only when unfiltered — v1 hides filtered-out groups.
pub fn project_visible(p: &crate::Project, ui: &Ui) -> bool {
    let any = p
        .threads
        .iter()
        .any(|th| thread_visible(th.status, ui.filter));
    if any {
        return true;
    }
    !ui.filtering() && !ui.hide_empty && p.threads.is_empty()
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

/// Commits the create dialog: appends the empty project card
/// and records the daemon-shaped request. Empty path is a
/// no-op (the Add button paints disabled in that state).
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
    s.projects.push(crate::Project {
        // Optimistic card; settle_add adopts the daemon id.
        id: String::new(),
        name: name.clone(),
        threads: Vec::new(),
        archived: false,
        collapsed: false,
        group,
    });
    s.projects_ui
        .pending_adds
        .push(AddRequest { path, name, group });
    s.projects_ui.create = None;
    s.projects_ui.view = View::Projects;
    s.projects_ui.hide_empty = false;
}

/// Folds a settled `projects.add`: success adopts the
/// daemon id into the optimistic card (the lists refresh
/// then owns it); failure removes that card and names the
/// error — a project the daemon refused never lingers as
/// if added.
pub fn settle_add(s: &mut State, request: &AddRequest, result: Result<String, String>) {
    match result {
        Ok(id) => {
            if let Some(p) = s
                .projects
                .iter_mut()
                .find(|p| p.id.is_empty() && p.name == request.name && p.group == request.group)
            {
                p.id = id;
            }
            s.projects_ui.add_error = None;
        }
        Err(reason) => {
            s.projects.retain(|p| {
                !(p.id.is_empty() && p.name == request.name && p.group == request.group)
            });
            s.projects_ui.add_error = Some(format!("Add project failed: {reason}"));
        }
    }
}

/// Activity row: 46px two-line form, title over project name
/// (audit §2.6; settle/reopen affordance not yet wired).
fn activity_row(idx: usize, th: &crate::Thread, project: &str, s: &State, t: Tokens) -> El {
    let selected = idx == s.selected && !s.new_chat;
    row()
        .key(format!("thread-{idx}"))
        .role("button")
        .label(th.title.clone())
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
        .hover(t.wash(0.037))
        .press_fill(t.wash(0.06))
        .on_press(move |s: &mut State| s.select_thread(idx))
        .child(
            el().size(16.0, 16.0)
                .center()
                .child(icon(&MARK, 13.0).color(crate::CLAUDE)),
        )
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(1.0)
                .child(
                    label(
                        &th.title,
                        14.0,
                        400.0,
                        if selected { t.text } else { t.dim(0.95) },
                    )
                    .truncate(),
                )
                .child(label(project, 12.0, 400.0, t.dim(0.52)).truncate()),
        )
}

/// Activity grouping: Pinned / Active / Working / Settled,
/// section headers with counts (v1 `activityRows`; Snoozed
/// needs daemon snooze state, owed).
pub fn activity_list<'a>(s: &'a State, t: Tokens) -> El {
    let mut list = col().key("activity-list").w_full().px(6.0);
    let mut idx = 0;
    let mut pinned: Vec<(usize, &crate::Thread, &str)> = Vec::new();
    let mut active: Vec<(usize, &crate::Thread, &str)> = Vec::new();
    let mut working: Vec<(usize, &crate::Thread, &str)> = Vec::new();
    let mut settled: Vec<(usize, &crate::Thread, &str)> = Vec::new();
    // v1 activity sections: Pinned / Active / Working /
    // Settled (Snoozed needs daemon snooze state, owed).
    let mut push = |idx: usize, th: &'a crate::Thread, project: &'a str| {
        if th.settled {
            settled.push((idx, th, project));
        } else if th.status == Status::Running {
            working.push((idx, th, project));
        } else if th.status == Status::Pinned {
            pinned.push((idx, th, project));
        } else {
            active.push((idx, th, project));
        }
    };
    for p in &s.projects {
        for th in &p.threads {
            if thread_visible(th.status, s.projects_ui.filter) {
                push(idx, th, &p.name);
            }
            idx += 1;
        }
    }
    for th in &s.recents {
        if thread_visible(th.status, s.projects_ui.filter) {
            push(idx, th, "Free chat");
        }
        idx += 1;
    }
    for (key, name, rows) in [
        ("activity-pinned", "Pinned", pinned),
        ("activity-active", "Active", active),
        ("activity-working", "Working", working),
        ("activity-settled", "Settled", settled),
    ] {
        if rows.is_empty() {
            continue;
        }
        list = list.child(
            row()
                .key(key.to_owned())
                .h(28.0)
                .mt(6.0)
                .items_center()
                .gap(6.0)
                .pl(10.0)
                .pr(8.0)
                .child(label(name, 14.0, 400.0, t.dim(0.52)))
                .child(label(&rows.len().to_string(), 12.0, 400.0, t.dim(0.45))),
        );
        for (at, th, project) in rows {
            list = list
                .child(activity_row(at, th, project, s, t))
                .child(el().h(2.0).key(format!("activity-gap-{at}")));
        }
    }
    if let Some(empty) = empty_message(s, t) {
        list = list.child(empty);
    }
    list.child(el().h(6.0).key("activity-end"))
}

type EmptyAction = Option<(&'static str, fn(&mut State))>;

/// v1 MessageRow empty states under the Projects header.
pub fn empty_message(s: &State, t: Tokens) -> Option<El> {
    let ui = &s.projects_ui;
    let any_visible = s.projects.iter().any(|p| project_visible(p, ui));
    if any_visible {
        return None;
    }
    let (text, action): (&str, EmptyAction) = if ui.filtering() {
        (
            match ui.filter {
                Filter::Pinned => "No pinned threads",
                Filter::Working => "No threads are working",
                Filter::All => "No threads",
            },
            Some((
                "Show all threads",
                (|s: &mut State| s.projects_ui.filter = Filter::All) as fn(&mut State),
            )),
        )
    } else if ui.hide_empty && !s.projects.is_empty() {
        (
            "All projects are empty",
            Some((
                "Show empty projects",
                (|s: &mut State| s.projects_ui.hide_empty = false) as fn(&mut State),
            )),
        )
    } else {
        ("No projects yet", None)
    };
    let mut row_ = row()
        .key("projects-empty")
        .items_center()
        .gap(6.0)
        .px(14.0)
        .py(8.0)
        .child(label(text, 14.0, 400.0, t.dim(0.6)));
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
    Some(row_)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_name_takes_folder_basename() {
        assert_eq!(derive_name("/home/grope/koko-rune"), "koko-rune");
        assert_eq!(derive_name("/home/grope/koko-rune/"), "koko-rune");
        assert_eq!(derive_name(r"C:\dev\koko"), "koko");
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
            threads: Vec::new(),
            archived: false,
            collapsed: false,
            group: false,
        });
        let empty = s.projects.last().expect("pushed");
        assert!(project_visible(empty, &s.projects_ui));
        s.projects_ui.hide_empty = true;
        assert!(!project_visible(empty, &s.projects_ui));
    }

    #[test]
    fn submit_create_appends_and_records_daemon_shape() {
        let mut s = State::default();
        s.projects_ui.create = Some(Create {
            group: true,
            path: TextEdit::new("/home/grope/repos/"),
            name: TextEdit::default(),
        });
        submit_create(&mut s);
        assert_eq!(s.projects.len(), 4);
        assert_eq!(s.projects[3].name, "repos");
        assert!(s.projects[3].group);
        assert_eq!(
            s.projects_ui.pending_adds,
            vec![AddRequest {
                path: "/home/grope/repos/".to_owned(),
                name: "repos".to_owned(),
                group: true,
            }]
        );
        assert!(s.projects_ui.create.is_none());
        // Settle success adopts the daemon id.
        let req = s.projects_ui.pending_adds[0].clone();
        settle_add(&mut s, &req, Ok("p-repos".to_owned()));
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
}
