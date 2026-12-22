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
//! (the v2 shell sends a `text` alias instead — canonical
//! `data` wins here, verify against real kokod is owed);
//! `terminals.resize{terminal_id, cols, rows}`;
//! `terminals.close{terminal_id}`;
//! `terminals.history.list{thread_id?, limit}` ->
//! `{entries:[{display_command, exit_code, ...}], total, cap}`.
//! Listed/created terminals subscribe once (replay), input is
//! the typed line + `\r`, a failed input restores the line.
//!
//! Honesty: this is a line fold, not VT emulation — ANSI
//! escapes are stripped, `\r` restarts the partial line,
//! backspace pops a char. Full-screen programs will not paint
//! faithfully (owed, docs/terminal-r5.md).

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
    /// Masked-when-secret command text.
    pub display_command: String,
    /// Exit code, when finished.
    pub exit_code: Option<i32>,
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
    /// `terminals.input`: one typed line (daemon gets line+`\r`).
    Input {
        /// Terminal receiving input.
        terminal_id: String,
        /// Typed line, kept for restore-on-failure.
        line: String,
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
    /// `terminals.history.list` for a thread scope.
    History {
        /// Thread scope.
        thread_id: Option<String>,
    },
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
            Self::Input { terminal_id, line } => (
                "terminals.input",
                json!({
                    "terminal_id": terminal_id,
                    "data": base64_encode(format!("{line}\r").as_bytes()),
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
            Self::History { thread_id } => {
                let mut params = scoped(thread_id);
                params["limit"] = json!(HISTORY_LIMIT);
                ("terminals.history.list", params)
            }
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
            Self::Input { terminal_id, line } => In::InputSettled {
                terminal_id: terminal_id.clone(),
                line: line.clone(),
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
    /// `terminals.input` settled; the line rides along so a
    /// failure can restore it into the input box.
    InputSettled {
        /// Terminal that was fed.
        terminal_id: String,
        /// Typed line.
        line: String,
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
    History(Result<Vec<HistoryEntry>, String>),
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

/// One live (or seeded) terminal session's paint state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// Daemon info; seeded scenes use an empty id.
    pub info: Info,
    /// Completed output lines, capped.
    pub lines: Vec<String>,
    /// Partial last line (prompt / in-progress output).
    pub partial: String,
    /// A subscribe ask is out or answered ok: output is
    /// expected. Cleared on refusal/disconnect so the next
    /// list re-asks instead of leaving a silent tab.
    pub subscribed: bool,
    /// Incomplete UTF-8 tail carried across output chunks.
    carry: Vec<u8>,
    /// A trailing `\r` whose meaning (CRLF vs redraw) the
    /// next chunk decides.
    pending_cr: bool,
}

impl Session {
    fn new(info: Info) -> Self {
        Self {
            info,
            lines: Vec::new(),
            partial: String::new(),
            subscribed: false,
            carry: Vec::new(),
            pending_cr: false,
        }
    }

    /// Tab label: daemon title, else cwd basename, else shell.
    pub fn label(&self) -> String {
        let title = self.info.title.trim();
        if !title.is_empty() {
            return title.to_owned();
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
        self.lines.push(std::mem::take(&mut self.partial));
        if self.lines.len() > MAX_LINES {
            let drop = self.lines.len() - MAX_LINES;
            self.lines.drain(..drop);
        }
    }

    /// Line fold: ANSI escapes stripped, `\n` completes a
    /// line, `\r` restarts the partial (progress redraws),
    /// backspace pops, other controls drop.
    fn push_text(&mut self, text: &str) {
        let mut chars = text.chars().peekable();
        while let Some(ch) = chars.next() {
            if self.pending_cr {
                self.pending_cr = false;
                if ch == '\n' {
                    // CRLF: the \r was half the line ending.
                    self.complete_line();
                    continue;
                }
                // Bare \r: redraw restarts the partial line.
                self.partial.clear();
            }
            match ch {
                '\u{1b}' => skip_escape(&mut chars),
                '\n' => self.complete_line(),
                '\r' => self.pending_cr = true,
                '\u{8}' => {
                    self.partial.pop();
                }
                '\t' => self.partial.push_str("    "),
                ch if ch.is_control() => {}
                ch => self.partial.push(ch),
            }
        }
    }
}

/// Skips one escape sequence after ESC: CSI (`[..final`),
/// OSC (`]..BEL` or `]..ESC\`), or a two-char sequence.
fn skip_escape(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    match chars.next() {
        Some('[') => {
            for ch in chars.by_ref() {
                if ('\u{40}'..='\u{7e}').contains(&ch) {
                    break;
                }
            }
        }
        Some(']') => {
            let mut prev = '\0';
            for ch in chars.by_ref() {
                if ch == '\u{7}' || (prev == '\u{1b}' && ch == '\\') {
                    break;
                }
                prev = ch;
            }
        }
        _ => {}
    }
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
    /// Requests queued for the daemon client.
    pub outbox: Vec<Out>,
    /// Thread scope the pane last listed for.
    scope: Option<Option<String>>,
    /// Seeded parity scene: never dial, never queue.
    seeded: bool,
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
            lines,
            partial: String::new(),
            subscribed: true,
            carry: Vec::new(),
            pending_cr: false,
        }];
        self.active = Some(String::new());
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

    /// Run button / Enter: queue the line for the active
    /// alive session. False when there is nowhere to send it
    /// (caller keeps the typed line).
    pub fn send_input(&mut self, line: &str) -> bool {
        let Some(active) = self.active.clone() else {
            return false;
        };
        let Some(session) = self.sessions.iter().find(|s| s.info.id == active) else {
            return false;
        };
        if !session.info.alive || active.is_empty() {
            return false;
        }
        self.outbox.push(Out::Input {
            terminal_id: active,
            line: line.to_owned(),
        });
        true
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

    /// History toggle opened: ask for the scope's commands.
    pub fn load_history(&mut self) {
        if self.seeded {
            return;
        }
        self.history_error = None;
        self.outbox.push(Out::History {
            thread_id: self.scope.clone().flatten(),
        });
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
            In::InputSettled { line, result, .. } => match result {
                Ok(()) => {
                    self.error = None;
                    None
                }
                Err(reason) => {
                    self.error = Some(format!("Terminal input failed: {reason}"));
                    Some(line)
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
            In::History(Ok(entries)) => {
                self.history = entries;
                self.history_error = None;
                None
            }
            In::History(Err(reason)) => {
                self.history_error = Some(format!("Command history failed: {reason}"));
                None
            }
            In::Output { terminal_id, bytes } => {
                if let Some(session) = self.sessions.iter_mut().find(|s| s.info.id == terminal_id) {
                    session.push_bytes(&bytes);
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
                        session.lines.push(std::mem::take(&mut session.partial));
                    }
                    session.lines.push(match exit_code {
                        Some(code) => format!("[process exited with code {code}]"),
                        None => "[process exited]".to_owned(),
                    });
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
pub fn parse_history(result: &Value) -> Vec<HistoryEntry> {
    result
        .get("entries")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let display_command = row
                        .get("display_command")
                        .or_else(|| row.get("command"))
                        .and_then(Value::as_str)?
                        .to_owned();
                    Some(HistoryEntry {
                        display_command,
                        exit_code: row
                            .get("exit_code")
                            .and_then(Value::as_i64)
                            .and_then(|n| i32::try_from(n).ok()),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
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
            line: "echo hi".into(),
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
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].display_command, "git status");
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
            line: "cargo test".into(),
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
}
