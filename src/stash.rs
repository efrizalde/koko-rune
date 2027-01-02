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
//! it. A corrupt file is moved aside under a
//! dated `.corrupt-` suffix before any fresh
//! write can replace it, and the person is told
//! once where it went; if it cannot be moved
//! aside, nothing is written over it this
//! session (v1 `shell/persist.ts`
//! `readStateFile`, docs/stash-corrupt-r35.md).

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
    /// Restored from a sent prompt (#1878): the upload
    /// belongs to the original thread, so draft cleanup
    /// never deletes it. Absent/false on a fresh pick.
    pub borrowed: bool,
    /// Pasted-text identity (v1 draft `hash`):
    /// kept so a restored chip matches a duplicate
    /// paste with no local text. `None` on a
    /// picked file, which v1 gives no hash.
    pub hash: Option<String>,
    /// Picked/dropped file identity (v1 `path`):
    /// kept so a chip restored from the stash or
    /// the persisted draft still dedupes a second
    /// pick of the same file. `None` on a paste
    /// (v1's data-URI path; the hash is its
    /// identity here), a borrowed chip, or a row
    /// saved before the path rode along.
    pub path: Option<String>,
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
    /// The stash file existed but could not be
    /// moved aside: never write over it this
    /// session (v1 persist `blocked`).
    blocked: bool,
    /// One startup notice for an unreadable
    /// stash file, taken once (v1
    /// `takeStateFileNotice`).
    notice: Option<String>,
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
        Self {
            entries,
            ..Self::default()
        }
    }

    /// Load from own-KokoRune
    /// `composer-stashes.json`. A missing file is
    /// a first launch and reads as empty; a file
    /// that exists but does not parse as the
    /// entry array is preserved under a dated
    /// name and reads as empty (v1 persist
    /// `readStateFile`).
    pub fn load() -> Self {
        Self::load_from_at(&stash_path(), crate::daemon::now_unix())
    }

    fn load_from_at(path: &std::path::Path, at_unix: i64) -> Self {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Self::default();
            }
            Err(_) => return Self::preserve_unreadable(path, at_unix),
        };
        match serde_json::from_str::<Value>(&text) {
            Ok(value) if value.is_array() => Self::parse(&value),
            _ => Self::preserve_unreadable(path, at_unix),
        }
    }

    /// Move an unreadable stash file aside under
    /// its dated name (never overwritten), keep
    /// only the newest preserved copies, and
    /// hold the one notice naming where it went.
    /// When it cannot be moved, the store is
    /// blocked: saves refuse instead of writing
    /// over it (v1 `preserveUnreadable`).
    fn preserve_unreadable(path: &std::path::Path, at_unix: i64) -> Self {
        let preserved = preserved_path(path, at_unix);
        if std::fs::rename(path, &preserved).is_err() {
            return Self {
                blocked: true,
                notice: Some(
                    "Saved drafts could not be read \u{2014} the saved stash file was \
                     unreadable and could not be moved aside, so it was left untouched. \
                     Drafts typed now are kept for this session only."
                        .to_owned(),
                ),
                ..Self::default()
            };
        }
        prune_preserved(path);
        Self {
            notice: Some(format!(
                "Saved drafts could not be read \u{2014} the saved stash file was \
                 unreadable, so it was kept as {}. New drafts will save normally.",
                preserved.display()
            )),
            ..Self::default()
        }
    }

    /// The one startup notice for an unreadable
    /// stash file, or none. Taken once (v1
    /// `takeStateFileNotice`).
    pub fn take_notice(&mut self) -> Option<String> {
        self.notice.take()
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
        if self.blocked {
            return Err("the unreadable stash file was left untouched this session".to_owned());
        }
        let root = path.parent().ok_or("no app data directory")?;
        std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, self.to_json().to_string()).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }
}

/// How many dated copies of an unreadable
/// stash file are kept (v1 `PRESERVED_KEEP`).
const PRESERVED_KEEP: usize = 3;

/// The dated name an unreadable stash file is
/// preserved under (v1
/// `preservedStateFileName`):
/// `composer-stashes.json.corrupt-2026-12-10T21-45-30`.
pub(crate) fn preserved_path(path: &std::path::Path, at_unix: i64) -> std::path::PathBuf {
    let stamp = crate::daemon::rfc3339_utc(at_unix)
        .trim_end_matches('Z')
        .replace(':', "-");
    let mut name = path.as_os_str().to_owned();
    name.push(format!(".corrupt-{stamp}"));
    std::path::PathBuf::from(name)
}

/// Drop all but the newest preserved copies
/// beside `path`. Best effort: pruning is
/// housekeeping, the preserved file matters
/// more (v1 `prunePreservedStateFiles`).
pub(crate) fn prune_preserved(path: &std::path::Path) {
    let (Some(dir), Some(file)) = (path.parent(), path.file_name()) else {
        return;
    };
    let prefix = format!("{}.corrupt-", file.to_string_lossy());
    let Ok(rows) = std::fs::read_dir(dir) else {
        return;
    };
    let mut copies: Vec<String> = rows
        .filter_map(Result::ok)
        .map(|row| row.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(&prefix))
        .collect();
    copies.sort();
    let excess = copies.len().saturating_sub(PRESERVED_KEEP);
    for name in copies.into_iter().take(excess) {
        drop(std::fs::remove_file(dir.join(name)));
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
        "attachments": entry.attachments.iter().map(attachment_json).collect::<Vec<_>>(),
        "quotes": entry.quotes.iter().map(quote_json).collect::<Vec<_>>(),
        "thread_id": entry.thread_id,
    })
}

pub(crate) fn quote_json(quote: &TerminalQuote) -> Value {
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
        "source": match quote.source {
            crate::quote::Source::Message => "message",
            crate::quote::Source::Terminal => "terminal",
        },
        "source_id": quote.source_id,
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

/// One attachment as persisted (shared with
/// composer drafts, r60): borrowed rides only
/// when set (v1 spread, #1878); a fresh
/// attachment writes no marker.
pub(crate) fn attachment_json(a: &StashedAttachment) -> Value {
    let mut row = json!({
        "name": a.name,
        "image": a.image,
        "asset_id": a.asset_id,
        "media_type": a.media_type,
        "size": a.size,
    });
    if a.borrowed {
        row["borrowed"] = json!(true);
    }
    if let Some(hash) = &a.hash {
        row["hash"] = json!(hash);
    }
    if let Some(path) = &a.path {
        row["path"] = json!(path);
    }
    row
}

pub(crate) fn parse_attachment(row: &Value) -> Option<StashedAttachment> {
    Some(StashedAttachment {
        name: text_of(row, "name")?.to_owned(),
        image: row.get("image").and_then(Value::as_bool).unwrap_or(false),
        asset_id: text_of(row, "asset_id").unwrap_or_default().to_owned(),
        media_type: text_of(row, "media_type").unwrap_or_default().to_owned(),
        size: row.get("size").and_then(Value::as_u64).unwrap_or(0),
        borrowed: row
            .get("borrowed")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        hash: text_of(row, "hash")
            .filter(|hash| !hash.is_empty())
            .map(str::to_owned),
        path: text_of(row, "path")
            .filter(|path| !path.is_empty())
            .map(str::to_owned),
    })
}

pub(crate) fn parse_quote(row: &Value) -> Option<TerminalQuote> {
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
        // Rows saved before message quotes read as
        // terminal chips, as they were.
        source: match text_of(row, "source") {
            Some("message") => crate::quote::Source::Message,
            _ => crate::quote::Source::Terminal,
        },
        source_id: text_of(row, "source_id").unwrap_or_default().to_owned(),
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
            borrowed: false,
            hash: None,
            path: None,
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
            borrowed: true,
            hash: Some("a9993e364706816aba3e25717850c26c9cd0d89d".to_owned()),
            path: Some("/home/grope/log.txt".to_owned()),
        });
        held.quotes.push(quote("thread-1", "check this"));
        let mut stashes = StashStore::default();
        assert!(stashes.add(entry(3, "older")));
        assert!(stashes.add(held));
        let dir = std::env::temp_dir().join(format!("koko-rune-stash-{}", std::process::id()));
        let path = dir.join("composer-stashes.json");
        stashes.save_to(&path).expect("save");
        let loaded = StashStore::load_from_at(&path, 0);
        assert_eq!(loaded.to_json(), stashes.to_json());
        // The borrowed marker survives the round trip
        // (#1878); the older entry's attachments stay fresh.
        assert!(loaded.get(7).expect("held").attachments[0].borrowed);
        assert_eq!(
            loaded.get(7).expect("held").attachments[0].hash.as_deref(),
            Some("a9993e364706816aba3e25717850c26c9cd0d89d"),
            "kept hash survives the round trip"
        );
        assert_eq!(
            loaded.get(7).expect("held").attachments[0].path.as_deref(),
            Some("/home/grope/log.txt"),
            "kept path survives the round trip"
        );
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
    // v1 persist.test.ts preservation cases,
    // ported to the stash file (an entry array
    // where v1's state file holds an object).
    fn scratch(tag: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("koko-rune-stash-{tag}-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(&dir).expect("scratch dir");
        dir.join("composer-stashes.json")
    }

    #[test]
    fn a_missing_stash_file_reads_as_a_first_launch() {
        let path = scratch("missing");
        let mut loaded = StashStore::load_from_at(&path, 0);
        assert!(loaded.is_empty());
        assert!(loaded.take_notice().is_none());
        assert!(!path.exists(), "nothing created");
        drop(std::fs::remove_dir_all(path.parent().expect("dir")));
    }

    #[test]
    fn a_corrupt_stash_file_is_moved_aside_not_overwritten() {
        let path = scratch("corrupt");
        let torn = "[{\"id\":1,\"text\":\"do not lose me\"";
        std::fs::write(&path, torn).expect("write torn");
        // 2026-12-10T21:45:30Z, the v1 test date.
        let mut loaded = StashStore::load_from_at(&path, 1_796_939_130);
        assert!(loaded.is_empty());
        assert!(!path.exists(), "moved aside");
        let preserved = path.with_file_name("composer-stashes.json.corrupt-2026-12-10T21-45-30");
        assert_eq!(
            std::fs::read_to_string(&preserved).expect("preserved"),
            torn
        );
        let notice = loaded.take_notice().expect("one notice");
        assert!(notice.contains("Saved drafts could not be read"));
        assert!(notice.contains(&preserved.display().to_string()));
        assert!(loaded.take_notice().is_none(), "taken once");
        // Fresh saves after preservation leave the
        // preserved copy alone (v1 case).
        assert!(loaded.add(entry(2, "new")));
        loaded.save_to(&path).expect("save fresh");
        assert_eq!(
            std::fs::read_to_string(&preserved).expect("preserved"),
            torn
        );
        assert_eq!(StashStore::load_from_at(&path, 0).len(), 1);
        drop(std::fs::remove_dir_all(path.parent().expect("dir")));
    }

    #[test]
    fn stash_state_that_is_not_an_array_is_preserved_the_same_way() {
        let path = scratch("not-array");
        std::fs::write(&path, "{\"not\":\"state\"}").expect("write");
        let mut loaded = StashStore::load_from_at(&path, 1_796_939_130);
        assert!(loaded.is_empty());
        assert!(!path.exists());
        assert!(loaded.take_notice().is_some());
        drop(std::fs::remove_dir_all(path.parent().expect("dir")));
    }

    #[test]
    fn preservation_keeps_only_the_newest_copies() {
        let path = scratch("prune");
        let dir = path.parent().expect("dir").to_path_buf();
        for stamp in [
            "2026-12-01T00-00-00",
            "2026-12-02T00-00-00",
            "2026-12-03T00-00-00",
            "2026-12-04T00-00-00",
            "2026-12-05T00-00-00",
        ] {
            std::fs::write(
                dir.join(format!("composer-stashes.json.corrupt-{stamp}")),
                "x",
            )
            .expect("write copy");
        }
        prune_preserved(&path);
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .expect("read dir")
            .filter_map(Result::ok)
            .map(|row| row.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(
            names,
            [
                "composer-stashes.json.corrupt-2026-12-03T00-00-00",
                "composer-stashes.json.corrupt-2026-12-04T00-00-00",
                "composer-stashes.json.corrupt-2026-12-05T00-00-00",
            ]
        );
        drop(std::fs::remove_dir_all(&dir));
    }

    #[test]
    fn an_unmovable_corrupt_file_blocks_saves_this_session() {
        // A directory where the file belongs can be
        // neither read nor renamed onto the dated
        // name when that name is taken by a
        // non-empty directory: preservation fails.
        let path = scratch("blocked");
        std::fs::create_dir_all(&path).expect("dir as file");
        let preserved = preserved_path(&path, 1_796_939_130);
        std::fs::create_dir_all(&preserved).expect("preserved dir");
        std::fs::write(preserved.join("held"), "x").expect("held");
        let mut loaded = StashStore::load_from_at(&path, 1_796_939_130);
        assert!(loaded.is_empty());
        let notice = loaded.take_notice().expect("one notice");
        assert!(notice.contains("left untouched"), "{notice}");
        assert!(loaded.add(entry(1, "session only")));
        assert!(loaded.save_to(&path).is_err(), "never written over");
        drop(std::fs::remove_dir_all(path.parent().expect("dir")));
    }
}
