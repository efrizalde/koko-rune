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
//! stash until restored there. Persisted like
//! v1's `koko.composer.stashes` preference, in
//! own-KokoRune `composer-stashes.json` beside
//! the other device-local prefs (never v1's
//! `~/.koko`); seeded scenes never read or write
//! it. A corrupt file loads as an empty stash
//! and is only replaced on the next real change
//! (v1 persist moves it aside instead; named in
//! docs/composer-r32.md).

use serde_json::{Value, json};

use crate::quote::{Intent, TerminalQuote, quote_preview};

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

    /// Where an entry sits (oldest-first), so a
    /// delete Undo puts it back in place.
    pub fn position(&self, id: u64) -> Option<usize> {
        self.entries.iter().position(|entry| entry.id == id)
    }

    /// Put an entry back at its old place (delete
    /// Undo, v1 `undoToast`); false when full.
    pub fn insert_at(&mut self, at: usize, entry: StashEntry) -> bool {
        if self.entries.len() >= STASH_LIMIT {
            return false;
        }
        self.entries.insert(at.min(self.entries.len()), entry);
        true
    }

    /// Next free entry id after a load, so a
    /// restored stash never reissues an id.
    pub fn next_key(&self) -> u64 {
        self.entries
            .iter()
            .map(|entry| entry.id)
            .max()
            .map_or(1, |id| id.saturating_add(1).max(1))
    }

    /// Highest quote-chip id held, so chips
    /// restored after a restart never collide
    /// with freshly staged ones.
    pub fn max_quote_key(&self) -> u64 {
        self.entries
            .iter()
            .flat_map(|entry| entry.quotes.iter().map(|quote| quote.id))
            .max()
            .unwrap_or(0)
    }

    /// The persisted document: entries oldest-first
    /// (v1 `savePreference('koko.composer.stashes')`).
    pub fn to_json(&self) -> Value {
        Value::Array(self.entries.iter().map(entry_json).collect())
    }

    /// Entries from a persisted document. Malformed
    /// rows are skipped, absent `quotes` (entries
    /// stashed before chips rode along, v1) reads
    /// as none, and an over-long file keeps its
    /// newest hundred, the store's own bound.
    pub fn parse(value: &Value) -> Self {
        let mut entries: Vec<StashEntry> = value
            .as_array()
            .map(|rows| rows.iter().filter_map(parse_entry).collect())
            .unwrap_or_default();
        if entries.len() > STASH_LIMIT {
            entries.drain(..entries.len() - STASH_LIMIT);
        }
        Self { entries }
    }

    /// Load from own-KokoRune
    /// `composer-stashes.json`; missing or
    /// unreadable is an empty stash, never an
    /// error surface (v1 persist load).
    pub fn load() -> Self {
        Self::load_from(&stash_path())
    }

    fn load_from(path: &std::path::Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .map_or_else(Self::default, |value| Self::parse(&value))
    }

    /// Persist every change (v1 `publish` saves on
    /// add/remove); temp file + rename so a crash
    /// mid-write keeps the old file. Failure is
    /// returned so the caller can name it instead
    /// of pretending the stash stuck.
    pub fn save(&self) -> Result<(), String> {
        self.save_to(&stash_path())
    }

    fn save_to(&self, path: &std::path::Path) -> Result<(), String> {
        let root = path.parent().ok_or("no app data directory")?;
        std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, self.to_json().to_string()).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }
}

/// Own-KokoRune stash file, beside the other
/// device-local prefs; never v1's `~/.koko`.
fn stash_path() -> std::path::PathBuf {
    crate::bundle::app_root().join("composer-stashes.json")
}

fn entry_json(entry: &StashEntry) -> Value {
    json!({
        "id": entry.id,
        "at": entry.at,
        "text": entry.text,
        "attachments": entry.attachments.iter().map(|a| json!({
            "name": a.name,
            "image": a.image,
            "asset_id": a.asset_id,
            "media_type": a.media_type,
            "size": a.size,
        })).collect::<Vec<_>>(),
        "quotes": entry.quotes.iter().map(quote_json).collect::<Vec<_>>(),
        "thread_id": entry.thread_id,
    })
}

fn quote_json(quote: &TerminalQuote) -> Value {
    json!({
        "id": quote.id,
        "thread_id": quote.thread_id,
        "text": quote.text,
        "truncated": quote.truncated,
        "comment": quote.comment,
        "intent": match quote.intent {
            Intent::Explain => "explain",
            Intent::Fix => "fix",
        },
        "cwd": quote.cwd,
        "command": quote.command,
        "exit_code": quote.exit_code,
        "omitted": quote.omitted,
    })
}

fn text_of<'a>(row: &'a Value, key: &str) -> Option<&'a str> {
    row.get(key).and_then(Value::as_str)
}

fn parse_entry(row: &Value) -> Option<StashEntry> {
    Some(StashEntry {
        id: row.get("id")?.as_u64()?,
        at: text_of(row, "at")?.to_owned(),
        text: text_of(row, "text")?.to_owned(),
        attachments: row
            .get("attachments")
            .and_then(Value::as_array)
            .map(|rows| rows.iter().filter_map(parse_attachment).collect())
            .unwrap_or_default(),
        quotes: row
            .get("quotes")
            .and_then(Value::as_array)
            .map(|rows| rows.iter().filter_map(parse_quote).collect())
            .unwrap_or_default(),
        thread_id: text_of(row, "thread_id").map(str::to_owned),
    })
}

fn parse_attachment(row: &Value) -> Option<StashedAttachment> {
    Some(StashedAttachment {
        name: text_of(row, "name")?.to_owned(),
        image: row.get("image").and_then(Value::as_bool).unwrap_or(false),
        asset_id: text_of(row, "asset_id").unwrap_or_default().to_owned(),
        media_type: text_of(row, "media_type").unwrap_or_default().to_owned(),
        size: row.get("size").and_then(Value::as_u64).unwrap_or(0),
    })
}

fn parse_quote(row: &Value) -> Option<TerminalQuote> {
    Some(TerminalQuote {
        id: row.get("id")?.as_u64()?,
        thread_id: text_of(row, "thread_id")?.to_owned(),
        text: text_of(row, "text")?.to_owned(),
        truncated: row
            .get("truncated")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        comment: text_of(row, "comment").unwrap_or_default().to_owned(),
        intent: match text_of(row, "intent") {
            Some("fix") => Intent::Fix,
            _ => Intent::Explain,
        },
        cwd: text_of(row, "cwd").unwrap_or_default().to_owned(),
        command: text_of(row, "command").map(str::to_owned),
        exit_code: row
            .get("exit_code")
            .and_then(Value::as_i64)
            .and_then(|code| i32::try_from(code).ok()),
        omitted: row
            .get("omitted")
            .and_then(Value::as_u64)
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(0),
        expanded: false,
    })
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

    #[test]
    fn entries_survive_a_save_and_load_round_trip() {
        let mut held = entry(7, "fix it");
        held.thread_id = Some("thread-1".to_owned());
        held.attachments.push(StashedAttachment {
            name: "log.txt".to_owned(),
            image: false,
            asset_id: "asset-1".to_owned(),
            media_type: "text/plain".to_owned(),
            size: 42,
        });
        held.quotes.push(quote("thread-1", "check this"));
        let mut stashes = StashStore::default();
        assert!(stashes.add(entry(3, "older")));
        assert!(stashes.add(held));
        let dir = std::env::temp_dir().join(format!("koko-rune-stash-{}", std::process::id()));
        let path = dir.join("composer-stashes.json");
        stashes.save_to(&path).expect("save");
        let loaded = StashStore::load_from(&path);
        assert_eq!(loaded.to_json(), stashes.to_json());
        assert_eq!(loaded.next_key(), 8, "ids never reissued");
        assert_eq!(loaded.max_quote_key(), 1);
        drop(std::fs::remove_dir_all(&dir));
    }

    #[test]
    fn a_corrupt_or_legacy_file_loads_what_it_can() {
        // Not an array at all: empty, never an error.
        assert!(StashStore::parse(&json!({"nope": true})).is_empty());
        // Absent quotes (pre-chip entries) and a
        // malformed row: the good entry still loads.
        let loaded = StashStore::parse(&json!([
            {"id": 1, "at": "2026-01-01T00:00:00Z", "text": "old"},
            {"id": "x", "text": "broken"},
            {"id": 2, "at": "2026-01-01T00:00:00Z", "text": "new", "quotes": []},
        ]));
        let ids: Vec<u64> = loaded.list().iter().map(|entry| entry.id).collect();
        assert_eq!(ids, [2, 1]);
        assert!(loaded.get(1).expect("kept").quotes.is_empty());
        // Over the bound: newest hundred kept.
        let rows: Vec<Value> = (0..=STASH_LIMIT as u64)
            .map(|id| json!({"id": id, "at": "t", "text": "p"}))
            .collect();
        let loaded = StashStore::parse(&Value::Array(rows));
        assert_eq!(loaded.len(), STASH_LIMIT);
        assert!(loaded.get(0).is_none(), "oldest past the bound goes");
    }

    #[test]
    fn delete_undo_puts_the_entry_back_in_place() {
        let mut stashes = StashStore::default();
        for id in 1..=3 {
            assert!(stashes.add(entry(id, "prompt")));
        }
        let at = stashes.position(2).expect("held");
        let gone = stashes.remove(2).expect("removed");
        assert!(stashes.insert_at(at, gone));
        let ids: Vec<u64> = stashes.list().iter().map(|entry| entry.id).collect();
        assert_eq!(ids, [3, 2, 1]);
    }
}
