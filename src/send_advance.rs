//! Send-and-advance target choice (v1
//! `composer/sendAdvance.ts` at 4dcaca7,
//! `nextVisibleThreadId`): the next thread in
//! visible sidebar order after the one just sent
//! from, or `None` after the last visible thread
//! (the caller opens a new draft). Child rows are
//! never in `visible` (the caller lists top-level
//! rows only, as v1's `visibleThreadIds` does), so
//! they are never advance targets.

/// The next visible thread after `current`, or
/// `None` when it is the last one. A current
/// thread the visible rows leave out (a filter
/// hides it while it is open, its project is
/// collapsed) advances by the full list's own
/// order to the next thread the rows do show; a
/// current thread in neither list advances to the
/// first visible thread.
pub fn next_visible<'a>(visible: &[&'a str], all: &[&str], current: &str) -> Option<&'a str> {
    if let Some(at) = visible.iter().position(|id| *id == current) {
        return visible.get(at + 1).copied();
    }
    let Some(from) = all.iter().position(|id| *id == current) else {
        return visible.first().copied();
    };
    all[from + 1..]
        .iter()
        .find(|id| visible.contains(id))
        .and_then(|id| visible.iter().find(|shown| *shown == id).copied())
}

#[cfg(test)]
mod tests {
    use super::next_visible;

    #[test]
    fn follows_visible_rows_across_projects_recents_last() {
        // v1 sendAdvance.test.ts: projects a then b,
        // the free chat (Recents) last; after the
        // last thread there is no next (new draft).
        let visible = ["a1", "a2", "b1", "chat"];
        let all = ["a1", "a2", "b1", "chat"];
        assert_eq!(next_visible(&visible, &all, "a1"), Some("a2"));
        assert_eq!(next_visible(&visible, &all, "a2"), Some("b1"));
        assert_eq!(next_visible(&visible, &all, "b1"), Some("chat"));
        assert_eq!(next_visible(&visible, &all, "chat"), None);
    }

    #[test]
    fn collapsed_or_filtered_rows_are_not_next() {
        // A collapsed project's threads and a
        // filter-hidden current thread: the hidden
        // current advances by list order to the
        // next shown one.
        let all = ["a1", "a2", "b1", "chat"];
        assert_eq!(
            next_visible(&["a1", "a2", "chat"], &all, "a2"),
            Some("chat")
        );
        let working = ["a1", "a2", "b1"];
        assert_eq!(next_visible(&["a1", "b1"], &working, "a2"), Some("b1"));
        assert_eq!(next_visible(&["a1", "b1"], &working, "b1"), None);
    }

    #[test]
    fn unknown_current_advances_to_first_visible() {
        assert_eq!(next_visible(&["a1", "b1"], &["x"], "gone"), Some("a1"));
        assert_eq!(next_visible(&[], &["x"], "gone"), None);
    }
}
