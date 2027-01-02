//! Drop files anywhere on a thread / new-chat pane
//! (delta P1.2, v1 `composer/PaneDrop.tsx` +
//! `paneDrop.ts` at `2f5f43a`, docs/v1-11d3987-delta.md):
//! the whole pane is the composer's drop target, not
//! just the composer card. While a file drag is over
//! the pane a paint-only surface shows: 8px inset, 12px
//! radius, 1.5px focus border (the accent edge) at 64%
//! alpha, accent wash at 10%, and a centred
//! "Drop files to attach" pill. On new chat the pill
//! centres above the composer card instead of in the
//! pane. Inner surfaces with their own file handling
//! stop propagation: Rune routes a drop to the
//! innermost `on_drop_files` under it, so the composer
//! card (and any modal surface over the pane, e.g. the
//! Pal avatar upload) keeps its own drop and the pane
//! handler only takes what lands elsewhere on the pane.
//! The dock, terminal, and split pane are siblings of
//! the content pane, never descendants, so a drop there
//! never attaches to this composer.
//!
//! Drag state is one bool flipped by
//! `on_drop_hover_within` on the pane crossings only
//! (enter/leave/drop/unmount) — never per drag move —
//! and the overlay is a separate keyed absolute child,
//! so the transcript subtree neither rebuilds its rows
//! nor relayouts while dragging (v1: drag state must
//! not re-render the transcript). The overlay carries
//! no handlers, so it takes no pointer events: paint
//! only, as v1.

use rune::{Color, El, col, el, row};

use crate::{State, Tokens, label};

/// Overlay inset from the pane edges (v1 PaneDrop).
pub const INSET: f32 = 8.0;
/// Overlay corner radius (v1 PaneDrop).
pub const RADIUS: f32 = 12.0;
/// Focus-border width (v1 PaneDrop).
pub const BORDER: f32 = 1.5;
/// Focus-border alpha (v1: focus border at 64%).
pub const BORDER_ALPHA: f32 = 0.64;
/// Accent wash alpha over the pane (v1: 10%).
pub const WASH_ALPHA: f32 = 0.10;
/// The centred pill's words (v1 PaneDrop).
pub const LABEL: &str = "Drop files to attach";
/// Pill height; its radius is half of this (a pill).
const PILL_H: f32 = 32.0;

/// Which pane the drop surface covers: the pill centres
/// in a thread pane, and above the composer card on
/// new chat (v1 `52236bb`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Thread,
    NewChat,
}

impl Kind {
    /// Pill centre as a fraction of the pane height.
    /// Thread: the pane centre. New chat: above the
    /// composer card, which sits above centre under the
    /// scope headline (the new-chat column's 0.59/1.0
    /// spacers put the card top near a third of the
    /// pane height), so the pill centres in the space
    /// over it rather than behind the card.
    #[must_use]
    pub fn pill_center_y(self) -> f32 {
        match self {
            Self::Thread => 0.5,
            Self::NewChat => 0.32,
        }
    }
}

/// The paint-only drag surface: accent wash + focus
/// border inset from the pane, pill centred (above the
/// composer card on new chat). Absolute and handler
/// free, so it neither relayouts nor intercepts the
/// pane under it.
#[must_use]
pub fn overlay(t: Tokens, kind: Kind) -> El {
    let center_y = kind.pill_center_y();
    let pill = row()
        .key("pane-drop-pill")
        .h(PILL_H)
        .items_center()
        .px(14.0)
        .radius(PILL_H / 2.0)
        .fill(t.popover)
        .border(1.0, t.accent().alpha(BORDER_ALPHA))
        .shadow(
            2.0,
            8.0,
            Color::BLACK.alpha(if t.dark { 0.4 } else { 0.12 }),
        )
        .child(label(LABEL, 13.0, 500.0, t.text));
    col()
        .key("pane-drop-overlay")
        .radius(RADIUS)
        .fill(t.accent().alpha(WASH_ALPHA))
        .border(BORDER, t.accent().alpha(BORDER_ALPHA))
        .child(el().grow(center_y))
        .child(row().justify_center().child(pill))
        .child(el().grow(1.0 - center_y))
        .pin(Some(INSET), Some(INSET), Some(INSET), Some(INSET))
}

/// Make a content pane the composer's drop target:
/// files dropped anywhere on it attach exactly as a
/// drop on the composer card does, and the overlay
/// paints while a drag is over the pane (including
/// over the composer card itself, whose own drop
/// handler is innermost and stops propagation).
/// `over` is the pane's drag state from
/// `State::pane_drop_over`.
#[must_use]
pub fn apply(body: El, over: bool, t: Tokens, kind: Kind) -> El {
    let mut body = body
        .on_drop_files(|s: &mut State, files, _| {
            s.pane_drop_over = false;
            crate::attach_paths(s, files);
        })
        .on_drop_hover_within(|s: &mut State, over, _| {
            s.pane_drop_over = over;
        });
    if over {
        body = body.child(overlay(t, kind));
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_geometry_matches_the_v1_pane_drop() {
        // Delta P1.2: 8px inset, 12px radius, 1.5px
        // focus border at 64% alpha, accent wash at
        // 10%, "Drop files to attach" pill.
        assert_eq!(INSET, 8.0);
        assert_eq!(RADIUS, 12.0);
        assert_eq!(BORDER, 1.5);
        assert_eq!(BORDER_ALPHA, 0.64);
        assert_eq!(WASH_ALPHA, 0.10);
        assert_eq!(LABEL, "Drop files to attach");
    }

    #[test]
    fn pill_centres_in_thread_and_above_the_new_chat_composer() {
        assert_eq!(Kind::Thread.pill_center_y(), 0.5);
        let new_chat = Kind::NewChat.pill_center_y();
        assert!(new_chat < 0.5, "above the composer card, not pane centre");
        assert!(new_chat > 0.0, "still inside the pane");
    }

    #[test]
    fn overlay_builds_for_both_panes_and_modes() {
        // Paint-only surface construction must not
        // depend on pane kind or theme variant.
        for mode in [crate::Mode::Light, crate::Mode::Dark] {
            let t = Tokens::of(mode);
            drop(overlay(t, Kind::Thread));
            drop(overlay(t, Kind::NewChat));
        }
    }
}
