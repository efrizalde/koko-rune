//! Editing a pasted-text (or draft text) attachment
//! in its preview (v1 `feat(chat): edit pasted text`,
//! `feac857`): sent attachments stay read-only, and
//! editing a draft creates a new upload only on
//! Save, so a borrowed upload or the file on disk
//! never changes. The chip and its position stay;
//! the saved text reopens under the same chip, and
//! cancelling leaves the last save intact.
//!
//! Pure rules here; the editor surface and the
//! upload settle live in main. `editableAttachmentText`
//! itself sits in v1 `composer/attached.ts`, which
//! is another lane's file in this round, so its rule
//! is ported here verbatim instead of touching it.

/// A pasted text's identity (v1 `contentHash`):
/// SHA-1 hex of its bytes. The chip keeps it in
/// the draft, so a restored chip with no local
/// text still matches a duplicate paste.
pub fn content_hash(bytes: &[u8]) -> String {
    let digest = ring::digest::digest(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY, bytes);
    digest.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

/// Only offer a lossless edit (v1
/// `editableAttachmentText`): a preview may end
/// mid-character, and a decoder normally strips a
/// leading BOM. The full bytes must be present,
/// hold no NUL, and decode as UTF-8 with the BOM
/// kept.
pub fn editable_attachment_text(bytes: &[u8], expected_size: u64) -> Result<String, String> {
    if expected_size != 0 && u64::try_from(bytes.len()).unwrap_or(u64::MAX) != expected_size {
        return Err("The full file could not be loaded. Try again.".to_owned());
    }
    if bytes.contains(&0) {
        return Err("This file doesn't look like text.".to_owned());
    }
    // `String::from_utf8` keeps a leading BOM as
    // U+FEFF, like v1's `ignoreBOM: true` decoder.
    String::from_utf8(bytes.to_vec()).map_err(|_| "Only UTF-8 text can be edited.".to_owned())
}

/// Byte size as v1 `formatBytes` (`textPreview.ts`
/// at `4dcaca7`): promote at 1023.5 of a unit, whole
/// numbers from 100 up, one decimal below. Integer
/// math, half-up like v1 `Math.round`/`toFixed(1)` —
/// Rust `{:.1}` rounds half-even, so 1.25 KB read
/// "1.2 KB" where v1 reads "1.3 KB".
pub fn format_bytes(size: u64) -> String {
    if size < 1024 {
        return format!("{size} B");
    }
    let units = ["KB", "MB", "GB", "TB"];
    let size = u128::from(size);
    let mut unit_bytes: u128 = 1024;
    let mut unit = units[0];
    for next in &units[1..] {
        if size * 2 < 2047 * unit_bytes {
            break;
        }
        unit_bytes *= 1024;
        unit = next;
    }
    if size >= 100 * unit_bytes {
        format!("{} {unit}", (size + unit_bytes / 2) / unit_bytes)
    } else {
        let tenths = (size * 10 + unit_bytes / 2) / unit_bytes;
        if tenths.is_multiple_of(10) {
            format!("{} {unit}", tenths / 10)
        } else {
            format!("{}.{} {unit}", tenths / 10, tenths % 10)
        }
    }
}

/// Paste-notice meta line (v1 `PasteNotice` at
/// `4dcaca7`): `{lines} line(s) · {bytes}`, beside a
/// one-line preview of the pasted text.
pub fn paste_meta(text: &str) -> String {
    let lines = text.split('\n').count();
    format!(
        "{lines} {} · {}",
        if lines == 1 { "line" } else { "lines" },
        format_bytes(u64::try_from(text.len()).unwrap_or(u64::MAX))
    )
}

/// First non-empty line for the notice preview
/// (v1 `pastePreview(text, 1)`: 72 wide, ellipsis
/// past that; JS counts UTF-16 units, chars here).
pub fn paste_preview(text: &str) -> String {
    let Some(line) = text.split('\n').find(|line| !line.trim().is_empty()) else {
        return String::new();
    };
    if line.chars().count() > 72 {
        let head: String = line.chars().take(71).collect();
        format!("{head}\u{2026}")
    } else {
        line.to_owned()
    }
}

/// A pasted-text file name no current attachment
/// uses (v1 `pastedTextName`): `pasted-text.txt`,
/// then `pasted-text-2.txt` and up, case-insensitive.
pub fn pasted_text_name<'a>(existing: impl IntoIterator<Item = &'a str>) -> String {
    let taken: Vec<String> = existing.into_iter().map(str::to_lowercase).collect();
    if !taken.iter().any(|name| name == "pasted-text.txt") {
        return "pasted-text.txt".to_owned();
    }
    let mut n = 2_u64;
    loop {
        let name = format!("pasted-text-{n}.txt");
        if !taken.contains(&name) {
            return name;
        }
        n += 1;
    }
}

/// Duplicate-paste feedback (v1 `alreadyAttachedText`
/// for one name, `composer/attached.ts`): the paste
/// points at the chip already holding its text.
pub fn already_attached_text(name: &str) -> String {
    format!("{name} is already attached.")
}

/// One spoken large-paste result (v1
/// `composer/pasteNoticeSpoken.ts`
/// `PasteNoticeEvent`): the notice row mounts
/// beside the editor while focus stays there, so
/// a screen reader hears nothing when a paste
/// becomes a file or its undo lands. Rune chips
/// carry no `@pastedN` token, so the line names
/// the chip file, as the duplicate feedback does;
/// the pasted text itself never enters a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PasteSpoken {
    Attached { name: String, bytes: u64 },
    Inline { name: String },
    Kept { name: String },
    Removed { name: String },
    Restored,
}

/// The exact line a screen reader hears for one
/// result (v1 `pasteNoticeSpoken`).
pub fn paste_spoken_line(event: &PasteSpoken) -> String {
    match event {
        PasteSpoken::Attached { name, bytes } => format!(
            "Large paste attached as {name}, {}. Paste inline, keep the file, or remove it.",
            format_bytes(*bytes)
        ),
        PasteSpoken::Inline { name } => {
            format!("Pasted text is back inline. {name} removed.")
        }
        PasteSpoken::Kept { name } => format!("Kept {name} as a file."),
        PasteSpoken::Removed { name } => format!("Removed {name}."),
        PasteSpoken::Restored => "Pasted text is back inline.".to_owned(),
    }
}

/// Keep file pressed (v1 `pasteKeepSpoken`): while
/// the upload still runs the kept result is held,
/// so a failure can restore the text inline with
/// no kept line to take back.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1 model port; bool mirrors v1"
)]
pub fn paste_keep_spoken(pending: bool, name: &str) -> Option<PasteSpoken> {
    if pending {
        None
    } else {
        Some(PasteSpoken::Kept {
            name: name.to_owned(),
        })
    }
}

/// The upload settled (v1
/// `pasteUploadSettledSpoken`): the first moment
/// attached or kept is true. A cancelled paste
/// (inlined or removed mid-upload) already spoke
/// its own result, and a failure restores the
/// text inline instead of naming the chip.
#[derive(Debug, Clone, Copy)]
pub struct PasteUploadSettled<'a> {
    pub ok: bool,
    pub cancelled: bool,
    pub kept: bool,
    pub name: &'a str,
    pub bytes: u64,
}

pub fn paste_upload_settled_spoken(input: PasteUploadSettled<'_>) -> Option<PasteSpoken> {
    if input.cancelled {
        return None;
    }
    if !input.ok {
        return Some(PasteSpoken::Restored);
    }
    if input.kept {
        Some(PasteSpoken::Kept {
            name: input.name.to_owned(),
        })
    } else {
        Some(PasteSpoken::Attached {
            name: input.name.to_owned(),
            bytes: input.bytes,
        })
    }
}

/// One queued line, waiting for its own composer
/// (v1 `PasteSpokenEntry`, minus the pane/machine
/// claim machinery Rune's single composer has no
/// use for: the identity is the draft key, so a
/// line offered just before switching threads is
/// still spoken on return, in that draft only).
#[derive(Debug, Clone)]
struct PasteSpokenEntry {
    identity: String,
    line: String,
    /// Frame-clock seconds the announcer claimed
    /// the head; `None` while it only waits.
    claimed_at: Option<f64>,
    /// The line reached the live region; leaving
    /// after this never repeats it.
    delivered: bool,
}

/// The spoken queue behind the paste announcer
/// (v1 `PasteNoticeAnnouncer`): each queued line
/// clears first, lands 50ms later, and finishes
/// 150ms after its claim, so a repeat of the same
/// line speaks again through its own entry.
#[derive(Debug, Default, Clone)]
pub struct PasteSpokenQueue {
    entries: std::collections::VecDeque<PasteSpokenEntry>,
    shown: String,
    shown_identity: String,
}

impl PasteSpokenQueue {
    /// Offer one result to its composer's queue.
    pub fn offer(&mut self, identity: &str, event: &PasteSpoken) {
        self.entries.push_back(PasteSpokenEntry {
            identity: identity.to_owned(),
            line: paste_spoken_line(event),
            claimed_at: None,
            delivered: false,
        });
    }

    /// Lines still waiting or landing, so the poll
    /// keeps ticking until the queue drains.
    pub fn pending(&self) -> bool {
        !self.entries.is_empty()
    }

    /// The line the announcer shows for this
    /// composer; another draft's line never paints
    /// here.
    pub fn shown(&self, identity: &str) -> &str {
        if self.shown_identity == identity {
            &self.shown
        } else {
            ""
        }
    }

    /// The announcer unmounted with its composer
    /// (v1 effect cleanup): a line already delivered
    /// is dropped and the shown text goes with the
    /// live region, a claimed-but-undelivered line
    /// is handed back unclaimed so the remounted
    /// announcer re-claims it (clear, +50ms) rather
    /// than landing it at once. Other drafts' lines
    /// are untouched. Returns whether anything
    /// changed.
    pub fn suspend(&mut self, identity: &str) -> bool {
        let mut changed = false;
        if self.shown_identity == identity && !self.shown.is_empty() {
            self.shown.clear();
            changed = true;
        }
        let before = self.entries.len();
        self.entries
            .retain(|entry| entry.identity != identity || !entry.delivered);
        changed |= self.entries.len() != before;
        for entry in &mut self.entries {
            if entry.identity == identity && entry.claimed_at.is_some() {
                entry.claimed_at = None;
                changed = true;
            }
        }
        changed
    }

    /// Advance the head line for the composer now
    /// showing (v1 claim/deliver/finish timers).
    /// Leaving before a line lands hands it back
    /// unclaimed; leaving after it lands drops it.
    /// Returns whether the announcer changed.
    pub fn tick(&mut self, now: f64, identity: &str) -> bool {
        let mut changed = false;
        if self.shown_identity != identity && !self.shown.is_empty() {
            self.shown.clear();
            changed = true;
        }
        let before = self.entries.len();
        self.entries
            .retain(|entry| entry.identity == identity || !entry.delivered);
        changed |= self.entries.len() != before;
        for entry in &mut self.entries {
            if entry.identity != identity && entry.claimed_at.is_some() {
                entry.claimed_at = None;
            }
        }
        let Some(head) = self
            .entries
            .iter()
            .position(|entry| entry.identity == identity)
        else {
            return changed;
        };
        let entry = &mut self.entries[head];
        match entry.claimed_at {
            None => {
                entry.claimed_at = Some(now);
                self.shown.clear();
                self.shown_identity = identity.to_owned();
                true
            }
            // The frame clock is f64 seconds, so a
            // 50ms/150ms boundary can land a hair
            // under (0.21 - 0.16 < 0.05); the epsilon
            // keeps the line on its scheduled tick.
            Some(claimed_at) if !entry.delivered && now - claimed_at >= 0.05 - 1e-9 => {
                entry.delivered = true;
                self.shown = entry.line.clone();
                self.shown_identity = identity.to_owned();
                true
            }
            Some(claimed_at) if entry.delivered && now - claimed_at >= 0.15 - 1e-9 => {
                drop(self.entries.remove(head));
                true
            }
            Some(_) => changed,
        }
    }
}

/// Whether a chip name is a pasted-text name above,
/// so the numbered chips keep the pencil, meta and
/// "Pasted text" title the first one gets.
pub fn is_pasted_text_name(name: &str) -> bool {
    if name == "pasted-text.txt" {
        return true;
    }
    name.strip_prefix("pasted-text-")
        .and_then(|rest| rest.strip_suffix(".txt"))
        .is_some_and(|n| n.parse::<u64>().is_ok_and(|n| n >= 2))
}

/// Whether a large paste landing at `at` in the
/// draft-as-it-was (`before`: the draft with the
/// replaced selection already removed, as v1
/// `scanLargePaste` builds it) sits inside a fenced
/// code block. Inside a fence the paste stays
/// literal: a chip there would be literal code and
/// lose its position on send. Fence lines are v1
/// `fencedCodeRanges` (composerTokens.ts): up to
/// three leading spaces, optional quote/list
/// prefixes, a run of 3+ backticks or tildes; a
/// closing fence carries no info string and is at
/// least as long as its opener; a backtick fence's
/// info string cannot itself contain a backtick;
/// an unclosed fence runs to the end. The paste
/// point counts at both range ends, as v1.
pub fn paste_inside_fenced_code(before: &str, at: usize) -> bool {
    if !before.contains("```") && !before.contains("~~~") {
        return false;
    }
    let mut open: Option<(usize, u8, usize)> = None;
    let mut pos = 0;
    loop {
        let line_end = before[pos..]
            .find('\n')
            .map_or(before.len(), |off| pos + off);
        let line = before[pos..line_end]
            .strip_suffix('\r')
            .unwrap_or(&before[pos..line_end]);
        if let Some((mark, run, info)) = fence_line(line) {
            match open {
                Some((start, open_mark, open_run)) => {
                    if mark == open_mark && run >= open_run && info.trim().is_empty() {
                        if (start..=pos + line.len()).contains(&at) {
                            return true;
                        }
                        open = None;
                    }
                }
                None => {
                    if mark == b'~' || !info.contains('`') {
                        open = Some((pos, mark, run));
                    }
                }
            }
        }
        if line_end >= before.len() {
            break;
        }
        pos = line_end + 1;
    }
    open.is_some_and(|(start, _, _)| (start..=before.len()).contains(&at))
}

/// One fence line (v1 `FENCE_LINE`): up to three
/// spaces, then any number of quote (`> `, `>`) or
/// list (`- `, `* `, `+ `, `1. `, `1) `) prefixes
/// each followed by up to three spaces, then the
/// marker run and its info string.
fn fence_line(line: &str) -> Option<(u8, usize, &str)> {
    let bytes = line.as_bytes();
    let mut i = 0;
    let spaces = |i: &mut usize| {
        let mut n = 0;
        while *i < bytes.len() && bytes[*i] == b' ' && n < 3 {
            *i += 1;
            n += 1;
        }
    };
    spaces(&mut i);
    loop {
        let rest = &line[i..];
        let prefix = if rest.starts_with("> ") {
            2
        } else if rest.starts_with('>') {
            1
        } else if ["- ", "* ", "+ "].iter().any(|p| rest.starts_with(p)) {
            2
        } else {
            let digits = rest.chars().take_while(char::is_ascii_digit).count();
            if (1..=9).contains(&digits)
                && matches!(rest[digits..].chars().next(), Some('.' | ')'))
                && rest[digits + 1..].starts_with(' ')
            {
                digits + 2
            } else {
                0
            }
        };
        if prefix == 0 {
            break;
        }
        i += prefix;
        spaces(&mut i);
    }
    let mark = *bytes.get(i)?;
    if mark != b'`' && mark != b'~' {
        return None;
    }
    let run = bytes[i..].iter().take_while(|b| **b == mark).count();
    (run >= 3).then_some((mark, run, &line[i + run..]))
}

/// Editor footer line (v1 `AttachmentTextPreview`):
/// `{lines} line(s) · {characters} characters`.
pub fn editor_meta(text: &str) -> String {
    let lines = text.split('\n').count();
    let characters = text.chars().count();
    format!(
        "{lines} {} · {characters} characters",
        if lines == 1 { "line" } else { "lines" }
    )
}

/// Save validation (v1 `saveAttachmentText`): the
/// chip must still be the one that was opened (not
/// removed, stale, or moving), the edited text must
/// not duplicate another chip or an in-flight
/// upload, and it must fit the attachment budget.
/// Duplication compares the known texts byte for
/// byte here; the caller also checks the other
/// chips' kept hashes, for a restored chip whose
/// text is not local (v1 hash comparison).
/// `others` are the other chips' known texts
/// (`None` when a chip's bytes are not local);
/// `budget_left` is the remaining attachment bytes
/// after the other chips, or `None` for no cap
/// beyond the per-file one the upload path enforces.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1 model port; bool fields mirror v1"
)]
pub fn validate_save(
    source_present: bool,
    source_stale: bool,
    source_moving: bool,
    value: &str,
    others: &[Option<&str>],
    budget_left: Option<u64>,
) -> Result<(), String> {
    if !source_present || source_stale || source_moving {
        return Err("The attachment changed. Open it again to edit.".to_owned());
    }
    if others.contains(&Some(value)) {
        return Err("This text is already attached.".to_owned());
    }
    if let Some(left) = budget_left
        && u64::try_from(value.len()).unwrap_or(u64::MAX) > left
    {
        return Err("This text is too large to attach.".to_owned());
    }
    Ok(())
}

/// Whether Save is offered (v1 footer): a saver
/// exists, the text changed, it is non-empty, and
/// no save is already landing.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1 model port; bool fields mirror v1"
)]
pub fn can_save(has_saver: bool, dirty: bool, text: &str, busy: bool) -> bool {
    has_saver && dirty && !text.is_empty() && !busy
}

/// Bytes a text preview fetches at most (v1
/// `TEXT_PREVIEW_BYTES`, `textPreview.ts`). Larger
/// files preview their head and say so.
pub const TEXT_PREVIEW_BYTES: usize = 256 * 1024;

/// The `Range` header value a bounded preview fetch
/// sends (v1 `textPreviewRange`).
pub fn text_preview_range() -> String {
    format!("bytes=0-{}", TEXT_PREVIEW_BYTES - 1)
}

/// How fetched bytes read as a preview (v1
/// `TextPreview`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextPreview {
    Text { text: String, truncated: bool },
    Binary,
}

/// Read fetched bytes as preview text (v1
/// `textPreviewOf`): truncated when fewer bytes
/// were fetched than the file holds, lossy UTF-8
/// cut at a character boundary so a partial fetch
/// never ends in a replacement glyph, and bytes
/// with NULs in their head are binary whatever the
/// name claimed.
pub fn text_preview_of(bytes: &[u8], total_size: u64) -> TextPreview {
    let head = &bytes[..bytes.len().min(8192)];
    if head.contains(&0) {
        return TextPreview::Binary;
    }
    let truncated = u64::try_from(bytes.len()).unwrap_or(u64::MAX) < total_size;
    let mut end = bytes.len();
    if truncated {
        // Back off a trailing partial UTF-8 sequence:
        // count the continuation bytes at the end;
        // drop the sequence only when its lead byte
        // promises more of them than the fetch holds.
        let mut continuations = 0;
        while continuations < 3
            && end > continuations
            && bytes[end - continuations - 1] & 0xc0 == 0x80
        {
            continuations += 1;
        }
        if end > continuations {
            let lead_index = end - continuations - 1;
            let lead = bytes[lead_index];
            let promised = if lead >= 0xf0 {
                3
            } else if lead >= 0xe0 {
                2
            } else if lead >= 0xc0 {
                1
            } else {
                0
            };
            if continuations < promised {
                end = lead_index;
            }
        } else if continuations > 0 {
            end = 0;
        }
    }
    TextPreview::Text {
        text: String::from_utf8_lossy(&bytes[..end]).into_owned(),
        truncated,
    }
}

/// The note under a truncated preview (v1
/// `truncatedNote`): what is shown of how much.
pub fn truncated_note(shown_bytes: u64, total_size: u64) -> String {
    format!(
        "Showing the first {} of {}.",
        format_bytes(shown_bytes),
        format_bytes(total_size)
    )
}

/// One settled preview state a screen reader hears
/// (v1 `AttachmentPreviewState`,
/// `attachmentPreviewSpoken.ts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviewSpoken<'a> {
    Loading,
    Ready { name: &'a str, note: &'a str },
    Binary { name: &'a str },
    Failed { name: &'a str },
    Copied { name: &'a str },
}

/// The exact line for one preview state (v1
/// `attachmentPreviewSpoken`): loading stays
/// silent, the Working row carries its own label.
pub fn preview_spoken_line(input: &PreviewSpoken<'_>) -> String {
    match input {
        PreviewSpoken::Loading => String::new(),
        PreviewSpoken::Ready { name, note } => format!(
            "Preview of {name} ready. {note}{}",
            if note.ends_with('.') { "" } else { "." }
        ),
        PreviewSpoken::Binary { name } => {
            format!("{name} doesn't look like text, so it can't preview.")
        }
        PreviewSpoken::Failed { name } => format!("Couldn't load the preview of {name}."),
        PreviewSpoken::Copied { name } => format!("Preview text of {name} copied."),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        PasteSpoken, PasteSpokenQueue, PasteUploadSettled, PreviewSpoken, TEXT_PREVIEW_BYTES,
        TextPreview, already_attached_text, can_save, content_hash, editable_attachment_text,
        editor_meta, format_bytes, is_pasted_text_name, paste_inside_fenced_code,
        paste_keep_spoken, paste_meta, paste_preview, paste_spoken_line,
        paste_upload_settled_spoken, pasted_text_name, preview_spoken_line, text_preview_of,
        text_preview_range, truncated_note, validate_save,
    };

    #[test]
    fn editing_an_attachment_requires_the_full_lossless_text() {
        // v1 `attached.test.ts` case, byte for byte.
        let bytes = "\u{feff}hello\r\n🌴".as_bytes();
        assert_eq!(
            editable_attachment_text(bytes, bytes.len() as u64).unwrap(),
            "\u{feff}hello\r\n🌴"
        );
        assert!(
            editable_attachment_text(&bytes[..5], bytes.len() as u64)
                .unwrap_err()
                .contains("full file")
        );
        assert!(
            editable_attachment_text(&bytes[..bytes.len() - 1], 0)
                .unwrap_err()
                .contains("UTF-8")
        );
        let mut binary = vec![65_u8; 9000];
        binary[8999] = 0;
        assert!(
            editable_attachment_text(&binary, 9000)
                .unwrap_err()
                .contains("text")
        );
    }

    #[test]
    fn content_hash_is_v1_sha1_hex() {
        // v1 `createHash('sha1').digest('hex')`.
        assert_eq!(
            content_hash(b"abc"),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        assert_eq!(
            content_hash(b""),
            "da39a3ee5e6b4b0d3255bfef95601890afd80709"
        );
    }

    #[test]
    fn paste_notice_meta_and_preview_match_v1() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2 KB");
        assert_eq!(format_bytes(1536), "1.5 KB");
        // v1 `toFixed(1)` rounds half-up: exact
        // quarter-KB sizes read up, not half-even.
        assert_eq!(format_bytes(1280), "1.3 KB");
        assert_eq!(format_bytes(4352), "4.3 KB");
        assert_eq!(format_bytes(256 * 1024), "256 KB");
        assert_eq!(format_bytes(3 * 1024 * 1024), "3 MB");
        assert_eq!(paste_meta("one"), "1 line · 3 B");
        assert_eq!(paste_meta("a\nb\nc"), "3 lines · 5 B");
        assert_eq!(
            paste_preview("\n\n  hello world  \nnext"),
            "  hello world  "
        );
        assert_eq!(editor_meta("a\nb"), "2 lines · 3 characters");
        assert_eq!(editor_meta("x"), "1 line · 1 characters");
    }

    #[test]
    fn pasted_text_names_never_collide() {
        assert_eq!(pasted_text_name([]), "pasted-text.txt");
        assert_eq!(
            pasted_text_name(["Pasted-Text.txt", "pasted-text-2.txt"]),
            "pasted-text-3.txt"
        );
        assert!(is_pasted_text_name("pasted-text.txt"));
        assert!(is_pasted_text_name("pasted-text-12.txt"));
        assert!(!is_pasted_text_name("pasted-text-1.txt"));
        assert!(!is_pasted_text_name("notes.txt"));
        // v1 `attached.test.ts`, byte for byte.
        assert_eq!(
            already_attached_text("one.png"),
            "one.png is already attached."
        );
    }

    #[test]
    fn a_large_paste_inside_a_code_fence_stays_literal() {
        // v1 `largePaste.test.ts`: closed and unclosed.
        assert!(paste_inside_fenced_code("~~~\n\n~~~", 4));
        assert!(paste_inside_fenced_code("~~~\n", 4));
        // Prose, and after the closing fence, convert.
        assert!(!paste_inside_fenced_code("hello ", 6));
        assert!(!paste_inside_fenced_code("~~~\nx\n~~~\n", 10));
        // Quote/list-carried fences count (v1
        // `FENCE_LINE`); a shorter or info-carrying
        // closer does not close; a backtick in the
        // info string makes it inline code, no fence.
        assert!(paste_inside_fenced_code("> ```rust\n", 10));
        assert!(paste_inside_fenced_code("- ~~~\n", 6));
        assert!(paste_inside_fenced_code("````\nx\n```\n", 11));
        assert!(paste_inside_fenced_code("~~~\nx\n~~~ rust\n", 14));
        assert!(!paste_inside_fenced_code("```a`b\n", 7));
        // Four leading spaces is indented code, and a
        // tilde fence's info may hold backticks.
        assert!(!paste_inside_fenced_code("    ```\n", 8));
        assert!(paste_inside_fenced_code("~~~a`b\n", 7));
    }

    #[test]
    fn save_validation_names_each_refusal() {
        assert!(validate_save(true, false, false, "new", &[Some("old")], None).is_ok());
        assert_eq!(
            validate_save(false, false, false, "new", &[], None).unwrap_err(),
            "The attachment changed. Open it again to edit."
        );
        assert_eq!(
            validate_save(true, true, false, "new", &[], None).unwrap_err(),
            "The attachment changed. Open it again to edit."
        );
        assert_eq!(
            validate_save(true, false, true, "new", &[], None).unwrap_err(),
            "The attachment changed. Open it again to edit."
        );
        assert_eq!(
            validate_save(true, false, false, "same", &[Some("same")], None).unwrap_err(),
            "This text is already attached."
        );
        assert!(validate_save(true, false, false, "new", &[None], Some(2)).is_err());
        assert!(can_save(true, true, "x", false));
        assert!(!can_save(true, false, "x", false));
        assert!(!can_save(true, true, "", false));
        assert!(!can_save(true, true, "x", true));
        assert!(!can_save(false, true, "x", false));
    }

    #[test]
    fn paste_spoken_lines_name_the_chip_never_the_text() {
        // v1 `pasteNoticeSpoken.test.ts`, with the
        // chip file where v1 names its token.
        assert_eq!(
            paste_spoken_line(&PasteSpoken::Attached {
                name: "pasted-text.txt".to_owned(),
                bytes: 48 * 1024,
            }),
            "Large paste attached as pasted-text.txt, 48 KB. Paste inline, keep the file, or remove it."
        );
        assert_eq!(
            paste_spoken_line(&PasteSpoken::Inline {
                name: "pasted-text.txt".to_owned(),
            }),
            "Pasted text is back inline. pasted-text.txt removed."
        );
        assert_eq!(
            paste_spoken_line(&PasteSpoken::Kept {
                name: "pasted-text.txt".to_owned(),
            }),
            "Kept pasted-text.txt as a file."
        );
        assert_eq!(
            paste_spoken_line(&PasteSpoken::Removed {
                name: "pasted-text.txt".to_owned(),
            }),
            "Removed pasted-text.txt."
        );
        assert_eq!(
            paste_spoken_line(&PasteSpoken::Restored),
            "Pasted text is back inline."
        );
        // Keep during upload is held; the settle
        // speaks kept, attached, or restored, and a
        // cancelled paste speaks nothing more.
        assert_eq!(paste_keep_spoken(true, "pasted-text.txt"), None);
        assert_eq!(
            paste_keep_spoken(false, "pasted-text.txt"),
            Some(PasteSpoken::Kept {
                name: "pasted-text.txt".to_owned(),
            })
        );
        let settled = |ok, cancelled, kept| {
            paste_upload_settled_spoken(PasteUploadSettled {
                ok,
                cancelled,
                kept,
                name: "pasted-text.txt",
                bytes: 4096,
            })
        };
        assert_eq!(
            settled(true, false, false),
            Some(PasteSpoken::Attached {
                name: "pasted-text.txt".to_owned(),
                bytes: 4096,
            })
        );
        assert_eq!(
            settled(true, false, true),
            Some(PasteSpoken::Kept {
                name: "pasted-text.txt".to_owned(),
            })
        );
        assert_eq!(settled(false, false, true), Some(PasteSpoken::Restored));
        assert_eq!(settled(true, true, false), None);
        assert_eq!(settled(false, true, false), None);
    }

    #[test]
    fn paste_spoken_queue_waits_for_its_own_composer() {
        let kept = PasteSpoken::Kept {
            name: "pasted-text.txt".to_owned(),
        };
        let mut queue = PasteSpokenQueue::default();
        queue.offer("thread:a", &kept);
        queue.offer("thread:a", &kept);
        // Another draft neither shows nor claims it.
        assert!(!queue.tick(0.0, "thread:b"));
        assert_eq!(queue.shown("thread:b"), "");
        // Claim clears first, the line lands 50ms
        // later and finishes at 150ms; the repeat is
        // its own entry and speaks again.
        assert!(queue.tick(0.0, "thread:a"));
        assert_eq!(queue.shown("thread:a"), "");
        assert!(!queue.tick(0.04, "thread:a"));
        assert!(queue.tick(0.05, "thread:a"));
        assert_eq!(queue.shown("thread:a"), "Kept pasted-text.txt as a file.");
        assert!(queue.tick(0.15, "thread:a"));
        assert!(queue.tick(0.16, "thread:a"));
        assert_eq!(queue.shown("thread:a"), "");
        assert!(queue.tick(0.21, "thread:a"));
        assert_eq!(queue.shown("thread:a"), "Kept pasted-text.txt as a file.");
        // Leaving after delivery drops the entry and
        // clears the line; returning never repeats.
        assert!(queue.tick(0.22, "thread:b"));
        assert_eq!(queue.shown("thread:a"), "");
        assert!(!queue.pending());
        // Leaving before delivery hands the line to
        // the returning composer.
        queue.offer("thread:a", &PasteSpoken::Restored);
        assert!(queue.tick(1.0, "thread:a"));
        queue.tick(1.01, "thread:b");
        assert!(queue.tick(2.0, "thread:a"));
        assert!(queue.tick(2.05, "thread:a"));
        assert_eq!(queue.shown("thread:a"), "Pasted text is back inline.");
    }

    #[test]
    fn paste_spoken_queue_suspends_when_announcer_unmounts() {
        let mut queue = PasteSpokenQueue::default();
        queue.offer("thread:a", &PasteSpoken::Restored);
        queue.offer("thread:b", &PasteSpoken::Restored);
        // Claimed but undelivered when the composer
        // unmounts: handed back, so a remount long
        // after re-claims (clear first) instead of
        // landing the line at once. The other
        // draft's line is untouched.
        assert!(queue.tick(0.0, "thread:a"));
        assert!(queue.suspend("thread:a"));
        assert!(queue.pending());
        assert!(queue.tick(10.0, "thread:a"));
        assert_eq!(queue.shown("thread:a"), "");
        assert!(queue.tick(10.05, "thread:a"));
        assert_eq!(queue.shown("thread:a"), "Pasted text is back inline.");
        // Delivered when it unmounts: dropped with
        // the shown text, never repeated on return.
        assert!(queue.suspend("thread:a"));
        assert_eq!(queue.shown("thread:a"), "");
        assert!(!queue.tick(20.0, "thread:a"));
        // thread:b still waits for its own composer.
        assert!(queue.pending());
        assert!(queue.tick(20.0, "thread:b"));
        assert!(queue.tick(20.05, "thread:b"));
        assert_eq!(queue.shown("thread:b"), "Pasted text is back inline.");
        // Suspending an idle queue changes nothing.
        let mut idle = PasteSpokenQueue::default();
        assert!(!idle.suspend("thread:a"));
    }

    #[test]
    fn text_preview_reads_like_v1() {
        // v1 `textPreview.test.ts` cases.
        let body = "1\n00:00:01,000 --> 00:00:02,000\nHello\n".as_bytes();
        assert_eq!(
            text_preview_of(body, body.len() as u64),
            TextPreview::Text {
                text: "1\n00:00:01,000 --> 00:00:02,000\nHello\n".to_owned(),
                truncated: false,
            }
        );
        // A partial fetch is truncated and never ends
        // mid-character.
        let body = "héllo wörld, this is a longer line".as_bytes();
        assert_eq!(
            text_preview_of(&body[..2], body.len() as u64),
            TextPreview::Text {
                text: "h".to_owned(),
                truncated: true,
            }
        );
        assert_eq!(
            text_preview_of(&body[..3], body.len() as u64),
            TextPreview::Text {
                text: "hé".to_owned(),
                truncated: true,
            }
        );
        // NULs are binary whatever the name claimed;
        // malformed UTF-8 degrades to replacement
        // glyphs, not a failure.
        assert_eq!(
            text_preview_of(&[0x50, 0x4b, 0x03, 0x04, 0x00, 0x00], 6),
            TextPreview::Binary
        );
        assert_eq!(
            text_preview_of(&[], 0),
            TextPreview::Text {
                text: String::new(),
                truncated: false,
            }
        );
        assert_eq!(
            text_preview_of(&[0x61, 0xff, 0x62], 3),
            TextPreview::Text {
                text: "a\u{fffd}b".to_owned(),
                truncated: false,
            }
        );
        assert_eq!(
            text_preview_range(),
            format!("bytes=0-{}", TEXT_PREVIEW_BYTES - 1)
        );
        assert_eq!(format_bytes(1023 * 1024), "1023 KB");
        assert_eq!(format_bytes(1024 * 1024 - 1), "1 MB");
        assert_eq!(
            truncated_note(TEXT_PREVIEW_BYTES as u64, 3 * 1024 * 1024),
            "Showing the first 256 KB of 3 MB."
        );
    }

    #[test]
    fn preview_spoken_names_each_settled_state() {
        assert_eq!(preview_spoken_line(&PreviewSpoken::Loading), "");
        assert_eq!(
            preview_spoken_line(&PreviewSpoken::Ready {
                name: "notes.txt",
                note: "12 KB",
            }),
            "Preview of notes.txt ready. 12 KB."
        );
        assert_eq!(
            preview_spoken_line(&PreviewSpoken::Ready {
                name: "big.log",
                note: "Showing the first 256 KB of 3 MB.",
            }),
            "Preview of big.log ready. Showing the first 256 KB of 3 MB."
        );
        assert_eq!(
            preview_spoken_line(&PreviewSpoken::Binary { name: "a.zip" }),
            "a.zip doesn't look like text, so it can't preview."
        );
        assert_eq!(
            preview_spoken_line(&PreviewSpoken::Failed { name: "a.txt" }),
            "Couldn't load the preview of a.txt."
        );
        assert_eq!(
            preview_spoken_line(&PreviewSpoken::Copied { name: "a.txt" }),
            "Preview text of a.txt copied."
        );
    }
}
