//! Terminal PTY daemon wiring (R5): the dock pane in
//! `crate::rest` against live kokod.
//!
//! Recorded v1 protocol (rust-anything judge `b482d8f`; no v1
//! checkout on this machine, so shapes are transcribed from
//! koko-v2's `koko-protocol/src/dock/terminal.rs`, itself
//! re-declared from v1 `methods.rs`, plus the v2 shell's
//! terminal actions — docs/terminal-r5.md):
//! `terminals.list{thread_id?}` -> `{terminals:[TerminalInfo]}`;
//! `terminals.create{thread_id?, cols, rows}` -> `TerminalInfo`
//! (`id, thread_id, cwd, cols, rows, title, alive, exit_code,
//! created_at`); `terminals.subscribe{terminal_id, replay:true}`
//! replays scrollback, then `terminal.output{terminal_id, data}`
//! notifications stream PTY bytes base64; `terminal.exited
//! {terminal_id, exit_code}` and `terminal.activity{...,
//! kind:output|command_finished|exited}` report lifecycle;
//! `terminals.input{terminal_id, data}` takes base64 bytes
//! (canonical in v1 source; the v2 shell's `text` alias was
//! its own invention);
//! `terminals.resize{terminal_id, cols, rows}`;
//! `terminals.close{terminal_id}`;
//! `terminals.history.list{query?, thread_id?, failures_only,
//! limit}` -> `{entries:[{command, display_command,
//! exit_code, ...}], total, cap}`;
//! `terminals.history.clear{}` -> `{cleared}`.
//! Listed/created terminals subscribe once (replay), input is
//! the typed line + `\r`, a failed input restores the line.
//!
//! Raw keys (R5 lane 2, recorded from v1 `terminal/keys.ts` +
//! `inputStream.ts` + `Terminal.tsx` at `b482d8f`, read via
//! `gh api`): v1 sends xterm.js 6.0.0 key bytes through one
//! ordered stream per terminal — bytes queue, one
//! `terminals.input` write in flight, everything queued
//! meanwhile goes as the next frame, frames cap at 32 KiB.
//! [`key_bytes`] ports `terminalKey`; [`Terminals::send_key`]
//! / [`Terminals::send_raw`] queue onto the outbox, coalescing
//! into a trailing unsent input frame for the same terminal
//! (the outbox drains in order through the one daemon leg, so
//! frames cannot pass each other). The pane hookup landed
//! (feat/r5-termhook): the focused screen in `crate::rest`
//! previews keys, claims v1's terminal commands first
//! (history/paste real, copy/find/latest/explain/fix/
//! select-all claimed with no selection surface yet), and
//! sends raw bytes here; paste is [`paste_bytes`] (newlines
//! to CR, bracketed when the program asked `CSI ?2004h`).
//! History
//! search is the v1 panel's `history.list` ask
//! (query/scope/failures, 120 ms debounce in the panel);
//! clear is the protocol call v1's Settings > Storage
//! confirm button makes — the pane itself has no clear
//! button in v1, and that row is still settings-lane work.
//!
//! Honesty: this is a line fold, not VT emulation — ANSI
//! escapes are stripped, `\r` restarts the partial line,
//! backspace pops a char. DECCKM (`CSI ?1h/l`, the
//! application-cursor mode raw arrows encode against),
//! bracketed paste (`?2004`), focus reporting (`?1004`,
//! with the enable reply), OSC 0/2 tab titles, escape
//! sequences split across output chunks (carried, like
//! split UTF-8), the alternate screen, OSC 133 shell
//! marks (v1 fa2733d: a
//! finished command's exit code stamps its command line,
//! painted as a quiet check/cross in the left padding),
//! soft-wrap rows at the PTY width (a wrapped command marks
//! its first row; reflow to the pane width keeps it there),
//! and erase-display/line mark removal (`CSI 2J` blanks the
//! screen rows and their marks, history above the screen
//! keeps both; `CSI 3J` drops history only; `CSI 2K` clears
//! the cursor row's text but not its mark, as in v1) are
//! tracked. There is no cursor addressing or screen/history
//! split beyond that window, so full-screen programs will
//! not paint faithfully (owed, docs/terminal-r5.md).

use serde_json::{Value, json};

/// Pane-derived PTY size: the dock pane is 538 wide, mono 12
/// text starts 24 from the edge with 12 trailing pad, a mono
/// cell is ~7.2px — (538-36)/7.2 = 69 cols. Rows match the
/// v1/v2 create height.
pub const COLS: u16 = 69;
/// PTY rows (v1/v2 create height).
pub const ROWS: u16 = 24;
/// Scrollback cap per session (lines kept).
const MAX_LINES: usize = 1000;
/// History page size (v1 pane ask).
const HISTORY_LIMIT: u32 = 100;
/// Most bytes one input write carries (v1 `MAX_INPUT_FRAME`);
/// a larger paste goes out as several writes in order.
const MAX_INPUT_FRAME: usize = 32 * 1024;

/// One daemon terminal (`TerminalInfo` subset we paint).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    /// Terminal id.
    pub id: String,
    /// Owning thread, when scoped.
    pub thread_id: Option<String>,
    /// Working directory.
    pub cwd: String,
    /// PTY columns the daemon holds.
    pub cols: u16,
    /// PTY rows the daemon holds.
    pub rows: u16,
    /// Tab title (may be empty).
    pub title: String,
    /// Process still running.
    pub alive: bool,
    /// Exit code once exited.
    pub exit_code: Option<i32>,
}

/// One recorded command (`terminals.history.list` entry).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    /// Command as typed, for insert/run (v1 `command`).
    pub command: String,
    /// Masked-when-secret command text lists show.
    pub display_command: String,
    /// Exit code, when finished.
    pub exit_code: Option<i32>,
    /// Project the command ran in (v1 meta line).
    pub project_name: Option<String>,
    /// Folder the command ran in (v1 meta line).
    pub cwd: String,
    /// The display text is masked (v1 meta "masked").
    pub secret_like: bool,
    /// When it started, RFC 3339 (v1 meta "when").
    pub started_at: String,
    /// It finished, exit code known or not (v1 badge:
    /// "exit unknown" vs "running").
    pub finished: bool,
}

/// Which commands the history panel asks for (v1 scope
/// toggle; default `Project`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HistoryScope {
    /// This thread's project (`thread_id` on the ask).
    #[default]
    Project,
    /// Every project on this machine (no `thread_id`).
    All,
}

/// What picking a history row does (v1 Enter vs Shift+Enter).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryPick {
    /// Send the command, no newline: nothing runs.
    Insert,
    /// Send the command, then Enter.
    Run,
}

/// One `terminals.history.list` answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryPage {
    /// Matching commands, newest first.
    pub entries: Vec<HistoryEntry>,
    /// Rows stored on this machine.
    pub total: u32,
    /// Retention cap they are pruned to.
    pub cap: u32,
}

/// UI -> daemon terminal request, queued in [`Terminals`]'s
/// outbox and drained by `poll` (dock/settings pattern).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Out {
    /// `terminals.list` for a thread scope (`None` = all).
    List {
        /// Thread scope.
        thread_id: Option<String>,
    },
    /// `terminals.create` in a thread scope.
    Create {
        /// Thread scope.
        thread_id: Option<String>,
    },
    /// `terminals.subscribe` with scrollback replay.
    Subscribe {
        /// Terminal to stream.
        terminal_id: String,
    },
    /// `terminals.input`: raw PTY bytes (a typed line + `\r`,
    /// raw keys, a history insert/run), base64 on the wire.
    Input {
        /// Terminal receiving input.
        terminal_id: String,
        /// Bytes to write, at most one v1 input frame.
        bytes: Vec<u8>,
        /// Typed line to restore into the box on failure;
        /// raw keys restore nothing.
        restore: Option<String>,
    },
    /// `terminals.resize` to the pane size.
    Resize {
        /// Terminal to resize.
        terminal_id: String,
        /// New columns.
        cols: u16,
        /// New rows.
        rows: u16,
    },
    /// `terminals.close`.
    Close {
        /// Terminal to close.
        terminal_id: String,
    },
    /// `terminals.history.list`: the v1 panel ask.
    History {
        /// Thread scope (`None` = all projects).
        thread_id: Option<String>,
        /// Trimmed search text; omitted when empty.
        query: Option<String>,
        /// Only non-zero exits (v1 Failures toggle).
        failures_only: bool,
    },
    /// `terminals.history.clear` (v1 Settings > Storage).
    HistoryClear,
}

impl Out {
    /// Wire method + params for this request.
    pub fn call(&self) -> (&'static str, Value) {
        match self {
            Self::List { thread_id } => ("terminals.list", scoped(thread_id)),
            Self::Create { thread_id } => {
                let mut params = scoped(thread_id);
                params["cols"] = json!(COLS);
                params["rows"] = json!(ROWS);
                ("terminals.create", params)
            }
            Self::Subscribe { terminal_id } => (
                "terminals.subscribe",
                json!({ "terminal_id": terminal_id, "replay": true }),
            ),
            Self::Input {
                terminal_id, bytes, ..
            } => (
                "terminals.input",
                json!({
                    "terminal_id": terminal_id,
                    "data": base64_encode(bytes),
                }),
            ),
            Self::Resize {
                terminal_id,
                cols,
                rows,
            } => (
                "terminals.resize",
                json!({ "terminal_id": terminal_id, "cols": cols, "rows": rows }),
            ),
            Self::Close { terminal_id } => {
                ("terminals.close", json!({ "terminal_id": terminal_id }))
            }
            Self::History {
                thread_id,
                query,
                failures_only,
            } => {
                // v1 panel ask: query only when typed, scope
                // only in project mode, failures always sent.
                let mut params = scoped(thread_id);
                if let Some(query) = query.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
                    params["query"] = json!(query);
                }
                params["failures_only"] = json!(failures_only);
                params["limit"] = json!(HISTORY_LIMIT);
                ("terminals.history.list", params)
            }
            Self::HistoryClear => ("terminals.history.clear", json!({})),
        }
    }

    /// The settle posted when the session drops mid-request:
    /// named connection-lost, never faked done. Resize and
    /// subscribe settles only clear their in-flight marks.
    pub fn lost(&self) -> In {
        let reason = "connection lost while talking to the terminal".to_owned();
        match self {
            Self::List { .. } => In::Listed(Err(reason)),
            Self::Create { .. } => In::Created(Err(reason)),
            Self::Subscribe { terminal_id } => In::Subscribed {
                terminal_id: terminal_id.clone(),
                result: Err(reason),
            },
            Self::Input {
                terminal_id,
                restore,
                ..
            } => In::InputSettled {
                terminal_id: terminal_id.clone(),
                restore: restore.clone(),
                result: Err(reason),
            },
            Self::Resize { terminal_id, .. } => In::Resized {
                terminal_id: terminal_id.clone(),
                result: Err(reason),
            },
            Self::Close { terminal_id } => In::Closed {
                terminal_id: terminal_id.clone(),
                result: Err(reason),
            },
            Self::History { .. } => In::History(Err(reason)),
            Self::HistoryClear => In::HistoryCleared(Err(reason)),
        }
    }
}

fn scoped(thread_id: &Option<String>) -> Value {
    match thread_id {
        Some(id) if !id.trim().is_empty() => json!({ "thread_id": id }),
        _ => json!({}),
    }
}

/// Daemon -> UI terminal settle/notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum In {
    /// `terminals.list` settled.
    Listed(Result<Vec<Info>, String>),
    /// `terminals.create` settled.
    Created(Result<Info, String>),
    /// `terminals.subscribe` settled.
    Subscribed {
        /// Terminal subscribed.
        terminal_id: String,
        /// Ok, or the daemon's error line.
        result: Result<(), String>,
    },
    /// `terminals.input` settled; a typed line rides along
    /// so a failure can restore it into the input box.
    InputSettled {
        /// Terminal that was fed.
        terminal_id: String,
        /// Typed line to restore, when there was one.
        restore: Option<String>,
        /// Ok, or the daemon's error line.
        result: Result<(), String>,
    },
    /// `terminals.resize` settled.
    Resized {
        /// Terminal resized.
        terminal_id: String,
        /// Ok, or the daemon's error line.
        result: Result<(), String>,
    },
    /// `terminals.close` settled.
    Closed {
        /// Terminal closed.
        terminal_id: String,
        /// Ok, or the daemon's error line.
        result: Result<(), String>,
    },
    /// `terminals.history.list` settled.
    History(Result<HistoryPage, String>),
    /// `terminals.history.clear` settled: rows cleared.
    HistoryCleared(Result<u32, String>),
    /// `terminal.output`: raw PTY bytes (base64 decoded).
    Output {
        /// Terminal that wrote.
        terminal_id: String,
        /// PTY bytes, may split a UTF-8 char across chunks.
        bytes: Vec<u8>,
    },
    /// `terminal.exited` / activity `exited`.
    Exited {
        /// Terminal that exited.
        terminal_id: String,
        /// Exit code, when reported.
        exit_code: Option<i32>,
    },
}

/// One completed terminal line. `exit_code` is the OSC 133
/// finish mark of the shell command on this line (v1
/// `Line.exitCode`, fa2733d), once it finished. Display
/// only: program output can forge the marks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// Line text, escapes stripped.
    pub text: String,
    /// Exit code of the command on this line, when marked.
    /// Only the first row of a wrapped command carries it.
    pub exit_code: Option<i32>,
    /// Continues the line above (soft wrap, v1 `wrapped`).
    pub wrapped: bool,
}

impl From<String> for Line {
    fn from(text: String) -> Self {
        Self {
            text,
            exit_code: None,
            wrapped: false,
        }
    }
}

impl PartialEq<str> for Line {
    fn eq(&self, other: &str) -> bool {
        self.text == other
    }
}

impl PartialEq<&str> for Line {
    fn eq(&self, other: &&str) -> bool {
        self.text == *other
    }
}

/// The command line awaiting its OSC 133 finish mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingCommand {
    /// Still the partial line (mark before the newline).
    Partial,
    /// Completed line index (mark on the blank output row).
    Line(usize),
}

/// One live (or seeded) terminal session's paint state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// Daemon info; seeded scenes use an empty id.
    pub info: Info,
    /// Completed output lines, capped.
    pub lines: Vec<Line>,
    /// Partial last line (prompt / in-progress output).
    pub partial: String,
    /// Exit mark stamped on the partial line before it
    /// completed; rides into the completed line.
    pub partial_exit_code: Option<i32>,
    /// The partial line continues the last completed line
    /// (soft wrap): its first row is already in `lines`.
    pub partial_wrapped: bool,
    /// A subscribe ask is out or answered ok: output is
    /// expected. Cleared on refusal/disconnect so the next
    /// list re-asks instead of leaving a silent tab.
    pub subscribed: bool,
    /// DECCKM: the program asked for application cursor keys
    /// (`CSI ?1h`), so arrows/Home/End encode `ESC O …`
    /// (v1 `model.applicationCursor`).
    pub application_cursor: bool,
    /// Bracketed paste (`CSI ?2004h`): paste wraps in
    /// `ESC[200~`/`ESC[201~` (v1 `model.bracketedPaste`).
    pub bracketed_paste: bool,
    /// Focus reporting (`CSI ?1004h`): focus in/out sends
    /// `ESC[I`/`ESC[O` (v1 `model.focusReporting`).
    pub focus_reporting: bool,
    /// OSC 0/2 title the program set (v1 `titleChanged`,
    /// shortened for the tab); wins over the daemon title.
    title_override: Option<String>,
    /// Alternate screen active (`CSI ?1049h`): shell marks
    /// inside it are ignored (v1 fa2733d).
    alternate: bool,
    /// DECAWM (`CSI ?7h/l`, default on): printing past the
    /// last column wraps instead of overwriting it.
    wrap_mode: bool,
    /// Command awaiting its OSC 133 finish mark, if any.
    pending_command: Option<PendingCommand>,
    /// Incomplete UTF-8 tail carried across output chunks.
    carry: Vec<u8>,
    /// Incomplete escape sequence carried across output
    /// chunks (a CSI/OSC split by the PTY read boundary
    /// must not leak its params as text).
    pending_escape: String,
    /// Reply bytes the fold owes the program (focus-report
    /// enable answer), drained by `Terminals::apply`.
    pending_reply: Vec<u8>,
    /// Pane focus as last told by the view (the `?1004h`
    /// enable reply names it, v1 `model.focused`).
    focused: bool,
    /// A trailing `\r` whose meaning (CRLF vs redraw) the
    /// next chunk decides.
    pending_cr: bool,
}

/// Friendly shell name when `raw` is just a shell
/// executable's path (v1 `shellExecutableLabel`, title.ts:
/// `Administrator: ` prefix and quotes allowed, Windows
/// consoles announce `C:\WINDOWS\system32\cmd.exe`).
fn shell_executable_label(raw: &str) -> Option<String> {
    let mut title = raw.trim();
    if title.len() > 14 && title[..14].eq_ignore_ascii_case("administrator:") {
        title = title[14..].trim_start();
    }
    if title.len() >= 2 && title.starts_with('"') && title.ends_with('"') {
        title = &title[1..title.len() - 1];
    }
    let lower = title.to_lowercase();
    let exe = lower.find(".exe")?;
    let after = &title[exe + 4..];
    if !after.is_empty() && !after.starts_with(char::is_whitespace) {
        return None;
    }
    let stem = &title[..exe];
    let name = stem.rsplit(['/', '\\']).next().unwrap_or_default();
    // The stem before the basename must be a path (or a
    // drive, or nothing), never words: `foo cmd.exe` is a
    // title, not an executable announcement.
    let prefix = &stem[..stem.len() - name.len()];
    let drive = prefix.len() == 2
        && prefix.as_bytes()[0].is_ascii_alphabetic()
        && prefix.as_bytes()[1] == b':';
    if name.is_empty()
        || name.chars().any(char::is_whitespace)
        || !(prefix.is_empty() || drive || prefix.ends_with(['/', '\\']))
    {
        return None;
    }
    Some(
        match name.to_lowercase().as_str() {
            "cmd" => "cmd",
            "powershell" | "pwsh" => "PowerShell",
            "wsl" => "WSL",
            "bash" => "bash",
            _ => name,
        }
        .to_owned(),
    )
}

/// Tab title as v1 `shortTitle` paints it: shell executable
/// paths become the shell's name, `user@host:path` becomes
/// the path, anything else stands trimmed.
fn short_title(raw: &str) -> String {
    let title = raw.trim();
    if title.is_empty() {
        return String::new();
    }
    if let Some(shell) = shell_executable_label(title) {
        return shell;
    }
    if let Some((user_host, path)) = title.split_once(':')
        && let Some((user, host)) = user_host.split_once('@')
        && !user.is_empty()
        && !user.chars().any(char::is_whitespace)
        && !host.is_empty()
        && !host.chars().any(char::is_whitespace)
    {
        return path.to_owned();
    }
    title.to_owned()
}

impl Session {
    fn new(info: Info) -> Self {
        Self {
            info,
            lines: Vec::new(),
            partial: String::new(),
            partial_exit_code: None,
            partial_wrapped: false,
            subscribed: false,
            application_cursor: false,
            bracketed_paste: false,
            focus_reporting: false,
            title_override: None,
            alternate: false,
            wrap_mode: true,
            pending_command: None,
            carry: Vec::new(),
            pending_escape: String::new(),
            pending_reply: Vec::new(),
            focused: false,
            pending_cr: false,
        }
    }

    /// Tab label: OSC title, else daemon title (both
    /// shortened as v1 `shortTitle`), else cwd basename.
    pub fn label(&self) -> String {
        let raw = self
            .title_override
            .as_deref()
            .filter(|title| !title.trim().is_empty())
            .unwrap_or(&self.info.title);
        let title = short_title(raw);
        if !title.is_empty() {
            return title;
        }
        let base = self
            .info
            .cwd
            .trim_end_matches(['/', '\\'])
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or_default()
            .trim();
        if base.is_empty() {
            "Terminal".to_owned()
        } else {
            base.to_owned()
        }
    }

    /// Folds raw PTY bytes into lines. Multi-byte chars split
    /// across chunks are carried, genuinely invalid bytes
    /// decode lossily in place (v2 link behaviour).
    fn push_bytes(&mut self, bytes: &[u8]) {
        let mut buf = std::mem::take(&mut self.carry);
        buf.extend_from_slice(bytes);
        let mut text = String::new();
        let mut rest: &[u8] = &buf;
        loop {
            match std::str::from_utf8(rest) {
                Ok(valid) => {
                    text.push_str(valid);
                    break;
                }
                Err(error) => {
                    let valid = error.valid_up_to();
                    text.push_str(std::str::from_utf8(&rest[..valid]).unwrap_or_default());
                    match error.error_len() {
                        None => {
                            self.carry = rest[valid..].to_vec();
                            break;
                        }
                        Some(len) => {
                            text.push('\u{fffd}');
                            rest = &rest[valid + len..];
                        }
                    }
                }
            }
        }
        self.push_text(&text);
    }

    fn complete_line(&mut self) {
        self.lines.push(Line {
            text: std::mem::take(&mut self.partial),
            exit_code: self.partial_exit_code.take(),
            wrapped: self.partial_wrapped,
        });
        self.partial_wrapped = false;
        if self.pending_command == Some(PendingCommand::Partial) {
            self.pending_command = Some(PendingCommand::Line(self.lines.len() - 1));
        }
        if self.lines.len() > MAX_LINES {
            let drop = self.lines.len() - MAX_LINES;
            self.lines.drain(..drop);
            if let Some(PendingCommand::Line(at)) = self.pending_command {
                self.pending_command = at.checked_sub(drop).map(PendingCommand::Line);
            }
        }
    }

    /// First row of the wrapped group ending at `at` (v1
    /// `shellMark` walks `wrapped` rows up to the command's
    /// first row, the one that carries the exit mark).
    fn first_row(&self, mut at: usize) -> usize {
        while at > 0 && self.lines.get(at).is_some_and(|line| line.wrapped) {
            at -= 1;
        }
        at
    }

    /// Re-splits completed lines at a new PTY width (v1
    /// reflow): wrapped groups rejoin, then re-wrap, and a
    /// group's exit mark stays on its first row. The partial
    /// (cursor) row is left as it stands, as v1 leaves the
    /// cursor row out of reflow. Pane resize is the caller.
    fn reflow(&mut self, cols: u16) {
        let cols = usize::from(cols.max(1));
        let old = std::mem::take(&mut self.lines);
        let mut lines: Vec<Line> = Vec::with_capacity(old.len());
        let mut pending = self.pending_command;
        let mut at = 0;
        while at < old.len() {
            let start = at;
            let mut text = old[at].text.clone();
            let mut exit_code = old[at].exit_code;
            at += 1;
            while at < old.len() && old[at].wrapped {
                text.push_str(&old[at].text);
                exit_code = exit_code.or(old[at].exit_code);
                at += 1;
            }
            if let Some(PendingCommand::Line(pending_at)) = pending
                && (start..at).contains(&pending_at)
            {
                pending = Some(PendingCommand::Line(lines.len()));
            }
            for (index, chunk) in wrap_chunks(&text, cols).into_iter().enumerate() {
                lines.push(Line {
                    text: chunk,
                    exit_code: (index == 0).then_some(exit_code).flatten(),
                    wrapped: index > 0,
                });
            }
        }
        self.lines = lines;
        self.pending_command = pending;
    }

    /// Screen rows are the last `rows - 1` completed lines
    /// plus the partial (cursor) row: the fold's stand-in
    /// for v1's screen/history split. Returns how many
    /// completed lines are history, above the screen.
    fn history_len(&self) -> usize {
        let screen = usize::from(self.info.rows.max(1)) - 1;
        self.lines.len().saturating_sub(screen)
    }

    /// Drops completed lines `[start, end)`, keeping the
    /// pending-command index honest: a pending row that is
    /// erased drops the pending mark with it (v1 keeps the
    /// blanked row object, so a later finish can stamp a
    /// blank or retyped row; the fold has no such row).
    fn drop_lines(&mut self, start: usize, end: usize) {
        if start >= end {
            return;
        }
        self.lines.drain(start..end);
        if let Some(PendingCommand::Line(at)) = self.pending_command {
            self.pending_command = if at < start {
                Some(PendingCommand::Line(at))
            } else if at >= end {
                Some(PendingCommand::Line(at - (end - start)))
            } else {
                None
            };
        }
    }

    /// `CSI J` erase in display (v1 `eraseDisplay`): mode 2
    /// blanks every screen row and deletes its exit mark
    /// (`resetLine`), history above the screen keeps text
    /// and marks; mode 3 drops history only, screen marks
    /// stay; mode 1 blanks screen rows above the cursor and
    /// the cursor row's text, whose mark survives
    /// (`replaceCells`); mode 0 erases from the cursor,
    /// which the fold holds at the partial's end, so it is
    /// a no-op here. Inside the alternate screen the erase
    /// lands on that screen, never on scrollback marks.
    /// Cleared rows collapse instead of staying blank: the
    /// fold has no cursor row to hold their place.
    fn erase_display(&mut self, mode: u32) {
        if self.alternate {
            return;
        }
        let history = self.history_len();
        match mode {
            1 => {
                let end = self.lines.len();
                self.drop_lines(history, end);
                self.partial.clear();
                self.partial_wrapped = false;
            }
            2 => {
                let end = self.lines.len();
                self.drop_lines(history, end);
                self.partial.clear();
                self.partial_exit_code = None;
                self.partial_wrapped = false;
                if self.pending_command == Some(PendingCommand::Partial) {
                    self.pending_command = None;
                }
            }
            3 => self.drop_lines(0, history),
            _ => {}
        }
    }

    /// `CSI K` erase in line (v1 `eraseLine`): unlike `2J`,
    /// erasing the cursor row keeps its exit mark in v1, so
    /// only the text (and, for mode 2, the wrap flag) goes.
    /// Mode 0 erases from the cursor at the partial's end.
    fn erase_line(&mut self, mode: u32) {
        if self.alternate {
            return;
        }
        match mode {
            1 => self.partial.clear(),
            2 => {
                self.partial.clear();
                self.partial_wrapped = false;
            }
            _ => {}
        }
    }

    /// Prints one char at the PTY width: past the last
    /// column it soft-wraps onto a continuation row (v1
    /// `print`), or overwrites the last cell with DECAWM
    /// off. Zero-width marks join the row as they stand.
    fn push_char(&mut self, ch: char) {
        let width = char_width(ch);
        if width == 0 {
            self.partial.push(ch);
            return;
        }
        let cols = usize::from(self.info.cols.max(1));
        let used: usize = self.partial.chars().map(char_width).sum();
        if used + width > cols {
            if !self.wrap_mode {
                self.partial.pop();
                self.partial.push(ch);
                return;
            }
            self.complete_line();
            self.partial_wrapped = true;
        }
        self.partial.push(ch);
    }

    /// Line fold: ANSI escapes stripped, `\n` completes a
    /// line, `\r` restarts the partial (progress redraws),
    /// backspace pops, other controls drop, printing wraps
    /// at the PTY width. An escape sequence split across
    /// output chunks is carried whole to the next chunk.
    fn push_text(&mut self, text: &str) {
        let combined;
        let mut rest = if self.pending_escape.is_empty() {
            text
        } else {
            combined = format!("{}{text}", std::mem::take(&mut self.pending_escape));
            &combined
        };
        while let Some(ch) = rest.chars().next() {
            if self.pending_cr {
                self.pending_cr = false;
                if ch == '\n' {
                    // CRLF: the \r was half the line ending.
                    self.complete_line();
                    rest = &rest[ch.len_utf8()..];
                    continue;
                }
                // Bare \r: redraw restarts the partial line.
                self.partial.clear();
                self.partial_exit_code = None;
            }
            match ch {
                '\u{1b}' => match escape_len(rest) {
                    Some(len) => {
                        let sequence = rest[..len].to_owned();
                        rest = &rest[len..];
                        self.apply_escape(&sequence);
                    }
                    None => {
                        // Split by the chunk boundary: carry
                        // it, unless it grows past any real
                        // sequence (a program that never
                        // terminates its OSC must not wedge
                        // the fold or eat memory).
                        if rest.len() <= MAX_ESCAPE_CARRY {
                            self.pending_escape = rest.to_owned();
                        }
                        return;
                    }
                },
                '\n' => self.complete_line(),
                '\r' => self.pending_cr = true,
                '\u{8}' => {
                    self.partial.pop();
                }
                '\t' => {
                    for _ in 0..4 {
                        self.push_char(' ');
                    }
                }
                ch if ch.is_control() => {}
                ch => self.push_char(ch),
            }
            if ch != '\u{1b}' {
                rest = &rest[ch.len_utf8()..];
            }
        }
    }
}

/// Longest incomplete escape carried across chunks; past
/// this the sequence is dropped as unterminated junk.
const MAX_ESCAPE_CARRY: usize = 64 * 1024;

/// Byte length of the complete escape sequence starting
/// `text` (which starts with ESC), or `None` when the
/// chunk ends inside it: CSI (`[params final`), string
/// sequences (OSC `]`, DCS `P`, SOS `X`, PM `^`, APC `_`,
/// ended by BEL or ST), charset/intermediate sequences
/// (`(B`, `#8`), or a two-char sequence.
fn escape_len(text: &str) -> Option<usize> {
    let mut chars = text.char_indices();
    chars.next(); // ESC
    let (_, second) = chars.next()?;
    match second {
        '[' => {
            for (at, ch) in chars {
                if ('\u{40}'..='\u{7e}').contains(&ch) {
                    return Some(at + ch.len_utf8());
                }
            }
            None
        }
        ']' | 'P' | 'X' | '^' | '_' => {
            let mut prev = '\0';
            for (at, ch) in chars {
                if ch == '\u{7}' || (prev == '\u{1b}' && ch == '\\') {
                    return Some(at + ch.len_utf8());
                }
                prev = ch;
            }
            None
        }
        ch if ('\u{20}'..='\u{2f}').contains(&ch) => {
            for (at, next) in chars {
                if ('\u{30}'..='\u{7e}').contains(&next) {
                    return Some(at + next.len_utf8());
                }
                if !('\u{20}'..='\u{2f}').contains(&next) {
                    return Some(at);
                }
            }
            None
        }
        _ => Some(1 + second.len_utf8()),
    }
}

impl Session {
    /// Applies one complete escape sequence. Modes the fold
    /// keeps: DECCKM (`CSI ?1h/l`), DECAWM (`?7`), focus
    /// reporting (`?1004`, enable answers with the current
    /// focus as v1 does), bracketed paste (`?2004`), the
    /// alternate screen (`?1049h/l` and kin), erase
    /// display/line (`CSI J`/`K`), soft reset (`CSI !p`,
    /// v1 `softReset`: cursor/bracketed/wrap reset, focus
    /// reporting kept), OSC 0/2 titles, and OSC 133 shell
    /// marks. RIS (`ESC c`) resets everything, scrollback
    /// included (v1 full reset).
    fn apply_escape(&mut self, sequence: &str) {
        let mut chars = sequence.chars();
        chars.next(); // ESC
        match chars.next() {
            Some('[') => {
                let inner = &sequence[2..];
                let (params, final_byte) = inner.split_at(inner.len() - 1);
                if params.starts_with('?') && (final_byte == "h" || final_byte == "l") {
                    let on = final_byte == "h";
                    // Private modes may arrive batched (`?1;25h`).
                    for mode in params[1..].split(';') {
                        match mode {
                            "1" => self.application_cursor = on,
                            "7" => self.wrap_mode = on,
                            "47" | "1047" | "1049" => self.alternate = on,
                            "1004" => {
                                self.focus_reporting = on;
                                if on {
                                    self.pending_reply.extend_from_slice(if self.focused {
                                        b"\x1b[I"
                                    } else {
                                        b"\x1b[O"
                                    });
                                }
                            }
                            "2004" => self.bracketed_paste = on,
                            _ => {}
                        }
                    }
                } else if final_byte == "J" || final_byte == "K" {
                    // Erase display/line, selective (`?J`/`?K`)
                    // included, as in v1.
                    let mode = params
                        .trim_start_matches('?')
                        .split(';')
                        .next()
                        .and_then(|first| first.parse::<u32>().ok())
                        .unwrap_or(0);
                    if final_byte == "J" {
                        self.erase_display(mode);
                    } else {
                        self.erase_line(mode);
                    }
                } else if params == "!" && final_byte == "p" {
                    self.application_cursor = false;
                    self.bracketed_paste = false;
                    self.wrap_mode = true;
                }
            }
            Some(']') => {
                let payload = sequence[2..]
                    .trim_end_matches('\u{7}')
                    .trim_end_matches("\u{1b}\\");
                if let Some(rest) = payload.strip_prefix("133;") {
                    self.shell_mark(rest);
                } else if payload == "133" {
                    self.shell_mark("");
                } else if let Some(title) = payload
                    .strip_prefix("0;")
                    .or_else(|| payload.strip_prefix("2;"))
                {
                    // v1 caps the stored title at 200 chars
                    // and only paints a non-empty shortening.
                    let title: String = title.chars().take(200).collect();
                    if !short_title(&title).is_empty() {
                        self.title_override = Some(title);
                    }
                }
            }
            Some('c') => {
                self.application_cursor = false;
                self.bracketed_paste = false;
                self.focus_reporting = false;
                self.title_override = None;
                self.alternate = false;
                self.wrap_mode = true;
                self.pending_command = None;
                self.lines.clear();
                self.partial.clear();
                self.partial_exit_code = None;
                self.partial_wrapped = false;
            }
            _ => {}
        }
    }

    /// OSC 133 shell marks (v1 `shellMark`, fa2733d): `C`
    /// starts a command, `D` finishes it with an exit code
    /// stamped on the command's own line, so the mark rides
    /// scrollback trimming. A finish with no start (first
    /// prompt, empty Enter, Ctrl+C at the prompt) marks
    /// nothing, and marks inside the alternate screen are
    /// ignored so a full-screen program cannot stamp the
    /// scrollback. A wrapped command marks its first row:
    /// `C` on the blank output row walks the wrapped rows
    /// above it up to the first, and `C` on a wrapped
    /// partial row does the same, so the mark never lands
    /// on a continuation row.
    fn shell_mark(&mut self, rest: &str) {
        if self.alternate {
            return;
        }
        let (kind, arg) = match rest.split_once(';') {
            Some((kind, arg)) => (kind, Some(arg)),
            None => (rest, None),
        };
        match kind {
            "C" => {
                self.pending_command = if self.partial.chars().any(|ch| ch != ' ') {
                    if self.partial_wrapped && !self.lines.is_empty() {
                        Some(PendingCommand::Line(self.first_row(self.lines.len() - 1)))
                    } else {
                        Some(PendingCommand::Partial)
                    }
                } else if self.lines.is_empty() {
                    None
                } else {
                    Some(PendingCommand::Line(self.first_row(self.lines.len() - 1)))
                };
            }
            "D" => {
                let pending = self.pending_command.take();
                let (Some(pending), Some(arg)) = (pending, arg) else {
                    return;
                };
                // v1 `Number(arg)`: empty reads 0, junk is NaN
                // and stamps nothing.
                let code = arg.split(';').next().unwrap_or_default().trim();
                let code = if code.is_empty() {
                    Some(0)
                } else {
                    code.parse::<i32>().ok()
                };
                let Some(code) = code else { return };
                match pending {
                    PendingCommand::Partial => self.partial_exit_code = Some(code),
                    PendingCommand::Line(at) => {
                        if let Some(line) = self.lines.get_mut(at) {
                            line.exit_code = Some(code);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

/// Cell width of one char (v1 `width.ts`, xterm.js
/// Unicode 6 table): the double-width ranges verbatim, the
/// common zero-width combining ranges; everything else is
/// one cell. Wrap points only; paint is the mono label.
fn char_width(ch: char) -> usize {
    let code = ch as u32;
    if matches!(
        code,
        0x300..=0x36f
            | 0x483..=0x489
            | 0x591..=0x5c7
            | 0x610..=0x61a
            | 0x64b..=0x65f
            | 0x1160..=0x11ff
            | 0x1ab0..=0x1aff
            | 0x1dc0..=0x1dff
            | 0x200b..=0x200f
            | 0x20d0..=0x20ff
            | 0x3099..=0x309a
            | 0xfe00..=0xfe0f
            | 0xfe20..=0xfe2f
    ) {
        0
    } else if matches!(
        code,
        0x1100..=0x115f
            | 0x2329..=0x232a
            | 0x2e80..=0x3029
            | 0x3030..=0x303e
            | 0x3040..=0x3098
            | 0x309b..=0xa4cf
            | 0xac00..=0xd7a3
            | 0xf900..=0xfaff
            | 0xfe10..=0xfe19
            | 0xfe30..=0xfe6f
            | 0xff00..=0xff60
            | 0xffe0..=0xffe6
            | 0x20000..=0x2fffd
            | 0x30000..=0x3fffd
    ) {
        2
    } else {
        1
    }
}

/// Splits one logical line into soft-wrap rows of at most
/// `cols` cells; a wide char that would straddle the edge
/// starts the next row, as in v1 `print`. An empty line is
/// one empty row.
fn wrap_chunks(text: &str, cols: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut chunk = String::new();
    let mut used = 0;
    for ch in text.chars() {
        let width = char_width(ch);
        if width > 0 && used + width > cols && !chunk.is_empty() {
            chunks.push(std::mem::take(&mut chunk));
            used = 0;
        }
        chunk.push(ch);
        used += width;
    }
    chunks.push(chunk);
    chunks
}

/// Terminal pane state, owned by `crate::rest::Rest`.
#[derive(Debug, Default)]
pub struct Terminals {
    /// Sessions in daemon order (seeded scene: one fake).
    pub sessions: Vec<Session>,
    /// Active session id.
    pub active: Option<String>,
    /// A list/create is in flight.
    pub loading: bool,
    /// Last failure line, painted in the pane.
    pub error: Option<String>,
    /// Command history rows, daemon order.
    pub history: Vec<HistoryEntry>,
    /// History failure line, when the ask refused.
    pub history_error: Option<String>,
    /// History search text (v1 panel field).
    pub history_query: String,
    /// History scope toggle (v1 default: this project).
    pub history_scope: HistoryScope,
    /// History Failures toggle.
    pub history_failures: bool,
    /// Rows stored / retention cap, from the last answer
    /// (v1 panel footer + Storage row).
    pub history_total: Option<(u32, u32)>,
    /// Highlighted history row (v1 `historyIndex`: reset
    /// on open and on every answer, ↑↓ move it).
    pub history_index: usize,
    /// Requests queued for the daemon client.
    pub outbox: Vec<Out>,
    /// Thread scope the pane last listed for.
    scope: Option<Option<String>>,
    /// Seeded parity scene: never dial, never queue.
    seeded: bool,
    /// Screen holds keyboard focus (view-told); focus
    /// reporting answers against it.
    focused: bool,
}

impl Terminals {
    /// Seeded snap scene: one shell tab with recorded lines,
    /// exactly the pre-wiring paint.
    pub fn seed(&mut self, lines: Vec<String>) {
        self.seeded = true;
        self.sessions = vec![Session {
            info: Info {
                id: String::new(),
                thread_id: None,
                cwd: String::new(),
                cols: COLS,
                rows: ROWS,
                title: "zsh".to_owned(),
                alive: true,
                exit_code: None,
            },
            lines: lines.into_iter().map(Line::from).collect(),
            partial: String::new(),
            partial_exit_code: None,
            partial_wrapped: false,
            subscribed: true,
            application_cursor: false,
            bracketed_paste: false,
            focus_reporting: false,
            title_override: None,
            alternate: false,
            wrap_mode: true,
            pending_command: None,
            carry: Vec::new(),
            pending_escape: String::new(),
            pending_reply: Vec::new(),
            focused: false,
            pending_cr: false,
        }];
        self.active = Some(String::new());
    }

    /// Seeded parity scene: keys stay local, never dial.
    pub fn is_seeded(&self) -> bool {
        self.seeded
    }

    /// The active session, if any.
    pub fn active_session(&self) -> Option<&Session> {
        let active = self.active.as_deref()?;
        self.sessions.iter().find(|s| s.info.id == active)
    }

    /// Pane opened for a thread: list its terminals once per
    /// scope (reconnect re-lists via [`Self::relist`]).
    pub fn open(&mut self, thread_id: Option<String>) {
        if self.seeded || self.scope.as_ref() == Some(&thread_id) {
            return;
        }
        self.scope = Some(thread_id.clone());
        self.loading = true;
        self.outbox.push(Out::List { thread_id });
    }

    /// Connection (re)established while the pane is open:
    /// subscriptions died with the socket, so re-list and let
    /// subscribe-on-list replay scrollback.
    pub fn relist(&mut self) {
        if self.seeded {
            return;
        }
        for session in &mut self.sessions {
            session.subscribed = false;
        }
        if let Some(scope) = self.scope.clone() {
            self.loading = true;
            self.outbox.push(Out::List { thread_id: scope });
        }
    }

    /// Connection dropped: output stops; named in the pane
    /// only through the app-level connection surface.
    pub fn disconnected(&mut self) {
        for session in &mut self.sessions {
            session.subscribed = false;
        }
        self.loading = false;
    }

    /// New-terminal button: ask the daemon; the tab appears
    /// when it answers, never faked locally.
    pub fn create(&mut self) {
        if self.seeded {
            return;
        }
        self.loading = true;
        self.error = None;
        self.outbox.push(Out::Create {
            thread_id: self.scope.clone().flatten(),
        });
    }

    /// Tab picked.
    pub fn select(&mut self, index: usize) {
        if let Some(session) = self.sessions.get(index) {
            self.active = Some(session.info.id.clone());
            self.ensure_subscribed(index);
            self.ensure_pane_size(index);
        }
    }

    /// The active session input may go to: alive, daemon-id'd,
    /// not the seeded scene.
    fn input_target(&self) -> Option<String> {
        let active = self.active.clone()?;
        let session = self.sessions.iter().find(|s| s.info.id == active)?;
        (!self.seeded && session.info.alive && !active.is_empty()).then_some(active)
    }

    /// Queues input bytes for one terminal, coalescing into
    /// a trailing unsent frame for it (v1 input stream: one
    /// write in flight, queued bytes ride the next frame;
    /// frames cap at 32 KiB, the rest follows in order). A
    /// typed line's restore text rides its frame and is
    /// never coalesced away.
    fn queue_input(&mut self, terminal_id: &str, bytes: &[u8], restore: Option<String>) {
        let mut rest = bytes;
        while !rest.is_empty() {
            if restore.is_none()
                && let Some(Out::Input {
                    terminal_id: queued_id,
                    bytes: queued,
                    restore: queued_restore,
                }) = self.outbox.last_mut()
                && queued_id == terminal_id
                && queued_restore.is_none()
                && queued.len() < MAX_INPUT_FRAME
            {
                let take = (MAX_INPUT_FRAME - queued.len()).min(rest.len());
                queued.extend_from_slice(&rest[..take]);
                rest = &rest[take..];
                continue;
            }
            let take = MAX_INPUT_FRAME.min(rest.len());
            self.outbox.push(Out::Input {
                terminal_id: terminal_id.to_owned(),
                bytes: rest[..take].to_vec(),
                restore: restore.clone(),
            });
            rest = &rest[take..];
        }
    }

    /// Run button / Enter: queue the line for the active
    /// alive session. False when there is nowhere to send it
    /// (caller keeps the typed line).
    pub fn send_input(&mut self, line: &str) -> bool {
        let Some(active) = self.input_target() else {
            return false;
        };
        self.queue_input(
            &active,
            format!("{line}\r").as_bytes(),
            Some(line.to_owned()),
        );
        true
    }

    /// Raw bytes for the active alive session (history
    /// insert/run, paste). False when nowhere to send them.
    pub fn send_raw(&mut self, bytes: &[u8]) -> bool {
        if bytes.is_empty() {
            return false;
        }
        let Some(active) = self.input_target() else {
            return false;
        };
        self.queue_input(&active, bytes, None);
        true
    }

    /// Screen focus changed (v1 onFocus/onBlur): when the
    /// program asked for focus reporting (`CSI ?1004h`),
    /// tell it `ESC[I` / `ESC[O` through the same ordered
    /// input stream as keys and paste.
    pub fn focus_in(&mut self) {
        self.focused = true;
        if self
            .active_session()
            .is_some_and(|session| session.focus_reporting)
        {
            self.send_raw(b"\x1b[I");
        }
    }

    /// Screen lost focus; see [`Self::focus_in`].
    pub fn focus_out(&mut self) {
        self.focused = false;
        if self
            .active_session()
            .is_some_and(|session| session.focus_reporting)
        {
            self.send_raw(b"\x1b[O");
        }
    }

    /// One key press against the active session, encoded as
    /// v1 encodes it ([`key_bytes`]). True when bytes were
    /// queued — the caller consumes the key then (Tab belongs
    /// to the shell, not focus navigation). False leaves the
    /// key to the app: ⌘ chords, Shift+PageUp/Down (viewport
    /// scroll in v1), no live session.
    pub fn send_key(&mut self, event: &rune::KeyEvent) -> bool {
        let Some(session) = self.active_session() else {
            return false;
        };
        let cursor = if session.application_cursor {
            CursorKeys::Application
        } else {
            CursorKeys::Normal
        };
        let Some(bytes) = key_bytes(event, cursor) else {
            return false;
        };
        self.send_raw(&bytes)
    }

    /// Close button: close the active session (removed now,
    /// v2 behaviour; a refusal is named and the next list
    /// restores it). False = no session, caller closes pane.
    pub fn close_active(&mut self) -> bool {
        let Some(active) = self.active.clone() else {
            return false;
        };
        let Some(at) = self.sessions.iter().position(|s| s.info.id == active) else {
            return false;
        };
        self.sessions.remove(at);
        self.active = self
            .sessions
            .get(at.min(self.sessions.len().saturating_sub(1)))
            .map(|s| s.info.id.clone());
        if !active.is_empty() && !self.seeded {
            self.outbox.push(Out::Close {
                terminal_id: active,
            });
        }
        true
    }

    /// History panel opened: v1 resets the query and asks
    /// (scope/failures keep their toggles).
    pub fn load_history(&mut self) {
        self.history_query.clear();
        self.history_index = 0;
        self.ask_history();
    }

    /// Search text changed: ask again (the panel debounces
    /// 120 ms in v1; the ask itself is this).
    pub fn set_history_query(&mut self, query: &str) {
        self.history_query = query.to_owned();
        self.ask_history();
    }

    /// Scope toggle flipped (This project / All projects).
    pub fn toggle_history_scope(&mut self) {
        self.history_scope = match self.history_scope {
            HistoryScope::Project => HistoryScope::All,
            HistoryScope::All => HistoryScope::Project,
        };
        self.ask_history();
    }

    /// Failures toggle flipped.
    pub fn toggle_history_failures(&mut self) {
        self.history_failures = !self.history_failures;
        self.ask_history();
    }

    fn ask_history(&mut self) {
        if self.seeded {
            return;
        }
        self.history_error = None;
        let query = self.history_query.trim();
        self.outbox.push(Out::History {
            thread_id: match self.history_scope {
                HistoryScope::Project => self.scope.clone().flatten(),
                HistoryScope::All => None,
            },
            query: (!query.is_empty()).then(|| query.to_owned()),
            failures_only: self.history_failures,
        });
    }

    /// Clear history (v1 Settings > Storage, after its
    /// confirm): the daemon drops every recorded command.
    pub fn clear_history(&mut self) {
        if self.seeded {
            return;
        }
        self.history_error = None;
        self.outbox.push(Out::HistoryClear);
    }

    /// History row picked: insert sends the command with no
    /// newline (nothing runs), run sends it + Enter (v1
    /// `insertText`/`runText`). False when nowhere to send.
    pub fn pick_history(&mut self, index: usize, run: HistoryPick) -> bool {
        let Some(entry) = self.history.get(index) else {
            return false;
        };
        let text = match run {
            HistoryPick::Insert => entry
                .command
                .replace("\r\n", " ")
                .replace(['\r', '\n'], " "),
            HistoryPick::Run => format!(
                "{}\r",
                entry.command.replace("\r\n", "\r").replace('\n', "\r")
            ),
        };
        self.send_raw(text.as_bytes())
    }

    fn ensure_subscribed(&mut self, index: usize) {
        if self.seeded {
            return;
        }
        if let Some(session) = self.sessions.get_mut(index)
            && !session.subscribed
            && !session.info.id.is_empty()
        {
            session.subscribed = true;
            self.outbox.push(Out::Subscribe {
                terminal_id: session.info.id.clone(),
            });
        }
    }

    /// A listed terminal created elsewhere may hold another
    /// size; the pane owns the size while it shows it.
    fn ensure_pane_size(&mut self, index: usize) {
        if self.seeded {
            return;
        }
        if let Some(session) = self.sessions.get_mut(index)
            && session.info.alive
            && !session.info.id.is_empty()
            && (session.info.cols != COLS || session.info.rows != ROWS)
        {
            session.reflow(COLS);
            session.info.cols = COLS;
            session.info.rows = ROWS;
            self.outbox.push(Out::Resize {
                terminal_id: session.info.id.clone(),
                cols: COLS,
                rows: ROWS,
            });
        }
    }

    /// Folds one daemon settle/notification. Returns a typed
    /// line to restore into the input box on input failure.
    pub fn apply(&mut self, incoming: In) -> Option<String> {
        match incoming {
            In::Listed(Ok(infos)) => {
                self.loading = false;
                self.error = None;
                // Daemon order; buffers survive a re-list,
                // vanished terminals leave, blanks/dupes drop.
                let mut sessions: Vec<Session> = Vec::new();
                for info in infos {
                    if info.id.trim().is_empty()
                        || sessions.iter().any(|s: &Session| s.info.id == info.id)
                    {
                        continue;
                    }
                    match self.sessions.iter().position(|s| s.info.id == info.id) {
                        Some(at) => {
                            let mut session = self.sessions.remove(at);
                            session.info = info;
                            sessions.push(session);
                        }
                        None => sessions.push(Session::new(info)),
                    }
                }
                self.sessions = sessions;
                if self
                    .active
                    .as_ref()
                    .is_none_or(|id| !self.sessions.iter().any(|s| &s.info.id == id))
                {
                    self.active = self.sessions.first().map(|s| s.info.id.clone());
                }
                for index in 0..self.sessions.len() {
                    self.ensure_subscribed(index);
                }
                if let Some(at) = self
                    .active
                    .as_ref()
                    .and_then(|id| self.sessions.iter().position(|s| &s.info.id == id))
                {
                    self.ensure_pane_size(at);
                }
                None
            }
            In::Listed(Err(reason)) => {
                self.loading = false;
                self.error = Some(format!("Terminal list failed: {reason}"));
                None
            }
            In::Created(Ok(info)) => {
                self.loading = false;
                self.error = None;
                if info.id.trim().is_empty() {
                    self.error = Some("Daemon created a terminal without an id".to_owned());
                    return None;
                }
                let id = info.id.clone();
                match self.sessions.iter_mut().find(|s| s.info.id == id) {
                    Some(session) => session.info = info,
                    None => self.sessions.push(Session::new(info)),
                }
                self.active = Some(id);
                let at = self.sessions.len() - 1;
                self.ensure_subscribed(at);
                None
            }
            In::Created(Err(reason)) => {
                self.loading = false;
                self.error = Some(format!("Terminal create failed: {reason}"));
                None
            }
            In::Subscribed {
                terminal_id,
                result,
            } => {
                if let Err(reason) = result {
                    if let Some(session) =
                        self.sessions.iter_mut().find(|s| s.info.id == terminal_id)
                    {
                        session.subscribed = false;
                    }
                    self.error = Some(format!("Terminal subscribe failed: {reason}"));
                }
                None
            }
            In::InputSettled {
                restore, result, ..
            } => match result {
                Ok(()) => {
                    self.error = None;
                    None
                }
                Err(reason) => {
                    self.error = Some(format!("Terminal input failed: {reason}"));
                    restore
                }
            },
            In::Resized { result, .. } => {
                if let Err(reason) = result {
                    self.error = Some(format!("Terminal resize failed: {reason}"));
                }
                None
            }
            In::Closed { result, .. } => {
                if let Err(reason) = result {
                    self.error = Some(format!("Terminal close failed: {reason}"));
                }
                None
            }
            In::History(Ok(page)) => {
                self.history = page.entries;
                self.history_total = Some((page.total, page.cap));
                self.history_error = None;
                self.history_index = 0;
                None
            }
            In::History(Err(reason)) => {
                self.history_error = Some(format!("Command history failed: {reason}"));
                None
            }
            In::HistoryCleared(Ok(_cleared)) => {
                self.history.clear();
                if let Some((total, _cap)) = &mut self.history_total {
                    *total = 0;
                }
                self.history_error = None;
                None
            }
            In::HistoryCleared(Err(reason)) => {
                self.history_error = Some(format!("Command history clear failed: {reason}"));
                None
            }
            In::Output { terminal_id, bytes } => {
                let focused = self.focused && self.active.as_deref() == Some(&terminal_id);
                let reply = match self.sessions.iter_mut().find(|s| s.info.id == terminal_id) {
                    Some(session) => {
                        session.focused = focused;
                        session.push_bytes(&bytes);
                        std::mem::take(&mut session.pending_reply)
                    }
                    None => Vec::new(),
                };
                // Fold replies (focus-report enable) ride the
                // ordered input stream back to that terminal.
                if !reply.is_empty() && !self.seeded {
                    self.queue_input(&terminal_id, &reply, None);
                }
                None
            }
            In::Exited {
                terminal_id,
                exit_code,
            } => {
                if let Some(session) = self.sessions.iter_mut().find(|s| s.info.id == terminal_id)
                    && session.info.alive
                {
                    session.info.alive = false;
                    session.info.exit_code = exit_code;
                    if !session.partial.is_empty() {
                        session.lines.push(Line {
                            text: std::mem::take(&mut session.partial),
                            exit_code: session.partial_exit_code.take(),
                            wrapped: session.partial_wrapped,
                        });
                    }
                    session.lines.push(Line::from(match exit_code {
                        Some(code) => format!("[process exited with code {code}]"),
                        None => "[process exited]".to_owned(),
                    }));
                }
                None
            }
        }
    }
}

/// Parses one `TerminalInfo` object; blank id names nothing.
pub fn parse_info(value: &Value) -> Option<Info> {
    let id = value.get("id").and_then(Value::as_str)?.trim().to_owned();
    if id.is_empty() {
        return None;
    }
    let text = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let size = |key: &str, fallback: u16| {
        value
            .get(key)
            .and_then(Value::as_u64)
            .and_then(|n| u16::try_from(n).ok())
            .filter(|n| *n > 0)
            .unwrap_or(fallback)
    };
    Some(Info {
        id,
        thread_id: value
            .get("thread_id")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(str::to_owned),
        cwd: text("cwd"),
        cols: size("cols", COLS),
        rows: size("rows", ROWS),
        title: text("title"),
        // Absent alive with no exit code reads as running:
        // create answers may omit it.
        alive: value
            .get("alive")
            .and_then(Value::as_bool)
            .unwrap_or_else(|| value.get("exit_code").is_none_or(Value::is_null)),
        exit_code: value
            .get("exit_code")
            .and_then(Value::as_i64)
            .and_then(|n| i32::try_from(n).ok()),
    })
}

/// Parses a `terminals.list` result.
pub fn parse_list(result: &Value) -> Vec<Info> {
    result
        .get("terminals")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().filter_map(parse_info).collect())
        .unwrap_or_default()
}

/// Parses a `terminals.history.list` result.
pub fn parse_history(result: &Value) -> HistoryPage {
    let count = |key: &str| {
        result
            .get(key)
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok())
            .unwrap_or_default()
    };
    let entries = result
        .get("entries")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let command = row.get("command").and_then(Value::as_str);
                    let display_command = row
                        .get("display_command")
                        .and_then(Value::as_str)
                        .or(command)?
                        .to_owned();
                    let text = |key: &str| {
                        row.get(key)
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_owned()
                    };
                    Some(HistoryEntry {
                        command: command.unwrap_or(&display_command).to_owned(),
                        display_command,
                        exit_code: row
                            .get("exit_code")
                            .and_then(Value::as_i64)
                            .and_then(|n| i32::try_from(n).ok()),
                        project_name: row
                            .get("project_name")
                            .and_then(Value::as_str)
                            .filter(|name| !name.is_empty())
                            .map(str::to_owned),
                        cwd: text("cwd"),
                        secret_like: row
                            .get("secret_like")
                            .and_then(Value::as_bool)
                            .unwrap_or_default(),
                        started_at: text("started_at"),
                        finished: row
                            .get("finished_at")
                            .and_then(Value::as_str)
                            .is_some_and(|at| !at.is_empty()),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    HistoryPage {
        entries,
        total: count("total"),
        cap: count("cap"),
    }
}

/// Parses a `terminals.history.clear` result (`{cleared}`).
pub fn parse_history_cleared(result: &Value) -> u32 {
    result
        .get("cleared")
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or_default()
}

/// Cursor-key encoding the program selected (DECCKM).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorKeys {
    /// `ESC [ A` form.
    Normal,
    /// `ESC O A` form (`CSI ?1h`).
    Application,
}

/// Bytes one key press sends the program, or `None` when
/// nothing is sent from the key itself. Port of v1
/// `terminalKey` (`terminal/keys.ts` at `b482d8f`, xterm.js
/// 6.0.0 bytes, macOptionIsMeta off, Shift+Enter = line
/// feed) onto Rune key events: ⌘/Super (`logo`) never
/// reaches the shell, Ctrl+letter is its control byte
/// (Ctrl+C `\x03`, Ctrl+D `\x04`, Ctrl+Z `\x1a`), arrows /
/// Home / End / F1-F12 carry the xterm modifier parameter,
/// Shift+PageUp/Down send nothing (v1 scrolls the viewport).
/// Terminal commands (copy/paste/find/history chords) are
/// the caller's to claim first, as v1 claims them before
/// `terminalKey`. Rune reports no `keyChar`, so two v1
/// layout cases narrow: Ctrl+2 (v1 reads `@` -> NUL) and
/// Ctrl+Shift+- (v1 reads `_` -> `\x1f`) send nothing here;
/// the composed characters themselves (Ctrl+@, Ctrl+_)
/// still encode.
pub fn key_bytes(event: &rune::KeyEvent, cursor: CursorKeys) -> Option<Vec<u8>> {
    use rune::Key;
    let m = event.mods;
    if m.logo {
        return None;
    }
    let modifiers = u8::from(m.shift) | u8::from(m.alt) << 1 | u8::from(m.ctrl) << 2;
    let modified = modifiers + 1;
    let cursor_key = |final_byte: char| -> Vec<u8> {
        if modifiers > 0 {
            format!("\u{1b}[1;{modified}{final_byte}").into_bytes()
        } else if cursor == CursorKeys::Application {
            format!("\u{1b}O{final_byte}").into_bytes()
        } else {
            format!("\u{1b}[{final_byte}").into_bytes()
        }
    };
    let tilde = |code: u8| -> Vec<u8> {
        if modifiers > 0 {
            format!("\u{1b}[{code};{modified}~").into_bytes()
        } else {
            format!("\u{1b}[{code}~").into_bytes()
        }
    };
    let bytes = match &event.key {
        Key::Backspace => {
            let mut out = Vec::new();
            if m.alt {
                out.push(0x1b);
            }
            out.push(if m.ctrl { 0x08 } else { 0x7f });
            out
        }
        Key::Tab => {
            if m.shift {
                b"\x1b[Z".to_vec()
            } else {
                b"\t".to_vec()
            }
        }
        Key::Enter => {
            if m.alt {
                b"\x1b\r".to_vec()
            } else if m.shift && !m.ctrl {
                b"\n".to_vec()
            } else {
                b"\r".to_vec()
            }
        }
        Key::Escape => {
            if m.alt {
                b"\x1b\x1b".to_vec()
            } else {
                b"\x1b".to_vec()
            }
        }
        Key::Left => cursor_key('D'),
        Key::Right => cursor_key('C'),
        Key::Up => cursor_key('A'),
        Key::Down => cursor_key('B'),
        Key::Home => cursor_key('H'),
        Key::End => cursor_key('F'),
        Key::Insert => tilde(2),
        Key::Delete => tilde(3),
        Key::PageUp | Key::PageDown => {
            if m.shift {
                return None;
            }
            let code = if event.key == Key::PageUp { 5 } else { 6 };
            if m.ctrl {
                format!("\u{1b}[{code};{modified}~").into_bytes()
            } else {
                format!("\u{1b}[{code}~").into_bytes()
            }
        }
        Key::Function(n) => match n {
            1..=4 => {
                let final_byte = char::from(b'P' + n - 1);
                if modifiers > 0 {
                    format!("\u{1b}[1;{modified}{final_byte}").into_bytes()
                } else {
                    format!("\u{1b}O{final_byte}").into_bytes()
                }
            }
            5 => tilde(15),
            6 => tilde(17),
            7 => tilde(18),
            8 => tilde(19),
            9 => tilde(20),
            10 => tilde(21),
            11 => tilde(23),
            12 => tilde(24),
            _ => return None,
        },
        // Ctrl+char off macOS (⌘ carries `logo`, handled
        // above): the control byte, or nothing for chords
        // the terminal/app claims (Ctrl+Shift+C and friends).
        Key::Command(ch) => return ctrl_byte(*ch, m),
        Key::Text(text) => {
            if m.ctrl && m.alt {
                // Windows AltGr reports Ctrl+Alt with the
                // composed character: that is text. On macOS
                // Ctrl+Option composes too, but v1 sends the
                // control reading (`@` -> NUL, `_` -> US).
                if cfg!(target_os = "macos") {
                    return match text.as_str() {
                        "_" => Some(vec![0x1f]),
                        "@" => Some(vec![0x00]),
                        _ => None,
                    };
                }
                text.as_bytes().to_vec()
            } else if m.ctrl {
                // Ctrl+Space and friends arriving as text.
                let mut chars = text.chars();
                match (chars.next(), chars.next()) {
                    (Some(ch), None) => return ctrl_byte(ch, m),
                    _ => return None,
                }
            } else {
                // Plain, shifted, or Option-composed text.
                text.as_bytes().to_vec()
            }
        }
        _ => return None,
    };
    (!bytes.is_empty()).then_some(bytes)
}

/// v1 Ctrl branch: plain Ctrl+key is its control byte;
/// with Shift/Alt only `_`/`@` still encode, the rest send
/// nothing of their own.
fn ctrl_byte(ch: char, m: rune::Mods) -> Option<Vec<u8>> {
    if !m.shift && !m.alt {
        let byte = match ch {
            'a'..='z' => u8::try_from(ch as u32 - 96).ok()?,
            ' ' => 0x00,
            '3'..='7' => u8::try_from(ch as u32 - 51 + 27).ok()?,
            '8' => 0x7f,
            '[' => 0x1b,
            '\\' => 0x1c,
            ']' => 0x1d,
            _ => return ctrl_byte_shifted(ch),
        };
        return Some(vec![byte]);
    }
    ctrl_byte_shifted(ch)
}

fn ctrl_byte_shifted(ch: char) -> Option<Vec<u8>> {
    match ch {
        '_' => Some(vec![0x1f]),
        '@' => Some(vec![0x00]),
        _ => None,
    }
}

/// Paste framing the program asked for (`CSI ?2004h`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paste {
    /// Bare text, newlines to CR.
    Plain,
    /// Wrapped in `ESC[200~`/`ESC[201~`, ESC stripped.
    Bracketed,
}

/// Bytes a paste sends the program (v1 `terminalPaste`):
/// xterm.js turns pasted newlines into carriage returns;
/// bracketed (`CSI ?2004h`) wraps in `ESC[200~`/`ESC[201~`
/// with any ESC in the text stripped — the delimiters are
/// protocol, never part of the pasted text.
pub fn paste_bytes(text: &str, mode: Paste) -> Vec<u8> {
    let text = text.replace("\r\n", "\r").replace('\n', "\r");
    if mode == Paste::Bracketed {
        format!("\u{1b}[200~{}\u{1b}[201~", text.replace('\u{1b}', "")).into_bytes()
    } else {
        text.into_bytes()
    }
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Standard base64 encode (no new dependency for one field).
pub fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let mut acc: u32 = 0;
        for (i, &b) in chunk.iter().enumerate() {
            acc |= u32::from(b) << (16 - 8 * i);
        }
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(B64[((acc >> (18 - 6 * i)) & 0x3f) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Standard base64 decode; whitespace ignored, bad padding
/// rejected (v2 link decoder shape).
pub fn base64_decode(input: &str) -> Option<Vec<u8>> {
    fn val(b: u8) -> Option<u32> {
        match b {
            b'A'..=b'Z' => Some(u32::from(b - b'A')),
            b'a'..=b'z' => Some(u32::from(b - b'a' + 26)),
            b'0'..=b'9' => Some(u32::from(b - b'0' + 52)),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let bytes: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if !bytes.len().is_multiple_of(4) {
        return None;
    }
    let (chunks, _) = bytes.as_chunks::<4>();
    let mut out = Vec::with_capacity(chunks.len() * 3);
    for chunk in chunks {
        let pad = match chunk {
            [a, b, b'=', b'='] if *a != b'=' && *b != b'=' => 2,
            [a, b, c, b'='] if *a != b'=' && *b != b'=' && *c != b'=' => 1,
            _ if chunk.contains(&b'=') => return None,
            _ => 0,
        };
        let mut acc: u32 = 0;
        for (i, &b) in chunk.iter().enumerate() {
            if b != b'=' {
                acc |= val(b)? << (18 - 6 * i);
            }
        }
        out.push(u8::try_from((acc >> 16) & 0xff).ok()?);
        if pad < 2 {
            out.push(u8::try_from((acc >> 8) & 0xff).ok()?);
        }
        if pad < 1 {
            out.push(u8::try_from(acc & 0xff).ok()?);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(id: &str) -> Info {
        Info {
            id: id.to_owned(),
            thread_id: Some("t1".to_owned()),
            cwd: "/work/alpha-service".to_owned(),
            cols: COLS,
            rows: ROWS,
            title: String::new(),
            alive: true,
            exit_code: None,
        }
    }

    #[test]
    fn base64_round_trips_and_rejects_bad_padding() {
        for raw in [
            &b""[..],
            b"f",
            b"fo",
            b"foo",
            b"echo hi\r",
            &[0xff, 0x00, 0xfe],
        ] {
            assert_eq!(base64_decode(&base64_encode(raw)).unwrap(), raw);
        }
        assert_eq!(base64_encode(b"hi\n"), "aGkK");
        assert_eq!(base64_decode("aGkK").unwrap(), b"hi\n");
        assert_eq!(base64_decode(" aG\nkK ").unwrap(), b"hi\n");
        for bad in ["====", "=Y==", "aGk", "aG$="] {
            assert_eq!(base64_decode(bad), None, "{bad}");
        }
    }

    #[test]
    fn out_calls_carry_v1_shapes() {
        assert_eq!(
            Out::List {
                thread_id: Some("t1".into())
            }
            .call(),
            ("terminals.list", json!({ "thread_id": "t1" }))
        );
        assert_eq!(
            Out::Create { thread_id: None }.call(),
            ("terminals.create", json!({ "cols": COLS, "rows": ROWS }))
        );
        let (method, params) = Out::Input {
            terminal_id: "term-1".into(),
            bytes: b"echo hi\r".to_vec(),
            restore: Some("echo hi".into()),
        }
        .call();
        assert_eq!(method, "terminals.input");
        assert_eq!(params["terminal_id"], "term-1");
        assert_eq!(
            base64_decode(params["data"].as_str().unwrap()).unwrap(),
            b"echo hi\r"
        );
        assert_eq!(
            Out::Subscribe {
                terminal_id: "term-1".into()
            }
            .call()
            .1,
            json!({ "terminal_id": "term-1", "replay": true })
        );
    }

    #[test]
    fn parse_info_list_and_history_tolerate_gaps() {
        let rows = parse_list(&json!({ "terminals": [
            { "id": "term-1", "thread_id": "t1", "cwd": "/w/app",
              "cols": 120, "rows": 32, "title": "zsh", "alive": true },
            { "id": "  ", "title": "junk" },
            { "id": "term-2", "exit_code": 3 },
        ]}));
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].cols, 120);
        assert!(rows[0].alive);
        assert!(!rows[1].alive, "exit code without alive = exited");
        assert_eq!(rows[1].exit_code, Some(3));
        assert_eq!(rows[1].cols, COLS, "missing size falls back to pane");
        let history = parse_history(&json!({ "entries": [
            { "display_command": "git status", "exit_code": 0 },
            { "command": "ls" },
            { "exit_code": 1 },
        ], "total": 3, "cap": 500 }));
        assert_eq!(history.entries.len(), 2);
        assert_eq!(history.entries[0].display_command, "git status");
        assert_eq!((history.total, history.cap), (3, 500));
    }

    #[test]
    fn output_fold_strips_ansi_and_carries_split_chars() {
        let mut term = Terminals::default();
        term.apply(In::Listed(Ok(vec![info("term-1")])));
        assert_eq!(
            term.outbox,
            [Out::Subscribe {
                terminal_id: "term-1".into()
            }],
            "listed terminals subscribe once"
        );
        term.outbox.clear();
        // Colour + OSC title + CR progress + backspace.
        term.apply(In::Output {
            terminal_id: "term-1".into(),
            bytes: b"\x1b]0;title\x07\x1b[32mok\x1b[0m\r\n10%\r20%\x08\x08\x08done\nprompt % "
                .to_vec(),
        });
        let session = term.active_session().unwrap();
        assert_eq!(session.lines, ["ok", "done"]);
        assert_eq!(session.partial, "prompt % ");
        // Split multi-byte char completes on the next chunk.
        let bytes = "caf\u{e9}\n".as_bytes();
        term.apply(In::Output {
            terminal_id: "term-1".into(),
            bytes: bytes[..4].to_vec(),
        });
        term.apply(In::Output {
            terminal_id: "term-1".into(),
            bytes: bytes[4..].to_vec(),
        });
        let session = term.active_session().unwrap();
        assert_eq!(session.lines.last().unwrap(), "prompt % caf\u{e9}");
        // Unknown terminal output drops, never phantoms.
        term.apply(In::Output {
            terminal_id: "nope".into(),
            bytes: b"boo\n".to_vec(),
        });
        assert_eq!(term.sessions.len(), 1);
    }

    #[test]
    fn shell_exit_marks_stamp_the_command_line() {
        // v1 fa2733d vt.test.ts cases, line-fold shape.
        let marked = |session: &Session| {
            session
                .lines
                .iter()
                .filter_map(|line| line.exit_code.map(|code| (line.text.clone(), code)))
                .collect::<Vec<_>>()
        };
        let mut session = Session::new(info("term-1"));
        // First-prompt finish marks nothing; success and
        // failure stamp their own command lines.
        session.push_bytes(
            b"\x1b]133;D;0\x07$ true\r\n\x1b]133;C\x07\x1b]133;D;0\x07$ false\r\n\x1b]133;C\x07oops\r\n\x1b]133;D;1\x07$ ",
        );
        assert_eq!(
            marked(&session),
            [("$ true".to_owned(), 0), ("$ false".to_owned(), 1)]
        );
        // Empty Enter and Ctrl+C at the prompt mark nothing:
        // the finish fires at every prompt, only a started
        // command counts.
        let mut session = Session::new(info("term-1"));
        session.push_bytes(b"$ \r\n\x1b]133;D;0\x07$ ^C\r\n\x1b]133;D;130\x07$ ");
        assert!(marked(&session).is_empty());
        // Alternate screen cannot stamp; the real finish
        // after it still does. No marks without shell marks.
        let mut session = Session::new(info("term-1"));
        session.push_bytes(
            b"$ make\r\n\x1b]133;C\x07\x1b[?1049h\x1b]133;D;9\x07editor\x1b[?1049lbuilt\r\n\x1b]133;D;0\x07$ old\r\noutput\r\n$ ",
        );
        assert_eq!(marked(&session), [("$ make".to_owned(), 0)]);
        // Mark before the newline stamps the partial line and
        // rides its completion; ST terminator works too.
        let mut session = Session::new(info("term-1"));
        session.push_bytes(b"$ false\x1b]133;C\x1b\\\x1b]133;D;2\x1b\\\r\n$ ");
        assert_eq!(marked(&session), [("$ false".to_owned(), 2)]);
    }

    #[test]
    fn wrapped_command_marks_first_row_through_reflow() {
        // v1 vt.test.ts "a wrapped command marks its first
        // row and keeps it through reflow", VT(10, 6) then
        // resize 20 then 8, line-fold shape.
        let marked = |session: &Session| {
            session
                .lines
                .iter()
                .filter_map(|line| line.exit_code.map(|code| (line.text.clone(), code)))
                .collect::<Vec<_>>()
        };
        let mut session = Session::new(Info {
            cols: 10,
            rows: 6,
            ..info("term-1")
        });
        session.push_bytes(b"$ echo aaaa bbbb\r\n\x1b]133;C\x07aaaa bbbb\r\n\x1b]133;D;2\x07$ ");
        assert_eq!(marked(&session), [("$ echo aaa".to_owned(), 2)]);
        let rows: Vec<(&str, bool)> = session
            .lines
            .iter()
            .map(|line| (line.text.as_str(), line.wrapped))
            .collect();
        assert_eq!(
            rows,
            [
                ("$ echo aaa", false),
                ("a bbbb", true),
                ("aaaa bbbb", false)
            ]
        );
        session.reflow(20);
        assert_eq!(marked(&session), [("$ echo aaaa bbbb".to_owned(), 2)]);
        session.reflow(8);
        assert_eq!(marked(&session), [("$ echo a".to_owned(), 2)]);
        // Mark before the newline on a wrapped partial row
        // stamps the first row, never the continuation.
        let mut session = Session::new(Info {
            cols: 10,
            rows: 6,
            ..info("term-1")
        });
        session.push_bytes(b"$ echo aaaa bbbb\x1b]133;C\x07\x1b]133;D;1\x07\r\n$ ");
        assert_eq!(marked(&session), [("$ echo aaa".to_owned(), 1)]);
        // DECAWM off overwrites the last cell instead of
        // wrapping; a wide char straddling the edge wraps.
        let mut session = Session::new(Info {
            cols: 4,
            rows: 6,
            ..info("term-1")
        });
        session.push_bytes("\x1b[?7labcdef\r\n\x1b[?7hab\u{754c}e\r\nabc\u{754c}\r\n".as_bytes());
        let rows: Vec<(&str, bool)> = session
            .lines
            .iter()
            .map(|line| (line.text.as_str(), line.wrapped))
            .collect();
        assert_eq!(
            rows,
            [
                ("abcf", false),
                ("ab\u{754c}", false),
                ("e", true),
                ("abc", false),
                ("\u{754c}", true)
            ]
        );
    }

    #[test]
    fn cleared_screen_loses_marks_history_keeps_them() {
        // v1 vt.test.ts "a cleared line loses its mark",
        // VT(40, 4): 2J blanks the screen rows. The fold
        // collapses them; history above the screen is v1's
        // untouched scrollback.
        let marked = |session: &Session| {
            session
                .lines
                .iter()
                .filter_map(|line| line.exit_code.map(|code| (line.text.clone(), code)))
                .collect::<Vec<_>>()
        };
        let mut session = Session::new(Info {
            cols: 40,
            rows: 4,
            ..info("term-1")
        });
        session.push_bytes(b"$ old\r\noutput\r\n$ ");
        assert!(marked(&session).is_empty());
        session.push_bytes(b"true\r\n\x1b]133;C\x07\x1b]133;D;0\x07$ ");
        assert_eq!(marked(&session), [("$ true".to_owned(), 0)]);
        session.push_bytes(b"\x1b[2J\x1b[H$ ");
        assert!(marked(&session).is_empty());
        assert!(session.lines.is_empty());
        assert_eq!(session.partial, "$ ");
        // Screen/history split: with more rows than the
        // screen holds, 2J clears only the screen window;
        // the older mark in history survives, 3J then drops
        // history and keeps the screen mark.
        let mut session = Session::new(Info {
            cols: 40,
            rows: 4,
            ..info("term-1")
        });
        session.push_bytes(
            b"$ old\r\n\x1b]133;C\x07\x1b]133;D;0\x07a\r\nb\r\nc\r\n$ new\r\n\x1b]133;C\x07\x1b]133;D;1\x07$ ",
        );
        assert_eq!(
            marked(&session),
            [("$ old".to_owned(), 0), ("$ new".to_owned(), 1)]
        );
        session.push_bytes(b"\x1b[2J\x1b[H$ ");
        assert_eq!(marked(&session), [("$ old".to_owned(), 0)]);
        session.push_bytes(b"x\r\ny\r\nz\r\n$ true\r\n\x1b]133;C\x07\x1b]133;D;0\x07$ \x1b[3J");
        assert_eq!(marked(&session), [("$ true".to_owned(), 0)]);
        // 2J inside the alternate screen never touches
        // scrollback; 2K clears the cursor row's text but,
        // unlike 2J, keeps its mark (v1 eraseLine).
        let mut session = Session::new(info("term-1"));
        session.push_bytes(
            b"$ make\r\n\x1b]133;C\x07\x1b]133;D;0\x07$ \x1b[?1049h\x1b[2Jeditor\x1b[?1049l",
        );
        assert_eq!(marked(&session), [("$ make".to_owned(), 0)]);
        let mut session = Session::new(info("term-1"));
        session.push_bytes(b"$ true\x1b]133;C\x07\x1b]133;D;0\x07\x1b[2K$ \r\n");
        assert_eq!(marked(&session), [("$ ".to_owned(), 0)]);
        // A pending command erased by 2J stamps nothing
        // when its finish arrives after the clear.
        let mut session = Session::new(Info {
            cols: 40,
            rows: 4,
            ..info("term-1")
        });
        session.push_bytes(b"$ make\r\n\x1b]133;C\x07\x1b[2J\x1b[H\x1b]133;D;0\x07$ ");
        assert!(marked(&session).is_empty());
    }

    #[test]
    fn lifecycle_create_input_close_exit_and_errors() {
        let mut term = Terminals::default();
        term.open(Some("t1".into()));
        term.open(Some("t1".into()));
        assert_eq!(term.outbox.len(), 1, "one list per scope");
        term.outbox.clear();
        term.create();
        assert!(term.loading);
        assert_eq!(
            term.outbox,
            [Out::Create {
                thread_id: Some("t1".into())
            }]
        );
        term.outbox.clear();
        term.apply(In::Created(Ok(info("term-9"))));
        assert!(!term.loading);
        assert_eq!(term.active.as_deref(), Some("term-9"));
        assert_eq!(term.active_session().unwrap().label(), "alpha-service");
        // Input queues; failure restores the line + names it.
        assert!(term.send_input("cargo test"));
        term.outbox.clear();
        let restore = term.apply(In::InputSettled {
            terminal_id: "term-9".into(),
            restore: Some("cargo test".into()),
            result: Err("terminal is gone".into()),
        });
        assert_eq!(restore.as_deref(), Some("cargo test"));
        assert!(term.error.as_deref().unwrap().contains("input failed"));
        // Exit settles once with the code line; input then refuses.
        term.apply(In::Exited {
            terminal_id: "term-9".into(),
            exit_code: Some(2),
        });
        term.apply(In::Exited {
            terminal_id: "term-9".into(),
            exit_code: Some(2),
        });
        let session = term.active_session().unwrap();
        assert!(!session.info.alive);
        assert_eq!(
            session.lines,
            ["[process exited with code 2]"],
            "exit line once"
        );
        assert!(!term.send_input("ls"));
        // Close removes locally and queues the daemon close.
        assert!(term.close_active());
        assert!(term.sessions.is_empty());
        assert_eq!(
            term.outbox.last(),
            Some(&Out::Close {
                terminal_id: "term-9".into()
            })
        );
        assert!(!term.close_active(), "no session = close the pane");
        // Create failure names itself, no fake tab.
        term.apply(In::Created(Err("no shell".into())));
        assert!(term.sessions.is_empty());
        assert!(term.error.as_deref().unwrap().contains("create failed"));
    }

    #[test]
    fn relist_preserves_buffers_and_resubscribes() {
        let mut term = Terminals::default();
        term.open(Some("t1".into()));
        term.outbox.clear();
        term.apply(In::Listed(Ok(vec![info("term-1")])));
        term.outbox.clear();
        term.apply(In::Output {
            terminal_id: "term-1".into(),
            bytes: b"hello\n".to_vec(),
        });
        term.disconnected();
        term.relist();
        assert_eq!(
            term.outbox,
            [Out::List {
                thread_id: Some("t1".into())
            }]
        );
        term.outbox.clear();
        let mut resized = info("term-1");
        resized.cols = 120;
        resized.rows = 32;
        term.apply(In::Listed(Ok(vec![resized])));
        let session = term.active_session().unwrap();
        assert_eq!(session.lines, ["hello"], "buffer survives re-list");
        assert_eq!(
            term.outbox,
            [
                Out::Subscribe {
                    terminal_id: "term-1".into()
                },
                Out::Resize {
                    terminal_id: "term-1".into(),
                    cols: COLS,
                    rows: ROWS,
                },
            ],
            "resubscribe + pane size wins"
        );
    }

    fn ev(key: rune::Key, mods: rune::Mods) -> rune::KeyEvent {
        rune::KeyEvent { key, mods }
    }

    /// Mods from bits: 1 shift, 2 alt, 4 ctrl.
    fn mods(bits: u8) -> rune::Mods {
        rune::Mods {
            shift: bits & 1 > 0,
            alt: bits & 2 > 0,
            ctrl: bits & 4 > 0,
            cmd: bits & 4 > 0,
            logo: false,
        }
    }

    #[test]
    fn key_bytes_match_v1_terminal_key() {
        use rune::Key;
        let plain = rune::Mods::default();
        let normal = CursorKeys::Normal;
        let app = CursorKeys::Application;
        let kb = |key: Key, m: rune::Mods| key_bytes(&ev(key, m), normal);
        // Ctrl letters reach the shell as control bytes.
        for (ch, byte) in [('c', 0x03), ('d', 0x04), ('z', 0x1a), ('a', 0x01)] {
            assert_eq!(kb(Key::Command(ch), mods(4)), Some(vec![byte]), "ctrl-{ch}");
        }
        // Ctrl+Shift+C is the terminal's copy chord: no bytes.
        assert_eq!(kb(Key::Command('c'), mods(5)), None);
        assert_eq!(kb(Key::Command('='), mods(4)), None);
        assert_eq!(kb(Key::Command('@'), mods(5)), Some(vec![0x00]));
        assert_eq!(kb(Key::Command('_'), mods(5)), Some(vec![0x1f]));
        assert_eq!(kb(Key::Command('['), mods(4)), Some(vec![0x1b]));
        assert_eq!(kb(Key::Command('8'), mods(4)), Some(vec![0x7f]));
        // ⌘/Super never reaches the shell.
        let logo = rune::Mods {
            cmd: true,
            logo: true,
            ..rune::Mods::default()
        };
        assert_eq!(kb(Key::Command('c'), logo), None);
        assert_eq!(kb(Key::Left, logo), None);
        // Arrows/Home/End: normal, application, modified.
        assert_eq!(kb(Key::Up, plain).unwrap(), b"\x1b[A");
        assert_eq!(key_bytes(&ev(Key::Up, plain), app).unwrap(), b"\x1bOA");
        assert_eq!(key_bytes(&ev(Key::Home, plain), app).unwrap(), b"\x1bOH");
        assert_eq!(kb(Key::End, plain).unwrap(), b"\x1b[F");
        assert_eq!(kb(Key::Left, mods(1)).unwrap(), b"\x1b[1;2D");
        assert_eq!(kb(Key::Right, mods(2)).unwrap(), b"\x1b[1;3C");
        assert_eq!(kb(Key::Down, mods(4)).unwrap(), b"\x1b[1;5B");
        assert_eq!(kb(Key::Up, mods(7)).unwrap(), b"\x1b[1;8A");
        // Backspace/Tab/Enter/Escape, v1 chords included.
        assert_eq!(kb(Key::Backspace, plain).unwrap(), b"\x7f");
        assert_eq!(kb(Key::Backspace, mods(4)).unwrap(), b"\x08");
        assert_eq!(kb(Key::Backspace, mods(2)).unwrap(), b"\x1b\x7f");
        assert_eq!(kb(Key::Tab, plain).unwrap(), b"\t");
        assert_eq!(kb(Key::Tab, mods(1)).unwrap(), b"\x1b[Z");
        assert_eq!(kb(Key::Enter, plain).unwrap(), b"\r");
        assert_eq!(kb(Key::Enter, mods(1)).unwrap(), b"\n");
        assert_eq!(kb(Key::Enter, mods(3)).unwrap(), b"\x1b\r");
        assert_eq!(kb(Key::Enter, mods(5)).unwrap(), b"\r");
        assert_eq!(kb(Key::Escape, plain).unwrap(), b"\x1b");
        assert_eq!(kb(Key::Escape, mods(2)).unwrap(), b"\x1b\x1b");
        // Insert/Delete/Page/F-keys with modifier parameter.
        assert_eq!(kb(Key::Insert, plain).unwrap(), b"\x1b[2~");
        assert_eq!(kb(Key::Insert, mods(1)).unwrap(), b"\x1b[2;2~");
        assert_eq!(kb(Key::Insert, mods(7)).unwrap(), b"\x1b[2;8~");
        assert_eq!(kb(Key::Delete, mods(4)).unwrap(), b"\x1b[3;5~");
        assert_eq!(kb(Key::PageUp, plain).unwrap(), b"\x1b[5~");
        assert_eq!(kb(Key::PageUp, mods(1)), None);
        assert_eq!(kb(Key::PageDown, mods(4)).unwrap(), b"\x1b[6;5~");
        assert_eq!(kb(Key::Function(1), plain).unwrap(), b"\x1bOP");
        assert_eq!(kb(Key::Function(4), mods(1)).unwrap(), b"\x1b[1;2S");
        assert_eq!(kb(Key::Function(5), plain).unwrap(), b"\x1b[15~");
        assert_eq!(kb(Key::Function(12), plain).unwrap(), b"\x1b[24~");
        assert_eq!(kb(Key::Function(13), plain), None);
        // Text: plain, composed, Ctrl+Space, AltGr off macOS.
        assert_eq!(kb(Key::Text("x".into()), plain).unwrap(), b"x");
        assert_eq!(kb(Key::Text(" ".into()), mods(4)).unwrap(), vec![0x00]);
        #[cfg(not(target_os = "macos"))]
        assert_eq!(
            kb(Key::Text("@".into()), mods(6)).unwrap(),
            b"@",
            "AltGr types the character"
        );
    }

    #[test]
    fn raw_keys_queue_coalesce_and_cap_frames() {
        let mut term = Terminals::default();
        term.open(Some("t1".into()));
        term.outbox.clear();
        term.apply(In::Listed(Ok(vec![info("term-1")])));
        term.outbox.clear();
        // Ctrl-C then Up then Tab coalesce into one frame.
        assert!(term.send_key(&ev(rune::Key::Command('c'), mods(4))));
        assert!(term.send_key(&ev(rune::Key::Up, rune::Mods::default())));
        assert!(term.send_key(&ev(rune::Key::Tab, rune::Mods::default())));
        assert_eq!(term.outbox.len(), 1, "one coalesced frame");
        let (method, params) = term.outbox[0].call();
        assert_eq!(method, "terminals.input");
        assert_eq!(
            base64_decode(params["data"].as_str().unwrap()).unwrap(),
            b"\x03\x1b[A\t"
        );
        // A typed line never coalesces into raw bytes.
        assert!(term.send_input("ls"));
        assert_eq!(term.outbox.len(), 2);
        // Oversize paste splits at the v1 frame cap, in order.
        term.outbox.clear();
        assert!(term.send_raw(&vec![b'x'; MAX_INPUT_FRAME + 5]));
        assert_eq!(term.outbox.len(), 2);
        let sizes: Vec<usize> = term
            .outbox
            .iter()
            .map(|out| match out {
                Out::Input { bytes, .. } => bytes.len(),
                _ => 0,
            })
            .collect();
        assert_eq!(sizes, [MAX_INPUT_FRAME, 5]);
        // DECCKM from output flips arrow encoding; RIS resets.
        term.outbox.clear();
        term.apply(In::Output {
            terminal_id: "term-1".into(),
            bytes: b"\x1b[?1h\x1b[?25l".to_vec(),
        });
        assert!(term.active_session().unwrap().application_cursor);
        assert!(term.send_key(&ev(rune::Key::Up, rune::Mods::default())));
        let (_, params) = term.outbox[0].call();
        assert_eq!(
            base64_decode(params["data"].as_str().unwrap()).unwrap(),
            b"\x1bOA"
        );
        term.apply(In::Output {
            terminal_id: "term-1".into(),
            bytes: b"\x1bc".to_vec(),
        });
        assert!(!term.active_session().unwrap().application_cursor);
        // Exited session takes no keys.
        term.apply(In::Exited {
            terminal_id: "term-1".into(),
            exit_code: Some(0),
        });
        assert!(!term.send_key(&ev(rune::Key::Up, rune::Mods::default())));
    }

    #[test]
    fn history_search_clear_and_pick() {
        let mut term = Terminals::default();
        term.open(Some("t1".into()));
        term.outbox.clear();
        term.apply(In::Listed(Ok(vec![info("term-1")])));
        term.outbox.clear();
        // Panel open: project scope, no query, failures sent.
        term.load_history();
        assert_eq!(
            term.outbox[0].call(),
            (
                "terminals.history.list",
                json!({ "thread_id": "t1", "failures_only": false, "limit": 100 })
            )
        );
        // Search + toggles re-ask in v1 shape.
        term.set_history_query(" git ");
        assert_eq!(
            term.outbox[1].call().1,
            json!({ "thread_id": "t1", "query": "git", "failures_only": false, "limit": 100 })
        );
        term.toggle_history_scope();
        term.toggle_history_failures();
        assert_eq!(
            term.outbox[3].call().1,
            json!({ "query": "git", "failures_only": true, "limit": 100 }),
            "all-projects scope drops thread_id"
        );
        term.outbox.clear();
        term.history_index = 1;
        term.apply(In::History(Ok(parse_history(&json!({
            "entries": [
                { "command": "git status", "display_command": "git status", "exit_code": 0,
                  "project_name": "koko", "cwd": "/home/grope/koko", "secret_like": false,
                  "started_at": "2026-12-23T00:00:00Z", "finished_at": "2026-12-23T00:00:01Z" },
                { "command": "echo a\nb", "display_command": "echo a b", "exit_code": 1 },
            ],
            "total": 2, "cap": 500,
        })))));
        assert_eq!(term.history_total, Some((2, 500)));
        assert_eq!(term.history_index, 0, "answer resets the highlight");
        // Meta fields parse for the panel badge/meta line;
        // absent fields stay empty, never guessed.
        assert_eq!(term.history[0].project_name.as_deref(), Some("koko"));
        assert_eq!(term.history[0].cwd, "/home/grope/koko");
        assert!(term.history[0].finished);
        assert_eq!(term.history[1].project_name, None);
        assert!(!term.history[1].finished);
        // Paste: newlines become carriage returns (v1);
        // bracketed wraps and strips ESC from the text.
        assert_eq!(paste_bytes("a\r\nb\nc\rd", Paste::Plain), b"a\rb\rc\rd");
        assert_eq!(
            paste_bytes("a\n\u{1b}[201~evil", Paste::Bracketed),
            b"\x1b[200~a\r[201~evil\x1b[201~"
        );
        // Insert sends no newline; run sends command + Enter.
        assert!(term.pick_history(1, HistoryPick::Insert));
        assert!(term.pick_history(0, HistoryPick::Run));
        let sent: Vec<Vec<u8>> = term
            .outbox
            .iter()
            .map(|out| match out {
                Out::Input { bytes, .. } => bytes.clone(),
                _ => Vec::new(),
            })
            .collect();
        assert_eq!(
            sent,
            [b"echo a bgit status\r".to_vec()],
            "one ordered stream"
        );
        assert!(!term.pick_history(9, HistoryPick::Run));
        // Clear asks, settles empty, failure names itself.
        term.outbox.clear();
        term.clear_history();
        assert_eq!(
            term.outbox[0].call(),
            ("terminals.history.clear", json!({}))
        );
        term.apply(In::HistoryCleared(Ok(2)));
        assert!(term.history.is_empty());
        assert_eq!(term.history_total, Some((0, 500)));
        term.apply(In::HistoryCleared(Err("read only".into())));
        assert!(
            term.history_error
                .as_deref()
                .unwrap()
                .contains("clear failed")
        );
        assert_eq!(parse_history_cleared(&json!({ "cleared": 7 })), 7);
    }

    #[test]
    fn vt_modes_split_escape_title_and_focus() {
        let mut term = Terminals::default();
        term.open(Some("t1".into()));
        term.apply(In::Listed(Ok(vec![info("term-1")])));
        term.outbox.clear();
        let out = |term: &mut Terminals, bytes: &[u8]| {
            term.apply(In::Output {
                terminal_id: "term-1".into(),
                bytes: bytes.to_vec(),
            });
        };
        let sent = |term: &Terminals| -> Vec<u8> {
            term.outbox
                .iter()
                .flat_map(|out| match out {
                    Out::Input { bytes, .. } => bytes.clone(),
                    _ => Vec::new(),
                })
                .collect()
        };
        // Bracketed paste + focus reporting on; enabling
        // focus reporting answers with current focus (v1).
        out(&mut term, b"\x1b[?2004h\x1b[?1004h");
        let session = term.active_session().unwrap();
        assert!(session.bracketed_paste && session.focus_reporting);
        assert_eq!(sent(&term), b"\x1b[O", "unfocused enable reply");
        term.outbox.clear();
        term.focus_in();
        term.focus_out();
        assert_eq!(sent(&term), b"\x1b[I\x1b[O");
        // Escape split across chunks: params never leak,
        // the mode still lands; OSC title split too.
        term.outbox.clear();
        out(&mut term, b"$ \x1b[?200");
        out(&mut term, b"4l\x1b]2;grope@host:~/koko\x07");
        let session = term.active_session().unwrap();
        assert!(!session.bracketed_paste);
        assert_eq!(session.partial, "$ ");
        assert_eq!(session.label(), "~/koko");
        // DCS payload and charset sequences print nothing.
        out(&mut term, b"\x1bPz$rg\x1b\\\x1b(Bok");
        assert_eq!(term.active_session().unwrap().partial, "$ ok");
        // Soft reset drops bracketed/cursor modes, keeps
        // focus reporting (v1 softReset); RIS drops all.
        out(&mut term, b"\x1b[?2004h\x1b[?1h\x1b[!p");
        let session = term.active_session().unwrap();
        assert!(!session.bracketed_paste && !session.application_cursor);
        assert!(session.focus_reporting);
        out(&mut term, b"\x1bc");
        let session = term.active_session().unwrap();
        assert!(!session.focus_reporting);
        assert_eq!(session.label(), "alpha-service", "title reset to cwd");
        // Shell-executable titles shorten (v1 title.ts).
        assert_eq!(short_title(r"C:\WINDOWS\system32\cmd.exe"), "cmd");
        assert_eq!(short_title("Administrator: pwsh.exe"), "PowerShell");
        assert_eq!(short_title("foo cmd.exe"), "foo cmd.exe");
        assert_eq!(short_title("vim"), "vim");
    }
}
