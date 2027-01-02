//! Composer draft text across restarts (v1
//! `composer/drafts.ts` at `7d6028d`): what a
//! composer keeps while it is away, by draft
//! key — a thread's unsent text under
//! `thread:<id>`, the new-chat text under
//! `free`. Keeping an empty draft forgets the
//! key; the store holds the newest [`LIMIT`]
//! drafts (v1 `slice(-LIMIT)`). Citation chips
//! already ride their own file
//! (`crate::quote`); the queued-edit ref v1
//! stores beside the text rides here too
//! (r46), and so do the draft's attachments
//! (r60): v1 keeps a draft while any part is
//! non-empty, so an attachment-only draft
//! survives a switch and a restart instead of
//! leaking into the next thread's composer.
//! Persisted in
//! own-KokoRune `composer-drafts.json`;
//! seeded scenes never read or write it. A
//! corrupt file is moved aside under a dated
//! `.corrupt-` suffix before any fresh write
//! can replace it (v1 `shell/persist.ts`
//! `readStateFile`), or left untouched with
//! saves blocked when it cannot move.

/// Drafts the store holds (v1 `LIMIT`).
pub const LIMIT: usize = 100;

/// The new-chat draft's key (v1 free draft).
pub const FREE_KEY: &str = "free";

/// A thread draft's key (v1 `thread:<id>`).
pub fn thread_key(thread_id: &str) -> String {
    format!("thread:{thread_id}")
}

/// A project's new-thread draft key (v1
/// `project:<id>:main` sidebar mark, from the
/// project composer's stored key): each project
/// keeps its own unsent new-thread text, apart
/// from the free draft and every other project.
pub fn project_key(project_id: &str) -> String {
    format!("project:{project_id}")
}

/// Whether a stored draft sits under `key`
/// (v1 sidebar marks derive from stored keys).
pub fn has_key(drafts: &[StoredDraft], key: &str) -> bool {
    drafts.iter().any(|draft| draft.key == key)
}

/// The queued follow-up a draft is editing
/// (v1 `composer/queuedEdit.ts`): row id plus a
/// fingerprint of its parts when editing began,
/// so a restart restores the edit in place and a
/// stale record cannot attach to a reused id or
/// silently overwrite a row changed elsewhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedEditRef {
    /// Queued row id.
    pub id: String,
    /// Fingerprint of the row's parts at edit start.
    pub fingerprint: String,
}

/// Fingerprint of a queued row's parts (v1
/// `fingerprintQueuedParts`: cyrb53 over their
/// JSON, UTF-16 units like JS `charCodeAt`).
/// `message_json` is the row's `UserMessage`
/// JSON; an unparseable row fingerprints raw.
pub fn fingerprint_message(message_json: &str) -> String {
    let text = serde_json::from_str::<serde_json::Value>(message_json)
        .ok()
        .and_then(|value| value.get("parts").map(serde_json::Value::to_string))
        .unwrap_or_else(|| message_json.to_owned());
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut h1: i32 = 0xdead_beefu32 as i32;
    let mut h2: i32 = 0x41c6_ce57;
    for unit in &units {
        let ch = i32::from(*unit);
        h1 = (h1 ^ ch).wrapping_mul(2_654_435_761u32 as i32);
        h2 = (h2 ^ ch).wrapping_mul(1_597_334_677);
    }
    h1 = (h1 ^ ((h1.cast_unsigned() >> 16) as i32)).wrapping_mul(2_246_822_507u32 as i32)
        ^ ((h2.cast_unsigned() >> 13) as i32).wrapping_mul(3_266_489_909u32 as i32);
    h2 = (h2 ^ ((h2.cast_unsigned() >> 16) as i32)).wrapping_mul(2_246_822_507u32 as i32)
        ^ ((h1.cast_unsigned() >> 13) as i32).wrapping_mul(3_266_489_909u32 as i32);
    format!(
        "{:x}-{:x}-{}",
        h2.cast_unsigned(),
        h1.cast_unsigned(),
        units.len()
    )
}

/// The edit ref for a queued row (v1
/// `queuedEditRef`).
pub fn queued_edit_ref(id: &str, message_json: &str) -> QueuedEditRef {
    QueuedEditRef {
        id: id.to_owned(),
        fingerprint: fingerprint_message(message_json),
    }
}

/// One stored draft: its key, unsent text, and
/// the queued edit it belongs to, when any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredDraft {
    /// `thread:<id>` or [`FREE_KEY`].
    pub key: String,
    /// The unsent text, exact (never trimmed).
    pub text: String,
    /// Queued follow-up being edited (v1
    /// `queuedEdit`), restored with the draft.
    pub queued_edit: Option<QueuedEditRef>,
    /// Attachment chips held with the draft
    /// (v1 `StoredDraft.attachments`), in chip
    /// order; an upload still in flight rides
    /// name-only and restores as a failed chip,
    /// never faked ready (stash precedent).
    pub attachments: Vec<crate::stash::StashedAttachment>,
}

/// Keeps the draft under `key`, or forgets
/// the key when every part is empty (v1
/// `keep`: text, attachments or quotes hold
/// a draft — quotes ride their own file here;
/// the queued-edit ref alone never keeps one,
/// clearing the draft forgets the edit with
/// it). A kept draft moves to the newest
/// end, so the cap drops the stalest first.
pub fn keep(
    drafts: &mut Vec<StoredDraft>,
    key: &str,
    text: &str,
    attachments: &[crate::stash::StashedAttachment],
    queued_edit: Option<&QueuedEditRef>,
) {
    drafts.retain(|draft| draft.key != key);
    if !text.is_empty() || !attachments.is_empty() {
        drafts.push(StoredDraft {
            key: key.to_owned(),
            text: text.to_owned(),
            queued_edit: queued_edit.cloned(),
            attachments: attachments.to_vec(),
        });
    }
    if drafts.len() > LIMIT {
        drafts.drain(..drafts.len() - LIMIT);
    }
}

/// The stored text under `key`, when held.
pub fn text_for<'a>(drafts: &'a [StoredDraft], key: &str) -> Option<&'a str> {
    drafts
        .iter()
        .find(|draft| draft.key == key)
        .map(|draft| draft.text.as_str())
}

/// The queued-edit ref stored under `key`.
pub fn queued_edit_for(drafts: &[StoredDraft], key: &str) -> Option<QueuedEditRef> {
    drafts
        .iter()
        .find(|draft| draft.key == key)
        .and_then(|draft| draft.queued_edit.clone())
}

/// The attachment chips stored under `key`.
pub fn attachments_for<'a>(
    drafts: &'a [StoredDraft],
    key: &str,
) -> &'a [crate::stash::StashedAttachment] {
    drafts
        .iter()
        .find(|draft| draft.key == key)
        .map_or(&[], |draft| draft.attachments.as_slice())
}

/// Drafts read back at live startup, with the
/// corrupt-file outcome named like the stash
/// file's (v1 `readStateFile`).
#[derive(Debug, Default)]
pub struct PersistedDrafts {
    /// Stored drafts, oldest first.
    pub drafts: Vec<StoredDraft>,
    /// One startup notice for an unreadable file.
    pub notice: Option<String>,
    /// The file could not be moved aside: saves
    /// refuse rather than write over it.
    pub blocked: bool,
}

/// The persisted document: one row per draft.
pub fn drafts_json(drafts: &[StoredDraft]) -> serde_json::Value {
    serde_json::Value::Array(
        drafts
            .iter()
            .map(|draft| {
                let mut row = serde_json::json!({ "key": draft.key, "text": draft.text });
                if !draft.attachments.is_empty() {
                    row["attachments"] = serde_json::Value::Array(
                        draft
                            .attachments
                            .iter()
                            .map(crate::stash::attachment_json)
                            .collect(),
                    );
                }
                if let Some(edit) = &draft.queued_edit {
                    row["queuedEdit"] = serde_json::json!({
                        "id": edit.id,
                        "fingerprint": edit.fingerprint,
                    });
                }
                row
            })
            .collect(),
    )
}

/// Drafts from a persisted document: malformed
/// rows and wholly empty drafts are skipped
/// (an attachment-only draft is kept, v1
/// `keep`), a repeated key keeps its last
/// row, and only the newest [`LIMIT`] survive.
pub fn parse_drafts(value: &serde_json::Value) -> Vec<StoredDraft> {
    let mut drafts: Vec<StoredDraft> = Vec::new();
    for row in value.as_array().into_iter().flatten() {
        let (Some(key), Some(text)) = (
            row.get("key").and_then(serde_json::Value::as_str),
            row.get("text").and_then(serde_json::Value::as_str),
        ) else {
            continue;
        };
        if key.is_empty() {
            continue;
        }
        let attachments: Vec<crate::stash::StashedAttachment> = row
            .get("attachments")
            .and_then(serde_json::Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(crate::stash::parse_attachment)
                    .collect()
            })
            .unwrap_or_default();
        if text.is_empty() && attachments.is_empty() {
            continue;
        }
        let edit = row.get("queuedEdit").and_then(|edit| {
            let id = edit.get("id").and_then(serde_json::Value::as_str)?;
            let fingerprint = edit
                .get("fingerprint")
                .and_then(serde_json::Value::as_str)?;
            (!id.is_empty() && !fingerprint.is_empty()).then(|| QueuedEditRef {
                id: id.to_owned(),
                fingerprint: fingerprint.to_owned(),
            })
        });
        keep(&mut drafts, key, text, &attachments, edit.as_ref());
    }
    drafts
}

fn drafts_path() -> std::path::PathBuf {
    crate::bundle::app_root().join("composer-drafts.json")
}

/// Load stored drafts live-only. A missing
/// file is a first launch; an unreadable one
/// is preserved under a dated name and reads
/// as empty, or blocks saves when it cannot
/// move.
pub fn load_persisted() -> PersistedDrafts {
    load_from_at(&drafts_path(), crate::daemon::now_unix())
}

fn load_from_at(path: &std::path::Path, at_unix: i64) -> PersistedDrafts {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return PersistedDrafts::default();
        }
        Err(_) => return preserve_unreadable(path, at_unix),
    };
    match serde_json::from_str::<serde_json::Value>(&text) {
        Ok(value) if value.is_array() => PersistedDrafts {
            drafts: parse_drafts(&value),
            ..PersistedDrafts::default()
        },
        _ => preserve_unreadable(path, at_unix),
    }
}

fn preserve_unreadable(path: &std::path::Path, at_unix: i64) -> PersistedDrafts {
    let preserved = crate::stash::preserved_path(path, at_unix);
    if std::fs::rename(path, &preserved).is_err() {
        return PersistedDrafts {
            blocked: true,
            notice: Some(
                "Saved drafts could not be read \u{2014} the saved drafts file was \
                 unreadable and could not be moved aside, so it was left untouched. \
                 Drafts typed now are kept for this session only."
                    .to_owned(),
            ),
            ..PersistedDrafts::default()
        };
    }
    crate::stash::prune_preserved(path);
    PersistedDrafts {
        notice: Some(format!(
            "Saved drafts could not be read \u{2014} the saved drafts file was \
             unreadable, so it was kept as {}. New drafts will save normally.",
            preserved.display()
        )),
        ..PersistedDrafts::default()
    }
}

/// Persist stored drafts; temp file + rename
/// so a crash mid-write keeps the old file.
pub fn save_persisted(drafts: &[StoredDraft]) -> Result<(), String> {
    save_to(&drafts_path(), drafts)
}

fn save_to(path: &std::path::Path, drafts: &[StoredDraft]) -> Result<(), String> {
    let root = path.parent().ok_or("no app data directory")?;
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, drafts_json(drafts).to_string()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keep_forgets_empty_and_caps_at_newest() {
        let mut drafts = Vec::new();
        keep(&mut drafts, &thread_key("t1"), "half-written", &[], None);
        keep(&mut drafts, FREE_KEY, "new chat words", &[], None);
        assert_eq!(text_for(&drafts, "thread:t1"), Some("half-written"));
        keep(
            &mut drafts,
            &thread_key("t1"),
            "half-written, more",
            &[],
            None,
        );
        assert_eq!(drafts[1].key, "thread:t1");
        keep(&mut drafts, &thread_key("t1"), "", &[], None);
        assert_eq!(text_for(&drafts, "thread:t1"), None);
        for id in 0..LIMIT + 5 {
            keep(&mut drafts, &thread_key(&format!("t{id}")), "x", &[], None);
        }
        assert_eq!(drafts.len(), LIMIT);
        assert_eq!(text_for(&drafts, "thread:t0"), None);
        assert_eq!(
            text_for(&drafts, &thread_key(&format!("t{}", LIMIT + 4))),
            Some("x")
        );
    }

    #[test]
    fn parse_skips_malformed_and_repeated_keys_keep_last() {
        let rows = serde_json::json!([
            { "key": "thread:t1", "text": "first" },
            { "key": "", "text": "no key" },
            { "key": "thread:t2", "text": "" },
            { "text": "no key field" },
            "junk",
            { "key": "thread:t1", "text": "last" },
            { "key": "free", "text": "  spaced  " },
        ]);
        let drafts = parse_drafts(&rows);
        assert_eq!(drafts.len(), 2);
        assert_eq!(text_for(&drafts, "thread:t1"), Some("last"));
        assert_eq!(text_for(&drafts, FREE_KEY), Some("  spaced  "));
    }

    #[test]
    fn queued_edit_ref_rides_the_draft_and_dies_with_it() {
        let message = r#"{"parts":[{"type":"text","text":"later"}]}"#;
        let edit = queued_edit_ref("q1", message);
        // Same parts, same fingerprint; changed
        // parts (edited elsewhere / reused id) differ.
        assert_eq!(edit.fingerprint, fingerprint_message(message));
        assert_ne!(
            edit.fingerprint,
            fingerprint_message(r#"{"parts":[{"type":"text","text":"changed"}]}"#)
        );
        let mut drafts = Vec::new();
        keep(
            &mut drafts,
            &thread_key("t1"),
            "edited words",
            &[],
            Some(&edit),
        );
        assert_eq!(queued_edit_for(&drafts, "thread:t1"), Some(edit.clone()));
        // The ref survives the persisted round trip.
        let rows = drafts_json(&drafts);
        assert_eq!(parse_drafts(&rows), drafts);
        // Clearing the text forgets the edit too
        // (v1 keep), and a malformed ref parses away
        // without losing the text.
        keep(&mut drafts, &thread_key("t1"), "", &[], Some(&edit));
        assert!(drafts.is_empty());
        let rows = serde_json::json!([
            { "key": "thread:t2", "text": "words",
              "queuedEdit": { "id": "", "fingerprint": "x" } },
        ]);
        let drafts = parse_drafts(&rows);
        assert_eq!(text_for(&drafts, "thread:t2"), Some("words"));
        assert_eq!(queued_edit_for(&drafts, "thread:t2"), None);
    }

    #[test]
    fn attachment_only_draft_is_kept_and_round_trips() {
        // v1 keep: attachments alone hold a draft;
        // clearing every part forgets it.
        let chip = crate::stash::StashedAttachment {
            name: "shot.png".into(),
            image: true,
            asset_id: "a1".into(),
            media_type: "image/png".into(),
            size: 42,
            borrowed: true,
            hash: Some("a9993e364706816aba3e25717850c26c9cd0d89d".into()),
            path: Some("/home/grope/shot.png".into()),
        };
        let mut drafts = Vec::new();
        keep(
            &mut drafts,
            &thread_key("t1"),
            "",
            std::slice::from_ref(&chip),
            None,
        );
        assert_eq!(attachments_for(&drafts, "thread:t1"), [chip]);
        assert_eq!(parse_drafts(&drafts_json(&drafts)), drafts);
        keep(&mut drafts, &thread_key("t1"), "", &[], None);
        assert!(drafts.is_empty());
        // A persisted attachment-only row parses
        // back; a malformed chip drops alone.
        let rows = serde_json::json!([
            { "key": "free", "text": "", "attachments": [
                { "name": "a.txt", "image": false, "asset_id": "a2",
                  "media_type": "text/plain", "size": 3 },
                { "image": true },
            ] },
        ]);
        let drafts = parse_drafts(&rows);
        assert_eq!(attachments_for(&drafts, FREE_KEY).len(), 1);
        assert_eq!(attachments_for(&drafts, FREE_KEY)[0].name, "a.txt");
    }

    #[test]
    fn corrupt_drafts_file_is_preserved_not_replaced() {
        let dir = std::env::temp_dir().join(format!("koko-rune-drafts-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("composer-drafts.json");
        std::fs::write(&path, "not json").expect("write");
        let loaded = load_from_at(&path, 1_700_000_000);
        assert!(loaded.drafts.is_empty() && !loaded.blocked);
        assert!(loaded.notice.is_some_and(|n| n.contains("kept as")));
        assert!(!path.exists(), "moved aside, not overwritten");
        let drafts = vec![StoredDraft {
            key: thread_key("t1"),
            text: "keep me".into(),
            queued_edit: Some(queued_edit_ref(
                "q1",
                r#"{"parts":[{"type":"text","text":"later"}]}"#,
            )),
            attachments: Vec::new(),
        }];
        save_to(&path, &drafts).expect("save");
        assert_eq!(load_from_at(&path, 1_700_000_000).drafts, drafts);
        drop(std::fs::remove_dir_all(&dir));
    }
}
