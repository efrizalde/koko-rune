//! Thread details panel (v1 `environment/Panel.tsx` +
//! `environment/store.ts`, pin 44e1640): the titlebar
//! `EnvironmentTrigger` toggles a floating 288px card
//! over the thread content's trailing edge; open state
//! persists per thread (`koko.env.open.<scope>` in v1,
//! `thread-details.json` here) and restores when the
//! thread is revisited, closing while another page or
//! settings covers the thread.
//!
//! Ported here: trigger toggle/active state, restore,
//! Escape close, the card shell (radius 12, padding 6,
//! borderLight rim, popover fill — v1's opaque fallback
//! for the lightened `frostStacked` glass tint, #2440),
//! the environment/checkout rows, the editor action
//! (v1 `environment/EditorAction.tsx` at 2f5f43a: the
//! thread's folder in the preferred editor, the same
//! editor choices as the local folder action, another
//! machine's folder over SSH only when a saved route
//! names its user/host — a discovery hint never
//! offers it — failures on the notice pill), plus
//! branch, repository, pull-request and changes rows
//! when the dock already holds that git read. Still
//! owed: the remaining v1 sections (scripts, servers,
//! automation, tasks, linked, lineage, side chat,
//! context/usage/machine-load telemetry, thread note,
//! pinned messages), section reorder/hide settings,
//! the running-in/workspace-folder menus, git actions,
//! and the slide motion.

use std::collections::HashSet;

use rune::{Color, El, col, el, icon, row};

use crate::{BRANCH, CHECK, CHEV_D, FOLDER, LAPTOP, State, Tokens, X, label};

/// Card width (v1 `Math.min(288, dock.width - 24)`).
pub const WIDTH: f32 = 288.0;

/// Open-panel state for one window.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Panel {
    /// Thread whose card is showing, if any.
    open_thread: Option<String>,
    /// Threads whose card was left open (v1 persisted
    /// `koko.env.open.<scope>`), restored on revisit.
    remembered: HashSet<String>,
    /// Serialized remembered set as last persisted, so
    /// a frame saves only on change.
    saved: String,
    /// Unreadable file left untouched: remembered state
    /// stays session-only (v1 persist posture).
    blocked: bool,
    /// Editor choices expanded under the editor row
    /// (v1 EditorAction menu); session-only, closes
    /// with the card and on a thread switch.
    editor_menu: bool,
}

impl Panel {
    /// Card showing for `thread_id` (v1 trigger
    /// `active`).
    pub fn is_open(&self, thread_id: &str) -> bool {
        !thread_id.is_empty() && self.open_thread.as_deref() == Some(thread_id)
    }

    /// Any card showing (Escape target).
    pub fn any_open(&self) -> bool {
        self.open_thread.is_some()
    }

    /// Editor choices expanded (v1 EditorAction menu).
    pub fn editor_menu_open(&self) -> bool {
        self.editor_menu
    }

    /// Editor row chevron: expand/collapse the choices.
    pub fn toggle_editor_menu(&mut self) {
        self.editor_menu = !self.editor_menu;
    }

    /// Titlebar trigger press (v1 `toggle`): close when
    /// this thread's card shows, else open it and
    /// remember the choice for the thread.
    pub fn toggle(&mut self, thread_id: &str) {
        if thread_id.is_empty() {
            return;
        }
        if self.is_open(thread_id) {
            self.close();
        } else {
            self.open_thread = Some(thread_id.to_owned());
            self.editor_menu = false;
            self.remembered.insert(thread_id.to_owned());
        }
    }

    /// Close the showing card and forget its thread
    /// (v1 `closeEnvironmentPanel` clears the persisted
    /// flag). True when a card was showing.
    pub fn close(&mut self) -> bool {
        self.editor_menu = false;
        match self.open_thread.take() {
            Some(thread_id) => {
                self.remembered.remove(&thread_id);
                true
            }
            None => false,
        }
    }

    /// Follow the visible thread (v1
    /// `restoreEnvironmentPanel`): a remembered thread
    /// reopens its card, any other thread or a covered
    /// thread page (`None`) shows none. Remembered
    /// choices for other threads survive. True on
    /// change.
    pub fn sync(&mut self, visible_thread: Option<&str>) -> bool {
        let next = visible_thread
            .filter(|thread_id| !thread_id.is_empty() && self.remembered.contains(*thread_id))
            .map(str::to_owned);
        if self.open_thread == next {
            return false;
        }
        self.open_thread = next;
        self.editor_menu = false;
        true
    }

    /// Load remembered threads live-only; a missing
    /// file is a first launch, an unreadable one blocks
    /// saves and is left untouched.
    pub fn load(&mut self) {
        self.load_from(&path());
    }

    fn load_from(&mut self, file: &std::path::Path) {
        match std::fs::read_to_string(file) {
            Ok(text) => match parse(&text) {
                Some(ids) => {
                    self.remembered = ids;
                    self.saved = self.json();
                }
                None => self.blocked = true,
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => self.blocked = true,
        }
    }

    fn json(&self) -> String {
        let mut ids: Vec<&String> = self.remembered.iter().collect();
        ids.sort();
        serde_json::Value::Array(
            ids.into_iter()
                .map(|id| serde_json::Value::String(id.clone()))
                .collect(),
        )
        .to_string()
    }

    /// Persist remembered threads when changed since
    /// the last write. `Err` names the failure once per
    /// change; blocked files stay untouched.
    pub fn persist(&mut self) -> Option<Result<(), String>> {
        if self.blocked {
            return None;
        }
        let json = self.json();
        if json == self.saved {
            return None;
        }
        self.saved = json;
        Some(save_to(&path(), &self.saved))
    }
}

fn parse(text: &str) -> Option<HashSet<String>> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let ids = value.as_array()?;
    ids.iter()
        .map(|id| id.as_str().filter(|id| !id.is_empty()).map(str::to_owned))
        .collect()
}

fn path() -> std::path::PathBuf {
    crate::bundle::app_root().join("thread-details.json")
}

fn save_to(file: &std::path::Path, json: &str) -> Result<(), String> {
    let root = file.parent().ok_or("no app data directory")?;
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let tmp = file.with_extension("json.tmp");
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, file).map_err(|e| e.to_string())
}

/// v1 `checkoutLabel` (`detailLayout.ts`): the
/// worktree folder's own name, or the plain local
/// checkout words when there is no worktree path.
pub fn checkout_label(worktree_path: Option<&str>) -> String {
    match worktree_path {
        None => "Local checkout".to_owned(),
        Some(path) => path
            .split(['/', '\\'])
            .rfind(|part| !part.is_empty())
            .unwrap_or(path)
            .to_owned(),
    }
}

/// Where the editor action opens (v1 EditorAction):
/// this machine's folder, or another machine's folder
/// over its saved SSH route. The caller builds the
/// remote arm only from a saved route naming
/// user/host; a discovery hint builds nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditorTarget {
    /// Folder on this machine.
    Local {
        /// Absolute folder path.
        folder: String,
    },
    /// Folder on another machine, over SSH.
    Remote {
        /// Absolute folder path on that machine.
        folder: String,
        /// Saved SSH route to it.
        route: crate::machines_rpc::SshRoute,
    },
}

/// Rows the card paints, folded by the caller from
/// state it already holds; `None` rows are omitted,
/// never invented.
pub struct Rows {
    /// Machine the thread runs on (v1 environment row:
    /// machine name, `Remote`, or the local name).
    pub machine: String,
    /// Checkout label (v1 `checkoutLabel`): the
    /// worktree folder's own name, else `Local
    /// checkout` — never the cwd's folder name.
    pub checkout: String,
    /// Thread runs in its own worktree: the checkout
    /// row wears v1's `Worktree` trailing hint.
    pub worktree: bool,
    /// Current branch + ahead/behind hint, when the
    /// dock holds a git read for this thread.
    pub branch: Option<(String, String)>,
    /// Repository slug, when known.
    pub repository: Option<String>,
    /// Open pull request label, when known.
    pub pull_request: Option<String>,
    /// Dirty file count, when known.
    pub dirty: Option<u64>,
    /// Editor action target, when the thread's folder
    /// is known (and, for another machine, a saved
    /// SSH route names its user/host).
    pub editor: Option<EditorTarget>,
}

/// One v1 `DetailRow`: 28 tall, gap 8, padding 8/6,
/// 14px glyph in textSecondary, 13/18 label, optional
/// 12px trailing hint and detail line indented to the
/// label.
fn detail_row(
    key: &str,
    glyph: &'static rune::Icon,
    text: &str,
    trailing: Option<&str>,
    detail: Option<&str>,
    t: Tokens,
) -> El {
    let mut line = row()
        .h(28.0)
        .items_center()
        .gap(8.0)
        .pl(8.0)
        .pr(6.0)
        .child(icon(glyph, 14.0).color(t.dim(0.62)))
        .child(label(text, 13.0, 400.0, t.text).grow(1.0).min_w(0.0));
    if let Some(trailing) = trailing.filter(|trailing| !trailing.is_empty()) {
        line = line.child(label(trailing, 12.0, 400.0, t.dim(0.62)));
    }
    let mut block = col().key(key.to_owned()).radius(6.0).child(line);
    if let Some(detail) = detail.filter(|detail| !detail.is_empty()) {
        block = block.child(
            label(detail, 12.0, 400.0, t.dim(0.62))
                .pl(30.0)
                .pr(6.0)
                .pb(4.0),
        );
    }
    block
}

/// The floating card (v1 `EnvironmentOverlay` +
/// `EnvironmentPanel` header): environment row first,
/// as the default section order paints it, then the
/// checkout and git rows the caller can stand behind.
/// Open `target` in `editor` (v1 EditorAction press):
/// the pick becomes the remembered default once it
/// opens, a failure lands on the notice pill like
/// v1's toast, and the choices collapse either way.
fn open_editor(s: &mut State, editor: &crate::editors::Editor, target: &EditorTarget) {
    s.thread_details.editor_menu = false;
    let opened = match target {
        EditorTarget::Local { folder } => crate::editors::open_folder(editor, folder),
        EditorTarget::Remote { folder, route } => {
            crate::editors::open_remote_folder(editor, route, folder)
        }
    };
    match opened {
        Ok(()) => crate::onboarding::save_editor_pref(editor.id),
        Err(reason) => s.rest.notice = Some(reason),
    }
}

/// The editor action row + expanded choices (v1
/// EditorAction): the row opens the preferred editor,
/// its chevron expands the same installed-editor
/// choices the local folder action offers — remote
/// included, so an editor with no SSH folder mode
/// refuses by name on press instead of vanishing.
/// Live only: detection probes this machine, so a
/// target-less (seeded) card never paints it.
fn editor_section(target: &EditorTarget, menu_open: bool, t: Tokens) -> Option<El> {
    let editors = crate::editors::installed_editors();
    let saved = crate::onboarding::load_editor_pref();
    let preferred = crate::editors::default_editor(&editors, saved.as_deref())?.clone();
    let remote = matches!(target, EditorTarget::Remote { .. });
    let row_target = target.clone();
    let row_editor = preferred.clone();
    let mut section = col().key("environment-editor").child(
        row()
            .h(28.0)
            .items_center()
            .gap(8.0)
            .pl(8.0)
            .pr(6.0)
            .radius(6.0)
            .child(icon(&FOLDER, 14.0).color(t.dim(0.62)))
            .child(
                el().key("environment-editor-open")
                    .role("button")
                    .label(format!("Open in {}", preferred.name))
                    .grow(1.0)
                    .min_w(0.0)
                    .hover(t.wash(0.05))
                    .on_press(move |s: &mut State| {
                        open_editor(s, &row_editor, &row_target);
                    })
                    .child(label(
                        &format!("Open in {}", preferred.name),
                        13.0,
                        400.0,
                        t.text,
                    )),
            )
            .child(if remote {
                label("SSH", 12.0, 400.0, t.dim(0.62))
            } else {
                label("", 12.0, 400.0, t.dim(0.62))
            })
            .child(
                el().key("environment-editor-menu")
                    .size(24.0, 24.0)
                    .radius(6.0)
                    .center()
                    .hover(t.wash(0.08))
                    .role("button")
                    .label("Choose editor")
                    .child(icon(&CHEV_D, 14.0).color(t.dim(0.62)))
                    .on_press(|s: &mut State| {
                        s.thread_details.toggle_editor_menu();
                    }),
            ),
    );
    if menu_open {
        for editor in editors {
            let choice_target = target.clone();
            let choice = editor.clone();
            let is_preferred = editor.id == preferred.id;
            section = section.child(
                row()
                    .key(format!("environment-editor-{}", editor.id))
                    .role("button")
                    .label(editor.name)
                    .h(28.0)
                    .items_center()
                    .gap(8.0)
                    .pl(30.0)
                    .pr(6.0)
                    .radius(6.0)
                    .hover(t.wash(0.05))
                    .on_press(move |s: &mut State| {
                        open_editor(s, &choice, &choice_target);
                    })
                    .child(label(editor.name, 13.0, 400.0, t.text).grow(1.0).min_w(0.0))
                    .child(if is_preferred {
                        icon(&CHECK, 12.0).color(t.dim(0.62))
                    } else {
                        icon(&CHECK, 12.0).color(t.dim(0.0))
                    }),
            );
        }
    }
    Some(section)
}

pub fn card(rows: &Rows, editor_menu_open: bool, t: Tokens) -> El {
    let mut card = col()
        .key("environment-panel")
        .role("region")
        .label("Thread details")
        .w(WIDTH)
        .padding(6.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.border_light())
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
        // Header (v1 `EnvironmentPanel`): the
        // environment row leads, close at its trailing
        // edge; the tools/settings menus beside it are
        // still owed (module doc).
        .child(
            row()
                .items_center()
                .child(
                    detail_row("environment-running", &LAPTOP, &rows.machine, None, None, t)
                        .grow(1.0)
                        .min_w(0.0),
                )
                .child(
                    el().key("environment-close")
                        .size(24.0, 24.0)
                        .radius(6.0)
                        .center()
                        .hover(t.wash(0.08))
                        .role("button")
                        .label("Close thread details")
                        .child(icon(&X, 14.0).color(t.dim(0.62)))
                        .on_press(|s: &mut State| {
                            s.thread_details.close();
                        }),
                ),
        )
        .child(detail_row(
            "environment-checkout",
            &FOLDER,
            &rows.checkout,
            rows.worktree.then_some("Worktree"),
            None,
            t,
        ));
    // Editor action between checkout and branch, as
    // v1's default section order paints it.
    if let Some(target) = &rows.editor
        && let Some(section) = editor_section(target, editor_menu_open, t)
    {
        card = card.child(section);
    }
    // v1 default section order (`detailLayout.ts`):
    // branch, pull request, repository, changes
    // (scripts between editor and branch are owed;
    // git actions start hidden). One divider
    // opens the git group, as v1's standalone rule
    // paints before branch.
    let git_rows = rows.branch.is_some()
        || rows.pull_request.is_some()
        || rows.repository.is_some()
        || rows.dirty.is_some();
    if git_rows {
        card = card.child(el().h(1.0).mx(6.0).my(3.0).fill(t.border_light()));
    }
    if let Some((branch, hint)) = &rows.branch {
        card = card.child(detail_row(
            "environment-branch",
            &BRANCH,
            branch,
            Some(hint),
            None,
            t,
        ));
    }
    if let Some(pull_request) = &rows.pull_request {
        card = card.child(detail_row(
            "environment-pull-request",
            &BRANCH,
            pull_request,
            None,
            None,
            t,
        ));
    }
    if let Some(repository) = &rows.repository {
        card = card.child(detail_row(
            "environment-repository",
            &FOLDER,
            repository,
            None,
            None,
            t,
        ));
    }
    if let Some(dirty) = rows.dirty {
        let hint = if dirty == 0 {
            "Clean".to_owned()
        } else {
            format!("{dirty} modified")
        };
        card = card.child(detail_row(
            "environment-changes",
            &FOLDER,
            "Changes",
            Some(&hint),
            None,
            t,
        ));
    }
    card
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_opens_closes_and_remembers_per_thread() {
        let mut panel = Panel::default();
        panel.toggle("t1");
        assert!(panel.is_open("t1"));
        assert!(!panel.is_open("t2"));
        // Switching threads hides t1's card; returning
        // restores it (v1 restoreEnvironmentPanel).
        assert!(panel.sync(Some("t2")));
        assert!(!panel.any_open());
        assert!(panel.sync(Some("t1")));
        assert!(panel.is_open("t1"));
        // A covered thread page shows no card but keeps
        // the remembered choice.
        assert!(panel.sync(None));
        assert!(!panel.any_open());
        assert!(panel.sync(Some("t1")));
        assert!(panel.is_open("t1"));
        // Editor choices collapse on a thread switch
        // and on close, never leak to the next card.
        panel.toggle_editor_menu();
        assert!(panel.editor_menu_open());
        assert!(panel.sync(Some("t2")));
        assert!(!panel.editor_menu_open());
        assert!(panel.sync(Some("t1")));
        panel.toggle_editor_menu();
        panel.close();
        assert!(!panel.editor_menu_open());
        panel.toggle("t1");
        // Toggle off forgets the thread.
        panel.toggle("t1");
        assert!(!panel.any_open());
        assert!(!panel.sync(Some("t1")));
        assert!(!panel.any_open());
        // Empty thread ids never open.
        panel.toggle("");
        assert!(!panel.any_open());
    }

    #[test]
    fn checkout_label_names_worktree_folder_only() {
        assert_eq!(checkout_label(None), "Local checkout");
        assert_eq!(
            checkout_label(Some("/seed/worktrees/retry-backoff")),
            "retry-backoff"
        );
        assert_eq!(
            checkout_label(Some(r"C:\wt\offline-queue\")),
            "offline-queue"
        );
    }

    #[test]
    fn remembered_threads_round_trip_and_block_unreadable() {
        let dir =
            std::env::temp_dir().join(format!("koko-rune-thread-details-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let file = dir.join("thread-details.json");
        let mut panel = Panel::default();
        panel.toggle("t2");
        panel.toggle("t1");
        save_to(&file, &panel.json()).expect("save");
        let mut loaded = Panel::default();
        loaded.load_from(&file);
        assert!(loaded.sync(Some("t1")));
        assert!(loaded.is_open("t1"));
        assert!(loaded.sync(Some("t2")));
        assert!(loaded.is_open("t2"));
        // Unreadable content blocks saves, file untouched.
        std::fs::write(&file, "not json").expect("corrupt");
        let mut blocked = Panel::default();
        blocked.load_from(&file);
        blocked.toggle("t3");
        assert!(blocked.persist().is_none());
        assert_eq!(
            std::fs::read_to_string(&file).expect("read back"),
            "not json"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
