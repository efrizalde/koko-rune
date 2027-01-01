//! Stray typing and paste (#255), ported from v1
//! `composer/strayTyping.ts` at `4dcaca7`: with focus
//! on a non-editable surface (the transcript, the
//! sidebar), printable typing and paste land in the
//! composer instead of going nowhere. The guard list
//! is the feature: any surface that owns the keyboard
//! (an editable field, a dialog, a menu, a card, a
//! terminal, a fullscreen layer, an active text
//! selection) keeps its input.
//!
//! This module is the pure half: which keys count as
//! stray text, and whether the guard snapshot allows
//! the redirect. `main.rs` builds the snapshot from
//! live state (Rune's `Tx::text_focused` is the
//! editable-field tracker) and performs the insert.
//! Rune reports the composed character as
//! `Key::Text` and the unmodified key through
//! `Tx::key_base`, where v1 reads `keyChar`/`key`.

use rune::{Key, KeyEvent};

/// The character a key press would type, when it is
/// stray text for the composer; `None` for
/// everything else. Space is never stray text: on
/// the transcript it scrolls, and on a focused
/// control it activates. Shortcut chords (Cmd/Ctrl)
/// are never text, except AltGr compositions off
/// macOS (Ctrl+Alt reports the composed character);
/// Option compositions on macOS carry their
/// character in the text too. A bare Alt+letter
/// whose character is the letter itself is a
/// modifier chord, not text.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn stray_char(ev: &KeyEvent, key_base: Option<char>, mac: bool) -> Option<char> {
    let Key::Text(text) = &ev.key else {
        return None;
    };
    let mut chars = text.chars();
    let char = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    let m = ev.mods;
    // AltGr text (v1 `isAltGrText`, applied off
    // macOS): Ctrl+Alt held, the composed character
    // is printable and other than the key itself.
    // Rune sets `cmd` alongside Ctrl off macOS, so
    // the Windows/Super key is `logo` here, where v1
    // excludes its `cmd`.
    let alt_gr = !mac
        && m.ctrl
        && m.alt
        && !m.logo
        && key_base.is_some_and(|base| base != char)
        && printable(char);
    if mac && (m.cmd || m.logo) {
        return None;
    }
    if m.ctrl && !alt_gr {
        return None;
    }
    if !mac && m.logo {
        return None;
    }
    if !printable(char) || char == ' ' {
        return None;
    }
    if m.alt && !alt_gr && key_base == Some(char) {
        return None;
    }
    Some(char)
}

fn printable(char: char) -> bool {
    let code = char as u32;
    code > 0x20 && code != 0x7f && !(0x80..0xa0).contains(&code)
}

/// A snapshot of every surface that could own the
/// keyboard when a stray key lands (v1 `StrayEnv`).
#[derive(Debug, Clone, Copy)]
pub struct Env {
    /// The composer cannot take text (a read-only
    /// conversation).
    pub read_only: bool,
    /// This composer is in the focused pane.
    pub pane_focused: bool,
    /// The pane is a frozen outgoing page.
    pub pane_frozen: bool,
    /// The focused group's chat tab is on top (no
    /// document, terminal or preview tab over it).
    pub chat_tab_active: bool,
    pub page_home: bool,
    pub settings_open: bool,
    pub palette_open: bool,
    /// A nav overlay (sessions, archived, handoff)
    /// is open.
    pub nav_overlay_open: bool,
    /// A kit overlay (dialog, sheet, select,
    /// combobox popup) is open.
    pub kit_overlay_open: bool,
    /// A nav dialog is open.
    pub dialog_open: bool,
    /// A nav menu or context menu is open.
    pub menu_open: bool,
    /// A composer picker menu is open.
    pub picker_open: bool,
    pub terminal_focused: bool,
    /// A file editor holds focus.
    pub file_editor_focused: bool,
    /// Any editable field holds focus.
    pub editable_focused: bool,
    /// A request card's root holds focus.
    pub card_focused: bool,
    /// A fullscreen layer (image preview, visual
    /// viewer, app view) is open.
    pub fullscreen_open: bool,
    /// The pasted-secret catcher is holding a key in
    /// this composer.
    pub secret_catch: bool,
    /// This composer's completion menu is open.
    pub completion_open: bool,
    /// Text is selected in the transcript (the Quote
    /// toolbar's moment).
    pub selection_active: bool,
}

/// Which stray candidate is asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Type,
    Paste,
}

/// Whether a stray key may move to the composer.
/// Every guard stands the redirect down; an active
/// selection blocks typing (the selection is a
/// deliberate act the reader may still quote or
/// copy) but not paste, which has no other target
/// than the composer.
pub fn stray_allowed(env: &Env, kind: Kind) -> bool {
    if env.read_only
        || !env.pane_focused
        || env.pane_frozen
        || !env.chat_tab_active
        || !env.page_home
    {
        return false;
    }
    if env.settings_open || env.palette_open || env.nav_overlay_open {
        return false;
    }
    if env.kit_overlay_open || env.dialog_open || env.menu_open || env.picker_open {
        return false;
    }
    if env.terminal_focused || env.file_editor_focused || env.editable_focused || env.card_focused {
        return false;
    }
    if env.fullscreen_open || env.secret_catch || env.completion_open {
        return false;
    }
    if kind == Kind::Type && env.selection_active {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::Mods;

    fn ev(text: &str, base: Option<char>, mods: Mods) -> (KeyEvent, Option<char>) {
        (
            KeyEvent {
                key: Key::Text(text.to_owned()),
                mods,
            },
            base,
        )
    }

    #[expect(clippy::fn_params_excessive_bools, reason = "test fixture flag")]
    fn char_of(text: &str, base: char, mods: Mods, mac: bool) -> Option<char> {
        let (event, base) = ev(text, Some(base), mods);
        stray_char(&event, base, mac)
    }

    #[test]
    fn plain_typing_is_stray_text_with_the_composed_character() {
        // v1 strayTyping.test.ts, adapted: Rune's
        // Key::Text already carries the composed
        // character (Shift, Caps Lock, layout).
        assert_eq!(char_of("h", 'h', Mods::default(), false), Some('h'));
        assert_eq!(char_of("H", 'h', Mods::SHIFT, false), Some('H'));
        assert_eq!(char_of("A", 'a', Mods::default(), false), Some('A'));
        assert_eq!(char_of("&", '7', Mods::SHIFT, false), Some('&'));
        assert_eq!(char_of(".", '.', Mods::default(), false), Some('.'));
    }

    #[test]
    fn navigation_activation_and_editing_keys_are_never_stray() {
        for key in [
            Key::Enter,
            Key::Tab,
            Key::Escape,
            Key::Backspace,
            Key::Delete,
            Key::Left,
            Key::Right,
            Key::Up,
            Key::Down,
            Key::Home,
            Key::End,
            Key::PageUp,
            Key::PageDown,
            Key::Function(6),
        ] {
            let event = KeyEvent {
                key,
                mods: Mods::default(),
            };
            assert_eq!(stray_char(&event, None, false), None);
        }
        // Space scrolls / activates, never types.
        assert_eq!(char_of(" ", ' ', Mods::default(), false), None);
    }

    #[test]
    fn shortcut_chords_are_never_stray_text() {
        let cmd = Mods {
            cmd: true,
            logo: true,
            ..Mods::default()
        };
        assert_eq!(char_of("c", 'c', cmd, true), None);
        assert_eq!(char_of("f", 'f', cmd, true), None);
        assert_eq!(char_of("1", '1', cmd, true), None);
        let ctrl = Mods {
            cmd: true,
            ctrl: true,
            ..Mods::default()
        };
        assert_eq!(char_of("k", 'k', ctrl, false), None);
        // Ctrl on macOS is a chord too.
        assert_eq!(char_of("k", 'k', Mods::CTRL, true), None);
        // Super off macOS likewise.
        assert_eq!(char_of("k", 'k', Mods::LOGO, false), None);
    }

    #[test]
    fn composed_characters_travel_option_on_macos_altgr_off_it() {
        assert_eq!(char_of("ß", 's', Mods::ALT, true), Some('ß'));
        assert_eq!(char_of("∫", 'b', Mods::ALT, true), Some('∫'));
        let alt_gr = Mods {
            cmd: true,
            ctrl: true,
            alt: true,
            ..Mods::default()
        };
        assert_eq!(char_of("@", 'q', alt_gr, false), Some('@'));
        assert_eq!(char_of("{", '7', alt_gr, false), Some('{'));
        // Ctrl+Alt without a composed character is a
        // chord, not text; so is a bare Alt+letter.
        assert_eq!(char_of("a", 'a', alt_gr, false), None);
        assert_eq!(char_of("a", 'a', Mods::ALT, false), None);
        assert_eq!(char_of("a", 'a', Mods::ALT, true), None);
    }

    #[test]
    fn control_characters_and_multi_character_reports_are_not_text() {
        assert_eq!(char_of("\u{1}", 'a', Mods::CTRL, false), None);
        assert_eq!(char_of("\r", 'r', Mods::default(), false), None);
        assert_eq!(char_of("ab", 'a', Mods::default(), false), None);
        assert_eq!(char_of("", 'a', Mods::default(), false), None);
        assert_eq!(char_of("\u{85}", 'a', Mods::default(), false), None);
    }

    const CLEAR: Env = Env {
        read_only: false,
        pane_focused: true,
        pane_frozen: false,
        chat_tab_active: true,
        page_home: true,
        settings_open: false,
        palette_open: false,
        nav_overlay_open: false,
        kit_overlay_open: false,
        dialog_open: false,
        menu_open: false,
        picker_open: false,
        terminal_focused: false,
        file_editor_focused: false,
        editable_focused: false,
        card_focused: false,
        fullscreen_open: false,
        secret_catch: false,
        completion_open: false,
        selection_active: false,
    };

    #[test]
    fn a_clear_chat_surface_allows_typing_and_paste() {
        assert!(stray_allowed(&CLEAR, Kind::Type));
        assert!(stray_allowed(&CLEAR, Kind::Paste));
    }

    #[test]
    fn each_guard_stands_the_redirect_down() {
        let blocks: [fn(&mut Env); 19] = [
            |e| e.read_only = true,
            |e| e.pane_focused = false,
            |e| e.pane_frozen = true,
            |e| e.chat_tab_active = false,
            |e| e.page_home = false,
            |e| e.settings_open = true,
            |e| e.palette_open = true,
            |e| e.nav_overlay_open = true,
            |e| e.kit_overlay_open = true,
            |e| e.dialog_open = true,
            |e| e.menu_open = true,
            |e| e.picker_open = true,
            |e| e.terminal_focused = true,
            |e| e.file_editor_focused = true,
            |e| e.editable_focused = true,
            |e| e.card_focused = true,
            |e| e.fullscreen_open = true,
            |e| e.secret_catch = true,
            |e| e.completion_open = true,
        ];
        for block in blocks {
            let mut env = CLEAR;
            block(&mut env);
            assert!(!stray_allowed(&env, Kind::Type));
            assert!(!stray_allowed(&env, Kind::Paste));
        }
    }

    #[test]
    fn an_active_selection_blocks_typing_but_not_paste() {
        let env = Env {
            selection_active: true,
            ..CLEAR
        };
        assert!(!stray_allowed(&env, Kind::Type));
        assert!(stray_allowed(&env, Kind::Paste));
    }
}
