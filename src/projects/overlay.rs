//! R3 projects overlays: view/filter/add menus, create
//! dialog, search palette (v1 `nav/overlay.tsx` MenuItem
//! geometry, docs/projects-r3.md).

use rune::{Color, El, Icon, ScrollSpec, TextEdit, col, el, icon, row, text, text_input};

use super::recent::{self, Entry};
use super::{
    Candidate, CloneCall, CloneStatus, Create, Filter, Menu, Sheet, View, all_tags,
    clone_card_action, clone_status_line, derive_name, folder_panel_failed,
    looks_like_repository_address, picked_group_folder, picked_repository_folders, provider_label,
    roots_supported, selection_helper, submit_clone, submit_create, submit_folders_review,
    submit_new_project, submit_sheet, thread_agents, toggle_candidate,
};
use crate::{CHECK, MARK, SEARCH, State, Tokens, font, glyph, label};

static BRANCH: Icon = glyph(
    "branch",
    r#"<circle cx="6" cy="6" r="2.5" fill="none" stroke="currentColor" stroke-width="1.8"/><circle cx="6" cy="18" r="2.5" fill="none" stroke="currentColor" stroke-width="1.8"/><circle cx="18" cy="8" r="2.5" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M6 8.5v7M18 10.5c0 4-5 3.5-8.5 5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
);

/// v1 kit accent (recorded in dock.rs): checkbox fill.
fn accent(t: Tokens) -> Color {
    t.accent()
}

static ACTIVITY: Icon = glyph(
    "activity",
    r#"<path d="M3 12h4l2.5-6 4 12L16 12h5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
pub static TAG: Icon = glyph(
    "tag",
    r#"<path d="M3 12V4a1 1 0 0 1 1-1h8l9 9-9 9-9-9Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/><circle cx="7.5" cy="7.5" r="1.6" fill="currentColor"/>"#,
);
pub static FOLDERS: Icon = glyph(
    "folders",
    r##"<path d="M8 5a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-2" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/><path d="M3 9a2 2 0 0 1 2-2h4l2 2.5h4a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" fill="currentColor" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/>"##,
);
/// v1 Line set (62b5248): folder-01, folders (folder +
/// check), folder-add, stroke 1.75.
pub static FOLDER_FILLED: Icon = glyph(
    "folder-filled",
    r##"<path d="M3 7 A2 2 0 0 1 5 5 H9 L11 7 H19 A2 2 0 0 1 21 9 V18 A2 2 0 0 1 19 20 H5 A2 2 0 0 1 3 18 Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"##,
);
pub static FOLDERS_FILLED: Icon = glyph(
    "folders-filled",
    r##"<path d="M3 7 A2 2 0 0 1 5 5 H9 L11 7 H19 A2 2 0 0 1 21 9 V18 A2 2 0 0 1 19 20 H5 A2 2 0 0 1 3 18 Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M8.5 13.5 L11 16 L15.5 11" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"##,
);

/// v1 folder-add: folder outline with a circled plus
/// overlapping its bottom-right corner (2f5f43a ref),
/// not a centred plus inside the folder.
pub static FOLDER_PLUS: Icon = glyph(
    "folder-plus",
    r##"<path d="M3 7 A2 2 0 0 1 5 5 H9 L11 7 H19 A2 2 0 0 1 21 9 V13" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M12.5 20 H5 A2 2 0 0 1 3 18 V7" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><circle cx="17" cy="17" r="4.5" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M17 14.8 V19.2 M14.8 17 H19.2" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"##,
);

fn menu_panel(key: &str, w: f32, t: Tokens) -> El {
    // v1 composer/Menu.tsx popoverStyle: radius 10.4
    // (0.65rem), border t.border, surfaceShadow (light
    // y4 blur18 spread-6 rgba(13,13,13,.07); dark y6
    // blur24 spread-10 rgba(0,0,0,.30); Rune shadow has
    // no spread, alpha carries it).
    col()
        .key(key.to_owned())
        .w(w)
        .padding(4.0)
        .radius(10.4)
        .fill(t.popover)
        .border(1.0, t.wash(0.07))
        .shadow(
            if t.dark { 6.0 } else { 4.0 },
            if t.dark { 24.0 } else { 18.0 },
            Color::BLACK.alpha(if t.dark { 0.24 } else { 0.07 }),
        )
}

/// v1 MenuItem: 26px, radius 8, icon 16, 12px check trailing.
fn menu_item(
    key: &str,
    glyph: Option<&'static Icon>,
    name: &str,
    checked: Option<bool>,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let mut row_ = row()
        .key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .h(26.0)
        .items_center()
        .gap(8.0)
        .px(8.0)
        .radius(8.0)
        .hover(t.wash(0.05))
        .press_fill(t.wash(0.08))
        .on_press(on_press);
    if let Some(g) = glyph {
        row_ = row_.child(icon(g, 16.0).color(t.dim(0.8)));
    }
    row_ = row_.child(
        label(name, 14.0, 400.0, t.text)
            .grow(1.0)
            .shrink()
            .truncate(),
    );
    if let Some(on) = checked {
        row_ = row_.child(if on {
            icon(&CHECK, 12.0).color(t.text)
        } else {
            el().size(12.0, 12.0)
        });
    }
    row_
}

fn separator(t: Tokens) -> El {
    el().h(1.0).mx(8.0).my(4.0).fill(t.wash(0.09))
}

/// v1 `MenuLabel` (`nav/overlay.tsx` fa16153): 12/16,
/// muted 0.45, padding 6/8/6.
fn menu_label(name: &str, t: Tokens) -> El {
    label(name, 12.0, 400.0, t.muted(0.45))
        .font(font(12.0, 400.0).lh(16.0))
        .px(8.0)
        .pt(6.0)
        .pb(6.0)
}

fn view_menu(s: &State, t: Tokens, dy: f32) -> El {
    menu_panel("projects-view-menu", 164.0, t)
        .child(menu_item(
            "view-projects",
            Some(&FOLDERS),
            "Projects",
            Some(s.projects_ui.view == View::Projects),
            t,
            |s: &mut State| {
                s.projects_ui.view = View::Projects;
                // v1 rememberedActivitySections: the
                // Settled fold is not remembered.
                s.projects_ui.activity_settled_open = false;
                s.projects_ui.menu = Menu::None;
            },
        ))
        .child(menu_item(
            "view-activity",
            Some(&ACTIVITY),
            "Activity",
            Some(s.projects_ui.view == View::Activity),
            t,
            |s: &mut State| {
                s.projects_ui.view = View::Activity;
                s.projects_ui.menu = Menu::None;
            },
        ))
        .absolute(66.0, 201.0 + dy)
}

fn filter_menu(s: &State, t: Tokens, dy: f32) -> El {
    let ui = &s.projects_ui;
    let mut menu = menu_panel("projects-filter-menu", 192.0, t).child(menu_label("Show", t));
    for (key, name, filter) in [
        ("filter-all", "All threads", Filter::All),
        ("filter-pinned", "Pinned", Filter::Pinned),
        ("filter-working", "Working", Filter::Working),
    ] {
        menu = menu.child(menu_item(
            key,
            None,
            name,
            Some(ui.filter == filter),
            t,
            move |s: &mut State| {
                s.projects_ui.filter = filter;
                s.projects_ui.menu = Menu::None;
            },
        ));
    }
    if ui.view == View::Projects {
        menu = menu
            .child(separator(t))
            .child(menu_item(
                "filter-hide-empty",
                None,
                "Hide empty projects",
                Some(ui.hide_empty),
                t,
                |s: &mut State| {
                    s.projects_ui.hide_empty = !s.projects_ui.hide_empty;
                },
            ))
            // v1 `filter-group-by-worktree` checkbox
            // (a29d4c6 #267), beside hide-empty; picking
            // keeps the menu open like its neighbour.
            .child(menu_item(
                "filter-group-by-worktree",
                None,
                "Group by worktree",
                Some(ui.group_by_worktree),
                t,
                |s: &mut State| {
                    s.projects_ui.group_by_worktree = !s.projects_ui.group_by_worktree;
                },
            ));
    }
    // v1 Agent/Tag dimensions (`rows.tsx` SectionLabel):
    // Agent lists only past one kind, Tag only with tags
    // in use. They are plain MenuItems, so picking one
    // closes the menu (only the checkbox rows above
    // keep it open, v1 `MenuCheckboxItem`).
    let threads = || {
        s.projects
            .iter()
            .flat_map(|p| p.threads.iter())
            .chain(s.recents.iter())
    };
    let agents = thread_agents(
        threads().map(|th| th.provider_kind.as_str()),
        ui.agent.as_deref(),
    );
    if agents.len() > 1 {
        menu = menu.child(separator(t)).child(menu_label("Agent", t));
        menu = menu.child(menu_item(
            "filter-agent-all",
            None,
            "All agents",
            Some(ui.agent.is_none()),
            t,
            |s: &mut State| {
                s.projects_ui.agent = None;
                s.projects_ui.menu = Menu::None;
            },
        ));
        for kind in agents {
            let checked = ui.agent.as_deref() == Some(kind.as_str());
            let name = provider_label(&kind).to_owned();
            menu = menu.child(menu_item(
                &format!("filter-agent-{kind}"),
                None,
                &name,
                Some(checked),
                t,
                move |s: &mut State| {
                    s.projects_ui.agent = Some(kind.clone());
                    s.projects_ui.menu = Menu::None;
                },
            ));
        }
    }
    let tags = all_tags(threads().flat_map(|th| th.tags.iter().map(String::as_str)));
    if !tags.is_empty() {
        menu = menu.child(separator(t)).child(menu_label("Tag", t));
        menu = menu.child(menu_item(
            "filter-tag-all",
            None,
            "All tags",
            Some(ui.tag.is_none()),
            t,
            |s: &mut State| {
                s.projects_ui.tag = None;
                s.projects_ui.menu = Menu::None;
            },
        ));
        for tag in tags {
            let checked = ui.tag.as_deref() == Some(tag.as_str());
            let name = tag.clone();
            menu = menu.child(menu_item(
                &format!("filter-tag-{tag}"),
                Some(&TAG),
                &name,
                Some(checked),
                t,
                move |s: &mut State| {
                    s.projects_ui.tag = Some(tag.clone());
                    s.projects_ui.menu = Menu::None;
                },
            ));
        }
    }
    if ui.dimensions() {
        menu = menu.child(separator(t)).child(menu_item(
            "filter-clear",
            None,
            "Clear filters",
            None,
            t,
            |s: &mut State| {
                s.projects_ui.clear_filters();
                s.projects_ui.menu = Menu::None;
            },
        ));
    }
    menu.absolute(84.0, 201.0 + dy)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Repository,
    Group,
}

/// System folder panel (v1 `pickFolderDialog` /
/// `pickFoldersDialog`): Repository allows several folders
/// at once (6b5042c NewProject), Group picks the parent.
/// Cancel changes nothing; a panel that cannot show falls
/// back to the typed-path dialog, failure named.
pub(crate) fn pick_folders(s: &mut State, tx: &mut rune::Tx, kind: Kind) {
    s.projects_ui.menu = Menu::None;
    let options = rune::FileDialogOptions {
        title: match kind {
            Kind::Repository => "Add project".into(),
            Kind::Group => "Add group of repositories".into(),
        },
        confirm_label: Some("Choose".into()),
        ..Default::default()
    };
    match kind {
        Kind::Repository => tx.open_folders(options, |s: &mut State, result, _| match result {
            Ok(Some(paths)) => picked_repository_folders(
                s,
                paths
                    .iter()
                    .map(|path| path.to_string_lossy().into_owned())
                    .collect(),
            ),
            Ok(None) => {}
            Err(err) => folder_panel_failed(s, Create::default(), &err.to_string()),
        }),
        Kind::Group => tx.open_folder(options, |s: &mut State, result, _| match result {
            Ok(Some(path)) => picked_group_folder(s, path.to_string_lossy().into_owned()),
            Ok(None) => {}
            Err(err) => folder_panel_failed(
                s,
                Create {
                    group: true,
                    ..Create::default()
                },
                &err.to_string(),
            ),
        }),
    }
}

/// Described add-menu row (v1 GROUP_COPY, icon on first line).
fn add_item(
    key: &str,
    glyph: &'static Icon,
    name: &str,
    desc: &str,
    t: Tokens,
    press: impl Fn(&mut State, &mut rune::Tx) + 'static,
) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .min_h(26.0)
        .items_start()
        .gap(8.0)
        .px(8.0)
        .pt(5.0)
        .pb(6.0)
        .radius(8.0)
        .hover(t.wash(0.05))
        .press_fill(t.wash(0.08))
        .on_press(press)
        // v1 MenuItem described (fa16153 nav/overlay.tsx):
        // icon 16 ink 0.8 mt2, label 14/20, desc 12/16
        // muted 0.72, column gap 1.
        .child(icon(glyph, 16.0).color(t.dim(0.8)).mt(2.0))
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(1.0)
                .child(
                    label(name, 14.0, 400.0, t.text)
                        .font(font(14.0, 400.0).lh(20.0))
                        .truncate(),
                )
                .child(
                    label(&super::menu_description(desc), 12.0, 400.0, t.muted(0.72))
                        .font(font(12.0, 400.0).lh(16.0))
                        .wrap(),
                ),
        )
}

fn add_menu(s: &State, t: Tokens, dy: f32) -> El {
    // v1 panelStyle padding 4 on every side.
    let mut menu = menu_panel("projects-add-menu", 288.0, t)
        .child(add_item(
            "add-repository",
            &FOLDER_FILLED,
            "Repository\u{2026}",
            "One folder, usually one git repository.",
            t,
            |s: &mut State, tx: &mut rune::Tx| pick_folders(s, tx, Kind::Repository),
        ))
        .child(add_item(
            "add-group",
            &FOLDERS_FILLED,
            "Group of repositories\u{2026}",
            "A parent folder with several git repositories inside. Agents see all of them.",
            t,
            |s: &mut State, tx: &mut rune::Tx| pick_folders(s, tx, Kind::Group),
        ));
    // v1 AddProjectButton: the clone row paints only when
    // the daemon answers `projects.clone.*`.
    if super::clone_supported(s) {
        menu = menu.child(add_item(
            "add-clone",
            &BRANCH,
            "Clone from address\u{2026}",
            "Copy a repository onto this machine as a new project",
            t,
            |s: &mut State, _tx: &mut rune::Tx| super::open_clone(s),
        ));
    }
    menu.absolute(276.0, 199.0 + dy)
}

fn field(
    key: &str,
    caption: &str,
    edit: &TextEdit,
    placeholder: &str,
    t: Tokens,
    pick: fn(&mut State) -> &mut TextEdit,
) -> El {
    col()
        .gap(6.0)
        .child(label(caption, 12.5, 500.0, t.dim(0.65)))
        .child(
            row()
                .key(key.to_owned())
                .h(34.0)
                .items_center()
                .px(10.0)
                .radius(8.0)
                .fill(t.popover_field)
                .border(1.0, t.wash(0.08))
                .child(
                    text_input(edit, font(14.0, 400.0))
                        .key(format!("{key}-input"))
                        .label(caption.to_owned())
                        .color(t.text)
                        .placeholder(placeholder.to_owned(), t.dim(0.4))
                        .on_edit(pick)
                        .grow(1.0)
                        .shrink(),
                ),
        )
}

fn create_dialog(s: &State, t: Tokens) -> El {
    let fallback = Create::default();
    let create = s.projects_ui.create.as_ref().unwrap_or(&fallback);
    let ready = !create.path.text.trim().is_empty();
    let derived = derive_name(create.path.text.trim());
    let name_hint = if derived.is_empty() {
        "Folder name".to_owned()
    } else {
        derived
    };
    let (title, desc) = if create.group {
        (
            "Add group of repositories",
            "A parent folder with several git repositories inside. Agents see all of them.",
        )
    } else {
        ("Add project", "One folder, usually one git repository.")
    };
    let panel = col()
        .key("create-project-dialog")
        .w(420.0)
        .padding(18.0)
        .gap(12.0)
        .radius(14.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(6.0, 32.0, Color::BLACK.alpha(0.18))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(
                    icon(if create.group { &FOLDERS } else { &FOLDER_PLUS }, 17.0)
                        .color(t.pack(0x00FE_C844)),
                )
                .child(label(title, 15.0, 600.0, t.text)),
        )
        .child(label(desc, 13.0, 400.0, t.dim(0.62)).wrap())
        .child(field(
            "create-path",
            "Folder path",
            &create.path,
            "/path/to/repository",
            t,
            |s: &mut State| {
                &mut s
                    .projects_ui
                    .create
                    .get_or_insert_with(Create::default)
                    .path
            },
        ))
        .child(field(
            "create-name",
            "Name",
            &create.name,
            &name_hint,
            t,
            |s: &mut State| {
                &mut s
                    .projects_ui
                    .create
                    .get_or_insert_with(Create::default)
                    .name
            },
        ))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(el().grow(1.0))
                .child(
                    row()
                        .key("create-cancel")
                        .role("button")
                        .label("Cancel")
                        .h(32.0)
                        .px(14.0)
                        .items_center()
                        .radius(8.0)
                        .hover(t.wash(0.05))
                        .on_press(|s: &mut State| s.projects_ui.create = None)
                        .child(label("Cancel", 14.0, 400.0, t.dim(0.85))),
                )
                .child(
                    row()
                        .key("create-submit")
                        .role("button")
                        .label(if create.group {
                            "Continue"
                        } else {
                            "Add project"
                        })
                        .h(32.0)
                        .px(14.0)
                        .items_center()
                        .radius(8.0)
                        .fill(if ready { t.text } else { t.wash(0.06) })
                        .hover(if ready { t.dim(0.85) } else { t.wash(0.06) })
                        .on_press(submit_create)
                        .child(label(
                            if create.group {
                                "Continue"
                            } else {
                                "Add project"
                            },
                            14.0,
                            500.0,
                            if ready { t.composer } else { t.dim(0.45) },
                        )),
                ),
        );
    col()
        .key("create-project-scrim")
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK.alpha(0.18))
        .child(panel)
        .absolute(0.0, 0.0)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Check {
    Off,
    On,
    Disabled,
}

/// v1 Checkbox: 16px, radius 5; off is a 1.5px ink ring,
/// on is the accent with an on-accent tick (dark on lime).
fn checkbox(check: Check, t: Tokens) -> El {
    let checked = check == Check::On;
    let ring = t.dim(if check == Check::Disabled { 0.18 } else { 0.35 });
    el().size(16.0, 16.0)
        .radius(5.0)
        .center()
        .fill(if checked {
            accent(t)
        } else {
            Color::TRANSPARENT
        })
        .border(1.5, if checked { Color::TRANSPARENT } else { ring })
        .child(if checked {
            icon(&CHECK, 11.0).color(t.on_accent())
        } else {
            el().size(11.0, 11.0)
        })
}

fn badge(text_: &str, t: Tokens) -> El {
    row()
        .h(18.0)
        .px(6.0)
        .items_center()
        .radius(5.0)
        .fill(t.wash(0.06))
        .child(label(text_, 11.0, 500.0, t.dim(0.62)).truncate())
}

/// One checklist row (v1 CandidateRow): whole row is the hit
/// area; submodules dimmed and not selectable.
fn candidate_row(candidate: &Candidate, check: Check, t: Tokens) -> El {
    let checked = check == Check::On;
    let selectable = candidate.selectable();
    let hint = if candidate.path == "." {
        Some("the group folder itself".to_owned())
    } else if candidate.path != candidate.name {
        Some(candidate.path.clone())
    } else {
        None
    };
    let path = candidate.path.clone();
    let mut row_ = row()
        .key(format!("group-candidate-{}", candidate.path))
        .role("checkbox")
        .label(candidate.name.clone())
        .a11y_selected(checked)
        .h(32.0)
        .items_center()
        .gap(10.0)
        .pl(8.0)
        .pr(10.0)
        .radius(8.0)
        .hover(if selectable {
            t.wash(0.04)
        } else {
            Color::TRANSPARENT
        })
        .on_press(move |s: &mut State| toggle_candidate(s, &path))
        .child(checkbox(check, t));
    if candidate.path == "." {
        row_ = row_.child(icon(&FOLDERS, 14.0).color(t.dim(0.55)));
    }
    row_ = row_.child(
        label(
            &candidate.name,
            13.0,
            500.0,
            if selectable { t.text } else { t.dim(0.45) },
        )
        .truncate(),
    );
    if let Some(hint) = hint {
        row_ = row_.child(
            text(hint)
                .font(font(11.5, 400.0).mono())
                .color(t.dim(0.45))
                .shrink()
                .truncate(),
        );
    }
    row_ = row_.child(el().grow(1.0));
    if candidate.added {
        row_ = row_.child(badge("Added", t));
    }
    if let Some(parent) = &candidate.submodule_of {
        row_ = row_.child(badge(&format!("Submodule of {parent}"), t));
    } else if let Some(branch) = &candidate.branch {
        row_ = row_.child(
            row()
                .items_center()
                .gap(4.0)
                .child(icon(&BRANCH, 12.0).color(t.dim(0.45)))
                .child(
                    text(branch.clone())
                        .font(if candidate.detached {
                            font(12.0, 400.0).mono()
                        } else {
                            font(12.0, 400.0)
                        })
                        .color(t.dim(0.45))
                        .truncate(),
                ),
        );
    }
    row_
}

fn sheet_field(caption: &str, body: El, t: Tokens) -> El {
    col()
        .gap(6.0)
        .child(label(caption, 12.0, 500.0, t.dim(0.62)).pl(2.0))
        .child(body)
}

/// The v1 "New group project" sheet (512 wide): group
/// folder, name, repository checklist, helper, buttons.
fn group_sheet(s: &State, t: Tokens) -> El {
    let Some(sheet) = &s.projects_ui.sheet else {
        return el();
    };
    let group = sheet
        .scan
        .as_ref()
        .map_or_else(|| derive_name(&sheet.path), |scan| scan.name.clone());
    let folder = sheet
        .scan
        .as_ref()
        .map_or_else(|| sheet.path.clone(), |scan| scan.path.clone());
    let existing = sheet
        .scan
        .as_ref()
        .and_then(|scan| scan.existing_project_id.clone());
    let can_add = sheet.can_add();

    let folder_field = row()
        .key("group-folder")
        .h(34.0)
        .items_center()
        .gap(8.0)
        .pl(10.0)
        .pr(4.0)
        .radius(8.0)
        .fill(t.popover_field)
        .border(1.0, t.wash(0.08))
        .child(icon(&FOLDERS, 14.0).color(t.dim(0.55)))
        .child(
            label(&folder, 13.0, 400.0, t.text)
                .grow(1.0)
                .shrink()
                .truncate(),
        )
        .child(
            row()
                .key("group-folder-change")
                .role("button")
                .label("Change\u{2026}")
                .h(26.0)
                .px(8.0)
                .items_center()
                .radius(7.0)
                .hover(t.wash(0.05))
                .on_press(|_s: &mut State, tx: &mut rune::Tx| {
                    // Change… re-picks with the system panel
                    // and rescans (v1 GroupProject); cancel
                    // keeps the sheet as it was.
                    let options = rune::FileDialogOptions {
                        title: "Add group of repositories".into(),
                        confirm_label: Some("Choose".into()),
                        ..Default::default()
                    };
                    tx.open_folder(options, |s: &mut State, result, _| match result {
                        Ok(Some(path)) => {
                            picked_group_folder(s, path.to_string_lossy().into_owned())
                        }
                        Ok(None) => {}
                        Err(err) => {
                            if let Some(sheet) = &mut s.projects_ui.sheet {
                                sheet.error = Some(format!("Folder picker failed: {err}"));
                            }
                        }
                    });
                })
                .child(label("Change\u{2026}", 13.0, 500.0, t.dim(0.85))),
        );
    let name_field = row()
        .key("group-name")
        .h(34.0)
        .items_center()
        .px(10.0)
        .radius(8.0)
        .fill(t.popover_field)
        .border(1.0, t.wash(0.08))
        .child(
            text_input(&sheet.name, font(14.0, 400.0))
                .key("group-name-input")
                .label("Name")
                .color(t.text)
                .placeholder("Folder name".to_owned(), t.dim(0.4))
                .on_edit(|s: &mut State| {
                    &mut s
                        .projects_ui
                        .sheet
                        .get_or_insert_with(|| Sheet {
                            path: String::new(),
                            name: TextEdit::default(),
                            scan: None,
                            selected: Vec::new(),
                            loading: false,
                            error: None,
                            busy: false,
                        })
                        .name
                })
                .grow(1.0)
                .shrink(),
        );

    // Checklist header + well (v1 ChecklistHeader/Checklist).
    let mut checklist = col().gap(8.0).child(
        row()
            .items_center()
            .px(2.0)
            .child(label("Repositories", 13.0, 500.0, t.dim(0.62)))
            .child(el().grow(1.0))
            .child(if sheet.loading {
                el()
            } else {
                label(
                    &format!(
                        "{} of {} selected",
                        sheet.selected.len(),
                        sheet.scan.as_ref().map_or(0, |scan| scan.candidates.len())
                    ),
                    12.0,
                    400.0,
                    t.dim(0.45),
                )
            }),
    );
    let well = col()
        .key("group-checklist")
        .gap(2.0)
        .padding(4.0)
        .radius(12.0)
        .border(1.0, t.wash(0.08))
        .fill(t.wash(0.015));
    let well = if sheet.loading {
        let mut well = well.key("group-checklist-loading");
        for (i, width) in [190.0, 135.0, 215.0].into_iter().enumerate() {
            well = well.child(
                row()
                    .key(format!("group-skeleton-{i}"))
                    .h(32.0)
                    .items_center()
                    .gap(10.0)
                    .pl(8.0)
                    .pr(10.0)
                    .child(checkbox(Check::Disabled, t))
                    .child(el().w(width).h(8.0).radius(4.0).fill(t.wash(0.07)))
                    .child(el().grow(1.0))
                    .child(el().w(44.0).h(8.0).radius(4.0).fill(t.wash(0.07))),
            );
        }
        well
    } else if sheet
        .scan
        .as_ref()
        .is_some_and(|scan| scan.candidates.is_empty())
    {
        well.key("group-checklist-empty")
            .items_center()
            .gap(4.0)
            .py(18.0)
            .px(24.0)
            .child(label(
                &format!("No git repositories in {group}"),
                13.0,
                500.0,
                t.text,
            ))
            .child(
                label(
                    "Koko looked two folders deep. Add a deeper folder, or pick another group folder.",
                    12.0,
                    400.0,
                    t.dim(0.62),
                )
                .wrap(),
            )
    } else {
        let mut rows = col().gap(2.0);
        if let Some(scan) = &sheet.scan {
            for candidate in &scan.candidates {
                let check = if !candidate.selectable() {
                    Check::Disabled
                } else if sheet.selected.contains(&candidate.path) {
                    Check::On
                } else {
                    Check::Off
                };
                rows = rows.child(candidate_row(candidate, check, t));
            }
        }
        well.child(rows.scroll(ScrollSpec::default()).max_h(336.0))
    };
    checklist = checklist.child(well);
    if sheet.loading {
        checklist = checklist.child(
            label(
                &format!("Looking for git repositories in {group}\u{2026}"),
                12.0,
                400.0,
                t.dim(0.45),
            )
            .pl(2.0),
        );
    }

    // Helper / existing / error + buttons (v1 sheet footer).
    let mut footer = col().gap(12.0);
    if let Some(existing_id) = existing {
        footer = footer.child(
            row()
                .items_center()
                .gap(4.0)
                .pl(2.0)
                .child(label(
                    &format!("{group} is already a project."),
                    12.0,
                    400.0,
                    t.dim(0.62),
                ))
                .child(
                    row()
                        .key("group-open-existing")
                        .role("button")
                        .label("Open it")
                        .h(26.0)
                        .px(8.0)
                        .items_center()
                        .radius(7.0)
                        .hover(t.wash(0.05))
                        .on_press(move |s: &mut State| {
                            s.projects_ui.sheet = None;
                            s.projects_ui.view = View::Projects;
                            if let Some(pi) = s.projects.iter().position(|p| p.id == existing_id) {
                                s.projects[pi].collapsed = false;
                                if !s.projects[pi].threads.is_empty() {
                                    s.selected =
                                        s.projects[..pi].iter().map(|p| p.threads.len()).sum();
                                    s.new_chat = false;
                                    s.request_open();
                                }
                            }
                        })
                        .child(label("Open it", 13.0, 500.0, t.text)),
                ),
        );
    } else if !sheet.loading {
        let helper = selection_helper(&sheet.selected);
        let invalid = super::selection_error(&sheet.selected).is_some();
        footer = footer.child(
            label(
                &helper,
                12.0,
                400.0,
                if invalid { t.dim(0.45) } else { t.dim(0.62) },
            )
            .pl(2.0)
            .wrap(),
        );
    }
    if let Some(error) = &sheet.error {
        footer = footer.child(label(error, 12.0, 400.0, t.red).pl(2.0).wrap());
    }
    footer = footer.child(
        row()
            .items_center()
            .gap(8.0)
            .child(el().grow(1.0))
            .child(
                row()
                    .key("group-cancel")
                    .role("button")
                    .label("Cancel")
                    .h(32.0)
                    .px(14.0)
                    .items_center()
                    .radius(8.0)
                    .border(1.0, t.wash(0.10))
                    .hover(t.wash(0.05))
                    .on_press(|s: &mut State| {
                        if !s.projects_ui.sheet.as_ref().is_some_and(|sh| sh.busy) {
                            s.projects_ui.sheet = None;
                        }
                    })
                    .child(label(
                        "Cancel",
                        14.0,
                        500.0,
                        if sheet.busy { t.dim(0.4) } else { t.text },
                    )),
            )
            .child(
                row()
                    .key("group-add")
                    .role("button")
                    .label("Add group")
                    .h(32.0)
                    .px(14.0)
                    .items_center()
                    .radius(8.0)
                    .fill(if can_add || sheet.busy {
                        t.text
                    } else {
                        t.wash(0.06)
                    })
                    .hover(if can_add {
                        t.dim(0.85)
                    } else if sheet.busy {
                        t.text
                    } else {
                        t.wash(0.06)
                    })
                    .on_press(submit_sheet)
                    .child(label(
                        if sheet.busy {
                            "Adding\u{2026}"
                        } else {
                            "Add group"
                        },
                        14.0,
                        500.0,
                        if can_add || sheet.busy {
                            t.composer
                        } else {
                            t.dim(0.45)
                        },
                    )),
            ),
    );

    let panel = col()
        .key("group-sheet")
        .w(512.0)
        .px(20.0)
        .pt(20.0)
        .pb(16.0)
        .gap(16.0)
        .radius(14.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(6.0, 32.0, Color::BLACK.alpha(0.18))
        .child(
            col()
                .gap(4.0)
                .child(label("New group project", 17.0, 600.0, t.text))
                .child(
                    label(
                        "Agents work in the group folder and can change any repository you select.",
                        13.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .wrap(),
                ),
        )
        .child(sheet_field("Group folder", folder_field, t))
        .child(sheet_field("Name", name_field, t))
        .child(checklist)
        .child(footer);
    col()
        .key("group-sheet-scrim")
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK.alpha(0.18))
        .child(panel)
        .absolute(0.0, 0.0)
}

fn sheet_scrim(key: &str, panel: El) -> El {
    col()
        .key(key.to_owned())
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK.alpha(0.18))
        .child(panel)
        .absolute(0.0, 0.0)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SheetButton {
    Primary,
    Secondary,
    PrimaryDisabled,
    SecondaryDisabled,
    /// Plain text action (clone-card Dismiss).
    Ghost,
}

fn sheet_button(
    key: &str,
    name: &str,
    kind: SheetButton,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let primary = matches!(kind, SheetButton::Primary | SheetButton::PrimaryDisabled);
    let enabled = matches!(kind, SheetButton::Primary | SheetButton::Secondary);
    row()
        .key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .h(32.0)
        .px(14.0)
        .items_center()
        .radius(8.0)
        .fill(if primary && enabled {
            t.text
        } else if primary {
            t.wash(0.06)
        } else {
            Color::TRANSPARENT
        })
        .border(
            1.0,
            if primary {
                Color::TRANSPARENT
            } else {
                t.wash(0.10)
            },
        )
        .hover(t.wash(0.05))
        .on_press(on_press)
        .child(label(
            name,
            14.0,
            500.0,
            if primary && enabled {
                t.composer
            } else if enabled {
                t.text
            } else {
                t.dim(0.45)
            },
        ))
}

/// v1 NewProject (512): "{n} folders picked. Choose the
/// main folder." radio rows, supported/unsupported helper,
/// Cancel / Create.
fn new_project_sheet(s: &State, t: Tokens) -> El {
    let Some(sheet) = &s.projects_ui.new_project else {
        return el();
    };
    let supported = roots_supported(s);
    let mut rows = col().gap(2.0);
    for path in &sheet.paths {
        let checked = *path == sheet.main;
        let pick = path.clone();
        rows = rows.child(
            row()
                .key(format!("new-project-main-{}", derive_name(path)))
                .role("radio")
                .label(derive_name(path))
                .a11y_selected(checked)
                .items_center()
                .gap(10.0)
                .px(8.0)
                .py(6.0)
                .radius(8.0)
                .hover(t.wash(0.04))
                .on_press(move |s: &mut State| {
                    if let Some(sheet) = &mut s.projects_ui.new_project
                        && !sheet.busy
                    {
                        sheet.main.clone_from(&pick);
                    }
                })
                .child(
                    el().size(16.0, 16.0)
                        .radius(8.0)
                        .center()
                        .border(1.5, t.dim(if checked { 0.9 } else { 0.35 }))
                        .child(if checked {
                            el().size(8.0, 8.0).radius(4.0).fill(t.text)
                        } else {
                            el().size(8.0, 8.0)
                        }),
                )
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .child(label(&derive_name(path), 14.0, 500.0, t.text).truncate())
                        .child(label(path, 12.0, 400.0, t.dim(0.5)).truncate()),
                ),
        );
    }
    let mut panel = col()
        .key("new-project-folders")
        .w(512.0)
        .px(20.0)
        .pt(20.0)
        .pb(16.0)
        .gap(12.0)
        .radius(14.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(6.0, 32.0, Color::BLACK.alpha(0.18))
        .child(
            col()
                .gap(4.0)
                .child(label("New project", 17.0, 600.0, t.text))
                .child(label(
                    &format!("{} folders picked. Choose the main folder.", sheet.paths.len()),
                    13.0,
                    400.0,
                    t.dim(0.62),
                )),
        )
        .child(rows)
        .child(
            label(
                if supported {
                    "The main folder names the project and is where chats start. The others join as extra folders, reviewed before saving."
                } else {
                    "Update Koko on this computer to add several folders at once. Cancel and pick one folder to add it now."
                },
                12.0,
                400.0,
                t.dim(0.45),
            )
            .wrap(),
        );
    if let Some(error) = &sheet.error {
        panel = panel.child(label(error, 12.0, 400.0, t.red).wrap());
    }
    panel = panel.child(
        row()
            .items_center()
            .gap(8.0)
            .child(el().grow(1.0))
            .child(sheet_button(
                "new-project-cancel",
                "Cancel",
                if sheet.busy {
                    SheetButton::SecondaryDisabled
                } else {
                    SheetButton::Secondary
                },
                t,
                |s: &mut State| {
                    if !s.projects_ui.new_project.as_ref().is_some_and(|sh| sh.busy) {
                        s.projects_ui.new_project = None;
                    }
                },
            ))
            .child(sheet_button(
                "new-project-create",
                "Create",
                if supported && !sheet.busy {
                    SheetButton::Primary
                } else {
                    SheetButton::PrimaryDisabled
                },
                t,
                submit_new_project,
            )),
    );
    sheet_scrim("new-project-scrim", panel)
}

/// v1 kit Button size="sm" for clone-card actions.
fn clone_button(
    key: String,
    name: &str,
    kind: SheetButton,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let primary = kind == SheetButton::Primary;
    row()
        .key(key)
        .role("button")
        .label(name.to_owned())
        .h(28.0)
        .px(10.0)
        .items_center()
        .radius(8.0)
        .fill(if primary { t.text } else { Color::TRANSPARENT })
        .border(
            1.0,
            if kind == SheetButton::Secondary {
                t.wash(0.10)
            } else {
                Color::TRANSPARENT
            },
        )
        .hover(t.wash(0.05))
        .on_press(on_press)
        .child(label(
            name,
            13.0,
            500.0,
            if primary { t.composer } else { t.text },
        ))
}

/// One mono clone field (v1 TextField mono): caption 12,
/// invalid address rings red while typed.
#[expect(clippy::too_many_arguments, reason = "v1 TextField mono field props")]
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1 invalid/submit field flags"
)]
fn clone_field(
    key: &str,
    caption: &str,
    edit: &TextEdit,
    placeholder: &str,
    invalid: bool,
    submit: bool,
    t: Tokens,
    pick: fn(&mut State) -> &mut TextEdit,
) -> El {
    let mut input = text_input(edit, font(13.0, 400.0).mono())
        .key(format!("{key}-input"))
        .label(caption.to_owned())
        .color(t.text)
        .placeholder(placeholder.to_owned(), t.dim(0.4))
        .on_edit(pick)
        .grow(1.0)
        .shrink();
    if submit {
        input = input.on_submit(|s: &mut State, _: &mut rune::Tx| submit_clone(s));
    }
    col()
        .gap(6.0)
        .child(label(caption, 12.0, 400.0, t.dim(0.62)))
        .child(
            row()
                .key(key.to_owned())
                .h(34.0)
                .items_center()
                .px(10.0)
                .radius(8.0)
                .fill(t.popover_field)
                .border(1.0, if invalid { t.red } else { t.wash(0.08) })
                .child(input),
        )
}

/// The v1 "Clone a repository" sheet (500 wide): address,
/// folder, shallow pick, one card per clone the daemon
/// holds, Close / Clone. Closing leaves a running clone
/// going; reopening shows it again.
fn clone_sheet(s: &State, t: Tokens) -> El {
    let Some(sheet) = &s.projects_ui.clone_sheet else {
        return el();
    };
    let valid = looks_like_repository_address(&sheet.url.text);
    let mut panel = col()
        .key("clone-project")
        .w(500.0)
        .px(20.0)
        .pt(20.0)
        .pb(16.0)
        .gap(14.0)
        .radius(14.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(6.0, 32.0, Color::BLACK.alpha(0.18))
        .child(label("Clone a repository", 17.0, 600.0, t.text))
        .child(clone_field(
            "clone-url",
            "Repository address",
            &sheet.url,
            "https://github.com/org/repo",
            !sheet.url.text.is_empty() && !valid,
            true,
            t,
            |s: &mut State| {
                &mut s
                    .projects_ui
                    .clone_sheet
                    .get_or_insert_with(Default::default)
                    .url
            },
        ))
        .child(
            col()
                .gap(6.0)
                .child(clone_field(
                    "clone-folder",
                    "Folder",
                    &sheet.folder,
                    "Beside your other projects",
                    false,
                    false,
                    t,
                    |s: &mut State| {
                        &mut s
                            .projects_ui
                            .clone_sheet
                            .get_or_insert_with(Default::default)
                            .folder
                    },
                ))
                .child(label(
                    "Leave empty to use a folder named after the repository.",
                    12.0,
                    400.0,
                    t.dim(0.45),
                )),
        )
        .child(
            row()
                .key("clone-shallow")
                .role("checkbox")
                .label("Only the latest commit")
                .a11y_selected(sheet.shallow)
                .items_start()
                .gap(8.0)
                .on_press(|s: &mut State| {
                    if let Some(sheet) = &mut s.projects_ui.clone_sheet {
                        sheet.shallow = !sheet.shallow;
                    }
                })
                .child(checkbox(
                    if sheet.shallow {
                        Check::On
                    } else {
                        Check::Off
                    },
                    t,
                ))
                .child(
                    col()
                        .gap(2.0)
                        .child(label("Only the latest commit", 13.0, 400.0, t.text))
                        .child(
                            label(
                                "Faster for a large repository. The full history can be fetched later with git.",
                                12.0,
                                400.0,
                                t.dim(0.45),
                            )
                            .wrap(),
                        ),
                ),
        );
    for clone in &sheet.clones {
        let id = clone.id.clone();
        let mut actions = row().items_center().gap(8.0).child(el().grow(1.0));
        match clone.status {
            CloneStatus::Cloning => {
                actions = actions.child(clone_button(
                    format!("clone-cancel-{id}"),
                    "Cancel clone",
                    SheetButton::Secondary,
                    t,
                    move |s: &mut State| {
                        clone_card_action(
                            s,
                            CloneCall::Cancel {
                                clone_id: id.clone(),
                            },
                        );
                    },
                ));
            }
            CloneStatus::Failed => {
                let dismiss_id = id.clone();
                actions = actions.child(clone_button(
                    format!("clone-dismiss-{id}"),
                    "Dismiss",
                    SheetButton::Ghost,
                    t,
                    move |s: &mut State| {
                        clone_card_action(
                            s,
                            CloneCall::Dismiss {
                                clone_id: dismiss_id.clone(),
                            },
                        );
                    },
                ));
                if !clone.shallow {
                    let shallow_id = id.clone();
                    actions = actions.child(clone_button(
                        format!("clone-shallow-{id}"),
                        "Shallow clone",
                        SheetButton::Secondary,
                        t,
                        move |s: &mut State| {
                            clone_card_action(
                                s,
                                CloneCall::Retry {
                                    clone_id: shallow_id.clone(),
                                    shallow: true,
                                },
                            );
                        },
                    ));
                }
                let shallow = clone.shallow;
                actions = actions.child(clone_button(
                    format!("clone-retry-{id}"),
                    "Try again",
                    SheetButton::Primary,
                    t,
                    move |s: &mut State| {
                        clone_card_action(
                            s,
                            CloneCall::Retry {
                                clone_id: id.clone(),
                                shallow,
                            },
                        );
                    },
                ));
            }
            CloneStatus::Done => {
                actions = actions.child(clone_button(
                    format!("clone-dismiss-{id}"),
                    "Dismiss",
                    SheetButton::Ghost,
                    t,
                    move |s: &mut State| {
                        clone_card_action(
                            s,
                            CloneCall::Dismiss {
                                clone_id: id.clone(),
                            },
                        );
                    },
                ));
            }
        }
        panel = panel.child(
            col()
                .key(format!("clone-{}", clone.id))
                .gap(6.0)
                .padding(10.0)
                .radius(8.0)
                .border(1.0, t.wash(0.10))
                .child(label(&clone.name, 13.0, 600.0, t.text).truncate())
                .child(
                    text(clone.path.clone())
                        .font(font(12.0, 400.0).mono())
                        .color(t.dim(0.45))
                        .truncate(),
                )
                .child(
                    label(
                        &clone_status_line(clone),
                        12.0,
                        400.0,
                        if clone.status == CloneStatus::Failed {
                            t.red
                        } else {
                            t.dim(0.62)
                        },
                    )
                    .wrap(),
                )
                .child(actions),
        );
    }
    if let Some(error) = &sheet.error {
        panel = panel.child(label(error, 12.0, 400.0, t.red).wrap());
    }
    panel = panel.child(
        row()
            .items_center()
            .gap(8.0)
            .child(el().grow(1.0))
            .child(sheet_button(
                "clone-close",
                "Close",
                SheetButton::Secondary,
                t,
                |s: &mut State| s.projects_ui.clone_sheet = None,
            ))
            .child(sheet_button(
                "clone-start",
                if sheet.busy {
                    "Starting\u{2026}"
                } else {
                    "Clone"
                },
                if valid && !sheet.busy {
                    SheetButton::Primary
                } else {
                    SheetButton::PrimaryDisabled
                },
                t,
                submit_clone,
            )),
    );
    sheet_scrim("clone-project-scrim", panel)
}

/// Folders review: main pinned first, extras removable,
/// Cancel drops the draft, Save applies (v1 Folders copy
/// for the bounded slice; full editor owed).
fn folders_review_sheet(s: &State, t: Tokens) -> El {
    let Some(review) = &s.projects_ui.folders_review else {
        return el();
    };
    let mut rows = col().gap(2.0).child(
        row()
            .key("folders-main")
            .items_center()
            .gap(10.0)
            .px(8.0)
            .py(6.0)
            .child(icon(&FOLDER_FILLED, 16.0).color(t.dim(0.55)))
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .child(label(&derive_name(&review.main_path), 14.0, 500.0, t.text).truncate())
                    .child(label(&review.main_path, 12.0, 400.0, t.dim(0.5)).truncate()),
            )
            .child(badge("Main", t)),
    );
    for (i, path) in review.extras.iter().enumerate() {
        rows = rows.child(
            row()
                .key(format!("folders-extra-{i}"))
                .items_center()
                .gap(10.0)
                .px(8.0)
                .py(6.0)
                .child(icon(&FOLDER_FILLED, 16.0).color(t.dim(0.55)))
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .child(label(&derive_name(path), 14.0, 500.0, t.text).truncate())
                        .child(label(path, 12.0, 400.0, t.dim(0.5)).truncate()),
                )
                .child(badge("Read-only", t))
                .child(
                    row()
                        .key(format!("folders-remove-{i}"))
                        .role("button")
                        .label(format!("Remove {}", derive_name(path)))
                        .h(26.0)
                        .px(8.0)
                        .items_center()
                        .radius(7.0)
                        .hover(t.wash(0.05))
                        .on_press(move |s: &mut State| {
                            if let Some(review) = &mut s.projects_ui.folders_review
                                && !review.busy
                                && i < review.extras.len()
                            {
                                review.extras.remove(i);
                            }
                        })
                        .child(label("Remove", 13.0, 500.0, t.dim(0.85))),
                ),
        );
    }
    let mut panel = col()
        .key("folders-review")
        .w(512.0)
        .px(20.0)
        .pt(20.0)
        .pb(16.0)
        .gap(12.0)
        .radius(14.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(6.0, 32.0, Color::BLACK.alpha(0.18))
        .child(
            col()
                .gap(4.0)
                .child(label("Folders", 17.0, 600.0, t.text))
                .child(
                    label(
                        "The main folder is where chats start. Extra folders join read-only; nothing is saved until Save.",
                        13.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .wrap(),
                ),
        )
        .child(rows);
    if let Some(error) = &review.error {
        panel = panel.child(label(error, 12.0, 400.0, t.red).wrap());
    }
    panel = panel.child(
        row()
            .items_center()
            .gap(8.0)
            .child(el().grow(1.0))
            .child(sheet_button(
                "folders-cancel",
                "Cancel",
                if review.busy {
                    SheetButton::SecondaryDisabled
                } else {
                    SheetButton::Secondary
                },
                t,
                |s: &mut State| {
                    if !s
                        .projects_ui
                        .folders_review
                        .as_ref()
                        .is_some_and(|r| r.busy)
                    {
                        s.projects_ui.folders_review = None;
                    }
                },
            ))
            .child(sheet_button(
                "folders-save",
                if review.busy {
                    "Saving\u{2026}"
                } else {
                    "Save"
                },
                if review.busy {
                    SheetButton::PrimaryDisabled
                } else {
                    SheetButton::Primary
                },
                t,
                submit_folders_review,
            )),
    );
    sheet_scrim("folders-review-scrim", panel)
}

/// Palette-style search: grouped Projects / Threads results.
fn search_palette(s: &State, t: Tokens) -> El {
    let query = s.projects_ui.query.text.trim().to_lowercase();
    let hits = |text: &str| query.is_empty() || text.to_lowercase().contains(&query);
    let mut panel = col()
        .key("projects-search")
        .w(560.0)
        .padding(6.0)
        .radius(14.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(6.0, 32.0, Color::BLACK.alpha(0.18))
        .child(
            row()
                .h(38.0)
                .items_center()
                .gap(8.0)
                .px(10.0)
                .child(icon(&SEARCH, 16.0).color(t.pack(0x00FA_CE63)))
                .child(
                    text_input(&s.projects_ui.query, font(15.0, 400.0))
                        .key("search-input")
                        .label("Search projects and threads")
                        .color(t.text)
                        .placeholder("Search projects and threads", t.dim(0.4))
                        .on_edit(|s: &mut State| &mut s.projects_ui.query)
                        .grow(1.0)
                        .shrink(),
                ),
        )
        .child(separator(t));
    // Search scopes like the sidebar it searches:
    // the active space and machine filter bound
    // both sections, so a pick never lands on a
    // row the sidebar is hiding.
    let projects: Vec<usize> = s
        .projects
        .iter()
        .enumerate()
        .filter(|(_, p)| hits(&p.name) && s.project_in_space(p) && s.project_on_machine(p))
        .map(|(i, _)| i)
        .collect();
    if !projects.is_empty() {
        panel = panel.child(
            label("Projects", 12.0, 500.0, t.dim(0.55))
                .px(8.0)
                .pt(4.0)
                .pb(2.0),
        );
        for pi in projects {
            let p = &s.projects[pi];
            let count = p.threads.len();
            panel = panel.child(
                row()
                    .key(format!("search-project-{pi}"))
                    .role("button")
                    .label(p.name.clone())
                    .h(30.0)
                    .items_center()
                    .gap(8.0)
                    .px(8.0)
                    .radius(8.0)
                    .hover(t.wash(0.05))
                    .on_press(move |s: &mut State| {
                        s.projects_ui.search_open = false;
                        s.projects_ui.view = View::Projects;
                        if let Some(p) = s.projects.get_mut(pi) {
                            p.collapsed = false;
                        }
                        let first: usize = s.projects[..pi].iter().map(|p| p.threads.len()).sum();
                        if s.projects.get(pi).is_some_and(|p| !p.threads.is_empty()) {
                            s.select_thread(first);
                        } else {
                            // An empty project has no row
                            // to open: start its scoped
                            // new chat (v1 header press
                            // on an inactive project).
                            crate::rest::new_thread_in_project(s, pi);
                        }
                    })
                    .child(
                        icon(
                            if p.group {
                                &FOLDERS_FILLED
                            } else {
                                &FOLDER_FILLED
                            },
                            16.0,
                        )
                        .color(t.pack(0x00FE_C844)),
                    )
                    .child(
                        label(&p.name, 14.0, 400.0, t.text)
                            .grow(1.0)
                            .shrink()
                            .truncate(),
                    )
                    .child(label(
                        &format!("{count} {}", if count == 1 { "thread" } else { "threads" }),
                        12.0,
                        400.0,
                        t.dim(0.5),
                    )),
            );
        }
    }
    // Flat thread index matches the sidebar selection model.
    let mut idx = 0;
    let mut thread_rows: Vec<El> = Vec::new();
    // Project threads, then free chats (Recents): a search
    // that cannot find a free chat is a fake surface.
    let groups: Vec<(&str, &[crate::Thread], bool, Option<usize>)> = s
        .projects
        .iter()
        .enumerate()
        .map(|(pi, p)| {
            (
                p.name.as_str(),
                p.threads.as_slice(),
                s.project_in_space(p) && s.project_on_machine(p),
                Some(pi),
            )
        })
        .chain(std::iter::once((
            "Free chat",
            s.recents.as_slice(),
            true,
            None,
        )))
        .collect();
    for (name, threads, in_scope, pi) in groups {
        for th in threads {
            if in_scope && s.thread_on_machine(th) && hits(&th.title) && thread_rows.len() < 6 {
                let at = idx;
                thread_rows.push(
                    row()
                        .key(format!("search-thread-{at}"))
                        .role("button")
                        .label(th.title.clone())
                        .h(30.0)
                        .items_center()
                        .gap(8.0)
                        .px(8.0)
                        .radius(8.0)
                        .hover(t.wash(0.05))
                        .on_press(move |s: &mut State| {
                            s.projects_ui.search_open = false;
                            // Reveal the picked row: a
                            // collapsed card would hide
                            // the selection it just made
                            // (v1 palette reveal opens
                            // the plan's folds).
                            if let Some(p) = pi.and_then(|pi| s.projects.get_mut(pi)) {
                                p.collapsed = false;
                            }
                            s.select_thread(at);
                        })
                        .child(icon(&MARK, 13.0).color(crate::CLAUDE))
                        .child(
                            label(&th.title, 14.0, 400.0, t.text)
                                .grow(1.0)
                                .shrink()
                                .truncate(),
                        )
                        .child(label(name, 12.0, 400.0, t.dim(0.5)).truncate()),
                );
            }
            idx += 1;
        }
    }
    if !thread_rows.is_empty() {
        panel = panel.child(
            label("Threads", 12.0, 500.0, t.dim(0.55))
                .px(8.0)
                .pt(6.0)
                .pb(2.0),
        );
        for row_ in thread_rows {
            panel = panel.child(row_);
        }
    }
    if panel_is_empty(s, &query) {
        panel = panel.child(
            label("No projects or threads match", 13.5, 400.0, t.dim(0.6))
                .px(8.0)
                .py(8.0),
        );
    }
    panel.absolute(360.0, 84.0)
}

fn panel_is_empty(s: &State, query: &str) -> bool {
    !query.is_empty()
        && !s.projects.iter().any(|p| {
            s.project_in_space(p)
                && s.project_on_machine(p)
                && (p.name.to_lowercase().contains(query)
                    || p.threads.iter().any(|th| {
                        s.thread_on_machine(th) && th.title.to_lowercase().contains(query)
                    }))
        })
        && !s
            .recents
            .iter()
            .any(|th| s.thread_on_machine(th) && th.title.to_lowercase().contains(query))
}

/// New-chat headline project picker (v1 draft
/// `projectPicker` at 2f5f43a): search field over
/// the projects in last-used order, Free chat and
/// Add project kept at the bottom. The highlighted
/// row is Enter's target; while a query is present
/// that is the first match. Anchored under the
/// centred headline, over the composer.
pub fn draft_picker(s: &State, t: Tokens) -> Option<El> {
    if !s.projects_ui.draft_picker_open || !s.new_chat {
        return None;
    }
    let machines = recent::machines_of(s);
    let matches = recent::matches(s, &machines);
    let highlighted = recent::highlighted(s);
    let mut list = col().key("draft-picker-projects").w_full();
    if matches.is_empty() {
        list = list.child(
            label("No projects match", 13.5, 400.0, t.dim(0.6))
                .key("draft-picker-no-match")
                .px(10.0)
                .py(6.0),
        );
    }
    for (project, hint) in &matches {
        let entry = Entry::Project(project.id.clone());
        let active = highlighted.as_ref() == Some(&entry);
        let current = s.draft_project.as_deref() == Some(project.id.as_str());
        let picked = entry.clone();
        let mut row_ = row()
            .key(format!("draft-picker-project-{}", project.id))
            .role("option")
            .label(match hint {
                Some(hint) => format!("{}, {hint}", project.name),
                None => project.name.clone(),
            })
            .a11y_selected(current)
            .h(32.0)
            .items_center()
            .gap(8.0)
            .px(10.0)
            .radius(8.0)
            .fill(if active {
                t.wash(0.06)
            } else {
                Color::TRANSPARENT
            })
            .hover(t.wash(0.05))
            .on_press(move |s: &mut State| {
                recent::pick(s, &picked);
            })
            .child(icon(&FOLDER_FILLED, 15.0).color(t.dim(0.8)))
            .child(label(&project.name, 14.0, 400.0, t.text).truncate());
        if let Some(hint) = hint {
            row_ = row_.child(
                label(hint, 12.5, 400.0, t.dim(0.55))
                    .key(format!("draft-picker-hint-{}", project.id))
                    .truncate(),
            );
        }
        row_ = row_.child(el().grow(1.0)).child(if current {
            icon(&CHECK, 13.0).color(t.dim(0.85))
        } else {
            el().size(13.0, 13.0)
        });
        list = list.child(row_);
    }
    let bottom = |entry: Entry, key: &str, name: &str, glyph: &'static Icon, badge: bool| {
        let active = highlighted.as_ref() == Some(&entry);
        let current = entry == Entry::Free && s.draft_project.is_none();
        let picked = entry.clone();
        row()
            .key(key.to_owned())
            .role("option")
            .label(name.to_owned())
            .a11y_selected(current)
            .h(32.0)
            .items_center()
            .gap(8.0)
            .px(10.0)
            .radius(8.0)
            .fill(if active {
                t.wash(0.06)
            } else {
                Color::TRANSPARENT
            })
            .hover(t.wash(0.05))
            .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                if recent::pick(s, &picked) {
                    pick_folders(s, tx, Kind::Repository);
                }
            })
            .child(if badge {
                // v1 larger Add-project badge (681a564):
                // the folder-plus rides a filled capsule,
                // not a bare glyph.
                row()
                    .key("draft-picker-add-badge")
                    .h(20.0)
                    .items_center()
                    .px(6.0)
                    .radius(10.0)
                    .fill(t.wash(0.08))
                    .child(icon(glyph, 14.0).color(t.dim(0.85)))
            } else {
                row().child(icon(glyph, 15.0).color(t.dim(0.8)))
            })
            .child(label(name, 14.0, 400.0, t.text).truncate())
            .child(el().grow(1.0))
            .child(if current {
                icon(&CHECK, 13.0).color(t.dim(0.85))
            } else {
                el().size(13.0, 13.0)
            })
    };
    Some(
        col()
            .key("draft-project-picker")
            .w(320.0)
            .padding(6.0)
            .gap(2.0)
            .radius(12.0)
            .fill(t.popover)
            .border(1.0, t.wash(0.10))
            .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
            .child(
                row()
                    .key("draft-picker-search")
                    .h(30.0)
                    .items_center()
                    .gap(6.0)
                    .px(8.0)
                    .radius(8.0)
                    .fill(t.popover_field)
                    .child(icon(&SEARCH, 14.0).color(t.dim(0.62)))
                    .child(
                        text_input(&s.projects_ui.draft_picker_query, font(13.5, 400.0))
                            .key("draft-picker-search-input")
                            .label("Search projects")
                            .color(t.text)
                            .placeholder("Search projects".to_owned(), t.dim(0.42))
                            .on_edit(|s: &mut State| &mut s.projects_ui.draft_picker_query)
                            .grow(1.0)
                            .shrink(),
                    ),
            )
            .child(list.scroll(ScrollSpec::default()).max_h(256.0))
            .child(separator(t))
            .child(bottom(
                Entry::Free,
                "draft-picker-free",
                "Free chat",
                &MARK,
                false,
            ))
            .child(bottom(
                Entry::Add,
                "draft-picker-add",
                "Add project",
                &FOLDER_PLUS,
                true,
            ))
            .absolute(480.0, 312.0),
    )
}

/// Root overlay: group sheet > folders review > new
/// project > create dialog > search palette > section
/// menus. Menus root-anchor (inside the sidebar they paint
/// under the list) offset by the Pals section height, so
/// they track the Projects row wherever Pals pushes it.
pub fn overlay(s: &State, t: Tokens) -> Option<El> {
    if s.projects_ui.sheet.is_some() {
        return Some(group_sheet(s, t));
    }
    if s.projects_ui.folders_review.is_some() {
        return Some(folders_review_sheet(s, t));
    }
    if s.projects_ui.new_project.is_some() {
        return Some(new_project_sheet(s, t));
    }
    if s.projects_ui.clone_sheet.is_some() {
        return Some(clone_sheet(s, t));
    }
    if s.projects_ui.create.is_some() {
        return Some(create_dialog(s, t));
    }
    if s.projects_ui.search_open {
        return Some(search_palette(s, t));
    }
    let dy = crate::pals_ui::section_height(&s.pals_ui);
    match s.projects_ui.menu {
        Menu::None => None,
        Menu::View => Some(view_menu(s, t, dy)),
        Menu::Filter => Some(filter_menu(s, t, dy)),
        Menu::Add => Some(add_menu(s, t, dy)),
    }
}
