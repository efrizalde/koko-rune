//! Prompt recall (v1 `composer/promptDraft.ts`
//! `recallHistory`/`recallUp`/`recallDown`/
//! `recallEdited` at `7d6028d`): ↑ in an empty
//! composer walks the thread's sent prompts
//! shell-style, ↓ walks back and past the newest
//! restores the draft browsing started from.
//! Editing a recalled prompt ends the walk.
//!
//! Text-only slice: the port holds no message
//! parts client-side, so a recalled prompt is its
//! token text (`@path`, `$skill`, `@"label"`,
//! `#42` rebuilt by the transcript fold) without
//! v1's chip references or attachment seeds.
//! Attachments and quote chips already in the
//! composer are never touched by the walk, so
//! they ride beside the recalled text and come
//! back exactly on restore, as v1 keeps them.

/// One history entry: daemon message id + the
/// prompt's token text.
pub type Entry = (String, String);

/// The thread's sent prompts, oldest first
/// (v1 `recallHistory`): a prompt that rebuilds
/// to no text (system row alone, attachment-only)
/// is not history, and consecutive duplicates
/// list once, as a shell history does; the same
/// prompt sent again after another lists again.
/// An id seen twice (a refold overlapping the
/// walk's freeze) lists once.
#[must_use]
pub fn history(prompts: impl IntoIterator<Item = Entry>) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    for (id, text) in prompts {
        if text.trim().is_empty() {
            continue;
        }
        if !id.is_empty() && out.iter().any(|(seen, _)| *seen == id) {
            continue;
        }
        if out.last().is_some_and(|(_, prev)| *prev == text) {
            continue;
        }
        out.push((id, text));
    }
    out
}

/// Which arrow pressed (v1 `direction`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
}

/// What one arrow press does (v1 `RecallStep`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Show this history text in the composer.
    Show(String),
    /// Browsing ended past the newest entry:
    /// put back the draft browsing started from.
    Restore(String),
    /// Browsing, consumed without moving: ↑
    /// on the oldest entry must not move the
    /// caret (v1 `stay`).
    Stay,
    /// Not recall's key: the caret moves.
    None,
}

/// One walk, frozen at its first ↑ (v1
/// `Composer.tsx` freezes the history so
/// streaming blocks cannot shift it mid-browse).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recall {
    /// Thread the walk belongs to; another
    /// thread's composer starts fresh.
    thread: String,
    history: Vec<Entry>,
    /// Index being shown; `None` = not browsing.
    index: Option<usize>,
    /// Draft text browsing started from.
    saved: String,
    /// History text currently shown; an edit
    /// that changes it ends the walk.
    shown: String,
}

impl Recall {
    /// An edit (or a send/stash/edit-queued load)
    /// that changed the text ends the walk: the
    /// recalled prompt is a normal draft from
    /// there (v1 `recallEdited`).
    pub fn edited(&mut self, text: &str) {
        if self.index.is_some() && text != self.shown {
            *self = Self::default();
        }
    }

    /// ↑: from an empty composer recall the
    /// newest prompt, again walks older.
    /// `build` freezes the history on the first
    /// press only. Browsing starts only with no
    /// text: ↑ in a draft moves the caret.
    /// Attachments alone do not block it.
    pub fn up(&mut self, thread: &str, current: &str, build: impl FnOnce() -> Vec<Entry>) -> Step {
        if self.thread != thread {
            *self = Self::default();
        }
        self.edited(current);
        if self.index.is_none() {
            if !current.trim().is_empty() {
                return Step::None;
            }
            let history = build();
            if history.is_empty() {
                return Step::None;
            }
            self.thread = thread.to_owned();
            self.saved = current.to_owned();
            self.index = Some(history.len() - 1);
            self.shown.clone_from(&history[history.len() - 1].1);
            self.history = history;
            return Step::Show(self.shown.clone());
        }
        let index = self.index.unwrap_or(0);
        if index == 0 {
            return Step::Stay;
        }
        self.index = Some(index - 1);
        self.shown.clone_from(&self.history[index - 1].1);
        Step::Show(self.shown.clone())
    }

    /// ↓: walk back toward the newest, and past
    /// it restore the starting draft. Not
    /// browsing = not recall's key.
    pub fn down(&mut self, thread: &str, current: &str) -> Step {
        if self.thread != thread {
            *self = Self::default();
            return Step::None;
        }
        self.edited(current);
        let Some(index) = self.index else {
            return Step::None;
        };
        if index + 1 >= self.history.len() {
            let saved = std::mem::take(&mut self.saved);
            *self = Self::default();
            return Step::Restore(saved);
        }
        self.index = Some(index + 1);
        self.shown.clone_from(&self.history[index + 1].1);
        Step::Show(self.shown.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::{Recall, Step, history};

    fn entries() -> Vec<(String, String)> {
        history([
            ("m1".into(), "first".into()),
            ("m2".into(), "second".into()),
        ])
    }

    #[test]
    fn history_skips_empty_and_consecutive_duplicates() {
        // v1 recallHistory cases: system-only /
        // attachment-only prompts rebuild to no
        // text and stay out; consecutive
        // duplicates list once, a repeat after
        // another prompt lists again; a refolded
        // id lists once.
        let out = history([
            ("m1".into(), "again".into()),
            ("m2".into(), "again".into()),
            ("m3".into(), String::new()),
            ("m4".into(), "  ".into()),
            ("m5".into(), "other".into()),
            ("m6".into(), "again".into()),
            ("m6".into(), "again".into()),
        ]);
        let ids: Vec<&str> = out.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(ids, ["m1", "m5", "m6"]);
    }

    #[test]
    fn up_walks_older_down_restores_starting_draft() {
        // v1 recall walk case, verbatim shape.
        let mut recall = Recall::default();
        assert_eq!(recall.up("t1", "", entries), Step::Show("second".into()));
        assert_eq!(
            recall.up("t1", "second", entries),
            Step::Show("first".into())
        );
        // ↑ on the oldest entry is consumed
        // without moving, so the caret stays.
        assert_eq!(recall.up("t1", "first", entries), Step::Stay);
        assert_eq!(recall.down("t1", "first"), Step::Show("second".into()));
        assert_eq!(recall.down("t1", "second"), Step::Restore(String::new()));
        assert_eq!(recall.down("t1", ""), Step::None);
    }

    #[test]
    fn up_in_a_draft_does_not_start_and_an_edit_ends_the_walk() {
        let mut recall = Recall::default();
        assert_eq!(recall.up("t1", "typing", entries), Step::None);
        assert_eq!(recall.up("t1", "", entries), Step::Show("second".into()));
        // Edited recalled text is a normal draft:
        // ↓ moves the caret, ↑ does not resume.
        assert_eq!(recall.down("t1", "second!"), Step::None);
        assert_eq!(recall.up("t1", "second!", entries), Step::None);
    }

    #[test]
    fn whitespace_starting_draft_comes_back_exactly() {
        // Attachments alone do not block the walk
        // (the composer keeps them untouched);
        // the saved text restores byte-exact.
        let mut recall = Recall::default();
        assert_eq!(recall.up("t1", " \n", entries), Step::Show("second".into()));
        assert_eq!(recall.down("t1", "second"), Step::Restore(" \n".into()));
    }

    #[test]
    fn another_thread_starts_fresh_and_empty_history_passes_through() {
        let mut recall = Recall::default();
        assert_eq!(recall.up("t1", "", entries), Step::Show("second".into()));
        assert_eq!(recall.down("t2", "second"), Step::None);
        assert_eq!(recall.up("t2", "", entries), Step::Show("second".into()));
        let mut recall = Recall::default();
        assert_eq!(recall.up("t1", "", Vec::new), Step::None);
    }
}
