//! R3 projects overlays: view/filter/add menus, create
//! dialog, search palette (v1 `nav/overlay.tsx` MenuItem
//! geometry, docs/projects-r3.md).

use rune::{Color, El, Icon, TextEdit, col, el, icon, row, text_input};

use super::{Create, Filter, Menu, View, derive_name, submit_create};
use crate::{CHECK, MARK, SEARCH, State, Tokens, font, glyph, hue, label};

static ACTIVITY: Icon = glyph(
    "activity",
    r#"<path d="M3 12h4l2.5-6 4 12L16 12h5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
pub static FOLDERS: Icon = glyph(
    "folders",
    r#"<path d="M8 5a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-2" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><path d="M3 9a2 2 0 0 1 2-2h4l2 2.5h4a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>"#,
);
/// v1 folder mark is filled, not outline (b482d8f refs:
/// yellow front, orange back tab, thin dark outline).
/// Front paints `currentColor` so callers pick the theme
/// yellow via [`folder_color`].
pub static FOLDER_FILLED: Icon = glyph(
    "folder-filled",
    r##"<path d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" fill="#fea467"/><path d="M3 10.5h18V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" fill="currentColor" stroke="#41375a" stroke-width="0.9" stroke-linejoin="round"/>"##,
);
pub static FOLDERS_FILLED: Icon = glyph(
    "folders-filled",
    r##"<path d="M8 5a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-2" fill="#fea467"/><path d="M3 9a2 2 0 0 1 2-2h4l2 2.5h4a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" fill="#fea467"/><path d="M3 12h14v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" fill="currentColor" stroke="#41375a" stroke-width="0.9" stroke-linejoin="round"/>"##,
);

/// Theme yellow for the filled folder front (refs:
/// #fecb53 light, #e8b63e dark).
pub fn folder_color(t: Tokens) -> rune::Color {
    hue(if t.dark { 0x00E8_B63E } else { 0x00FE_CB53 })
}

static FOLDER_PLUS: Icon = glyph(
    "folder-plus",
    r#"<path d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><path d="M12 11v5M9.5 13.5h5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
);

fn menu_panel(key: &str, w: f32, t: Tokens) -> El {
    col()
        .key(key.to_owned())
        .w(w)
        .padding(4.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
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

fn view_menu(s: &State, t: Tokens) -> El {
    menu_panel("projects-view-menu", 164.0, t)
        .child(menu_item(
            "view-projects",
            Some(&FOLDERS),
            "Projects",
            Some(s.projects_ui.view == View::Projects),
            t,
            |s: &mut State| {
                s.projects_ui.view = View::Projects;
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
        .absolute(66.0, 201.0)
}

fn filter_menu(s: &State, t: Tokens) -> El {
    let ui = &s.projects_ui;
    let mut menu = menu_panel("projects-filter-menu", 192.0, t).child(
        label("Show", 12.0, 500.0, t.dim(0.55))
            .px(8.0)
            .pt(6.0)
            .pb(2.0),
    );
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
        menu = menu.child(separator(t)).child(menu_item(
            "filter-hide-empty",
            None,
            "Hide empty projects",
            Some(ui.hide_empty),
            t,
            |s: &mut State| {
                s.projects_ui.hide_empty = !s.projects_ui.hide_empty;
            },
        ));
    }
    if ui.filtering() {
        menu = menu.child(separator(t)).child(menu_item(
            "filter-clear",
            None,
            "Clear filters",
            None,
            t,
            |s: &mut State| {
                s.projects_ui.filter = Filter::All;
                s.projects_ui.menu = Menu::None;
            },
        ));
    }
    menu.absolute(84.0, 201.0)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Repository,
    Group,
}

/// Described add-menu row (v1 GROUP_COPY, icon on first line).
fn add_item(key: &str, glyph: &'static Icon, name: &str, desc: &str, kind: Kind, t: Tokens) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .min_h(48.0)
        .items_start()
        .gap(8.0)
        .px(8.0)
        .pt(5.0)
        .pb(5.0)
        .radius(8.0)
        .hover(t.wash(0.05))
        .press_fill(t.wash(0.08))
        .on_press(move |s: &mut State| {
            s.projects_ui.menu = Menu::None;
            s.projects_ui.create = Some(Create {
                group: kind == Kind::Group,
                ..Create::default()
            });
        })
        .child(icon(glyph, 16.0).color(folder_color(t)).mt(2.0))
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(1.0)
                .child(label(name, 14.0, 400.0, t.text).truncate())
                .child(label(desc, 12.0, 400.0, t.dim(0.5)).wrap()),
        )
}

fn add_menu(t: Tokens) -> El {
    menu_panel("projects-add-menu", 288.0, t)
        .child(add_item(
            "add-repository",
            &FOLDER_FILLED,
            "Repository...",
            "One folder, usually one git repository.",
            Kind::Repository,
            t,
        ))
        .child(add_item(
            "add-group",
            &FOLDERS_FILLED,
            "Group of repositories...",
            "A parent folder with several git repositories inside. Agents see all of them.",
            Kind::Group,
            t,
        ))
        .absolute(276.0, 202.0)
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
                        .color(hue(0x00D9_9A2B)),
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
                        .label("Add project")
                        .h(32.0)
                        .px(14.0)
                        .items_center()
                        .radius(8.0)
                        .fill(if ready { t.text } else { t.wash(0.06) })
                        .hover(if ready { t.dim(0.85) } else { t.wash(0.06) })
                        .on_press(submit_create)
                        .child(label(
                            "Add project",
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
                .child(icon(&SEARCH, 16.0).color(t.dim(0.55)))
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
    let projects: Vec<usize> = s
        .projects
        .iter()
        .enumerate()
        .filter(|(_, p)| hits(&p.name))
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
                            s.selected = first;
                            s.new_chat = false;
                            s.request_open();
                        }
                    })
                    .child(
                        icon(
                            if p.group {
                                &FOLDERS_FILLED
                            } else {
                                &FOLDER_FILLED
                            },
                            15.0,
                        )
                        .color(folder_color(t)),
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
    for p in &s.projects {
        for th in &p.threads {
            if hits(&th.title) && thread_rows.len() < 6 {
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
                            s.selected = at;
                            s.new_chat = false;
                            s.projects_ui.search_open = false;
                            s.request_open();
                        })
                        .child(icon(&MARK, 12.0).color(crate::CLAUDE))
                        .child(
                            label(&th.title, 14.0, 400.0, t.text)
                                .grow(1.0)
                                .shrink()
                                .truncate(),
                        )
                        .child(label(&p.name, 12.0, 400.0, t.dim(0.5)).truncate()),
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
            p.name.to_lowercase().contains(query)
                || p.threads
                    .iter()
                    .any(|th| th.title.to_lowercase().contains(query))
        })
}

/// Root overlay: create dialog > search palette > menus.
pub fn overlay(s: &State, t: Tokens) -> Option<El> {
    if s.projects_ui.create.is_some() {
        return Some(create_dialog(s, t));
    }
    if s.projects_ui.search_open {
        return Some(search_palette(s, t));
    }
    match s.projects_ui.menu {
        Menu::None => None,
        Menu::View => Some(view_menu(s, t)),
        Menu::Filter => Some(filter_menu(s, t)),
        Menu::Add => Some(add_menu(t)),
    }
}
