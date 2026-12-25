//! Right-click edit menu on raw/secret fields (v1 948c8db,
//! `kit/EditMenu.tsx` + `kit/editMenuModel.ts` at 62b5248).
//!
//! Rune's `text_input` already carries a built-in field menu
//! (Cut/Copy/Paste/Select All, native on macOS/Windows), so
//! plain fields — rename, note, search, composer — get the
//! v1 menu without per-field wiring, and nothing in `src/`
//! suppresses it (`without_field_menu` is never called).
//! Two gaps remained, and this module closes both:
//!
//! - Platforms without a native popup menu (Linux) deliver
//!   the request to `App::on_field_menu`; unhandled, the
//!   right-click did nothing. The handler stores the request
//!   here and `view` paints the v1 menu in-window (192px,
//!   Cut/Copy/Paste/Select All with ⌘ shortcuts), answering
//!   through `Tx::resolve_field_menu` so the edit runs
//!   through Rune's native input path (onChange/undo as
//!   typed, as v1's `editInput`).
//! - Masked secret fields must never cut or copy (v1:
//!   `secure: !revealed` disables both rows and
//!   `selectedText` is empty). The one secret field ported
//!   so far — a Tools env/header value marked Secret — now
//!   paints masked via Rune's `El::secure` (which also
//!   disables copy/cut/selection/undo/IME and redacts
//!   accessibility text), and the fallback menu additionally
//!   forces Cut/Copy disabled for a masked field even if an
//!   entry arrived enabled. Revealed secret fields
//!   (AddSecret, secret request, prompt, form secret) and
//!   note/quick-note title fields are not ported surfaces
//!   yet; when they land they take `.secure()` while masked
//!   and drop it while revealed, which is exactly v1's
//!   `secure: !revealed` (Rune's `revealed(true)` would keep
//!   copy/cut disabled, stricter than v1, so it is not used).
//!
//! Enablement otherwise stays Rune's: selection, clipboard,
//! disabled/read-only and empty-value state are already
//! encoded in the ready-built menu entries, matching v1's
//! `editRows` rules (cut needs selection+unlocked, copy
//! needs selection, paste needs clipboard+unlocked,
//! select-all needs a non-empty value).

use rune::{Color, El, FieldMenuRequest, PopupEntry, col, el, row};

use crate::{State, Tokens, label};

/// Whether a field is currently masked (secret, unrevealed);
/// v1 `secure: !revealed`. Enum, not bool (crate clippy rule).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Masked {
    Yes,
    No,
}

impl From<bool> for Masked {
    fn from(masked: bool) -> Self {
        if masked { Self::Yes } else { Self::No }
    }
}

/// One v1 edit-menu row (`editMenuModel.ts` `EditAction`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditAction {
    Cut,
    Copy,
    Paste,
    SelectAll,
}

impl EditAction {
    /// v1 row order, labels and shortcuts (`editRows`).
    pub const ROWS: [(Self, &'static str, &'static str); 4] = [
        (Self::Cut, "Cut", "⌘X"),
        (Self::Copy, "Copy", "⌘C"),
        (Self::Paste, "Paste", "⌘V"),
        (Self::SelectAll, "Select All", "⌘A"),
    ];

    /// Rune's built-in field-menu item id for this action.
    pub fn id(self) -> &'static str {
        match self {
            Self::Cut => "cut",
            Self::Copy => "copy",
            Self::Paste => "paste",
            Self::SelectAll => "select-all",
        }
    }

    /// Whether a masked (secure, unrevealed) field may run
    /// this action. v1: masked fields never cut or copy;
    /// paste and select-all stay available.
    pub fn allowed_masked(self) -> bool {
        matches!(self, Self::Paste | Self::SelectAll)
    }
}

/// One painted fallback-menu row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuRow {
    pub action: EditAction,
    pub enabled: bool,
}

/// The open in-window fallback menu (Linux; native menus
/// never reach here).
#[derive(Debug, Clone, PartialEq)]
pub struct OpenMenu {
    /// Pointer point in window points.
    pub x: f32,
    pub y: f32,
    pub rows: Vec<MenuRow>,
}

impl OpenMenu {
    /// Build from Rune's ready-built menu: keep only v1's
    /// four rows in v1 order (spellcheck entries are not
    /// part of the v1 edit menu), take enablement from the
    /// entries, and force Cut/Copy off for a masked field.
    /// An action Rune omitted paints disabled, never faked.
    pub fn from_request(req: &FieldMenuRequest, masked: Masked) -> Self {
        let point = req.point();
        Self {
            x: point.x,
            y: point.y,
            rows: rows(req.menu().entries(), masked),
        }
    }
}

/// v1 rows over Rune's entries; see [`OpenMenu::from_request`].
pub fn rows(entries: &[PopupEntry], masked: Masked) -> Vec<MenuRow> {
    EditAction::ROWS
        .iter()
        .map(|(action, _, _)| {
            let entry_enabled = entries.iter().any(|entry| match entry {
                PopupEntry::Item(item) => item.id() == action.id() && item.is_enabled(),
                _ => false,
            });
            MenuRow {
                action: *action,
                enabled: entry_enabled && (masked == Masked::No || action.allowed_masked()),
            }
        })
        .collect()
}

/// Whether `key` names a currently-masked secret field:
/// a Tools env/header value whose Secret box is checked,
/// or the add-secret sheet's value while unrevealed
/// (v1 `secure: !revealed`).
pub fn masked_field(s: &State, key: Option<&str>) -> Masked {
    if key == Some("add-secret-value") {
        return (!s.rest.secret.revealed
            && matches!(s.rest.dialog, Some(crate::rest::Dialog::AddSecret { .. })))
        .into();
    }
    let Some(index) = key
        .and_then(|key| key.strip_prefix("tools-form-value-"))
        .and_then(|index| index.parse::<usize>().ok())
    else {
        return Masked::No;
    };
    s.settings
        .tools_sheet
        .as_ref()
        .and_then(|sheet| sheet.form.values.get(index))
        .is_some_and(|(secret, _)| *secret)
        .into()
}

/// The in-window fallback menu overlay, or `None` when no
/// field menu is open. A full-window scrim dismisses on any
/// outside press; rows answer through
/// `Tx::resolve_field_menu`.
pub fn overlay(s: &State, t: Tokens) -> Option<El> {
    let menu = s.edit_menu.as_ref()?;
    let mut panel = col()
        .key("field-edit-menu")
        .role("menu")
        .label("Edit")
        .w(192.0)
        .padding(6.0)
        .gap(2.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    for (row_spec, (_, title, shortcut)) in menu.rows.iter().zip(EditAction::ROWS.iter()) {
        let action = row_spec.action;
        let mut item = row()
            .key(format!("field-edit-{}", action.id()))
            .role("menuitem")
            .label((*title).to_owned())
            .h(32.0)
            .items_center()
            .px(10.0)
            .radius(8.0)
            .child(
                label(
                    title,
                    13.5,
                    400.0,
                    if row_spec.enabled { t.text } else { t.dim(0.4) },
                )
                .grow(1.0),
            )
            .child(label(shortcut, 12.5, 400.0, t.dim(0.5)));
        if row_spec.enabled {
            item = item
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    s.edit_menu = None;
                    tx.resolve_field_menu(Some(action.id()));
                });
        }
        panel = panel.child(item);
    }
    // Keep the 192px panel inside the seeded window size;
    // a larger live window only ever shifts it left/up.
    let x = menu.x.clamp(0.0, 1280.0 - 192.0 - 8.0);
    let y = menu.y.clamp(0.0, 820.0 - 4.0 * 34.0 - 20.0);
    Some(
        el().key("field-edit-menu-scrim")
            .w_full()
            .h_full()
            .on_press(|s: &mut State, tx: &mut rune::Tx| {
                s.edit_menu = None;
                tx.resolve_field_menu(None);
            })
            .child(panel.absolute(x, y))
            .absolute(0.0, 0.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{PopupItem, PopupMenu};

    fn entries(enabled: &[&str]) -> Vec<PopupEntry> {
        PopupMenu::new()
            .item(PopupItem::new("cut", "Cut").enabled(enabled.contains(&"cut")))
            .item(PopupItem::new("copy", "Copy").enabled(enabled.contains(&"copy")))
            .item(PopupItem::new("paste", "Paste").enabled(enabled.contains(&"paste")))
            .item(
                PopupItem::new("select-all", "Select All").enabled(enabled.contains(&"select-all")),
            )
            .entries()
            .to_vec()
    }

    fn disabled(rows: &[MenuRow]) -> Vec<bool> {
        rows.iter().map(|row| !row.enabled).collect()
    }

    #[test]
    fn rows_follow_entry_enablement_in_v1_order() {
        // v1 editMenuModel.test.ts: selection + clipboard ->
        // all enabled; no selection + empty clipboard -> cut,
        // copy and paste disabled, select-all enabled; locked
        // (disabled field) -> cut/paste disabled, copy and
        // select-all enabled. Rune encodes those states in
        // its entries; the fallback must paint them as-is.
        let all = rows(
            &entries(&["cut", "copy", "paste", "select-all"]),
            Masked::No,
        );
        assert_eq!(disabled(&all), [false, false, false, false]);
        assert_eq!(
            all.iter().map(|row| row.action).collect::<Vec<_>>(),
            [
                EditAction::Cut,
                EditAction::Copy,
                EditAction::Paste,
                EditAction::SelectAll
            ]
        );
        let idle = rows(&entries(&["select-all"]), Masked::No);
        assert_eq!(disabled(&idle), [true, true, true, false]);
        let locked = rows(&entries(&["copy", "select-all"]), Masked::No);
        assert_eq!(disabled(&locked), [true, false, true, false]);
        // Empty value: Rune omits/disables select-all.
        let empty = rows(&entries(&["paste"]), Masked::No);
        assert_eq!(disabled(&empty), [true, true, false, true]);
    }

    #[test]
    fn masked_fields_never_cut_or_copy() {
        // v1: secure fields never cut or copy, even with a
        // full selection and enabled entries; paste and
        // select-all remain.
        let masked = rows(
            &entries(&["cut", "copy", "paste", "select-all"]),
            Masked::Yes,
        );
        assert_eq!(disabled(&masked), [true, true, false, false]);
        assert!(!EditAction::Cut.allowed_masked());
        assert!(!EditAction::Copy.allowed_masked());
        assert!(EditAction::Paste.allowed_masked());
        assert!(EditAction::SelectAll.allowed_masked());
    }

    #[test]
    fn spellcheck_entries_are_not_v1_rows() {
        let menu = PopupMenu::new()
            .item(PopupItem::new("suggestion-0", "teh"))
            .separator()
            .item(PopupItem::new("copy", "Copy"))
            .item(PopupItem::new("spellcheck", "Spellcheck"));
        let rows = rows(menu.entries(), Masked::No);
        assert_eq!(disabled(&rows), [true, false, true, true]);
    }
}
