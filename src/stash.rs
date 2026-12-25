//! The prompt stash (v1 `composer/stash.ts` at
//! `f568c48`, PR #1756): drafts set aside on
//! purpose, with their attachments and quote
//! chips, to restore later — from any composer.
//! Bounded at a hundred entries, and never
//! silently pruned: a full stash refuses the next
//! draft until the person restores or deletes
//! one. Quote chips ride the entry, comments
//! included, in draft order; a quote tied to
//! another conversation keeps its prompt in the
//! stash until restored there. The store is
//! in-memory for now; v1 persists it under
//! `koko.composer.stashes` (leftover, named in
//! docs/composer-r31.md).

use crate::quote::{TerminalQuote, quote_preview};

/// Entries the stash holds (v1 `STASH_LIMIT`).
pub const STASH_LIMIT: usize = 100;

/// An attachment as the composer holds it (v1
/// `StashedAttachment`, minus the fields rune
/// attachments don't carry yet).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StashedAttachment {
    /// File name, for the chip and the preview.
    pub name: String,
    /// Paints as an image chip.
    pub image: bool,
    /// Uploaded asset id; empty when the upload
    /// failed (restores as a failed chip).
    pub asset_id: String,
    /// Wire media type.
    pub media_type: String,
    /// Byte size.
    pub size: u64,
}

/// One set-aside draft (v1 `StashEntry`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StashEntry {
    /// Entry identity (composer-local).
    pub id: u64,
    /// When it was stashed (ISO), for the list.
    pub at: String,
    /// Draft text.
    pub text: String,
    /// Attachments held with the draft.
    pub attachments: Vec<StashedAttachment>,
    /// Citation chips held above the composer,
    /// comments included, in draft order.
    pub quotes: Vec<TerminalQuote>,
    /// The thread the draft was written in, when
    /// there was one.
    pub thread_id: Option<String>,
}

impl StashEntry {
    /// A quote tied to another conversation stays
    /// in the stash with its prompt (v1
    /// `restoreStash` + `quoteFitsDraft`): rune
    /// terminal chips belong to their thread, so
    /// every chip must belong to the open one.
    pub fn fits_thread(&self, thread_id: &str) -> bool {
        self.quotes.iter().all(|quote| quote.thread_id == thread_id)
    }
}

/// The stash store (v1 `createStashStore`):
/// entries oldest-first inside, listed newest
/// first.
#[derive(Debug, Default)]
pub struct StashStore {
    entries: Vec<StashEntry>,
}

impl StashStore {
    /// Newest first, for the list.
    pub fn list(&self) -> Vec<&StashEntry> {
        self.entries.iter().rev().collect()
    }

    /// Entries held.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Nothing held.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// False when the stash is full: nothing is
    /// dropped to make room.
    pub fn add(&mut self, entry: StashEntry) -> bool {
        if self.entries.len() >= STASH_LIMIT {
            return false;
        }
        self.entries.push(entry);
        true
    }

    /// Take an entry out (restore or delete);
    /// `None` when it is already gone.
    pub fn remove(&mut self, id: u64) -> Option<StashEntry> {
        let at = self.entries.iter().position(|entry| entry.id == id)?;
        Some(self.entries.remove(at))
    }

    /// One entry by id, still held.
    pub fn get(&self, id: u64) -> Option<&StashEntry> {
        self.entries.iter().find(|entry| entry.id == id)
    }
}

/// One line for the stash list: the prompt's
/// first words, its files, or its quote (v1
/// `stashPreview`).
pub fn stash_preview(entry: &StashEntry) -> String {
    let text = entry.text.split_whitespace().collect::<Vec<_>>().join(" ");
    if !text.is_empty() {
        // v1 counts UTF-16 units and clips at 79.
        if text.chars().map(char::len_utf16).sum::<usize>() > 80 {
            let mut units = 0;
            let mut end = 0;
            for (at, ch) in text.char_indices() {
                if units + ch.len_utf16() > 79 {
                    break;
                }
                units += ch.len_utf16();
                end = at + ch.len_utf8();
            }
            return format!("{}…", &text[..end]);
        }
        return text;
    }
    if !entry.attachments.is_empty() {
        return entry
            .attachments
            .iter()
            .map(|attachment| attachment.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
    }
    match entry.quotes.first() {
        Some(quote) => quote_preview(&quote.text, 80),
        None => "Empty prompt".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quote::{Intent, make_terminal_quote};

    fn entry(id: u64, text: &str) -> StashEntry {
        StashEntry {
            id,
            at: "2026-01-01T00:00:00Z".to_owned(),
            text: text.to_owned(),
            attachments: Vec::new(),
            quotes: Vec::new(),
            thread_id: None,
        }
    }

    fn quote(thread_id: &str, comment: &str) -> TerminalQuote {
        let mut quote = make_terminal_quote(
            1,
            thread_id.to_owned(),
            Intent::Explain,
            "/work".into(),
            None,
            None,
            "the retry loop never backs off",
        )
        .expect("chip");
        quote.comment = comment.to_owned();
        quote
    }

    // v1 stash.test.ts, ported case for case.
    #[test]
    fn entries_list_newest_first() {
        let mut stashes = StashStore::default();
        assert!(stashes.add(entry(1, "prompt a")));
        assert!(stashes.add(entry(2, "prompt b")));
        let ids: Vec<u64> = stashes.list().iter().map(|entry| entry.id).collect();
        assert_eq!(ids, [2, 1]);
        assert!(stashes.remove(2).is_some());
        let ids: Vec<u64> = stashes.list().iter().map(|entry| entry.id).collect();
        assert_eq!(ids, [1]);
        assert!(stashes.remove(2).is_none(), "already gone");
    }

    #[test]
    fn a_full_stash_refuses_instead_of_dropping_the_oldest() {
        let mut stashes = StashStore::default();
        for id in 0..STASH_LIMIT as u64 {
            assert!(stashes.add(entry(id, "prompt")));
        }
        assert!(!stashes.add(entry(999, "overflow")));
        assert_eq!(stashes.len(), STASH_LIMIT);
        assert!(stashes.get(0).is_some(), "oldest kept");
        assert!(stashes.remove(0).is_some());
        assert!(stashes.add(entry(999, "overflow")));
    }

    #[test]
    fn the_preview_names_the_prompt_or_its_files() {
        assert_eq!(
            stash_preview(&entry(1, "  fix   the\nlogin  ")),
            "fix the login"
        );
        let mut files = entry(2, "");
        files.attachments.push(StashedAttachment {
            name: "log.txt".to_owned(),
            image: false,
            asset_id: "x".to_owned(),
            media_type: "text/plain".to_owned(),
            size: 1,
        });
        assert_eq!(stash_preview(&files), "log.txt");
        assert_eq!(stash_preview(&entry(3, "")), "Empty prompt");
        let long = entry(4, &"y".repeat(90));
        assert_eq!(stash_preview(&long), format!("{}…", "y".repeat(79)));
    }

    #[test]
    fn a_quote_only_prompt_previews_its_quote_and_keeps_its_chips() {
        let mut held = entry(3, "");
        held.quotes.push(quote("thread-1", "check this"));
        assert_eq!(stash_preview(&held), "the retry loop never backs off");
        let mut stashes = StashStore::default();
        assert!(stashes.add(held));
        let listed = stashes.list()[0];
        assert_eq!(listed.quotes.len(), 1);
        assert_eq!(listed.quotes[0].comment, "check this");
        // The chip is tied to its conversation.
        assert!(listed.fits_thread("thread-1"));
        assert!(!listed.fits_thread("thread-2"));
    }
}
