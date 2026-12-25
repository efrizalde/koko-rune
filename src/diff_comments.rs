//! Diff line comments (v1 #105, `dock/diffComments.ts` +
//! `dock/diffCommentQueue.ts` at f568c48): the user comments
//! on diff lines, queues the notes locally, and "Send to
//! composer" inserts one structured block per comment into
//! the thread draft. Nothing sends on its own and no daemon
//! RPC carries comments — the queue is client-local, kept in
//! the saved UI state (`diff-comments.json` beside the other
//! app-root prefs) so it survives a restart.
//!
//! A comment anchors by file, side, line range, and the exact
//! quoted lines, so a refreshed patch can prove the anchor
//! still names the same code — or mark the comment stale
//! instead of guessing a new anchor. A turn/commit comment
//! additionally rechecks against the cumulative thread
//! patch: when a later turn changed its quoted added lines,
//! it goes stale (v1 PR #1763).

use serde_json::{Map, Value, json};

/// Which numbering the range uses: `new` for added/context
/// lines, `old` for removed ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    New,
    Old,
}

impl Side {
    fn name(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Old => "old",
        }
    }
}

/// One diff line's kind (v1 `DiffLine['kind']`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    Add,
    Del,
    Ctx,
}

impl LineKind {
    fn name(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Del => "del",
            Self::Ctx => "ctx",
        }
    }

    /// Sign painted before the line (v1 card marker; removed
    /// lines paint a minus sign, the composer block a hyphen).
    pub fn sign(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Del => "\u{2212}",
            Self::Ctx => " ",
        }
    }
}

/// One exact line a comment was started on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuotedLine {
    pub kind: LineKind,
    pub text: String,
}

/// One queued line comment (v1 `DiffComment`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffComment {
    pub id: String,
    pub path: String,
    pub side: Side,
    pub start_line: u32,
    pub end_line: u32,
    /// The exact lines the comment was started on.
    pub quoted: Vec<QuotedLine>,
    /// The range quoted more than the cap, so `quoted` holds
    /// only its first lines. `None` on comments queued before
    /// the flag existed.
    pub truncated: Option<bool>,
    pub text: String,
    /// The quoted lines no longer sit at this anchor.
    pub stale: bool,
    /// The diff source the comment was anchored in
    /// (`thread`, `turn:<id>`, `commit:<hash>`, …); only
    /// that source revalidates it.
    pub source: String,
}

/// Most comments queued per thread (v1 `MAX_DIFF_COMMENTS`).
pub const MAX_DIFF_COMMENTS: usize = 50;
/// A range longer than this quotes its first lines and says
/// so in the block (v1 `MAX_QUOTED_LINES`).
pub const MAX_QUOTED_LINES: usize = 100;
/// Threads whose queued comments are kept across restarts
/// (v1 `MAX_DIFF_COMMENT_THREADS`).
pub const MAX_DIFF_COMMENT_THREADS: usize = 100;

// --- Unified-diff parsing (v1 `shared/lib/diff.ts`) --------

struct PatchLine {
    kind: LineKind,
    text: String,
    old_no: Option<u32>,
    new_no: Option<u32>,
}

struct PatchFile {
    path: String,
    old_path: Option<String>,
    lines: Vec<PatchLine>,
}

/// `@@ -a[,b] +c[,d] @@` hunk header starts.
fn hunk_starts(raw: &str) -> Option<(u32, u32)> {
    let rest = raw.strip_prefix("@@ -")?;
    let (old, rest) = rest.split_once(" +")?;
    let (new, _) = rest.split_once(" @@")?;
    let start = |part: &str| part.split(',').next()?.parse::<u32>().ok();
    Some((start(old)?, start(new)?))
}

/// Files -> numbered lines, in patch order. Faithful to v1
/// `parseUnifiedDiff`, including an empty line inside a hunk
/// reading as a context line.
fn parse_patch(patch: &str) -> Vec<PatchFile> {
    let mut files: Vec<PatchFile> = Vec::new();
    let mut in_hunk = false;
    let (mut old_no, mut new_no) = (0u32, 0u32);
    for raw in patch.split('\n') {
        if let Some(rest) = raw.strip_prefix("diff --git ") {
            // `a/<old> b/<new>`; the new path is the tail.
            let path = rest.split_once(" b/").map_or("", |(_, new)| new).to_owned();
            files.push(PatchFile {
                path,
                old_path: None,
                lines: Vec::new(),
            });
            in_hunk = false;
            continue;
        }
        let Some(file) = files.last_mut() else {
            continue;
        };
        if let Some(old) = raw.strip_prefix("rename from ") {
            file.old_path = Some(old.to_owned());
            continue;
        }
        if raw.starts_with("new file mode")
            || raw.starts_with("deleted file mode")
            || raw.starts_with("Binary files")
            || raw.starts_with("index ")
            || raw.starts_with("--- ")
            || raw.starts_with("+++ ")
            || raw.starts_with("similarity")
            || raw.starts_with("rename to ")
            || raw.starts_with("old mode")
            || raw.starts_with("new mode")
        {
            continue;
        }
        if let Some((old_start, new_start)) = hunk_starts(raw) {
            in_hunk = true;
            old_no = old_start;
            new_no = new_start;
            continue;
        }
        if !in_hunk || raw == "\\ No newline at end of file" {
            continue;
        }
        let line = if let Some(text) = raw.strip_prefix('+') {
            let line = PatchLine {
                kind: LineKind::Add,
                text: text.to_owned(),
                old_no: None,
                new_no: Some(new_no),
            };
            new_no += 1;
            line
        } else if let Some(text) = raw.strip_prefix('-') {
            let line = PatchLine {
                kind: LineKind::Del,
                text: text.to_owned(),
                old_no: Some(old_no),
                new_no: None,
            };
            old_no += 1;
            line
        } else if raw.starts_with(' ') || raw.is_empty() {
            let line = PatchLine {
                kind: LineKind::Ctx,
                text: raw.get(1..).unwrap_or("").to_owned(),
                old_no: Some(old_no),
                new_no: Some(new_no),
            };
            old_no += 1;
            new_no += 1;
            line
        } else {
            continue;
        };
        file.lines.push(line);
    }
    files
}

fn line_no(line: &PatchLine, side: Side) -> Option<u32> {
    match side {
        Side::New => line.new_no,
        Side::Old => line.old_no,
    }
}

/// Every line of one file in a patch, in patch order. A
/// per-file patch is the fallback when its header path
/// differs from the comment path (a group thread prefixes
/// the repository, the patch does not). A multi-file patch
/// with no matching file quotes nothing: borrowing another
/// file's lines would re-point a comment at code the user
/// never saw.
fn patch_lines<'a>(files: &'a [PatchFile], path: &str) -> &'a [PatchLine] {
    let file = files
        .iter()
        .find(|file| file.path == path)
        .or_else(|| (files.len() == 1).then(|| &files[0]));
    file.map_or(&[], |file| &file.lines)
}

/// Where a comment path lands when a patch renames its file,
/// else `None`. A group thread prefixes the repository on
/// the comment path while the patch header does not, so the
/// prefix carries over to the new path.
pub fn renamed_comment_path(comment_path: &str, patch: &str) -> Option<String> {
    let files = parse_patch(patch);
    renamed_in(&files, comment_path)
}

fn renamed_in(files: &[PatchFile], comment_path: &str) -> Option<String> {
    let file = files.iter().find(|file| {
        file.old_path.as_deref().is_some_and(|old| {
            comment_path == old
                || comment_path
                    .strip_suffix(old)
                    .is_some_and(|prefix| prefix.ends_with('/'))
        })
    })?;
    let old = file.old_path.as_deref()?;
    let next = format!(
        "{}{}",
        &comment_path[..comment_path.len() - old.len()],
        file.path
    );
    (next != comment_path).then_some(next)
}

/// The lines a range quotes: patch lines on `side` whose
/// number falls in the range, in patch order. A new-side
/// range quotes added and context lines; an old-side range
/// quotes removed and context lines.
pub fn quote_range(
    patch: &str,
    path: &str,
    side: Side,
    start_line: u32,
    end_line: u32,
    limit: usize,
) -> Vec<QuotedLine> {
    quote_in(&parse_patch(patch), path, side, start_line, end_line, limit)
}

fn quote_in(
    files: &[PatchFile],
    path: &str,
    side: Side,
    start_line: u32,
    end_line: u32,
    limit: usize,
) -> Vec<QuotedLine> {
    let (lo, hi) = if start_line <= end_line {
        (start_line, end_line)
    } else {
        (end_line, start_line)
    };
    patch_lines(files, path)
        .iter()
        .filter(|line| line_no(line, side).is_some_and(|no| (lo..=hi).contains(&no)))
        .take(limit)
        .map(|line| QuotedLine {
            kind: line.kind,
            text: line.text.clone(),
        })
        .collect()
}

/// Whether the quote stops at the cap while the range runs
/// past it. Comments queued before the flag existed carry no
/// marker, so a full quote inside a wider range reads as
/// truncated there too.
pub fn diff_comment_truncated(comment: &DiffComment) -> bool {
    comment.truncated.unwrap_or_else(|| {
        comment.quoted.len() >= MAX_QUOTED_LINES
            && (comment.end_line - comment.start_line + 1) as usize > MAX_QUOTED_LINES
    })
}

/// The first changed line of a file, for the keyboard-only
/// start.
pub fn first_changed_line(patch: &str, path: &str) -> Option<(Side, u32)> {
    let files = parse_patch(patch);
    let lines = patch_lines(&files, path);
    for line in lines {
        match line.kind {
            LineKind::Add => {
                if let Some(no) = line.new_no {
                    return Some((Side::New, no));
                }
            }
            LineKind::Del => {
                if let Some(no) = line.old_no {
                    return Some((Side::Old, no));
                }
            }
            LineKind::Ctx => {}
        }
    }
    lines
        .iter()
        .find_map(|line| line.new_no)
        .map(|no| (Side::New, no))
}

/// Re-anchor a comment against a refreshed patch. The anchor
/// holds when the same range still quotes the same lines.
/// When the quoted block moved as one piece to exactly one
/// other range on the same side, the comment follows its
/// quoted lines. Anything else — the lines changed, vanished,
/// or now match in several places — marks the comment stale
/// rather than re-pointing it at code the user never saw.
pub fn reanchor_comment(comment: &DiffComment, patch: &str) -> DiffComment {
    let files = parse_patch(patch);
    // A rename keeps the file, so the comment follows it to
    // the new path and revalidates there.
    let mut base = comment.clone();
    if let Some(renamed) = renamed_in(&files, &comment.path) {
        base.path = renamed;
    }
    if base.quoted.is_empty() {
        base.stale = true;
        return base;
    }
    let at_range = quote_in(
        &files,
        &base.path,
        base.side,
        base.start_line,
        base.end_line,
        MAX_QUOTED_LINES,
    );
    if at_range == base.quoted {
        base.stale = false;
        return base;
    }
    let lines: Vec<&PatchLine> = patch_lines(&files, &base.path)
        .iter()
        .filter(|line| line_no(line, base.side).is_some())
        .collect();
    let mut matches: Vec<u32> = Vec::new();
    if base.quoted.len() <= lines.len() {
        for i in 0..=lines.len() - base.quoted.len() {
            let window = &lines[i..i + base.quoted.len()];
            // The block must be contiguous in the side's
            // numbering, not stitched across hunks that happen
            // to hold the same text.
            let contiguous = window.windows(2).all(|pair| {
                line_no(pair[1], base.side) == line_no(pair[0], base.side).map(|no| no + 1)
            });
            if contiguous
                && window
                    .iter()
                    .zip(&base.quoted)
                    .all(|(line, want)| line.kind == want.kind && line.text == want.text)
            {
                matches.push(line_no(window[0], base.side).unwrap_or(0));
            }
        }
    }
    if let [start] = matches.as_slice() {
        // Keep the range width: a truncated quote holds fewer
        // lines than the range spans, and shrinking the range
        // would hide the truncation.
        base.end_line = start + (base.end_line - base.start_line);
        base.start_line = *start;
        base.stale = false;
        return base;
    }
    base.stale = true;
    base
}

/// Recheck a historical comment (anchored in one turn or
/// commit) against the thread patch, which is cumulative
/// since the thread started. A quote made only of added
/// lines must still appear in that patch as one contiguous
/// block; when it does not, a later turn changed or removed
/// those lines, so the comment goes stale. A quote with
/// context lines, or a removed-lines quote, can be absent
/// from the cumulative patch without having changed (hunk
/// context is trimmed, and removed lines may predate the
/// thread), so those stay as they are rather than going
/// stale on a guess. This never un-stales or moves a
/// comment: the thread patch numbers lines as they are now,
/// not as the anchored turn numbered them.
pub fn stale_against_thread_patch(comment: &DiffComment, patch: &str) -> DiffComment {
    if comment.stale || comment.side != Side::New || comment.quoted.is_empty() {
        return comment.clone();
    }
    if comment.quoted.iter().any(|line| line.kind != LineKind::Add) {
        return comment.clone();
    }
    let files = parse_patch(patch);
    if files.len() > 1
        && !files.iter().any(|file| {
            comment.path == file.path
                || comment
                    .path
                    .strip_suffix(&file.path)
                    .is_some_and(|prefix| prefix.ends_with('/'))
        })
    {
        return comment.clone();
    }
    let lines: Vec<&PatchLine> = patch_lines(&files, &comment.path)
        .iter()
        .filter(|line| line.new_no.is_some())
        .collect();
    if comment.quoted.len() <= lines.len() {
        for i in 0..=lines.len() - comment.quoted.len() {
            let window = &lines[i..i + comment.quoted.len()];
            let contiguous = window
                .windows(2)
                .all(|pair| pair[1].new_no == pair[0].new_no.map(|no| no + 1));
            // Text only: the cumulative patch may show the
            // same lines as context now.
            if contiguous
                && window
                    .iter()
                    .zip(&comment.quoted)
                    .all(|(line, want)| line.text == want.text)
            {
                return comment.clone();
            }
        }
    }
    let mut stale = comment.clone();
    stale.stale = true;
    stale
}

/// `src/a.ts:3-5`, one line as `src/a.ts:3`; old-side ranges
/// say so.
pub fn diff_comment_label(path: &str, side: Side, start_line: u32, end_line: u32) -> String {
    let range = if end_line > start_line {
        format!("{start_line}-{end_line}")
    } else {
        format!("{start_line}")
    };
    let removed = if side == Side::Old {
        " (removed lines)"
    } else {
        ""
    };
    format!("{path}:{range}{removed}")
}

/// One comment as it lands in the composer: a header naming
/// the file and range, the quoted lines as a diff fence
/// (markers kept, so removed and added lines stay distinct),
/// an explicit stale note when the code has moved on, then
/// the user's words.
pub fn serialize_diff_comment(comment: &DiffComment) -> String {
    let anchor = if comment.end_line > comment.start_line {
        format!("#L{}-L{}", comment.start_line, comment.end_line)
    } else {
        format!("#L{}", comment.start_line)
    };
    let range = if comment.end_line > comment.start_line {
        format!("lines {}-{}", comment.start_line, comment.end_line)
    } else {
        format!("line {}", comment.start_line)
    };
    let side = if comment.side == Side::Old {
        ", removed lines"
    } else {
        ""
    };
    let quoted: Vec<String> = comment
        .quoted
        .iter()
        .map(|line| {
            let marker = match line.kind {
                LineKind::Add => '+',
                LineKind::Del => '-',
                LineKind::Ctx => ' ',
            };
            format!("{marker}{}", line.text)
        })
        .collect();
    let longest_run = quoted
        .iter()
        .flat_map(|line| line.split(|c| c != '`').map(str::len).collect::<Vec<_>>())
        .max()
        .unwrap_or(0);
    let fence = "`".repeat(usize::max(3, longest_run + 1));
    let mut parts = vec![
        format!(
            "Review comment on `{}{anchor}` ({range}{side}):",
            comment.path
        ),
        format!("{fence}diff"),
    ];
    parts.extend(quoted);
    parts.push(fence);
    if diff_comment_truncated(comment) {
        parts.push(format!(
            "Quote truncated to the first {MAX_QUOTED_LINES} lines of this range."
        ));
    }
    if comment.stale {
        parts.push(
            "This comment refers to code that has changed since it was written; \
             check whether it still applies."
                .to_owned(),
        );
    }
    if !comment.text.trim().is_empty() {
        parts.push(String::new());
        parts.push(comment.text.trim().to_owned());
    }
    parts.join("\n")
}

/// The whole queue as composer text: one block per comment,
/// then the handoff rule — the agent changes code, the human
/// resolves the comments.
pub fn serialize_diff_comments(comments: &[DiffComment]) -> String {
    if comments.is_empty() {
        return String::new();
    }
    let mut blocks: Vec<String> = comments.iter().map(serialize_diff_comment).collect();
    blocks.push(
        "Address these review comments in code. Do not resolve or reply to the comments; \
         I will resolve them."
            .to_owned(),
    );
    blocks.join("\n\n")
}

// --- Stored shape (v1 `parseStoredDiffComments`) -----------

fn stored_comment(value: &Value) -> Option<DiffComment> {
    let obj = value.as_object()?;
    let name = |key: &str| {
        obj.get(key)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    let line_no = |key: &str| {
        obj.get(key)
            .and_then(Value::as_u64)
            .filter(|no| *no > 0)
            .and_then(|no| u32::try_from(no).ok())
    };
    let truncated = match obj.get("truncated") {
        None => None,
        Some(Value::Bool(flag)) => Some(*flag),
        Some(_) => return None,
    };
    let side = match obj.get("side").and_then(Value::as_str) {
        Some("new") => Side::New,
        Some("old") => Side::Old,
        _ => return None,
    };
    let (start_line, end_line) = (line_no("startLine")?, line_no("endLine")?);
    if end_line < start_line {
        return None;
    }
    let quoted_raw = obj.get("quoted")?.as_array()?;
    if quoted_raw.is_empty() || quoted_raw.len() > MAX_QUOTED_LINES {
        return None;
    }
    let mut quoted = Vec::new();
    for line in quoted_raw {
        let line = line.as_object()?;
        let kind = match line.get("kind").and_then(Value::as_str) {
            Some("add") => LineKind::Add,
            Some("del") => LineKind::Del,
            Some("ctx") => LineKind::Ctx,
            _ => return None,
        };
        quoted.push(QuotedLine {
            kind,
            text: line.get("text")?.as_str()?.to_owned(),
        });
    }
    Some(DiffComment {
        id: name("id")?,
        path: name("path")?,
        side,
        start_line,
        end_line,
        quoted,
        truncated,
        text: obj.get("text")?.as_str()?.to_owned(),
        stale: obj.get("stale")?.as_bool()?,
        source: name("source")?,
    })
}

/// Queued comments read back from the saved UI state, by
/// thread, oldest thread first. The state file is plain JSON
/// the user can edit, so anything that does not match the
/// comment shape is dropped instead of trusted, and the same
/// caps the live queue enforces apply here.
pub fn parse_stored(value: &Value) -> Vec<(String, Vec<DiffComment>)> {
    let Some(obj) = value.as_object() else {
        return Vec::new();
    };
    let mut queues: Vec<(String, Vec<DiffComment>)> = Vec::new();
    for (thread_id, stored) in obj {
        if thread_id.is_empty() {
            continue;
        }
        let Some(stored) = stored.as_array() else {
            continue;
        };
        let mut comments: Vec<DiffComment> = Vec::new();
        for entry in stored {
            let Some(comment) = stored_comment(entry) else {
                continue;
            };
            if comments.iter().any(|kept| kept.id == comment.id) {
                continue;
            }
            comments.push(comment);
            if comments.len() >= MAX_DIFF_COMMENTS {
                break;
            }
        }
        if !comments.is_empty() {
            queues.push((thread_id.clone(), comments));
        }
        if queues.len() >= MAX_DIFF_COMMENT_THREADS {
            break;
        }
    }
    queues
}

fn comment_json(comment: &DiffComment) -> Value {
    let mut obj = Map::new();
    obj.insert("id".into(), json!(comment.id));
    obj.insert("path".into(), json!(comment.path));
    obj.insert("side".into(), json!(comment.side.name()));
    obj.insert("startLine".into(), json!(comment.start_line));
    obj.insert("endLine".into(), json!(comment.end_line));
    obj.insert(
        "quoted".into(),
        Value::Array(
            comment
                .quoted
                .iter()
                .map(|line| json!({ "kind": line.kind.name(), "text": line.text }))
                .collect(),
        ),
    );
    if comment.truncated == Some(true) {
        obj.insert("truncated".into(), json!(true));
    }
    obj.insert("text".into(), json!(comment.text));
    obj.insert("stale".into(), json!(comment.stale));
    obj.insert("source".into(), json!(comment.source));
    Value::Object(obj)
}

// --- The per-thread queue (v1 `diffCommentQueue.ts`) -------

/// Queues by thread, oldest first; a thread moves to the
/// newest end whenever its queue changes, and only the
/// newest [`MAX_DIFF_COMMENT_THREADS`] threads are kept.
#[derive(Debug, Default)]
pub struct Queue {
    queues: Vec<(String, Vec<DiffComment>)>,
}

impl Queue {
    pub fn from_stored(value: &Value) -> Self {
        Self {
            queues: parse_stored(value),
        }
    }

    /// Saved-state shape; `None` when nothing is queued (v1
    /// saves `undefined`, dropping the key).
    pub fn to_stored(&self) -> Option<Value> {
        if self.queues.is_empty() {
            return None;
        }
        let mut obj = Map::new();
        for (thread_id, comments) in &self.queues {
            obj.insert(
                thread_id.clone(),
                Value::Array(comments.iter().map(comment_json).collect()),
            );
        }
        Some(Value::Object(obj))
    }

    pub fn comments_for(&self, thread_id: &str) -> &[DiffComment] {
        self.queues
            .iter()
            .find(|(id, _)| id == thread_id)
            .map_or(&[], |(_, comments)| comments)
    }

    fn set_queue(&mut self, thread_id: &str, next: Vec<DiffComment>) {
        self.queues.retain(|(id, _)| id != thread_id);
        if !next.is_empty() {
            self.queues.push((thread_id.to_owned(), next));
        }
        if self.queues.len() > MAX_DIFF_COMMENT_THREADS {
            let excess = self.queues.len() - MAX_DIFF_COMMENT_THREADS;
            self.queues.drain(..excess);
        }
    }

    /// Queue a comment; false when the queue is full and
    /// nothing was added.
    pub fn queue(&mut self, thread_id: &str, comment: DiffComment) -> bool {
        let queue = self.comments_for(thread_id);
        if queue.len() >= MAX_DIFF_COMMENTS {
            return false;
        }
        let mut next = queue.to_vec();
        next.push(comment);
        self.set_queue(thread_id, next);
        true
    }

    /// Edit one comment's text (v1 `update` with a text
    /// patch; the card editor is its only caller).
    pub fn update_text(&mut self, thread_id: &str, id: &str, text: &str) {
        let next: Vec<DiffComment> = self
            .comments_for(thread_id)
            .iter()
            .map(|comment| {
                let mut comment = comment.clone();
                if comment.id == id {
                    comment.text = text.to_owned();
                }
                comment
            })
            .collect();
        self.set_queue(thread_id, next);
    }

    pub fn remove(&mut self, thread_id: &str, id: &str) {
        let next: Vec<DiffComment> = self
            .comments_for(thread_id)
            .iter()
            .filter(|comment| comment.id != id)
            .cloned()
            .collect();
        self.set_queue(thread_id, next);
    }

    pub fn clear(&mut self, thread_id: &str) {
        self.set_queue(thread_id, Vec::new());
    }

    /// Revalidate one file's comments from one source against
    /// its refreshed patch. Comments anchored in another
    /// source keep their state: a turn's historical patch
    /// must not un-stale a comment the workspace moved past.
    /// Returns whether anything changed (persist then).
    pub fn revalidate(&mut self, thread_id: &str, path: &str, source: &str, patch: &str) -> bool {
        let mut changed = false;
        let next: Vec<DiffComment> = self
            .comments_for(thread_id)
            .iter()
            .map(|comment| {
                // A renamed file revalidates under its new
                // path, so its comments follow the rename
                // instead of stranding on the old path.
                if comment.source != source {
                    return comment.clone();
                }
                if comment.path != path
                    && renamed_comment_path(&comment.path, patch).as_deref() != Some(path)
                {
                    return comment.clone();
                }
                let reanchored = reanchor_comment(comment, patch);
                if reanchored != *comment {
                    changed = true;
                }
                reanchored
            })
            .collect();
        if changed {
            self.set_queue(thread_id, next);
        }
        changed
    }

    /// Recheck one file's historical comments (anchored in a
    /// turn or commit) against the cumulative thread patch,
    /// so a later turn that changed their quoted lines marks
    /// them stale. Same-source comments revalidate through
    /// [`Queue::revalidate`] instead and are left alone here.
    pub fn recheck_against_thread(&mut self, thread_id: &str, path: &str, patch: &str) -> bool {
        let mut changed = false;
        let next: Vec<DiffComment> = self
            .comments_for(thread_id)
            .iter()
            .map(|comment| {
                if comment.path != path
                    || !(comment.source.starts_with("turn:")
                        || comment.source.starts_with("commit:"))
                {
                    return comment.clone();
                }
                let rechecked = stale_against_thread_patch(comment, patch);
                if rechecked != *comment {
                    changed = true;
                }
                rechecked
            })
            .collect();
        if changed {
            self.set_queue(thread_id, next);
        }
        changed
    }

    /// Mark a source's comments stale (its turn was
    /// discarded; v1 `staleDiffComments` on the discarded
    /// turn source). The dock has no discarded-turn set yet,
    /// so only tests call this until that seam lands.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "discarded-turn seam owed, docs/diff-comments-r31.md"
        )
    )]
    pub fn stale_source(&mut self, thread_id: &str, source: &str) -> bool {
        let queue = self.comments_for(thread_id);
        if !queue
            .iter()
            .any(|comment| comment.source == source && !comment.stale)
        {
            return false;
        }
        let next: Vec<DiffComment> = queue
            .iter()
            .map(|comment| {
                let mut comment = comment.clone();
                if comment.source == source {
                    comment.stale = true;
                }
                comment
            })
            .collect();
        self.set_queue(thread_id, next);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ported from v1 `diffComments.test.ts` (f568c48).
    const PATCH: &str = "diff --git a/src/a.ts b/src/a.ts\n--- a/src/a.ts\n+++ b/src/a.ts\n@@ -1,4 +1,4 @@\n const a = 1\n-const b = 2\n+const b = 3\n const c = 4\n const d = 5\n";

    fn comment() -> DiffComment {
        DiffComment {
            id: "c1".into(),
            path: "src/a.ts".into(),
            side: Side::New,
            start_line: 2,
            end_line: 3,
            quoted: quote_range(PATCH, "src/a.ts", Side::New, 2, 3, MAX_QUOTED_LINES),
            truncated: None,
            text: "why 3?".into(),
            stale: false,
            source: "thread".into(),
        }
    }

    fn quoted(kind: LineKind, text: &str) -> QuotedLine {
        QuotedLine {
            kind,
            text: text.into(),
        }
    }

    #[test]
    fn range_quotes_exactly_its_lines() {
        assert_eq!(
            quote_range(PATCH, "src/a.ts", Side::New, 2, 3, MAX_QUOTED_LINES),
            vec![
                quoted(LineKind::Add, "const b = 3"),
                quoted(LineKind::Ctx, "const c = 4"),
            ]
        );
        assert_eq!(
            quote_range(PATCH, "src/a.ts", Side::Old, 2, 2, MAX_QUOTED_LINES),
            vec![quoted(LineKind::Del, "const b = 2")]
        );
        assert_eq!(first_changed_line(PATCH, "src/a.ts"), Some((Side::Old, 2)));
    }

    #[test]
    fn refreshing_same_diff_keeps_anchor() {
        assert_eq!(reanchor_comment(&comment(), PATCH), comment());
    }

    #[test]
    fn moved_block_keeps_comment_on_quoted_lines() {
        let moved = PATCH.replace("@@ -1,4 +1,4 @@", "@@ -1,4 +3,4 @@");
        let next = reanchor_comment(&comment(), &moved);
        assert!(!next.stale);
        assert_eq!((next.start_line, next.end_line), (4, 5));
    }

    #[test]
    fn changed_quoted_lines_mark_stale_never_repointed() {
        let changed = PATCH.replace("const b = 3", "const b = 30");
        let next = reanchor_comment(&comment(), &changed);
        assert!(next.stale);
        assert_eq!(next.start_line, 2);
    }

    #[test]
    fn vanished_file_and_ambiguous_match_go_stale() {
        assert!(reanchor_comment(&comment(), "").stale);
        let twice = "diff --git a/src/a.ts b/src/a.ts\n--- a/src/a.ts\n+++ b/src/a.ts\n@@ -1,2 +1,6 @@\n+const b = 3\n+const c = 4\n const x = 0\n+const b = 3\n+const c = 4\n";
        assert!(reanchor_comment(&comment(), twice).stale);
    }

    const RENAMED: &str = "diff --git a/src/a.ts b/src/b.ts\nsimilarity index 90%\nrename from src/a.ts\nrename to src/b.ts\n--- a/src/a.ts\n+++ b/src/b.ts\n@@ -1,4 +1,4 @@\n const a = 1\n-const b = 2\n+const b = 3\n const c = 4\n const d = 5\n";

    #[test]
    fn renamed_file_keeps_comment_under_new_path() {
        let next = reanchor_comment(&comment(), RENAMED);
        assert_eq!(next.path, "src/b.ts");
        assert!(!next.stale);
        assert_eq!(next.start_line, 2);
        let mut grouped = comment();
        grouped.path = "api/src/a.ts".into();
        let grouped = reanchor_comment(&grouped, RENAMED);
        assert_eq!(grouped.path, "api/src/b.ts");
        assert!(!grouped.stale);
    }

    #[test]
    fn rename_with_changed_lines_goes_stale_under_new_path() {
        let next = reanchor_comment(&comment(), &RENAMED.replace("const b = 3", "const b = 30"));
        assert_eq!(next.path, "src/b.ts");
        assert!(next.stale);
        assert_eq!(next.start_line, 2);
    }

    #[test]
    fn queue_revalidates_renamed_file_under_new_path_only() {
        let mut queue = Queue::default();
        assert!(queue.queue("t1", comment()));
        let mut turn = comment();
        turn.id = "c2".into();
        turn.source = "turn".into();
        assert!(queue.queue("t1", turn));
        queue.revalidate("t1", "src/b.ts", "thread", RENAMED);
        let comments = queue.comments_for("t1");
        assert_eq!(comments[0].path, "src/b.ts");
        assert!(!comments[0].stale);
        assert_eq!(comments[1].path, "src/a.ts");
    }

    #[test]
    fn multi_file_patch_never_quotes_another_file() {
        let other = PATCH.replace("src/a.ts", "src/other.ts");
        let both = format!("{PATCH}{other}");
        assert!(quote_range(&both, "src/missing.ts", Side::New, 2, 3, MAX_QUOTED_LINES).is_empty());
        let mut missing = comment();
        missing.path = "src/missing.ts".into();
        assert!(reanchor_comment(&missing, &both).stale);
        // A per-file patch still quotes when the header path
        // differs, as a group repository prefix makes it.
        assert_eq!(
            quote_range(PATCH, "api/src/a.ts", Side::New, 2, 3, MAX_QUOTED_LINES).len(),
            2
        );
    }

    #[test]
    fn composer_insertion_is_one_block_per_comment() {
        let mut old = comment();
        old.id = "c2".into();
        old.side = Side::Old;
        old.end_line = 2;
        old.quoted = quote_range(PATCH, "src/a.ts", Side::Old, 2, 2, MAX_QUOTED_LINES);
        old.text = "this guard was right".into();
        let text = serialize_diff_comments(&[comment(), old]);
        assert!(
            text.contains("Review comment on `src/a.ts#L2-L3` (lines 2-3):"),
            "{text}"
        );
        assert!(
            text.contains("```diff\n+const b = 3\n const c = 4\n```"),
            "{text}"
        );
        assert!(text.contains("why 3?"), "{text}");
        assert!(
            text.contains("Review comment on `src/a.ts#L2` (line 2, removed lines):"),
            "{text}"
        );
        assert!(text.contains("-const b = 2"), "{text}");
        assert!(
            text.contains("Do not resolve or reply to the comments; I will resolve them."),
            "{text}"
        );
    }

    #[test]
    fn stale_comment_says_code_changed_in_its_block() {
        let mut stale = comment();
        stale.stale = true;
        assert!(serialize_diff_comment(&stale).contains(
            "refers to code that has changed since it was written; check whether it still applies"
        ));
    }

    #[test]
    fn quote_past_cap_says_so_flagged_or_legacy() {
        let wide: Vec<String> = (1..=MAX_QUOTED_LINES + 5)
            .map(|i| format!("+line {i}"))
            .collect();
        let patch = format!(
            "diff --git a/src/a.ts b/src/a.ts\n--- a/src/a.ts\n+++ b/src/a.ts\n@@ -0,0 +1,{} @@\n{}\n",
            MAX_QUOTED_LINES + 5,
            wide.join("\n")
        );
        let quoted = quote_range(&patch, "src/a.ts", Side::New, 1, 105, MAX_QUOTED_LINES);
        assert_eq!(quoted.len(), MAX_QUOTED_LINES);
        assert_eq!(
            quote_range(&patch, "src/a.ts", Side::New, 1, 105, MAX_QUOTED_LINES + 1).len(),
            MAX_QUOTED_LINES + 1
        );
        for truncated in [Some(true), None] {
            let mut entry = comment();
            entry.start_line = 1;
            entry.end_line = 105;
            entry.quoted = quoted.clone();
            entry.truncated = truncated;
            assert!(diff_comment_truncated(&entry));
            assert!(serialize_diff_comment(&entry).contains(&format!(
                "Quote truncated to the first {MAX_QUOTED_LINES} lines of this range."
            )));
        }
        assert!(!diff_comment_truncated(&comment()));
        assert!(!serialize_diff_comment(&comment()).contains("Quote truncated"));
        // A stored truncated flag of the wrong shape drops
        // the entry, not the queue.
        let mut flagged = comment();
        flagged.start_line = 1;
        flagged.end_line = 105;
        flagged.quoted = quoted;
        flagged.truncated = Some(true);
        let mut bad = comment_json(&flagged);
        bad["id"] = json!("c2");
        bad["truncated"] = json!("yes");
        let queue = Queue::from_stored(&json!({ "t1": [comment_json(&flagged), bad] }));
        assert_eq!(queue.comments_for("t1"), [flagged]);
    }

    #[test]
    fn moved_truncated_quote_keeps_range_width() {
        let moved = PATCH.replace("@@ -1,4 +1,4 @@", "@@ -1,4 +3,4 @@");
        let mut entry = comment();
        entry.end_line = 9;
        entry.truncated = Some(true);
        let next = reanchor_comment(&entry, &moved);
        assert!(!next.stale);
        assert_eq!((next.start_line, next.end_line), (4, 11));
        assert_eq!(next.truncated, Some(true));
    }

    #[test]
    fn quoted_backticks_cannot_close_fence_early() {
        let mut entry = comment();
        entry.quoted = vec![quoted(LineKind::Add, "```")];
        assert!(serialize_diff_comment(&entry).contains("````diff\n+```\n````"));
    }

    #[test]
    fn queue_revalidates_only_its_own_source_and_file() {
        let mut queue = Queue::default();
        assert!(queue.queue("t1", comment()));
        let mut turn = comment();
        turn.id = "c2".into();
        turn.source = "turn".into();
        assert!(queue.queue("t1", turn));
        queue.revalidate(
            "t1",
            "src/a.ts",
            "thread",
            &PATCH.replace("const b = 3", "const b = 30"),
        );
        assert!(queue.comments_for("t1")[0].stale);
        assert!(!queue.comments_for("t1")[1].stale);
        assert!(queue.stale_source("t1", "turn"));
        assert!(queue.comments_for("t1")[1].stale);
        queue.clear("t1");
        assert!(queue.comments_for("t1").is_empty());
    }

    #[test]
    fn turn_comment_goes_stale_when_later_turn_changed_added_lines() {
        let mut turn = comment();
        turn.source = "turn:t1".into();
        turn.end_line = 2;
        turn.quoted = quote_range(PATCH, "src/a.ts", Side::New, 2, 2, MAX_QUOTED_LINES);
        // Still in the cumulative patch: current, even moved.
        assert_eq!(stale_against_thread_patch(&turn, PATCH), turn);
        let moved = PATCH.replace("@@ -1,4 +1,4 @@", "@@ -1,4 +3,4 @@");
        assert_eq!(stale_against_thread_patch(&turn, &moved), turn);
        // Changed or removed outright: stale, range kept.
        let changed =
            stale_against_thread_patch(&turn, &PATCH.replace("const b = 3", "const b = 30"));
        assert!(changed.stale);
        assert_eq!(changed.start_line, 2);
        assert!(stale_against_thread_patch(&turn, "").stale);
        // Context or removed quotes can be absent without
        // having changed: left as they are.
        let mut with_context = comment();
        with_context.source = "turn:t1".into();
        assert_eq!(
            stale_against_thread_patch(
                &with_context,
                &PATCH.replace("const b = 3", "const b = 30")
            ),
            with_context
        );
        let mut removed = comment();
        removed.source = "turn:t1".into();
        removed.side = Side::Old;
        removed.end_line = 2;
        removed.quoted = quote_range(PATCH, "src/a.ts", Side::Old, 2, 2, MAX_QUOTED_LINES);
        assert_eq!(stale_against_thread_patch(&removed, ""), removed);
        // Already stale stays stale; a multi-file patch for
        // other files proves nothing.
        let mut stale = turn.clone();
        stale.stale = true;
        assert_eq!(stale_against_thread_patch(&stale, PATCH), stale);
        let other = PATCH.replace("src/a.ts", "src/other.ts");
        assert_eq!(
            stale_against_thread_patch(&turn, &format!("{PATCH}{other}")),
            turn
        );
        let third = PATCH.replace("src/a.ts", "src/third.ts");
        assert_eq!(
            stale_against_thread_patch(&turn, &format!("{other}{third}")),
            turn
        );
    }

    #[test]
    fn queue_rechecks_turn_and_commit_against_thread_only() {
        let added = quote_range(PATCH, "src/a.ts", Side::New, 2, 2, MAX_QUOTED_LINES);
        let mut queue = Queue::default();
        for (id, source, path) in [
            ("c1", "turn:old", "src/a.ts"),
            ("c2", "commit:abc", "src/a.ts"),
            ("c3", "thread", "src/a.ts"),
            ("c4", "turn:old", "src/other.ts"),
        ] {
            let mut entry = comment();
            entry.id = id.into();
            entry.source = source.into();
            entry.path = path.into();
            entry.end_line = 2;
            entry.quoted = added.clone();
            assert!(queue.queue("t1", entry));
        }
        queue.recheck_against_thread(
            "t1",
            "src/a.ts",
            &PATCH.replace("const b = 3", "const b = 30"),
        );
        let stale: Vec<bool> = queue
            .comments_for("t1")
            .iter()
            .map(|entry| entry.stale)
            .collect();
        assert_eq!(stale, [true, true, false, false]);
    }

    #[test]
    fn queued_comments_survive_restart_through_saved_state() {
        let mut first = Queue::default();
        assert!(first.queue("t1", comment()));
        let mut stale = comment();
        stale.id = "c2".into();
        stale.stale = true;
        assert!(first.queue("t2", stale.clone()));
        first.update_text("t1", "c1", "edited before restart");
        let saved = first.to_stored().expect("saved queues");
        let mut restarted = Queue::from_stored(&saved);
        let mut edited = comment();
        edited.text = "edited before restart".into();
        assert_eq!(restarted.comments_for("t1"), [edited]);
        assert_eq!(restarted.comments_for("t2"), [stale]);
        restarted.remove("t2", "c2");
        restarted.clear("t1");
        assert!(restarted.to_stored().is_none());
    }

    #[test]
    fn saved_comments_off_shape_are_dropped_not_trusted() {
        let mut sideways = comment_json(&comment());
        sideways["id"] = json!("c2");
        sideways["side"] = json!("sideways");
        let mut no_text = comment_json(&comment());
        no_text["id"] = json!("c3");
        no_text["quoted"] = json!([{ "kind": "add" }]);
        let mut zero = comment_json(&comment());
        zero["id"] = json!("c4");
        zero["startLine"] = json!(0);
        let queue = Queue::from_stored(&json!({
            "t1": [comment_json(&comment()), comment_json(&comment()), sideways, no_text, zero, "not a comment"],
            "t2": "not a queue",
            "": [comment_json(&comment())],
        }));
        assert_eq!(queue.comments_for("t1"), [comment()]);
        assert!(queue.comments_for("t2").is_empty());
        assert!(
            Queue::from_stored(&json!("junk"))
                .comments_for("t1")
                .is_empty()
        );
        assert!(
            Queue::from_stored(&Value::Null)
                .comments_for("t1")
                .is_empty()
        );
    }

    #[test]
    fn queue_full_refuses_and_label_names_removed_lines() {
        let mut queue = Queue::default();
        for i in 0..MAX_DIFF_COMMENTS {
            let mut entry = comment();
            entry.id = format!("c{i}");
            assert!(queue.queue("t1", entry));
        }
        assert!(!queue.queue("t1", comment()));
        assert_eq!(queue.comments_for("t1").len(), MAX_DIFF_COMMENTS);
        assert_eq!(
            diff_comment_label("src/a.ts", Side::Old, 2, 2),
            "src/a.ts:2 (removed lines)"
        );
        assert_eq!(
            diff_comment_label("src/a.ts", Side::New, 2, 3),
            "src/a.ts:2-3"
        );
    }
}
