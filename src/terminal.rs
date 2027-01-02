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
//! `terminals.history.clear{}` -> `{cleared}`;
//! `terminals.visibility{visible}` (feature
//! `terminal.visibility.v1`) votes this window's
//! occlusion state so the daemon pauses terminal
//! polling only while every client is hidden (v1
//! `nav/live.ts`); `terminals.activity.set{enabled}`
//! (feature `terminals.activity.v1`) opts this
//! connection into `terminal.activity` reports, which
//! feed the attention tracker below (v1
//! `terminal/attention.ts` + `notify.ts`): long-command
//! / exited / sustained-then-quiet notices, Done/Failed/
//! Idle tab markers until viewed. Per-tab close and
//! pane-fit resize port v1 `Terminal.tsx`/`fit.ts`.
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
//! (history/paste/copy/find/select-all real round10,
//! latest/explain/fix claimed), and
//! sends raw bytes here; paste is [`paste_bytes`] (newlines
//! to CR, bracketed when the program asked `CSI ?2004h`).
//! History
//! search is the v1 panel's `history.list` ask
//! (query/scope/failures, 120 ms debounce in the panel);
//! clear is the protocol call v1's Settings > Storage
//! confirm button makes — the pane itself has no clear
//! button in v1, and that row is still settings-lane work.
//!
//! VT: a full cell grid (v1 `terminal/vt.ts` at
//! 49fe014): cursor addressing, scroll regions, SGR
//! pens (indexed/RGB, attributes, OSC 8 links), insert/
//! delete/erase, tab stops, DEC charsets, alternate
//! screen with save/restore, mouse/focus/bracketed/
//! synchronized modes, OSC titles/palette/colour
//! queries, DA/DSR/DECRQM replies, OSC 133 shell marks
//! tracked by row identity through scroll/reflow.
//! `lines`/`partial` stay as a synced legacy view;
//! paint reads styled runs. Selection/copy/find and
//! mouse click/wheel wiring landed round10
//! (docs/owed-term-signin-r10.md); explain/fix
//! staging, the right-click menu, SGR-pixels and
//! the synchronized-output hold landed round11
//! (docs/owed-staging-r11.md). Cursor blink/inactive
//! outline and the agent-CLI create landed r38
//! (docs/termfind-r38.md); SGR blink/overline pens
//! stay unpainted, as v1 paints neither. Box/block
//! custom glyph rects (v1 `glyphs.ts`) landed r45
//! (docs/term-r45.md).

use serde_json::{Value, json};

/// Pane-derived PTY size: v1 fitTerminal at the 546-wide
/// dock pane with CELL 7 gives 69 cols. Rows match the
/// v1/v2 create height.
pub const COLS: u16 = 69;
/// PTY rows (v1/v2 create height).
pub const ROWS: u16 = 24;
/// Scrollback caps per session (v1 `vt.ts` `maxHistory` /
/// `maxCells`): 24,000 history rows / 6M cells, batch-trimmed
/// past a 128-row slack (`remember`), covering the daemon's
/// 5,000-line replay whole. The pane mounts a paint window
/// over the rows (see `paint_window_ranges`), so the cap no
/// longer taxes every frame.
const MAX_HISTORY: usize = 24_000;
const MAX_HISTORY_CELLS: usize = 6_000_000;
/// Rows the pane mounts at once over a long scrollback
/// (v1 virtual-list window + overdraw, widened for Rune's
/// spacer scroll): ~10 viewports of 24 rows.
pub const PAINT_WINDOW: usize = 240;
/// Terminal row pitch in px (v1 `ROW`).
pub const ROW_PX: f32 = 21.0;

/// Which paint rows the pane mounts over `total` rows
/// (v1 virtual-list `windowStart` + overdraw, spacer
/// form): everything while it fits one window; past that,
/// the window around `anchor` (first row the scroll
/// offset named), or head + tail while no offset has
/// landed yet, so the pane is never blank at either end.
/// Spacers between/around the ranges keep the scroll
/// height exact.
#[must_use]
#[expect(
    clippy::single_range_in_vec_init,
    reason = "ranges of rows, not a range of rows"
)]
pub fn paint_window_ranges(total: usize, anchor: Option<usize>) -> Vec<std::ops::Range<usize>> {
    if total <= PAINT_WINDOW {
        return vec![0..total];
    }
    match anchor {
        Some(start) => {
            let start = start.min(total - PAINT_WINDOW);
            vec![start..start + PAINT_WINDOW]
        }
        None => {
            let half = PAINT_WINDOW / 2;
            vec![0..half, total - half..total]
        }
    }
}

/// First mounted row for a scroll offset (px): the offset
/// row less a quarter-window of overdraw above it, so a
/// scroll settles inside mounted rows before the window
/// has to move again.
#[must_use]
pub fn paint_anchor(offset_y: f32) -> usize {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "offset clamped non-negative; rows fit usize"
    )]
    let row = (offset_y.max(0.0) / ROW_PX) as usize;
    row.saturating_sub(PAINT_WINDOW / 4)
}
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
    /// Terminal the command ran in (v1
    /// `terminal_id`); explain/fix staging finds the
    /// latest entry for its terminal by it.
    pub terminal_id: String,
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

/// What the history panel speaks for its search and
/// Failures filter (v1 `historySpoken`, history.ts):
/// browsing stays silent, a pending read speaks
/// searching so the previous count never stands for
/// the new filter, a settled read names only loaded
/// rows, and a full page may hide older matches.
#[must_use]
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn history_spoken(
    query: &str,
    failures: bool,
    pending: bool,
    failed: bool,
    count: usize,
    empty_text: &str,
) -> String {
    let query = query.trim_matches(js_space);
    if (query.is_empty() && !failures) || failed {
        return String::new();
    }
    if pending {
        return "Searching command history.".to_owned();
    }
    if count == 0 {
        return empty_text.to_owned();
    }
    let noun = if failures {
        "failed command"
    } else {
        "command"
    };
    let plural = if count == 1 {
        noun.to_owned()
    } else {
        format!("{noun}s")
    };
    if count >= HISTORY_LIMIT as usize {
        if query.is_empty() {
            format!("Showing {count} {plural}. More may be available.")
        } else {
            format!(
                "Showing {count} {plural} matching \u{201c}{query}\u{201d}. More may be available."
            )
        }
    } else if query.is_empty() {
        format!("{count} {plural}.")
    } else {
        let verb = if count == 1 { "matches" } else { "match" };
        format!("{count} {plural} {verb} \u{201c}{query}\u{201d}.")
    }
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
    /// `terminals.create` in a thread scope, at the
    /// pane's fitted size (v1 `cols()`/`rows: 24`).
    Create {
        /// Thread scope.
        thread_id: Option<String>,
        /// Fitted columns.
        cols: u16,
        /// Fitted rows.
        rows: u16,
        /// Agent CLI argv (v1 `create([binary_path])`);
        /// `None` opens the shell.
        command: Option<Vec<String>>,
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
    /// `terminals.visibility`: this window's vote.
    Visibility {
        /// Window on screen (not occluded/minimized).
        visible: bool,
    },
    /// `terminals.activity.set`: activity reports on/off
    /// for this connection.
    ActivitySet {
        /// Reports wanted.
        enabled: bool,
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
    /// `terminals.history.list` for explain/fix
    /// staging (v1 `stageAsk`): thread scope, no
    /// query, failures unfiltered; the answer stages
    /// the chip, it never paints the history panel.
    AskHistory {
        /// Thread scope.
        thread_id: String,
    },
}

impl Out {
    /// Wire method + params for this request.
    pub fn call(&self) -> (&'static str, Value) {
        match self {
            Self::List { thread_id } => ("terminals.list", scoped(thread_id)),
            Self::Create {
                thread_id,
                cols,
                rows,
                command,
            } => {
                let mut params = scoped(thread_id);
                params["cols"] = json!(cols);
                params["rows"] = json!(rows);
                if let Some(command) = command {
                    params["command"] = json!(command);
                }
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
            Self::Visibility { visible } => ("terminals.visibility", json!({ "visible": visible })),
            Self::ActivitySet { enabled } => {
                ("terminals.activity.set", json!({ "enabled": enabled }))
            }
            Self::HistoryClear => ("terminals.history.clear", json!({})),
            Self::AskHistory { thread_id } => (
                "terminals.history.list",
                json!({
                    "thread_id": thread_id,
                    "failures_only": false,
                    "limit": HISTORY_LIMIT,
                }),
            ),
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
            Self::Visibility { visible } => In::VisibilitySettled {
                visible: *visible,
                result: Err(reason),
            },
            Self::ActivitySet { enabled } => In::ActivitySettled {
                enabled: *enabled,
                result: Err(reason),
            },
            Self::History { .. } => In::History(Err(reason)),
            Self::HistoryClear => In::HistoryCleared(Err(reason)),
            // History is context, not a requirement
            // (v1 `stageAsk` catch): the chip stages
            // without it.
            Self::AskHistory { .. } => In::AskHistory(Err(reason)),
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
    /// Staging history settled; the caller stages
    /// the explain/fix chip from it (or without it
    /// on error, v1 `stageAsk`).
    AskHistory(Result<HistoryPage, String>),
    /// `terminal.output`: raw PTY bytes (base64 decoded).
    Output {
        /// Terminal that wrote.
        terminal_id: String,
        /// PTY bytes, may split a UTF-8 char across chunks.
        bytes: Vec<u8>,
        /// Retained scrollback replayed on subscribe (v1
        /// `TerminalOutputNotification.replay`): query
        /// answers stay muted, focus reports do not.
        replay: bool,
    },
    /// `terminals.visibility` settled; a failure rolls
    /// the applied vote back so the next sync retries
    /// (v1 `.catch(() => {})` + re-vote on open).
    VisibilitySettled {
        /// Vote that was sent.
        visible: bool,
        /// Ok, or the daemon's error line.
        result: Result<(), String>,
    },
    /// `terminals.activity.set` settled; same rollback.
    ActivitySettled {
        /// Setting that was sent.
        enabled: bool,
        /// Ok, or the daemon's error line.
        result: Result<(), String>,
    },
    /// `terminal.activity`: name/outcome only, never
    /// output text (v1 attention wiring).
    Activity {
        /// Terminal reporting.
        terminal_id: String,
        /// What happened.
        kind: ActivityKind,
    },
    /// `terminal.exited` / activity `exited`.
    Exited {
        /// Terminal that exited.
        terminal_id: String,
        /// Exit code, when reported.
        exit_code: Option<i32>,
    },
    /// `terminal.lagged`: the daemon dropped output for
    /// this client; v1 resets the screen and replays
    /// from a fresh subscribe, never paints the gap.
    Lagged {
        /// Terminal whose output was dropped.
        terminal_id: String,
    },
}

/// One `terminal.activity` report kind (v1
/// `TerminalActivityNotification`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityKind {
    /// Output heartbeat: bytes since the last report.
    Output {
        /// Bytes written.
        bytes: u64,
    },
    /// A shell-reported command finished.
    CommandFinished {
        /// Exit code, when reported.
        exit_code: Option<i32>,
        /// How long it ran.
        duration_ms: u64,
    },
    /// The program exited on its own.
    Exited {
        /// Exit code, when reported.
        exit_code: Option<i32>,
    },
}

/// Tab marker outcome (v1 `TerminalOutcome`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Finished cleanly.
    Done,
    /// Finished with a non-zero exit.
    Failed,
    /// Sustained output went quiet.
    Idle,
}

impl Outcome {
    /// The tab strip's marker word (v1 `terminalMarker`).
    pub fn marker(self) -> &'static str {
        match self {
            Self::Done => "Done",
            Self::Failed => "Failed",
            Self::Idle => "Idle",
        }
    }
}

/// One attention notice for the caller to announce
/// (toast / OS post, gated by the terminal
/// notifications setting; the marker is passive and
/// stays either way, v1 `deliver`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// Terminal that finished.
    pub terminal_id: String,
    /// Owning thread, when scoped (toast Open target).
    pub thread_id: Option<String>,
    /// Terminal name (tab label).
    pub title: String,
    /// Outcome line (v1 `terminalNoticeText` body).
    pub body: String,
}

/// OSC 133 exit code (v1 `Line.exitCode: number`): a JS
/// number, so `D;0x10`, `D;1e2` and codes past `i32` all
/// stamp, and the mark label prints the JS
/// `Number::toString` form. Only finite integers are
/// ever stored (v1 `Number.isInteger` gate), `-0`
/// normalised to `0` as JS prints it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExitCode(f64);

impl Eq for ExitCode {}

impl From<i32> for ExitCode {
    fn from(code: i32) -> Self {
        Self(f64::from(code))
    }
}

impl PartialEq<i32> for ExitCode {
    fn eq(&self, other: &i32) -> bool {
        self.0 == f64::from(*other)
    }
}

impl std::fmt::Display for ExitCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // JS `Number::toString` for an integer: plain
        // digits below 1e21, shortest exponential at or
        // past it (`1e+21`, `1.23e+25`).
        if self.0 == 0.0 {
            return f.write_str("0");
        }
        if self.0.abs() < 1e21 {
            return write!(f, "{:.0}", self.0);
        }
        let text = format!("{:e}", self.0);
        match text.split_once('e') {
            Some((mantissa, exp)) if !exp.starts_with('-') => {
                write!(f, "{mantissa}e+{exp}")
            }
            _ => f.write_str(&text),
        }
    }
}

impl ExitCode {
    /// v1 `Number(raw)` then `Number.isInteger`: the
    /// full JS string-numeric grammar (surrounding JS
    /// whitespace, empty is 0, signed decimal with
    /// fraction/exponent, unsigned `0x`/`0o`/`0b`), so
    /// `1.5`, `Infinity`, `-0x10`, `1_000` and junk
    /// mark nothing, as in v1.
    fn parse_js(raw: &str) -> Option<Self> {
        fn js_space(ch: char) -> bool {
            matches!(
                ch,
                '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
                    ..='\u{200a}'
                        | '\u{2028}'
                        | '\u{2029}'
                        | '\u{202f}'
                        | '\u{205f}'
                        | '\u{3000}'
                        | '\u{feff}'
            )
        }
        let text = raw.trim_matches(js_space);
        if text.is_empty() {
            return Some(Self(0.0));
        }
        let value = if let Some(digits) =
            text.strip_prefix("0x").or_else(|| text.strip_prefix("0X"))
        {
            radix_value(digits, 16)?
        } else if let Some(digits) = text.strip_prefix("0o").or_else(|| text.strip_prefix("0O")) {
            radix_value(digits, 8)?
        } else if let Some(digits) = text.strip_prefix("0b").or_else(|| text.strip_prefix("0B")) {
            radix_value(digits, 2)?
        } else {
            if !decimal_grammar(text) {
                return None;
            }
            text.parse::<f64>().ok()?
        };
        (value.is_finite() && value.fract() == 0.0).then_some(Self(if value == 0.0 {
            0.0
        } else {
            value
        }))
    }
}

/// JS `StrDecimalLiteral`: optional sign, then
/// `Infinity` or digits with an optional fraction and
/// exponent (at least one digit either side of the
/// point, exponent digits required).
fn decimal_grammar(text: &str) -> bool {
    let body = text
        .strip_prefix('+')
        .or_else(|| text.strip_prefix('-'))
        .unwrap_or(text);
    if body == "Infinity" {
        return true;
    }
    let (mantissa, exponent) = match body.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, Some(exponent)),
        None => (body, None),
    };
    let (whole, fraction) = match mantissa.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (mantissa, None),
    };
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(whole) || fraction.is_some_and(|part| !digits(part)) {
        return false;
    }
    if whole.is_empty() && fraction.is_none_or(str::is_empty) {
        return false;
    }
    match exponent {
        None => true,
        Some(exponent) => {
            let exponent = exponent
                .strip_prefix('+')
                .or_else(|| exponent.strip_prefix('-'))
                .unwrap_or(exponent);
            !exponent.is_empty() && digits(exponent)
        }
    }
}

/// JS non-decimal integer literal value: exact integer
/// arithmetic, then one round-to-nearest-even into
/// `f64` (so `0x20000000000001` stamps
/// `9007199254740992`, as v1 does). Past the `f64`
/// range the value is infinite and the integer gate
/// rejects it.
#[expect(
    clippy::cast_possible_truncation,
    reason = "limb is the low 32 bits by construction"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "mantissa is at most 2^53, exact in f64"
)]
fn radix_value(digits: &str, radix: u32) -> Option<f64> {
    if digits.is_empty() {
        return None;
    }
    // Little-endian base-2^32 limbs.
    let mut limbs: Vec<u32> = vec![0];
    for ch in digits.chars() {
        let digit = u64::from(ch.to_digit(radix)?);
        let mut carry = digit;
        for limb in &mut limbs {
            let next = u64::from(*limb) * u64::from(radix) + carry;
            *limb = next as u32;
            carry = next >> 32;
        }
        while carry > 0 {
            limbs.push(carry as u32);
            carry >>= 32;
        }
    }
    while limbs.last() == Some(&0) && limbs.len() > 1 {
        limbs.pop();
    }
    let top = *limbs.last()?;
    let bits = (limbs.len() - 1) * 32 + (32 - top.leading_zeros() as usize);
    if bits <= 53 {
        let mut value = 0.0;
        for limb in limbs.iter().rev() {
            value = value * 4_294_967_296.0 + f64::from(*limb);
        }
        return Some(value);
    }
    // Keep the top 54 bits (53 kept + round bit), note
    // whether anything below them is set, round to even.
    let shift = bits - 54;
    let mut kept: u64 = 0;
    let mut sticky = false;
    for (index, limb) in limbs.iter().enumerate() {
        let base = index * 32;
        if base + 32 <= shift {
            sticky |= *limb != 0;
        } else if base < shift {
            sticky |= limb & ((1u32 << (shift - base)) - 1) != 0;
            kept |= u64::from(limb >> (shift - base));
        } else {
            kept |= u64::from(*limb) << (base - shift);
        }
    }
    let round = kept & 1 == 1;
    let mut mantissa = kept >> 1;
    if round && (sticky || mantissa & 1 == 1) {
        mantissa += 1;
    }
    Some(mantissa as f64 * 2f64.powi(i32::try_from(shift + 1).ok()?))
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
    pub exit_code: Option<ExitCode>,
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

/// Terminal colour (v1 `Pen.fg/bg`): palette index or RGB.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermColor {
    /// 256-colour palette index.
    Indexed(u8),
    /// Truecolour.
    Rgb(u8, u8, u8),
}

/// Cell pen (v1 `Pen`): SGR attributes + OSC 8 link.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pen {
    /// Foreground colour.
    pub fg: Option<TermColor>,
    /// Background colour.
    pub bg: Option<TermColor>,
    /// Bold (SGR 1).
    pub bold: bool,
    /// Dim (SGR 2).
    pub dim: bool,
    /// Italic (SGR 3).
    pub italic: bool,
    /// Underline (SGR 4/21).
    pub underline: bool,
    /// Blink (SGR 5; tracked, paint does not blink).
    pub blink: bool,
    /// Inverse video (SGR 7).
    pub inverse: bool,
    /// Hidden (SGR 8).
    pub hidden: bool,
    /// Strikethrough (SGR 9).
    pub strike: bool,
    /// Overline (SGR 53; tracked, no paint rule yet).
    pub overline: bool,
    /// Underline style (SGR 4:2-5 / 21; `None` = single).
    pub underline_style: Option<u8>,
    /// Underline colour (SGR 58; cleared by 59).
    pub underline_color: Option<TermColor>,
    /// OSC 8 link target.
    pub link: Option<String>,
}

/// One grid cell. Empty text is a blank (never written)
/// or a wide glyph's second half (`width` 0 there).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Cell {
    text: String,
    pen: Pen,
    width: u8,
}

impl Cell {
    fn blank(pen: Pen) -> Self {
        Self {
            text: String::new(),
            pen,
            width: 1,
        }
    }
}

/// One screen/history row (v1 `Line`): identity survives
/// scroll/reflow so OSC 133 marks track their row.
#[derive(Debug, Clone, PartialEq, Eq)]
struct GridRow {
    id: u64,
    cells: Vec<Cell>,
    wrapped: bool,
    exit_code: Option<ExitCode>,
}

impl GridRow {
    fn text(&self) -> String {
        // Legacy lines view: leading unwritten blanks are
        // cursor positioning, not content (LF keeps the
        // column in the grid; paint_rows keeps them).
        let mut out = String::new();
        let mut started = false;
        for cell in &self.cells {
            if !started && cell.text.is_empty() && cell.width == 1 {
                continue;
            }
            started = true;
            if cell.text.is_empty() {
                if cell.width == 1 {
                    out.push(' ');
                }
            } else {
                out.push_str(&cell.text);
            }
        }
        out
    }

    fn has_content(&self) -> bool {
        self.cells
            .iter()
            .any(|cell| !cell.text.is_empty() && cell.text != " ")
    }

    fn is_blank(&self) -> bool {
        self.exit_code.is_none()
            && self
                .cells
                .iter()
                .all(|cell| cell.text.is_empty() || cell.text == " ")
    }
}

/// Saved cursor (DECSC / CSI s).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct SavedCursor {
    x: usize,
    y: usize,
    pen: Pen,
    /// Active charset at save time (v1 `saved.charset`:
    /// the charset itself, not the G-level slot, so a
    /// restore does not rewrite any slot). `None` is
    /// the identity set (`B`); `Some` is the designate
    /// final of a `charsets.ts` table.
    charset: Option<char>,
}

/// One buffer (normal/alternate): screen + scroll region.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Buffer {
    screen: Vec<GridRow>,
    top: usize,
    bottom: usize,
    saved: SavedCursor,
    tabs: Vec<bool>,
}

/// Cursor shape (DECSCUSR `CSI Ps SP q`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorShape {
    /// Terminal default (bar in the pane paint).
    #[default]
    Default,
    /// Block.
    Block,
    /// Underline.
    Underline,
    /// Bar.
    Bar,
    /// Inactive outline (v1 `cursorInactiveStyle`:
    /// unfocused, a 1px box inside the cell).
    Outline,
}

/// The VT grid (v1 `terminal/vt.ts` at 49fe014, ported
/// behaviour): cell screen + scrollback history, cursor
/// addressing, scroll regions, SGR pens, alternate
/// screen, insert/delete, erase, tab stops, charsets,
/// mouse/focus/bracketed/synchronized modes, OSC titles/
/// links/palette, DA/DSR/DECRQM replies.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Grid {
    cols: usize,
    rows: usize,
    history: Vec<GridRow>,
    /// Cells held in `history` (v1 `historyCells`), the
    /// second scrollback cap's running total.
    history_cells: usize,
    /// Scrollback rows counted for saved-cursor
    /// addressing (v1 `base`): grows with `remember`
    /// up to the history cap, reset by ED 3 / RIS and
    /// re-synced to `history.len()` on resize.
    base: usize,
    normal: Buffer,
    alt: Buffer,
    alternate: bool,
    x: usize,
    y: usize,
    pen: Pen,
    wrap: bool,
    insert: bool,
    origin: bool,
    newline: bool,
    reverse_wrap: bool,
    cursor_visible: bool,
    cursor_shape: CursorShape,
    /// DECSCUSR blink (`None` = the pane option, v1
    /// `cursorBlink`): odd styles blink, even steady.
    cursor_blink: Option<bool>,
    /// Pane blink option (v1 `blinkOption`, set true
    /// by the desktop pane; DECSET 12 changes it).
    blink_option: bool,
    /// Cursor shown at least once (v1
    /// `cursorInitialized`: first focus, or an
    /// alternate-screen switch).
    cursor_initialized: bool,
    mouse_tracking: u16,
    mouse_sgr: bool,
    mouse_pixels: bool,
    synchronized: bool,
    application_keypad: bool,
    /// Designated G0-G3 charsets (v1 `charsets`), the
    /// locked G-level (v1 `glevel`), and the active
    /// charset (v1 `charset`), which a saved-cursor
    /// restore can set independently of the slots.
    charsets: [Option<char>; 4],
    glevel: usize,
    charset: Option<char>,
    next_id: u64,
    pending_command: Option<u64>,
    title_stack: Vec<String>,
    palette_overrides: Vec<(u8, (u8, u8, u8))>,
    /// Theme ANSI palette (v1 deriveTerminalPalette): OSC
    /// 4/10/12 report it; OSC overrides still win.
    theme_ansi: Option<[(u8, u8, u8); 16]>,
    theme_fg: Option<(u8, u8, u8)>,
    theme_cursor: Option<(u8, u8, u8)>,
    fg_override: Option<(u8, u8, u8)>,
    bg_override: Option<(u8, u8, u8)>,
    cursor_override: Option<(u8, u8, u8)>,
    /// Width of the last printed glyph (v1
    /// `joinWidth`); zero after any control
    /// sequence, so CSI `b` repeats only the
    /// cell printed immediately before it.
    join_width: usize,
}

/// One styled paint run (v1 `Run`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaintRun {
    /// Run text (blanks as spaces).
    pub text: String,
    /// Pen the cells carry.
    pub pen: Pen,
    /// Columns the run spans.
    pub columns: usize,
}

/// One painted terminal row: styled runs + exit mark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaintRow {
    /// Styled runs, left to right.
    pub runs: Vec<PaintRun>,
    /// OSC 133 exit mark, when stamped.
    pub exit_code: Option<ExitCode>,
}

/// One custom-glyph rectangle in cell pixels (v1
/// `glyphs.ts` `GlyphRect`); `alpha` is the shade-block
/// opacity, 1 elsewhere.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlyphRect {
    /// Left edge within the cell.
    pub x: f32,
    /// Top edge within the cell.
    pub y: f32,
    /// Width.
    pub w: f32,
    /// Height.
    pub h: f32,
    /// Opacity multiplier on the pen foreground.
    pub alpha: f32,
}

/// Box-drawing line weights [left, right, up, down]
/// for U+2500..=U+257F: 0 none, 1 light, 2 heavy,
/// 3 double (v1 `glyphs.ts` `BOX`; the U+2571..=2573
/// diagonals are absent there and stay font-drawn).
const BOX_WEIGHTS: [[u8; 4]; 128] = [
    [1, 1, 0, 0],
    [2, 2, 0, 0],
    [0, 0, 1, 1],
    [0, 0, 2, 2],
    [1, 1, 0, 0],
    [2, 2, 0, 0],
    [0, 0, 1, 1],
    [0, 0, 2, 2],
    [1, 1, 0, 0],
    [2, 2, 0, 0],
    [0, 0, 1, 1],
    [0, 0, 2, 2],
    [0, 1, 0, 1],
    [0, 2, 0, 1],
    [0, 1, 0, 2],
    [0, 2, 0, 2],
    [1, 0, 0, 1],
    [2, 0, 0, 1],
    [1, 0, 0, 2],
    [2, 0, 0, 2],
    [0, 1, 1, 0],
    [0, 2, 1, 0],
    [0, 1, 2, 0],
    [0, 2, 2, 0],
    [1, 0, 1, 0],
    [2, 0, 1, 0],
    [1, 0, 2, 0],
    [2, 0, 2, 0],
    [0, 1, 1, 1],
    [0, 2, 1, 1],
    [0, 1, 2, 1],
    [0, 1, 1, 2],
    [0, 1, 2, 2],
    [0, 2, 2, 1],
    [0, 2, 1, 2],
    [0, 2, 2, 2],
    [1, 0, 1, 1],
    [2, 0, 1, 1],
    [1, 0, 2, 1],
    [1, 0, 1, 2],
    [1, 0, 2, 2],
    [2, 0, 2, 1],
    [2, 0, 1, 2],
    [2, 0, 2, 2],
    [1, 1, 0, 1],
    [2, 1, 0, 1],
    [1, 2, 0, 1],
    [2, 2, 0, 1],
    [1, 1, 0, 2],
    [2, 1, 0, 2],
    [1, 2, 0, 2],
    [2, 2, 0, 2],
    [1, 1, 1, 0],
    [2, 1, 1, 0],
    [1, 2, 1, 0],
    [2, 2, 1, 0],
    [1, 1, 2, 0],
    [2, 1, 2, 0],
    [1, 2, 2, 0],
    [2, 2, 2, 0],
    [1, 1, 1, 1],
    [2, 1, 1, 1],
    [1, 2, 1, 1],
    [2, 2, 1, 1],
    [1, 1, 2, 1],
    [1, 1, 1, 2],
    [1, 1, 2, 2],
    [2, 1, 2, 1],
    [1, 2, 2, 1],
    [2, 1, 1, 2],
    [1, 2, 1, 2],
    [2, 2, 2, 1],
    [2, 2, 1, 2],
    [2, 1, 2, 2],
    [1, 2, 2, 2],
    [2, 2, 2, 2],
    [1, 1, 0, 0],
    [2, 2, 0, 0],
    [0, 0, 1, 1],
    [0, 0, 2, 2],
    [3, 3, 0, 0],
    [0, 0, 3, 3],
    [0, 3, 0, 1],
    [0, 1, 0, 3],
    [0, 3, 0, 3],
    [3, 0, 0, 1],
    [1, 0, 0, 3],
    [3, 0, 0, 3],
    [0, 3, 1, 0],
    [0, 1, 3, 0],
    [0, 3, 3, 0],
    [3, 0, 1, 0],
    [1, 0, 3, 0],
    [3, 0, 3, 0],
    [0, 3, 1, 1],
    [0, 1, 3, 3],
    [0, 3, 3, 3],
    [3, 0, 1, 1],
    [1, 0, 3, 3],
    [3, 0, 3, 3],
    [3, 3, 0, 1],
    [1, 1, 0, 3],
    [3, 3, 0, 3],
    [3, 3, 1, 0],
    [1, 1, 3, 0],
    [3, 3, 3, 0],
    [3, 3, 1, 1],
    [1, 1, 3, 3],
    [3, 3, 3, 3],
    [0, 1, 0, 1],
    [1, 0, 0, 1],
    [1, 0, 1, 0],
    [0, 1, 1, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [1, 0, 0, 0],
    [0, 0, 1, 0],
    [0, 1, 0, 0],
    [0, 0, 0, 1],
    [2, 0, 0, 0],
    [0, 0, 2, 0],
    [0, 2, 0, 0],
    [0, 0, 0, 2],
    [1, 2, 0, 0],
    [0, 0, 1, 2],
    [2, 1, 0, 0],
    [0, 0, 2, 1],
];

/// Quadrants for U+2596..=U+259F as [upper-left,
/// upper-right, lower-left, lower-right] (v1
/// `glyphs.ts` `QUADRANTS`).
const QUADRANTS: [[bool; 4]; 10] = [
    [false, false, true, false],
    [false, false, false, true],
    [true, false, false, false],
    [true, false, true, true],
    [true, false, false, true],
    [true, true, true, false],
    [true, true, false, true],
    [false, true, false, false],
    [false, true, true, false],
    [false, true, true, true],
];

/// Whether the code point paints as cell-filling
/// rectangles instead of a font glyph (v1
/// `isCustomGlyph`): box drawing and block elements,
/// whose font glyphs are shorter than the row height
/// and would leave gaps between rows.
#[must_use]
pub fn is_custom_glyph(cp: u32) -> bool {
    (0x2500..=0x259f).contains(&cp)
        && (cp >= 0x2580 || BOX_WEIGHTS[(cp - 0x2500) as usize] != [0, 0, 0, 0])
}

/// Rectangles, in cell pixels, that draw the glyph;
/// empty when the font should draw it (v1
/// `glyphRects`, same geometry at any cell size).
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "code point offsets within U+2500..=U+259F are exact in f32"
)]
pub fn glyph_rects(cp: u32, w: f32, h: f32) -> Vec<GlyphRect> {
    let rect = |x, y, w, h| GlyphRect {
        x,
        y,
        w,
        h,
        alpha: 1.0,
    };
    if (0x2580..=0x259f).contains(&cp) {
        return match cp {
            0x2580 => vec![rect(0.0, 0.0, w, h / 2.0)],
            0x2581..=0x2588 => {
                let n = (cp - 0x2580) as f32 / 8.0;
                vec![rect(0.0, h * (1.0 - n), w, h * n)]
            }
            0x2589..=0x258f => {
                let n = (0x2590 - cp) as f32 / 8.0;
                vec![rect(0.0, 0.0, w * n, h)]
            }
            0x2590 => vec![rect(w / 2.0, 0.0, w / 2.0, h)],
            0x2591..=0x2593 => vec![GlyphRect {
                alpha: (cp - 0x2590) as f32 / 4.0,
                ..rect(0.0, 0.0, w, h)
            }],
            0x2594 => vec![rect(0.0, 0.0, w, h / 8.0)],
            0x2595 => vec![rect(w * 7.0 / 8.0, 0.0, w / 8.0, h)],
            _ => QUADRANTS[(cp - 0x2596) as usize]
                .iter()
                .enumerate()
                .filter(|(_, on)| **on)
                .map(|(i, _)| {
                    rect(
                        if i % 2 == 1 { w / 2.0 } else { 0.0 },
                        if i < 2 { 0.0 } else { h / 2.0 },
                        w / 2.0,
                        h / 2.0,
                    )
                })
                .collect(),
        };
    }
    if !(0x2500..0x2580).contains(&cp) {
        return Vec::new();
    }
    let weights = BOX_WEIGHTS[(cp - 0x2500) as usize];
    if weights == [0, 0, 0, 0] {
        return Vec::new();
    }
    let cx = (w / 2.0).floor();
    let cy = (h / 2.0).floor()
        + if (h / 2.0).floor() * 2.0 == h.floor() {
            0.0
        } else {
            0.5
        };
    let mut rects = Vec::new();
    // Directions in v1 order: left, right, up, down.
    for (direction, weight) in weights.into_iter().enumerate() {
        if weight == 0 {
            continue;
        }
        let thickness = [0.0, 1.0, 3.0, 1.0][usize::from(weight)];
        let offsets: &[f32] = if weight == 3 { &[-1.5, 1.5] } else { &[0.0] };
        for offset in offsets {
            let centre = if direction < 2 { cy } else { cx };
            let mid = centre + offset - thickness / 2.0 + if weight == 3 { 0.5 } else { 0.0 };
            let reach = thickness / 2.0 + if weight == 3 { 1.5 } else { 0.0 };
            rects.push(match direction {
                0 => rect(0.0, mid, cx + reach, thickness),
                1 => rect(cx - reach, mid, w - (cx - reach), thickness),
                2 => rect(mid, 0.0, thickness, cy + reach),
                _ => rect(mid, cy - reach, thickness, h - (cy - reach)),
            });
        }
    }
    rects
}

/// Split a run's text for paint (v1 `TerminalLine`):
/// custom-glyph cells hold a space in the plain text
/// and paint as rectangles at (column within the run,
/// rect) over a 7px cell and `row_h` row; hidden runs
/// keep the font glyph (painted transparent) and get
/// no rectangles.
#[must_use]
pub fn plain_and_glyphs(text: &str, pen: &Pen, row_h: f32) -> (String, Vec<(usize, GlyphRect)>) {
    let mut plain = String::with_capacity(text.len());
    let mut glyphs = Vec::new();
    let mut column = 0_usize;
    for ch in text.chars() {
        let width = char_width(ch);
        let cp = ch as u32;
        if width == 1 && !pen.hidden && is_custom_glyph(cp) {
            plain.push(' ');
            glyphs.extend(
                glyph_rects(cp, 7.0, row_h)
                    .into_iter()
                    .map(|rect| (column, rect)),
            );
        } else {
            plain.push(ch);
        }
        column += width;
    }
    (plain, glyphs)
}

/// xterm 256 palette (v1 `paletteColor` + XTERM_ANSI).
pub fn palette_rgb(index: u8) -> (u8, u8, u8) {
    const ANSI: [(u8, u8, u8); 16] = [
        (0x2e, 0x34, 0x36),
        (0xcc, 0x00, 0x00),
        (0x4e, 0x9a, 0x06),
        (0xc4, 0xa0, 0x00),
        (0x34, 0x65, 0xa4),
        (0x75, 0x50, 0x7b),
        (0x06, 0x98, 0x9a),
        (0xd3, 0xd7, 0xcf),
        (0x55, 0x57, 0x53),
        (0xef, 0x29, 0x29),
        (0x8a, 0xe2, 0x34),
        (0xfc, 0xe9, 0x4f),
        (0x72, 0x9f, 0xcf),
        (0xad, 0x7f, 0xa8),
        (0x34, 0xe2, 0xe2),
        (0xee, 0xee, 0xec),
    ];
    const CUBE: [u8; 6] = [0, 95, 135, 175, 215, 255];
    match index {
        0..=15 => ANSI[usize::from(index)],
        232..=255 => {
            let c = 8 + (index - 232) * 10;
            (c, c, c)
        }
        _ => {
            let i = index - 16;
            (
                CUBE[usize::from(i / 36)],
                CUBE[usize::from(i / 6 % 6)],
                CUBE[usize::from(i % 6)],
            )
        }
    }
}

/// One selection endpoint (v1 `CellPoint`): row identity,
/// not index, so scroll/reflow cannot retarget it; an
/// evicted row selects nothing (v1 `selectionByIndex`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellPoint {
    /// Grid row id (seeded rows carry synthetic ids).
    pub line: u64,
    /// Column, 0..=cols (head may sit past the last cell).
    pub column: usize,
}

/// Scrollback find direction (v1 `find(search,
/// backwards)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindDir {
    /// Next match below, wrapping to the top.
    Forward,
    /// Previous match above, wrapping to the end.
    Backward,
}

/// One wheel turn over the screen, Rune delta sign
/// (see `Terminals::send_wheel`).
#[derive(Debug, Clone, Copy)]
pub struct Wheel {
    /// Cell column under the pointer.
    pub col: usize,
    /// Screen row under the pointer.
    pub row: usize,
    /// Rune content delta; positive moves content down.
    pub dy: f32,
    /// Trackpad-precise delta (pixels, not lines).
    pub precise: bool,
    /// Shift held: scrollback scrolls, nothing reports.
    pub shift: bool,
    /// xterm modifier bits (Alt 8, Ctrl 16).
    pub mods: u8,
    /// Pointer in text-area pixels, for SGR-pixels
    /// (DECSET 1016) reports.
    pub px: f32,
    /// Pointer in text-area pixels, vertical.
    pub py: f32,
}

/// A text selection (v1 `TerminalSelection`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    /// Where the drag began.
    pub anchor: CellPoint,
    /// Where the drag currently ends.
    pub head: CellPoint,
}

/// One row as selection/find read it: cell texts, with a
/// wide glyph's second half marked in `tails` (v1 keeps
/// it distinct from a never-written cell: `''` vs `NULL`,
/// so only it backs a selection start up to the glyph
/// and only it joins a word's tail).
struct SelRow {
    id: u64,
    cells: Vec<String>,
    tails: Vec<bool>,
    wrapped: bool,
}

/// xterm.js's default `wordSeparator` (v1
/// selection.ts `WORD_SEPARATORS` =
/// `' ()[]{}\',"`'`; the `\'` is an escaped
/// quote, so there is no backslash separator
/// and a Windows path double-clicks whole).
const WORD_SEPARATORS: &str = " ()[]{}',\"`";

/// Whether PTY bytes are live output or replayed
/// scrollback (v1 `write(text, replay)`); replay
/// answers no queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feed {
    Live,
    Replay,
}

/// One live (or seeded) terminal session's paint state.
#[derive(Debug, Clone)]
pub struct Session {
    /// Daemon info; seeded scenes use an empty id.
    pub info: Info,
    /// Completed output lines, capped.
    pub lines: Vec<Line>,
    /// Partial last line (prompt / in-progress output).
    pub partial: String,
    /// Exit mark stamped on the partial line before it
    /// completed; rides into the completed line.
    pub partial_exit_code: Option<ExitCode>,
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
    /// OSC 0/2 title the program set (v1 model `title`);
    /// the push/pop stack records this raw form.
    title_override: Option<String>,
    /// Shortened OSC title the tab paints (v1
    /// `titles[id]`): set only when `shortTitle` yields
    /// text, so an empty OSC title keeps the old tab
    /// label instead of falling back to the daemon's.
    tab_title: Option<String>,
    /// The VT grid: screen, history, cursor, modes.
    grid: Grid,
    /// PTY byte decoder (v1 `Utf8ToUtf32`): invalid
    /// sequences drop, a split sequence waits in its
    /// interim for the next chunk.
    decoder: Utf8Decoder,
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
    /// True while retained scrollback is folding (v1
    /// `replaying`): program queries in it go unanswered.
    replaying: bool,
    /// Current text selection (v1 `selection` state).
    pub selection: Option<Selection>,
    /// A selection drag is in flight (v1 `selecting`).
    selecting: bool,
    /// Scrollback find match: paint-row index (v1 `match`,
    /// -1 = none; the bar paints `Line {match + 1}`).
    pub find_match: Option<usize>,
    /// Mouse button currently held over the screen, xterm
    /// code 0/1/2 (drag-motion reports name it, v1
    /// `pressedButton`).
    pub pressed_button: Option<u8>,
    /// Synchronized-output frame hold (DECSET 2026,
    /// v1 `changed`): while the program holds its
    /// update, paint keeps the frame from before the
    /// hold; the grid itself keeps folding.
    held_frame: Option<HeldFrame>,
    /// Agent CLI this tab was opened as (kind +
    /// display name, v1 tab `cli`); `None` = shell.
    pub cli: Option<(String, String)>,
    /// Cursor blink phase (v1 `blinkOn`): solid
    /// until the 600 ms tick turns it off.
    blink_on: bool,
    /// Tick-clock seconds of the last blink toggle
    /// or typing restart (v1 interval + `restart`).
    blink_at: f64,
    /// Last tick-clock seconds seen, so focus/typing
    /// restarts between ticks use the same clock.
    tick_now: f64,
    /// Screen-reader announcer (v1 `screenReader.ts` +
    /// TerminalPane): line-id watermark past which
    /// completed lines announce, the coalescing batch,
    /// the settled announcement the live region holds,
    /// and when each timer settles (tick-clock secs).
    announced_up_to: u64,
    pending_announcement: Vec<String>,
    announcement: String,
    announce_due: Option<f64>,
    /// Up/Down recall awaiting the shell's redraw: the
    /// caret line before the key and when it was pressed.
    pending_recall: Option<(f64, CaretLine)>,
    recall_due: Option<f64>,
    /// This write outage already notified (v1
    /// `writeNotice.ts`): typing into a dead
    /// connection fails on every keystroke, so only
    /// the first failure names itself; a successful
    /// write (or the connection listing live again)
    /// re-arms it for the next outage.
    write_notified: bool,
}

/// The logical line the caret sits in (v1 `CaretLine`):
/// soft-wrapped rows joined, `offset` characters before
/// the caret, prompt included.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CaretLine {
    /// Readable line text, trailing space trimmed.
    pub text: String,
    /// Characters before the caret in `text`'s line.
    pub offset: usize,
}

/// The frame paint keeps during a synchronized
/// hold, with when the hold began (v1's 1s guard).
#[derive(Debug, Clone)]
struct HeldFrame {
    rows: Vec<PaintRow>,
    cursor: Option<(usize, usize, CursorShape)>,
    since: std::time::Instant,
}

/// JS `\s` / `String.trim` whitespace: White_Space plus
/// line terminators and U+FEFF, but not U+0085 (NEL),
/// which Rust's `char::is_whitespace` would trim.
fn js_space(ch: char) -> bool {
    matches!(
        ch,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// What the live region says for a batch of new lines
/// (v1 `announcementText`): the last three, capped at
/// 600 UTF-16 units from the tail. A cut through a
/// surrogate pair drops the split character where JS
/// would keep a lone surrogate.
fn announcement_text(texts: &[String]) -> String {
    let tail = texts[texts.len().saturating_sub(3)..].join("\n");
    if tail.encode_utf16().count() <= 600 {
        return tail;
    }
    let mut units = 0_usize;
    let mut start = tail.len();
    for (at, ch) in tail.char_indices().rev() {
        units += ch.len_utf16();
        if units > 600 {
            break;
        }
        start = at;
    }
    tail[start..].to_owned()
}

/// JS regex `.`: anything but a line terminator.
fn js_line_terminator(ch: char) -> bool {
    matches!(ch, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// Friendly shell name when `raw` is just a shell
/// executable's path (v1 `shellExecutableLabel`, title.ts:
/// `Administrator: ` prefix and quotes allowed, Windows
/// consoles announce `C:\\WINDOWS\\system32\\cmd.exe`).
/// Ports the v1 regex
/// `^(?:[A-Za-z]:)?(?:.*[\\/])?([^\\/\s]+)\.exe(?:\s.*)?$`
/// with its backtracking order: drive first, then the
/// last slash, then the longest name before `.exe`
/// (`a.exe.exe` is the program `a.exe`, `CC:cmd.exe`
/// keeps its colon, a suffix must start with space).
fn shell_executable_label(raw: &str) -> Option<String> {
    let mut title = raw.trim_matches(js_space);
    if title
        .get(..14)
        .is_some_and(|head| head.eq_ignore_ascii_case("administrator:"))
    {
        title = title[14..].trim_start_matches(js_space);
    }
    if title.len() >= 2
        && title.starts_with('"')
        && title.ends_with('"')
        && !title[1..title.len() - 1].chars().any(js_line_terminator)
    {
        title = &title[1..title.len() - 1];
    }
    let bytes = title.as_bytes();
    let drives: &[usize] = if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
    {
        &[2, 0]
    } else {
        &[0]
    };
    for &drive_end in drives {
        let mut starts: Vec<usize> = title[drive_end..]
            .char_indices()
            .filter(|(_, ch)| matches!(ch, '/' | '\\'))
            .map(|(at, ch)| drive_end + at + ch.len_utf8())
            .filter(|&start| !title[drive_end..start - 1].chars().any(js_line_terminator))
            .collect();
        starts.reverse();
        starts.push(drive_end);
        for start in starts {
            let mut exes: Vec<usize> = title[start..]
                .char_indices()
                .map(|(at, _)| start + at)
                .filter(|&at| {
                    title
                        .get(at..at + 4)
                        .is_some_and(|tail| tail.eq_ignore_ascii_case(".exe"))
                })
                .collect();
            exes.reverse();
            for exe in exes {
                let name = &title[start..exe];
                if name.is_empty()
                    || name
                        .chars()
                        .any(|ch| matches!(ch, '/' | '\\') || js_space(ch))
                {
                    continue;
                }
                let after = &title[exe + 4..];
                let mut chars = after.chars();
                let suffix_ok = match chars.next() {
                    None => true,
                    Some(first) => js_space(first) && !chars.any(js_line_terminator),
                };
                if !suffix_ok {
                    continue;
                }
                return Some(
                    match name.to_lowercase().as_str() {
                        "cmd" => "cmd",
                        "powershell" | "pwsh" => "PowerShell",
                        "wsl" => "WSL",
                        "bash" => "bash",
                        _ => name,
                    }
                    .to_owned(),
                );
            }
        }
    }
    None
}

/// Tab title as v1 `shortTitle` (Terminal.tsx) paints an
/// OSC title: shell executable paths become the shell's
/// name, `user@host:path` keeps only the path, and either
/// way only the last `/` segment stands, cut at 32 UTF-16
/// units with an ellipsis (`~/projects/koko` is `koko`).
fn short_title(raw: &str) -> String {
    let title = raw.trim_matches(js_space);
    if title.is_empty() {
        return String::new();
    }
    if let Some(shell) = shell_executable_label(title) {
        return shell;
    }
    let path = title
        .split_once('@')
        .filter(|(user, _)| !user.is_empty() && !user.chars().any(js_space))
        .and_then(|(_, rest)| rest.split_once(':'))
        .filter(|(host, path)| {
            !host.is_empty() && !path.is_empty() && !path.chars().any(js_line_terminator)
        })
        .map_or(title, |(_, path)| path);
    let segment = path
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or_default();
    let name = if segment.is_empty() { path } else { segment };
    let units: Vec<u16> = name.encode_utf16().collect();
    if units.len() > 32 {
        format!("{}…", String::from_utf16_lossy(&units[..31]))
    } else {
        name.to_owned()
    }
}

/// What a notice calls the terminal (v1
/// `terminalTabLabel` without a machine name, title.ts):
/// the daemon title trimmed, shell executables shortened,
/// empty reading `Terminal`. The OSC tab title and the
/// cwd never name a notice in v1.
fn terminal_tab_label(raw: &str) -> String {
    let title = raw.trim_matches(js_space);
    if let Some(shell) = shell_executable_label(title) {
        return shell;
    }
    if title.is_empty() {
        "Terminal".to_owned()
    } else {
        title.to_owned()
    }
}

fn sel_row(row: &GridRow) -> SelRow {
    SelRow {
        id: row.id,
        cells: row.cells.iter().map(|cell| cell.text.clone()).collect(),
        tails: row.cells.iter().map(|cell| cell.width == 0).collect(),
        wrapped: row.wrapped,
    }
}

/// v1 `selectionColumns` over indexed endpoints.
fn selection_columns(
    selection: Option<Selection>,
    line: usize,
    cols: usize,
) -> Option<(usize, usize)> {
    let selection = selection?;
    let (anchor, head) = (selection.anchor, selection.head);
    let forward =
        anchor.line < head.line || (anchor.line == head.line && anchor.column <= head.column);
    let (first, last) = if forward {
        (anchor, head)
    } else {
        (head, anchor)
    };
    let line = line as u64;
    if line < first.line || line > last.line {
        return None;
    }
    Some((
        if line == first.line { first.column } else { 0 },
        if line == last.line { last.column } else { cols },
    ))
}

/// Characters of one row in `[from, to)`, trailing
/// never-written cells trimmed (v1 `rowText`).
fn row_text(row: &SelRow, from: usize, to: usize) -> String {
    let mut end = to.min(row.cells.len());
    while end > from
        && row.cells[end - 1].is_empty()
        && !row.tails.get(end - 1).copied().unwrap_or(false)
    {
        end -= 1;
    }
    row.cells[from.min(end)..end].concat()
}

/// A wide glyph belongs to both its cells (v1 `leadCell`):
/// a selection starting on the trailing cell backs up.
fn lead_cell(row: &SelRow, column: usize) -> usize {
    if column > 0 && row.tails.get(column).copied().unwrap_or(false) {
        column - 1
    } else {
        column
    }
}

/// Double click (v1 `wordRange`): the run of
/// non-separator characters under the cell; a separator
/// selects itself alone.
fn word_range(rows: &[SelRow], index: usize, column: usize, cols: usize) -> Option<Selection> {
    let line = rows.get(index)?;
    let at = lead_cell(line, column.min(cols.saturating_sub(1)));
    let char_at = |i: usize| line.cells.get(i).map_or("", String::as_str);
    // v1 reads cells through `cellText` and tests
    // `WORD_SEPARATORS.includes(char)`: a never-written
    // cell reads as a space and a wide glyph's second
    // half as '', and both stop the word (every string
    // includes ''), the second half joining only via
    // the tail loop below.
    let is_separator = |i: usize| {
        let text = char_at(i);
        text.is_empty() || WORD_SEPARATORS.contains(text)
    };
    if is_separator(at) {
        return Some(Selection {
            anchor: CellPoint {
                line: line.id,
                column: at,
            },
            head: CellPoint {
                line: line.id,
                column: at + 1,
            },
        });
    }
    let mut start = at;
    let mut end = at;
    while start > 0 && !is_separator(start - 1) {
        start -= 1;
    }
    while end + 1 < cols && !is_separator(end + 1) {
        end += 1;
    }
    // A wide glyph's second cell is part of the word.
    while end + 1 < cols && line.tails.get(end + 1).copied().unwrap_or(false) {
        end += 1;
    }
    Some(Selection {
        anchor: CellPoint {
            line: line.id,
            column: lead_cell(line, start),
        },
        head: CellPoint {
            line: line.id,
            column: end + 1,
        },
    })
}

/// Triple click (v1 `lineRange`): the whole logical line,
/// across soft wraps.
fn line_range(rows: &[SelRow], index: usize, cols: usize) -> Option<Selection> {
    rows.get(index)?;
    let mut first = index;
    let mut last = index;
    while first > 0 && rows[first].wrapped {
        first -= 1;
    }
    while last + 1 < rows.len() && rows[last + 1].wrapped {
        last += 1;
    }
    Some(Selection {
        anchor: CellPoint {
            line: rows[first].id,
            column: 0,
        },
        head: CellPoint {
            line: rows[last].id,
            column: cols,
        },
    })
}

/// Screen row a mouse report names for a paint row
/// (v1 `reportMouse`: `min(model.rows - 1, ...)` and
/// `terminalWheelCell(..., model.rows)`): history rows
/// above the screen clamp to its top, and the bottom
/// clamp is the session's fitted rows, not the create
/// height — a tall pane reports rows past 24, a short
/// one never reports past its last row.
#[must_use]
pub fn mouse_screen_row(paint_row: usize, history_offset: usize, grid_rows: usize) -> usize {
    paint_row
        .saturating_sub(history_offset)
        .min(grid_rows.saturating_sub(1))
}

/// v1 `Utf8ToUtf32` (xterm.js's decoder): invalid
/// sequences, overlong forms, surrogates and U+FEFF
/// are dropped, never replaced with U+FFFD, and a
/// sequence split across chunks waits in `interim`.
/// The rewinds are v1's: a starter whose continuation
/// never comes drops alone and the next byte is
/// re-read as its own start.
#[derive(Debug, Clone, Default)]
struct Utf8Decoder {
    interim: [u8; 3],
}

impl Utf8Decoder {
    fn decode(&mut self, input: &[u8]) -> String {
        if input.is_empty() {
            return String::new();
        }
        // Only a complete chunk can bypass the stateful
        // decoder; U+FEFF drops even inside a valid one.
        if self.interim[0] == 0
            && let Ok(valid) = std::str::from_utf8(input)
        {
            return if valid.contains('\u{feff}') {
                valid.replace('\u{feff}', "")
            } else {
                valid.to_owned()
            };
        }
        let mut out = String::new();
        let push = |out: &mut String, cp: u32| {
            if let Some(ch) = char::from_u32(cp) {
                out.push(ch);
            }
        };
        let mut start = 0;
        if self.interim[0] != 0 {
            let first = self.interim[0];
            let mut cp = u32::from(
                first
                    & if first & 0xe0 == 0xc0 {
                        0x1f
                    } else if first & 0xf0 == 0xe0 {
                        0x0f
                    } else {
                        0x07
                    },
            );
            let mut pos = 0;
            loop {
                pos += 1;
                let tmp = self.interim.get(pos).copied().unwrap_or(0) & 0x3f;
                if tmp == 0 || pos >= 4 {
                    break;
                }
                cp = (cp << 6) | u32::from(tmp);
            }
            let kind: usize = if first & 0xe0 == 0xc0 {
                2
            } else if first & 0xf0 == 0xe0 {
                3
            } else {
                4
            };
            let missing = kind.saturating_sub(pos);
            let mut discard = false;
            while start < missing {
                if start >= input.len() {
                    // Consumed bytes stay in `interim` for
                    // the next chunk, as in v1.
                    return out;
                }
                let tmp = input[start];
                start += 1;
                if tmp & 0xc0 != 0x80 {
                    start -= 1;
                    discard = true;
                    break;
                }
                if pos < self.interim.len() {
                    self.interim[pos] = tmp;
                }
                pos += 1;
                cp = (cp << 6) | u32::from(tmp & 0x3f);
            }
            if !discard {
                match kind {
                    2 if cp < 0x80 => start = start.saturating_sub(1),
                    3 if cp < 0x0800 || (0xd800..=0xdfff).contains(&cp) || cp == 0xfeff => {}
                    4 if !(0x1_0000..=0x10_ffff).contains(&cp) => {}
                    _ => push(&mut out, cp),
                }
            }
            self.interim = [0; 3];
        }
        let mut i = start;
        while i < input.len() {
            let byte1 = input[i];
            i += 1;
            if byte1 < 0x80 {
                push(&mut out, u32::from(byte1));
            } else if byte1 & 0xe0 == 0xc0 {
                if i >= input.len() {
                    self.interim[0] = byte1;
                    return out;
                }
                let byte2 = input[i];
                i += 1;
                if byte2 & 0xc0 != 0x80 {
                    i -= 1;
                    continue;
                }
                let cp = (u32::from(byte1 & 0x1f) << 6) | u32::from(byte2 & 0x3f);
                if cp < 0x80 {
                    i -= 1;
                    continue;
                }
                push(&mut out, cp);
            } else if byte1 & 0xf0 == 0xe0 {
                if i >= input.len() {
                    self.interim[0] = byte1;
                    return out;
                }
                let byte2 = input[i];
                i += 1;
                if byte2 & 0xc0 != 0x80 {
                    i -= 1;
                    continue;
                }
                if i >= input.len() {
                    self.interim[0] = byte1;
                    self.interim[1] = byte2;
                    return out;
                }
                let byte3 = input[i];
                i += 1;
                if byte3 & 0xc0 != 0x80 {
                    i -= 1;
                    continue;
                }
                let cp = (u32::from(byte1 & 0x0f) << 12)
                    | (u32::from(byte2 & 0x3f) << 6)
                    | u32::from(byte3 & 0x3f);
                if cp < 0x0800 || (0xd800..=0xdfff).contains(&cp) || cp == 0xfeff {
                    continue;
                }
                push(&mut out, cp);
            } else if byte1 & 0xf8 == 0xf0 {
                if i >= input.len() {
                    self.interim[0] = byte1;
                    return out;
                }
                let byte2 = input[i];
                i += 1;
                if byte2 & 0xc0 != 0x80 {
                    i -= 1;
                    continue;
                }
                if i >= input.len() {
                    self.interim[0] = byte1;
                    self.interim[1] = byte2;
                    return out;
                }
                let byte3 = input[i];
                i += 1;
                if byte3 & 0xc0 != 0x80 {
                    i -= 1;
                    continue;
                }
                if i >= input.len() {
                    self.interim[0] = byte1;
                    self.interim[1] = byte2;
                    self.interim[2] = byte3;
                    return out;
                }
                let byte4 = input[i];
                i += 1;
                if byte4 & 0xc0 != 0x80 {
                    i -= 1;
                    continue;
                }
                let cp = (u32::from(byte1 & 0x07) << 18)
                    | (u32::from(byte2 & 0x3f) << 12)
                    | (u32::from(byte3 & 0x3f) << 6)
                    | u32::from(byte4 & 0x3f);
                if !(0x1_0000..=0x10_ffff).contains(&cp) {
                    continue;
                }
                push(&mut out, cp);
            }
            // Any other byte is illegal and skipped.
        }
        out
    }
}

impl Session {
    /// A standalone session for an embedded terminal
    /// (the account sheet's login terminal, v1
    /// `TerminalScreen`): same grid/paint/keys as a pane
    /// session, owned by the sheet instead of the dock.
    pub fn embedded(info: Info) -> Self {
        Self::new(info)
    }

    /// Folds PTY bytes; returns reply bytes to write back
    /// (DA/DSR/focus answers ride the input stream).
    /// Replayed scrollback answers no queries (v1
    /// `write(text, replay)`).
    pub fn feed(&mut self, bytes: &[u8], feed: Feed) -> Vec<u8> {
        self.focused = true;
        self.replaying = feed == Feed::Replay;
        self.push_bytes(bytes);
        self.replaying = false;
        std::mem::take(&mut self.pending_reply)
    }

    /// The process exited (v1 `terminal.exited`).
    pub fn exited(&mut self, exit_code: Option<i32>) {
        if self.info.alive {
            self.info.alive = false;
            self.info.exit_code = exit_code;
            self.exit_line(exit_code);
        }
    }

    /// Fresh screen for a subscribe replay (v1
    /// `model.write('\x1bc')` before `attach` on lag /
    /// reconnect; a first attach starts from a fresh
    /// model): RIS clears grid and modes (title stands,
    /// as v1), and the selection/find the replay would
    /// orphan go
    /// with it, so replayed scrollback never doubles
    /// what the pane already painted.
    pub fn reset_for_replay(&mut self) {
        // The decoder is the session's, not the screen's:
        // v1 writes RIS straight to the model, so a split
        // sequence in its interim survives the reset and
        // meets the replay's first bytes.
        self.pending_escape.clear();
        self.pending_reply.clear();
        self.held_frame = None;
        self.selection = None;
        self.selecting = false;
        self.find_match = None;
        self.push_text("\u{1b}c");
    }

    /// Resize the grid to the embedded box.
    pub fn resize(&mut self, cols: u16, rows: u16) {
        self.resize_grid(cols, rows);
        self.info.cols = cols;
        self.info.rows = rows;
    }

    /// Key bytes for this session's cursor mode.
    pub fn key_bytes(&self, event: &rune::KeyEvent) -> Option<Vec<u8>> {
        let cursor = if self.application_cursor {
            CursorKeys::Application
        } else {
            CursorKeys::Normal
        };
        key_bytes(event, cursor)
    }

    fn new(info: Info) -> Self {
        let grid = Grid::new(info.cols, info.rows);
        // Announcer watermark starts at zero: the screen
        // is blank and nothing has completed yet, so the
        // first lines to complete announce even though
        // they land in screen rows minted at creation.
        // Replayed scrollback advances the watermark
        // without announcing (see `note_output`), which
        // is what keeps old output silent on attach.
        let announced_up_to = 0;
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
            tab_title: None,
            grid,
            decoder: Utf8Decoder::default(),
            pending_escape: String::new(),
            pending_reply: Vec::new(),
            focused: false,
            replaying: false,
            selection: None,
            selecting: false,
            find_match: None,
            pressed_button: None,
            held_frame: None,
            cli: None,
            blink_on: true,
            blink_at: 0.0,
            tick_now: 0.0,
            announced_up_to,
            pending_announcement: Vec::new(),
            announcement: String::new(),
            announce_due: None,
            pending_recall: None,
            recall_due: None,
            write_notified: false,
        }
    }

    /// Tab label at `index` (v1 TerminalPane `label`):
    /// the shortened OSC title when one stands; else a
    /// daemon title that is just a shell name reads as
    /// the cwd's last segment, a shell executable path
    /// as its friendly name, any other daemon title as
    /// it stands, and an empty one as the cwd's last
    /// segment on the first tab (`Terminal` when the
    /// cwd has none), the second tab onward numbered
    /// `Terminal {n}`.
    fn label_at(&self, index: usize) -> String {
        if let Some(title) = &self.tab_title {
            return title.clone();
        }
        let title = &self.info.title;
        if matches!(title.as_str(), "zsh" | "bash" | "sh" | "fish")
            || (title.is_empty() && index == 0)
        {
            return self
                .info
                .cwd
                .split('/')
                .rfind(|segment| !segment.is_empty())
                .unwrap_or("Terminal")
                .to_owned();
        }
        if let Some(shell) = shell_executable_label(title) {
            return shell;
        }
        if title.is_empty() {
            format!("Terminal {}", index + 1)
        } else {
            title.clone()
        }
    }

    /// What a notice calls this terminal (v1 notify
    /// `nameOf`): an agent-CLI tab keeps its daemon
    /// title, a shell reads through `terminalTabLabel`.
    /// Rune sessions carry no machine name, so the
    /// `shell · machine` form cannot paint yet.
    fn notice_name(&self) -> String {
        if self.cli.is_some() {
            if self.info.title.is_empty() {
                "Terminal".to_owned()
            } else {
                self.info.title.clone()
            }
        } else {
            terminal_tab_label(&self.info.title)
        }
    }

    /// Record a program-set title (v1 model `title` +
    /// `titleChanged`): the raw form stands for the
    /// push/pop stack, the tab keeps the last shortened
    /// form that had text.
    fn set_title(&mut self, title: String) {
        let short = short_title(&title);
        if !short.is_empty() {
            self.tab_title = Some(short);
        }
        self.title_override = Some(title);
    }

    /// Folds raw PTY bytes into lines through the v1
    /// decoder: split sequences wait, invalid bytes
    /// drop instead of painting U+FFFD.
    fn push_bytes(&mut self, bytes: &[u8]) {
        let text = self.decoder.decode(bytes);
        // Synchronized output (v1 `changed`): a chunk
        // that ends with the hold on keeps painting
        // the frame from before it; the chunk that
        // ends it paints whole.
        // Capturing the held frame materializes every paint
        // row; only a chunk that can open the hold (DECSET
        // 2026, possibly split across the chunk boundary
        // into `pending_escape`) needs the frame from
        // before it. Other chunks paint straight through.
        let may_hold = text.contains("?2026") || self.pending_escape.contains("?2026");
        let before = (self.held_frame.is_none() && may_hold).then(|| HeldFrame {
            rows: self.paint_rows(),
            cursor: self.cursor_paint(self.focused, false),
            since: std::time::Instant::now(),
        });
        self.push_text(&text);
        if self.grid.synchronized {
            if self.held_frame.is_none() {
                self.held_frame = before;
            }
        } else {
            self.held_frame = None;
        }
        self.note_output();
    }

    /// Syncs the legacy lines/partial view from the grid:
    /// screen above cursor are completed lines, cursor row
    /// is the partial. History is not copied in: the view
    /// only seeds paint/selection before any output lands
    /// (seeded scenes), and rebuilding 24k history strings
    /// per output chunk was the scrollback cap's real tax.
    fn sync_lines(&mut self) {
        let mut lines: Vec<Line> = Vec::new();
        let screen = &self.grid.buf().screen;
        lines.extend(screen[..self.grid.y].iter().map(|row| Line {
            text: row.text(),
            exit_code: row.exit_code,
            wrapped: row.wrapped,
        }));
        let cursor = &screen[self.grid.y];
        self.partial = cursor.text();
        self.partial_exit_code = cursor.exit_code;
        self.partial_wrapped = cursor.wrapped;
        self.lines = lines;
    }

    /// Paint rows: history + screen from the grid, or the
    /// seeded lines when no output ever landed (seeded
    /// scenes paint exactly as before).
    pub fn paint_rows(&self) -> Vec<PaintRow> {
        if let Some(held) = &self.held_frame {
            return held.rows.clone();
        }
        if self.seeded() {
            let mut rows: Vec<PaintRow> = self
                .lines
                .iter()
                .map(|line| PaintRow {
                    runs: vec![PaintRun {
                        text: line.text.clone(),
                        pen: Pen::default(),
                        columns: line.text.chars().count(),
                    }],
                    exit_code: line.exit_code,
                })
                .collect();
            if !self.partial.is_empty() {
                rows.push(PaintRow {
                    runs: vec![PaintRun {
                        text: self.partial.clone(),
                        pen: Pen::default(),
                        columns: self.partial.chars().count(),
                    }],
                    exit_code: self.partial_exit_code,
                });
            }
            return rows;
        }
        self.grid.paint_rows()
    }

    /// Paint-row count without materializing rows (wheel /
    /// find / latest callers only need the length; at 24k
    /// history rows `paint_rows().len()` rebuilt the lot).
    pub fn paint_row_count(&self) -> usize {
        if let Some(held) = &self.held_frame {
            return held.rows.len();
        }
        if self.seeded() {
            return self.lines.len() + usize::from(!self.partial.is_empty());
        }
        self.grid.paint_row_count()
    }

    /// Paint rows in `range` only (the pane's window over a
    /// long scrollback); out-of-range ends clamp.
    pub fn paint_window(&self, range: std::ops::Range<usize>) -> Vec<PaintRow> {
        if let Some(held) = &self.held_frame {
            let start = range.start.min(held.rows.len());
            let end = range.end.clamp(start, held.rows.len());
            return held.rows[start..end].to_vec();
        }
        if self.seeded() {
            let mut rows = self.paint_rows();
            let start = range.start.min(rows.len());
            let end = range.end.clamp(start, rows.len());
            return rows.drain(start..end).collect();
        }
        self.grid.paint_rows_range(range)
    }

    /// One cell as readable text (v1 `readableCell`):
    /// unwritten and concealed (SGR 8) cells are spaces,
    /// never their characters.
    fn readable_cell(cell: &Cell) -> &str {
        if cell.pen.hidden || cell.text.is_empty() {
            " "
        } else {
            &cell.text
        }
    }

    /// One grid row as readable text, trailing space
    /// trimmed (v1 `terminalLineText`, JS `\s+$`).
    fn readable_text(row: &GridRow) -> String {
        let mut text = String::new();
        for cell in &row.cells {
            text.push_str(Self::readable_cell(cell));
        }
        text.trim_end_matches(js_space).to_owned()
    }

    /// Row `index` of v1 `lines()`: history + screen, or
    /// the alternate screen alone.
    fn v1_line(&self, index: usize) -> Option<&GridRow> {
        if self.grid.alternate {
            self.grid.buf().screen.get(index)
        } else if index < self.grid.history.len() {
            self.grid.history.get(index)
        } else {
            self.grid.buf().screen.get(index - self.grid.history.len())
        }
    }

    /// The visible rows in paint `range` as readable
    /// lines for the screen-reader mirror (v1
    /// `visibleTerminalLines` over the mounted window):
    /// trailing blank rows dropped, a finished command's
    /// row names its exit code. Concealed cells read
    /// blank, as everywhere here.
    pub fn readable_lines(&self, range: std::ops::Range<usize>) -> Vec<(u64, String)> {
        let mut rows: Vec<(u64, String)> = Vec::new();
        if self.seeded() {
            let mut texts: Vec<(u64, String, Option<ExitCode>)> = self
                .lines
                .iter()
                .enumerate()
                .map(|(i, line)| ((1_u64 << 62) | i as u64, line.text.clone(), line.exit_code))
                .collect();
            if !self.partial.is_empty() {
                let i = texts.len();
                texts.push((
                    (1_u64 << 62) | i as u64,
                    self.partial.clone(),
                    self.partial_exit_code,
                ));
            }
            let start = range.start.min(texts.len());
            let end = range.end.clamp(start, texts.len());
            rows = texts[start..end]
                .iter()
                .map(|(id, text, exit)| {
                    let suffix =
                        exit.map_or_else(String::new, |code| format!(" (exit code {code})"));
                    (*id, format!("{}{suffix}", text.trim_end_matches(js_space)))
                })
                .collect();
        } else {
            let history_len = if self.grid.alternate {
                0
            } else {
                self.grid.history.len()
            };
            let total = self.paint_row_count();
            let start = range.start.min(total);
            let end = range.end.clamp(start, total);
            for at in start..end {
                let row = if at < history_len {
                    &self.grid.history[at]
                } else {
                    &self.grid.buf().screen[at - history_len]
                };
                let suffix = row
                    .exit_code
                    .map_or_else(String::new, |code| format!(" (exit code {code})"));
                rows.push((row.id, format!("{}{suffix}", Self::readable_text(row))));
            }
        }
        while rows.last().is_some_and(|(_, text)| text.is_empty()) {
            rows.pop();
        }
        rows
    }

    /// The caret's logical line (v1 `caretLine` over
    /// `lines()`, alternate/mouse-tracking index as v1
    /// passes it): wrapped rows joined, offset in
    /// characters. Exposed on the screen for reading on
    /// demand; never announced by itself.
    pub fn caret_line(&self) -> CaretLine {
        if self.seeded() {
            let text = if self.partial.is_empty() {
                self.lines.last().map_or("", |line| line.text.as_str())
            } else {
                &self.partial
            };
            let text = text.trim_end_matches(js_space).to_owned();
            return CaretLine {
                offset: text.chars().count(),
                text,
            };
        }
        let count = if self.grid.alternate {
            self.grid.buf().screen.len()
        } else {
            self.grid.history.len() + self.grid.buf().screen.len()
        };
        if count == 0 {
            return CaretLine::default();
        }
        let cursor = if self.grid.alternate || self.grid.mouse_tracking != 0 {
            self.grid.y
        } else {
            self.grid.history.len() + self.grid.y
        };
        let row = cursor.min(count - 1);
        let mut start = row;
        while start > 0 && self.v1_line(start).is_some_and(|line| line.wrapped) {
            start -= 1;
        }
        let mut end = row;
        while end + 1 < count && self.v1_line(end + 1).is_some_and(|line| line.wrapped) {
            end += 1;
        }
        let mut text = String::new();
        let mut offset = 0_usize;
        for index in start..=end {
            let Some(line) = self.v1_line(index) else {
                continue;
            };
            // A wrapped row is full width: its trailing
            // blanks are part of the line.
            let width = line
                .cells
                .len()
                .max(if index == row { self.grid.x } else { 0 });
            for column in 0..width {
                let cell = line.cells.get(column).map_or(" ", Self::readable_cell);
                text.push_str(cell);
                if index < row || (index == row && column < self.grid.x) {
                    offset += cell.chars().count();
                }
            }
        }
        CaretLine {
            text: text.trim_end_matches(js_space).to_owned(),
            offset,
        }
    }

    /// The settled announcement the live region holds
    /// (v1 `terminal-announcer`).
    pub fn announcement(&self) -> &str {
        &self.announcement
    }

    /// Output landed: newly completed lines queue for
    /// the announcer (v1 `newCompletedLines` effect),
    /// watermarked by line id so scrolling, resizing or
    /// re-rendering never re-announces, and a pending
    /// recall checks whether the shell redrew its line.
    fn note_output(&mut self) {
        if self.seeded() {
            return;
        }
        let cursor_line = if self.grid.alternate || self.grid.mouse_tracking != 0 {
            self.grid.y
        } else {
            self.grid.history.len() + self.grid.y
        };
        let mut queued = false;
        for index in 0..cursor_line {
            let Some(row) = self.v1_line(index) else {
                break;
            };
            if row.id <= self.announced_up_to {
                continue;
            }
            let id = row.id;
            let text = Self::readable_text(row);
            self.announced_up_to = self.announced_up_to.max(id);
            // Replayed scrollback only advances the
            // watermark: old output never announces on
            // attach, live lines after it still do.
            if !self.replaying && !text.trim_matches(js_space).is_empty() {
                self.pending_announcement.push(text);
                queued = true;
            }
        }
        if queued {
            // Bulk output announces its tail once, 600 ms
            // after the last batch (v1 coalescing timer).
            self.announce_due = Some(self.tick_now + 0.6);
        }
        if let Some((at, before)) = self.pending_recall.clone() {
            if self.tick_now - at > 1.5 {
                // A recall the shell never answered expires.
                self.pending_recall = None;
                self.recall_due = None;
            } else if self.caret_line() != before {
                // The redraw can arrive in pieces; announce
                // the settled line once, 120 ms on.
                self.recall_due = Some(self.tick_now + 0.12);
            }
        }
    }

    /// Settle due announcer timers; true when the live
    /// region's text changed.
    fn tick_announcements(&mut self, now: f64) -> bool {
        let mut changed = false;
        if self.announce_due.is_some_and(|due| now >= due) {
            self.announce_due = None;
            self.announcement = announcement_text(&self.pending_announcement);
            self.pending_announcement.clear();
            changed = true;
        }
        if self.recall_due.is_some_and(|due| now >= due) {
            self.recall_due = None;
            self.pending_recall = None;
            let text = self.caret_line().text;
            if !text.is_empty() {
                self.announcement = text;
                changed = true;
            }
        }
        changed
    }

    /// The pane (re)mounted on this session (v1 tab
    /// switch): the watermark starts past the lines
    /// already completed, nothing pending announces.
    /// Blank rows below the cursor keep their ids out
    /// of the watermark, so lines that complete in
    /// them after the remount still announce.
    fn reset_announcer(&mut self) {
        let cursor_line = if self.grid.alternate || self.grid.mouse_tracking != 0 {
            self.grid.y
        } else {
            self.grid.history.len() + self.grid.y
        };
        self.announced_up_to = (0..cursor_line)
            .filter_map(|index| self.v1_line(index))
            .map(|row| row.id)
            .max()
            .unwrap_or(0);
        self.pending_announcement.clear();
        self.announcement.clear();
        self.announce_due = None;
        self.pending_recall = None;
        self.recall_due = None;
    }

    /// Plain Up/Down at a shell prompt: remember the
    /// line before the keypress so the redrawn recall
    /// announces once (v1 `pendingRecall`).
    fn note_recall_key(&mut self) {
        self.pending_recall = Some((self.tick_now, self.caret_line()));
        self.recall_due = None;
    }

    /// Seeded scene (no output ever landed): paint reads
    /// the seeded lines, not the blank grid.
    fn seeded(&self) -> bool {
        self.grid.history.is_empty()
            && self.grid.buf().screen.iter().all(GridRow::is_blank)
            && !self.lines.is_empty()
    }

    /// Whether the cursor blinks now (v1 `blink`):
    /// DECSCUSR blink, else the pane option, only
    /// while focused, shown and motion is allowed
    /// (v1 `!REDUCED_MOTION`; the caller reads the
    /// host signal from Rune's `Cx` in the view).
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameters; an enum would only rename them"
    )]
    pub fn cursor_blinking(&self, focused: bool, reduced_motion: bool) -> bool {
        self.grid.cursor_blink.unwrap_or(self.grid.blink_option)
            && focused
            && !reduced_motion
            && self.grid.cursor_visible
            && self.info.alive
    }

    /// One blink tick (v1 600 ms interval): toggles
    /// while blinking and the window shows; solid
    /// again the moment blinking stops. True when
    /// paint changed.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameters; an enum would only rename them"
    )]
    pub fn tick_blink(
        &mut self,
        now: f64,
        focused: bool,
        window_visible: bool,
        reduced_motion: bool,
    ) -> bool {
        self.tick_now = now;
        // The announcer timers ride the same tick.
        let announced = self.tick_announcements(now);
        if !self.cursor_blinking(focused, reduced_motion) {
            let changed = !self.blink_on;
            self.blink_on = true;
            self.blink_at = now;
            return changed || announced;
        }
        if window_visible && now - self.blink_at >= 0.6 {
            self.blink_on = !self.blink_on;
            self.blink_at = now;
            return true;
        }
        announced
    }

    /// Typing restarts the cursor solid (v1
    /// `setRestart` on a key that sends bytes), from
    /// the last tick's clock.
    pub fn restart_blink(&mut self) {
        self.blink_on = true;
        self.blink_at = self.tick_now;
    }

    /// Screen took focus (v1 onFocus):
    /// `cursorInitialized` sets, blink restarts solid.
    pub fn note_focus(&mut self) {
        self.focused = true;
        self.grid.cursor_initialized = true;
        self.restart_blink();
    }

    /// Screen lost focus (v1 onBlur): the outline
    /// paints steady.
    pub fn note_blur(&mut self) {
        self.focused = false;
        self.restart_blink();
    }

    /// Cursor paint position (row index into
    /// paint_rows, column, shape), when v1 would
    /// draw it: initialized, shown, alive, and not
    /// in a blink-off phase; unfocused it is the
    /// inactive outline, never blinking.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn cursor_paint(
        &self,
        focused: bool,
        reduced_motion: bool,
    ) -> Option<(usize, usize, CursorShape)> {
        if let Some(held) = &self.held_frame {
            return held.cursor;
        }
        if !self.grid.cursor_visible
            || !self.grid.cursor_initialized
            || !self.info.alive
            || self.info.id.is_empty()
            || (focused && !reduced_motion && !self.blink_on)
        {
            return None;
        }
        let seeded = self.grid.history.is_empty()
            && self.grid.buf().screen.iter().all(GridRow::is_blank)
            && !self.lines.is_empty();
        if seeded {
            return None;
        }
        let base = if self.grid.alternate {
            0
        } else {
            self.grid.history.len()
        };
        Some((
            base + self.grid.y,
            self.grid.x.min(self.grid.cols - 1),
            if focused {
                self.grid.cursor_shape
            } else {
                CursorShape::Outline
            },
        ))
    }

    /// Cursor colour override (v1 `cursorOverride`
    /// from OSC 12, else the theme palette cursor);
    /// `None` paints the fixed palette colour.
    pub fn cursor_color(&self) -> Option<(u8, u8, u8)> {
        self.grid.cursor_override.or(self.grid.theme_cursor)
    }

    /// Glyph under a block cursor (v1 paints it in
    /// the surface colour over the block); blank
    /// cells paint a space.
    pub fn cursor_char(&self) -> String {
        let row = &self.grid.buf().screen[self.grid.y];
        let col = self.grid.x.min(self.grid.cols - 1);
        match row.cells.get(col) {
            Some(cell) if !cell.text.is_empty() && cell.text != "\0" => cell.text.clone(),
            _ => " ".to_owned(),
        }
    }

    /// Resolves a pen colour through palette overrides.
    pub fn resolve_color(&self, color: TermColor) -> (u8, u8, u8) {
        self.grid.resolve(color)
    }

    /// Sets/clears the theme palette OSC 4/10/12 report
    /// (v1 `terminalColors` with the theme override).
    pub fn set_theme_palette(
        &mut self,
        ansi: Option<[(u8, u8, u8); 16]>,
        fg: Option<(u8, u8, u8)>,
        cursor: Option<(u8, u8, u8)>,
    ) {
        self.grid.theme_ansi = ansi;
        self.grid.theme_fg = fg;
        self.grid.theme_cursor = cursor;
    }

    /// Whether the alternate screen is up.
    pub fn alternate_screen(&self) -> bool {
        self.grid.alternate
    }

    /// Whether synchronized output (CSI ?2026) is held.
    #[cfg(test)]
    pub fn synchronized_output(&self) -> bool {
        self.grid.synchronized
    }

    /// Rows selection/find/paint share, paint-row order:
    /// history + screen (alternate: screen only), trailing
    /// blank screen rows trimmed exactly as `paint_rows`;
    /// seeded lines when no output ever landed.
    fn sel_rows(&self) -> Vec<SelRow> {
        let seeded = self.grid.history.is_empty()
            && self.grid.buf().screen.iter().all(GridRow::is_blank)
            && !self.lines.is_empty();
        if seeded {
            let mut rows: Vec<SelRow> = self
                .lines
                .iter()
                .enumerate()
                .map(|(i, line)| SelRow {
                    id: (1_u64 << 62) | i as u64,
                    tails: vec![false; line.text.chars().count()],
                    cells: line.text.chars().map(|c| c.to_string()).collect(),
                    wrapped: line.wrapped,
                })
                .collect();
            if !self.partial.is_empty() {
                let i = rows.len();
                rows.push(SelRow {
                    id: (1_u64 << 62) | i as u64,
                    tails: vec![false; self.partial.chars().count()],
                    cells: self.partial.chars().map(|c| c.to_string()).collect(),
                    wrapped: self.partial_wrapped,
                });
            }
            return rows;
        }
        let mut rows: Vec<SelRow> = Vec::new();
        if !self.grid.alternate {
            rows.extend(self.grid.history.iter().map(sel_row));
        }
        let screen = &self.grid.buf().screen;
        let mut last = screen.len();
        while last > 0 {
            let row = &screen[last - 1];
            if !row.is_blank() || last - 1 == self.grid.y {
                break;
            }
            last -= 1;
        }
        rows.extend(screen[..last].iter().map(sel_row));
        rows
    }

    /// Grid columns (selection clamp).
    pub fn cols(&self) -> usize {
        self.grid.cols
    }

    /// Fitted grid rows (mouse-report clamp, v1
    /// `model.rows`): the pane fit, not the create
    /// height [`ROWS`].
    pub fn rows(&self) -> usize {
        self.grid.rows
    }

    /// Paint rows above the screen (history length;
    /// alternate screen paints no history): a paint row
    /// minus this is the screen row mouse reports name,
    /// clamped at the top for history rows.
    pub fn paint_screen_offset(&self) -> usize {
        if self.grid.alternate {
            0
        } else {
            self.grid.history.len()
        }
    }

    /// Whether the program enabled mouse tracking, and
    /// which protocol (9/1000/1002/1003; 0 = off).
    pub fn mouse_tracking(&self) -> u16 {
        self.grid.mouse_tracking
    }

    /// Selection resolved to paint-row indices; `None`
    /// when either endpoint's row was evicted (v1
    /// `selectionByIndex`).
    fn indexed_selection(&self, rows: &[SelRow]) -> Option<Selection> {
        let selection = self.selection?;
        let at = |point: CellPoint| {
            rows.iter()
                .position(|row| row.id == point.line)
                .map(|line| CellPoint {
                    line: line as u64,
                    column: point.column,
                })
        };
        Some(Selection {
            anchor: at(selection.anchor)?,
            head: at(selection.head)?,
        })
    }

    /// Selected column span `[from, to)` on one paint row
    /// (v1 `selectionColumns`), for the highlight overlay.
    pub fn selection_columns(&self, row: usize) -> Option<(usize, usize)> {
        let rows = self.sel_rows();
        selection_columns(self.indexed_selection(&rows), row, self.grid.cols)
    }

    /// The selected text (v1 `selectedText`): chosen cells
    /// across rows in either drag direction, soft-wrapped
    /// rows joined without a newline, trailing never-written
    /// cells trimmed (typed spaces stay), a drag starting
    /// inside a wide glyph keeping the whole character.
    pub fn selected_text(&self) -> String {
        let rows = self.sel_rows();
        let Some(indexed) = self.indexed_selection(&rows) else {
            return String::new();
        };
        let mut result = String::new();
        let mut previous: Option<usize> = None;
        for (index, row) in rows.iter().enumerate() {
            let Some((from, to)) = selection_columns(Some(indexed), index, self.grid.cols) else {
                continue;
            };
            if previous.is_some() && !row.wrapped {
                result.push('\n');
            }
            result.push_str(&row_text(row, lead_cell(row, from), to));
            previous = Some(index);
        }
        result
    }

    /// One pointer cell event (v1 `selectCell`): begin
    /// starts a drag (double click = word, triple = whole
    /// logical line across soft wraps, shift extends the
    /// old selection's head), move extends while dragging,
    /// end finishes. `row` is a paint-row index, already
    /// clamped by the caller from drag travel.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn select_cell(
        &mut self,
        row: usize,
        column: usize,
        begin: bool,
        end: bool,
        clicks: u32,
        shift: bool,
    ) {
        let rows = self.sel_rows();
        let Some(line) = rows.get(row) else {
            return;
        };
        let cols = self.grid.cols;
        if begin {
            if clicks >= 3 {
                self.selecting = false;
                self.selection = line_range(&rows, row, cols);
                return;
            }
            if clicks == 2 {
                self.selecting = false;
                self.selection = word_range(&rows, row, column, cols);
                return;
            }
            self.selecting = true;
            let head = CellPoint {
                line: line.id,
                column,
            };
            self.selection = Some(match (shift, self.selection) {
                (true, Some(previous)) => Selection {
                    anchor: previous.anchor,
                    head,
                },
                _ => Selection { anchor: head, head },
            });
        } else if self.selecting {
            let head = CellPoint {
                line: line.id,
                column,
            };
            self.selection = self.selection.map(|previous| Selection {
                anchor: previous.anchor,
                head,
            });
        }
        if end {
            self.selecting = false;
        }
    }

    /// Select every row (v1 `allRange`, ⌘A/Ctrl+Shift+A).
    pub fn select_all(&mut self) {
        let rows = self.sel_rows();
        self.selection = match (rows.first(), rows.last()) {
            (Some(first), Some(last)) => Some(Selection {
                anchor: CellPoint {
                    line: first.id,
                    column: 0,
                },
                head: CellPoint {
                    line: last.id,
                    column: self.grid.cols,
                },
            }),
            _ => None,
        };
    }

    /// Drop the selection (typing into the shell, v1).
    pub fn clear_selection(&mut self) {
        self.selection = None;
        self.selecting = false;
    }

    /// Scrollback find (v1 `find`): case-insensitive
    /// substring over row text, wrapping; `from` is the
    /// current match (`None` = fresh query, first hit from
    /// the top going forward / from the end backwards).
    /// Stores and returns the paint-row index matched.
    pub fn find_in_scrollback(
        &mut self,
        query: &str,
        dir: FindDir,
        from: Option<usize>,
    ) -> Option<usize> {
        let backwards = dir == FindDir::Backward;
        let rows = self.sel_rows();
        let needle = query.to_lowercase();
        if needle.is_empty() || rows.is_empty() {
            self.find_match = None;
            return None;
        }
        let len = i64::try_from(rows.len()).unwrap_or(i64::MAX);
        let start: i64 = match from {
            Some(at) => i64::try_from(at).unwrap_or(0),
            None if backwards => 0,
            None => -1,
        };
        for step in 1..=len {
            let delta = if backwards { -step } else { step };
            let index = usize::try_from((start + delta).rem_euclid(len)).unwrap_or(0);
            let text: String = rows[index]
                .cells
                .iter()
                .map(|cell| if cell.is_empty() { " " } else { cell.as_str() })
                .collect();
            if text.to_lowercase().contains(&needle) {
                self.find_match = Some(index);
                return Some(index);
            }
        }
        self.find_match = None;
        None
    }

    /// Mouse report bytes when tracking is on.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    #[expect(clippy::too_many_arguments, reason = "v1 terminalMouse event fields")]
    pub fn mouse_report(
        &self,
        button: u8,
        col: usize,
        row: usize,
        pressed: bool,
        motion: bool,
        mods: u8,
        px: f32,
        py: f32,
    ) -> Option<Vec<u8>> {
        self.grid
            .mouse_report(button, col, row, pressed, motion, mods, px, py)
    }

    /// Reflows completed rows to a new width (pane resize).
    #[cfg(test)]
    fn reflow(&mut self, cols: u16) {
        let rows = u16::try_from(self.grid.rows).unwrap_or(ROWS);
        self.resize_grid(cols, rows);
    }

    /// Resizes the grid (pane size / daemon size).
    fn resize_grid(&mut self, cols: u16, rows: u16) {
        self.grid.resize(cols, rows);
        if !self.info.id.is_empty() {
            self.sync_lines();
        }
    }

    /// Writes the process-exit line into the grid (v1
    /// `terminal.exited` handler, verbatim bytes: CRLF,
    /// dim `[process exited with N]`, reset, CRLF).
    fn exit_line(&mut self, code: Option<i32>) {
        let text = match code {
            Some(code) => format!("\r\n\x1b[2m[process exited with {code}]\x1b[0m\r\n"),
            None => "\r\n\x1b[2m[process exited]\x1b[0m\r\n".to_string(),
        };
        self.push_bytes(text.as_bytes());
    }

    /// Folds decoded output text into the grid: printable
    /// chars print, controls act, escapes dispatch. The
    /// raw stream first passes `scan_input` (v1
    /// `writeInner`/`c1` state machine), which resolves
    /// sequence interruptions and C1 controls into the
    /// complete sequences `apply_escape` dispatches; an
    /// incomplete tail is carried in `pending_escape`.
    fn push_text(&mut self, text: &str) {
        let pending = std::mem::take(&mut self.pending_escape);
        let (normalized, pending) = scan_input(&pending, text);
        self.pending_escape = pending;
        let mut rest = normalized.as_str();
        while let Some(ch) = rest.chars().next() {
            if ch == '\u{1b}' {
                let len = normalized_escape_len(rest);
                let sequence = rest[..len].to_owned();
                rest = &rest[len..];
                self.apply_escape(&sequence);
            } else {
                if ch.is_control() {
                    self.grid.control(ch);
                } else {
                    self.grid.print_char(ch);
                }
                rest = &rest[ch.len_utf8()..];
            }
        }
        self.sync_lines();
    }
}

/// Byte length of one complete sequence in `scan_input`
/// output (which starts with ESC): CSI to its final, OSC
/// to BEL or ST, intermediates plus final, or two chars.
/// The scanner guarantees completion, so no `None` case.
fn normalized_escape_len(text: &str) -> usize {
    let mut chars = text.char_indices();
    chars.next(); // ESC
    let Some((_, second)) = chars.next() else {
        return text.len();
    };
    match second {
        '[' => chars
            .find(|(_, ch)| ('\u{40}'..='\u{7e}').contains(ch))
            .map_or(text.len(), |(at, ch)| at + ch.len_utf8()),
        ']' => {
            let mut prev = '\0';
            for (at, ch) in chars {
                if ch == '\u{7}' || (prev == '\u{1b}' && ch == '\\') {
                    return at + ch.len_utf8();
                }
                prev = ch;
            }
            text.len()
        }
        ch if ('\u{20}'..='\u{2f}').contains(&ch) => chars
            .find(|(_, next)| !('\u{20}'..='\u{2f}').contains(next))
            .map_or(text.len(), |(at, next)| at + next.len_utf8()),
        _ => 1 + second.len_utf8(),
    }
}

/// Parser states (v1 `Mode` in `vt.ts`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum ScanMode {
    Ground,
    Esc,
    EscInter,
    Csi,
    CsiInter,
    CsiIgnore,
    Osc,
    Ignore,
}

/// v1 `writeInner` + `c1` as a stream normalizer: walks
/// `text` continuing the sequence carried in `pending`,
/// and returns the equivalent stream of ground chars and
/// complete sequences plus the new incomplete tail.
/// Controls inside CSI/escape sequences execute in place
/// (emitted before the sequence they interrupt, whose
/// parameters have no effect until its final), CAN/SUB
/// cancel a sequence, ESC inside CSI cancels it and ESC
/// inside OSC executes the OSC first, DCS/SOS/PM/APC
/// strings ignore everything (BEL included) until
/// ESC/CAN/SUB/ST, controls inside OSC are dropped, DEL
/// is ignored inside sequences, a malformed CSI (second
/// prefix, parameter byte after an intermediate) is
/// discarded whole, and C1 controls act as in v1 `c1`
/// (CSI/OSC/string starters, ST, other C1 as controls,
/// discarding any OSC in progress). An OSC ended by ESC
/// or ST is emitted ST-terminated, which `apply_escape`
/// treats as join-preserving (v1 clears the join only
/// on BEL; a following escape final clears it itself).
fn scan_input(pending: &str, text: &str) -> (String, String) {
    let mut out = String::with_capacity(text.len());
    let mut buf = pending.to_owned();
    let mut mode = if buf.is_empty() {
        ScanMode::Ground
    } else if buf == "\u{1b}" {
        ScanMode::Esc
    } else if buf.starts_with("\u{1b}[") {
        if buf.ends_with('\0') {
            buf.pop();
            ScanMode::CsiIgnore
        } else if buf[2..]
            .chars()
            .any(|ch| ('\u{20}'..='\u{2f}').contains(&ch))
        {
            ScanMode::CsiInter
        } else {
            ScanMode::Csi
        }
    } else if buf.starts_with("\u{1b}]") {
        ScanMode::Osc
    } else if buf.starts_with("\u{1b}P")
        || buf.starts_with("\u{1b}X")
        || buf.starts_with("\u{1b}^")
        || buf.starts_with("\u{1b}_")
    {
        ScanMode::Ignore
    } else {
        ScanMode::EscInter
    };
    // v1 caps OSC content at 65536 UTF-16 units and CSI
    // parameters at 32 (a digit past the cap truncates).
    let mut osc_units = if mode == ScanMode::Osc {
        buf[2..].chars().map(char::len_utf16).sum()
    } else {
        0
    };
    let mut segments = if matches!(mode, ScanMode::Csi | ScanMode::CsiInter) {
        buf.matches(';').count() + 1
    } else {
        1
    };
    for ch in text.chars() {
        let code = u32::from(ch);
        // Cancel and escape work in every state (v1).
        if code == 0x18 || code == 0x1a {
            buf.clear();
            mode = ScanMode::Ground;
            out.push('\u{18}');
            continue;
        }
        if code == 0x1b {
            if mode == ScanMode::Osc {
                out.push_str(&buf);
                out.push_str("\u{1b}\\");
            }
            buf.clear();
            buf.push(ch);
            mode = ScanMode::Esc;
            continue;
        }
        if (0x80..=0x9f).contains(&code) {
            match code {
                0x9c => {
                    if mode == ScanMode::Osc {
                        out.push_str(&buf);
                        out.push_str("\u{1b}\\");
                    }
                    buf.clear();
                    mode = ScanMode::Ground;
                }
                0x9b => {
                    buf.clear();
                    buf.push_str("\u{1b}[");
                    segments = 1;
                    mode = ScanMode::Csi;
                }
                0x9d => {
                    buf.clear();
                    buf.push_str("\u{1b}]");
                    osc_units = 0;
                    mode = ScanMode::Osc;
                }
                0x90 | 0x98 | 0x9e | 0x9f => {
                    buf.clear();
                    buf.push_str("\u{1b}P");
                    mode = ScanMode::Ignore;
                    out.push('\u{18}');
                }
                _ => {
                    buf.clear();
                    mode = ScanMode::Ground;
                    out.push(ch);
                }
            }
            continue;
        }
        match mode {
            ScanMode::Ground => out.push(ch),
            ScanMode::Esc => match ch {
                ch if code < 0x20 => out.push(ch),
                '[' => {
                    buf.push(ch);
                    segments = 1;
                    mode = ScanMode::Csi;
                }
                ']' => {
                    buf.push(ch);
                    osc_units = 0;
                    mode = ScanMode::Osc;
                }
                'P' | 'X' | '^' | '_' => {
                    buf.push(ch);
                    mode = ScanMode::Ignore;
                }
                ch if ('\u{20}'..='\u{2f}').contains(&ch) => {
                    buf.push(ch);
                    mode = ScanMode::EscInter;
                }
                '\u{7f}' => {}
                _ => {
                    buf.push(ch);
                    out.push_str(&buf);
                    buf.clear();
                    mode = ScanMode::Ground;
                }
            },
            ScanMode::EscInter => match ch {
                ch if code < 0x20 => out.push(ch),
                // Only the first two intermediates can
                // matter (designate/DECALN keys are one);
                // v1's string grows unbounded, inertly.
                ch if code <= 0x2f => {
                    if buf.chars().count() < 3 {
                        buf.push(ch);
                    }
                }
                '\u{7f}' => {}
                _ => {
                    buf.push(ch);
                    out.push_str(&buf);
                    buf.clear();
                    mode = ScanMode::Ground;
                }
            },
            ScanMode::Csi | ScanMode::CsiInter => match ch {
                ch if code < 0x20 => out.push(ch),
                '\u{7f}' => {}
                ch if ('\u{40}'..='\u{7e}').contains(&ch) => {
                    buf.push(ch);
                    out.push_str(&buf);
                    buf.clear();
                    mode = ScanMode::Ground;
                }
                ch if ('\u{20}'..='\u{2f}').contains(&ch) => {
                    buf.push(ch);
                    mode = ScanMode::CsiInter;
                }
                _ if mode == ScanMode::CsiInter => mode = ScanMode::CsiIgnore,
                ch if ('\u{3c}'..='\u{3f}').contains(&ch) => {
                    if buf == "\u{1b}[" {
                        buf.push(ch);
                    } else {
                        mode = ScanMode::CsiIgnore;
                    }
                }
                ';' => {
                    buf.push(ch);
                    segments += 1;
                }
                ch if ch.is_ascii_digit() || ch == ':' => {
                    if ch.is_ascii_digit() && segments > 32 {
                        // v1 `param` truncates to 32
                        // parameters on a digit past them.
                        truncate_csi_segments(&mut buf, 32);
                        segments = 32;
                    } else {
                        buf.push(ch);
                        if buf.len() > 8192 {
                            buf = compress_csi(&buf);
                        }
                    }
                }
                // v1 `param` takes any other char as a
                // digit of `code - 0x30` in the current
                // parameter/subparameter.
                _ => {
                    if segments > 32 {
                        truncate_csi_segments(&mut buf, 32);
                        segments = 32;
                    } else {
                        rewrite_csi_segment(&mut buf, code - 0x30);
                    }
                }
            },
            ScanMode::CsiIgnore => match ch {
                ch if code < 0x20 => out.push(ch),
                ch if ('\u{40}'..='\u{7e}').contains(&ch) => {
                    buf.clear();
                    mode = ScanMode::Ground;
                }
                _ => {}
            },
            ScanMode::Osc => match ch {
                '\u{7}' => {
                    buf.push(ch);
                    out.push_str(&buf);
                    buf.clear();
                    mode = ScanMode::Ground;
                }
                ch if code >= 0x20 && osc_units < 65536 => {
                    osc_units += ch.len_utf16();
                    buf.push(ch);
                }
                _ => {}
            },
            ScanMode::Ignore => {}
        }
    }
    if mode == ScanMode::CsiIgnore {
        buf.push('\0');
    }
    (out, buf)
}

/// Drop CSI parameters past `keep` segments (v1 `param`
/// truncation), keeping the prefix and intermediates
/// cannot be present yet when a digit truncates.
fn truncate_csi_segments(buf: &mut String, keep: usize) {
    let mut seen = 0;
    for (at, ch) in buf.char_indices() {
        if ch == ';' {
            seen += 1;
            if seen == keep {
                buf.truncate(at);
                return;
            }
        }
    }
}

/// Cap every numeric run in a CSI buffer at v1's
/// parameter cap, so a digit flood cannot grow the
/// carried sequence without bound.
fn compress_csi(buf: &str) -> String {
    let mut out = String::with_capacity(buf.len());
    let mut run: Option<u64> = None;
    for ch in buf.chars() {
        if let Some(digit) = ch.to_digit(10) {
            run = Some((run.unwrap_or(0) * 10 + u64::from(digit)).min(0x7fff_ffff));
        } else {
            if let Some(value) = run.take() {
                out.push_str(&value.to_string());
            }
            out.push(ch);
        }
    }
    if let Some(value) = run {
        out.push_str(&value.to_string());
    }
    out
}

/// Fold a non-parameter char into the current CSI
/// segment as v1 `param` does (`value * 10 + digit`,
/// capped), rewriting the segment in place.
fn rewrite_csi_segment(buf: &mut String, digit: u32) {
    let body_at = buf
        .char_indices()
        .skip(2)
        .find(|(_, ch)| !matches!(ch, '<' | '=' | '>' | '?'))
        .map_or(buf.len(), |(at, _)| at);
    let seg_at = buf[body_at..]
        .rfind([';', ':'])
        .map_or(body_at, |at| body_at + at + 1);
    let value = buf[seg_at..]
        .parse::<u64>()
        .unwrap_or(0)
        .saturating_mul(10)
        .saturating_add(u64::from(digit))
        .min(0x7fff_ffff);
    buf.truncate(seg_at);
    buf.push_str(&value.to_string());
}

/// Whether a tab stop is set or cleared at the cursor
/// column (v1 `buf.tabs[this.x] = true/false`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum TabStop {
    Set,
    Clear,
}

impl Grid {
    fn new(cols: u16, rows: u16) -> Self {
        let cols = usize::from(cols).clamp(2, 512);
        let rows = usize::from(rows).clamp(2, 200);
        let mut grid = Self {
            cols,
            rows,
            history: Vec::new(),
            history_cells: 0,
            base: 0,
            normal: Buffer {
                screen: Vec::new(),
                top: 0,
                bottom: rows - 1,
                saved: SavedCursor::default(),
                tabs: Vec::new(),
            },
            alt: Buffer {
                screen: Vec::new(),
                top: 0,
                bottom: rows - 1,
                saved: SavedCursor::default(),
                tabs: Vec::new(),
            },
            alternate: false,
            x: 0,
            y: 0,
            pen: Pen::default(),
            wrap: true,
            insert: false,
            origin: false,
            newline: false,
            reverse_wrap: false,
            cursor_visible: true,
            cursor_shape: CursorShape::Default,
            cursor_blink: None,
            blink_option: true,
            cursor_initialized: false,
            mouse_tracking: 0,
            mouse_sgr: false,
            mouse_pixels: false,
            synchronized: false,
            application_keypad: false,
            charsets: [None; 4],
            glevel: 0,
            charset: None,
            next_id: 1,
            pending_command: None,
            title_stack: Vec::new(),
            palette_overrides: Vec::new(),
            theme_ansi: None,
            theme_fg: None,
            theme_cursor: None,
            fg_override: None,
            bg_override: None,
            cursor_override: None,
            join_width: 0,
        };
        grid.normal = grid.new_buffer();
        grid.alt = grid.new_buffer();
        grid
    }

    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    fn blank_row(&mut self, wrapped: bool) -> GridRow {
        let id = self.next_id;
        self.next_id += 1;
        GridRow {
            id,
            cells: Vec::new(),
            wrapped,
            exit_code: None,
        }
    }

    /// A blank row in the erase style (v1
    /// `blank(this.erase, this.cols, wrapped)`):
    /// back-color-erase keeps only the pen's
    /// background, and v1 `blank` materializes cells
    /// only for a non-zero style, so with no
    /// background set the row stays empty.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    fn erase_blank_row(&mut self, wrapped: bool) -> GridRow {
        let mut row = self.blank_row(wrapped);
        let pen = self.erase_pen();
        if pen.bg.is_some() {
            row.cells = vec![Cell::blank(pen); self.cols];
        }
        row
    }

    fn new_buffer(&mut self) -> Buffer {
        let screen = (0..self.rows).map(|_| self.blank_row(false)).collect();
        Buffer {
            screen,
            top: 0,
            bottom: self.rows - 1,
            saved: SavedCursor::default(),
            tabs: (0..self.cols).map(|i| i % 8 == 0).collect(),
        }
    }

    fn buf(&self) -> &Buffer {
        if self.alternate {
            &self.alt
        } else {
            &self.normal
        }
    }

    fn buf_mut(&mut self) -> &mut Buffer {
        if self.alternate {
            &mut self.alt
        } else {
            &mut self.normal
        }
    }

    fn top(&self) -> usize {
        self.buf().top
    }

    fn bottom(&self) -> usize {
        self.buf().bottom
    }

    fn erase_pen(&self) -> Pen {
        Pen {
            bg: self.pen.bg,
            ..Pen::default()
        }
    }

    /// Set/clear the tab stop at the raw cursor
    /// column (v1 `buf.tabs[this.x] = …`): in
    /// pending wrap (`x == cols`) the stop lands
    /// one past the last column — the array grows
    /// — and never touches `cols - 1`.
    fn set_tab(&mut self, stop: TabStop) {
        if self.x > self.cols {
            return;
        }
        let x = self.x;
        let tabs = &mut self.buf_mut().tabs;
        if tabs.len() <= x {
            tabs.resize(x + 1, false);
        }
        tabs[x] = stop == TabStop::Set;
    }

    /// Seed tab stops after a resize (v1 `resize`
    /// tail): each buffer keeps its stops as they
    /// stand — custom stops, cleared stops and stops
    /// past the new edge all survive — and new stops
    /// continue every 8 from the last stop below the
    /// new `cols`. A stop exactly at the new `cols`
    /// seeds nothing; no stop below it seeds from 0,
    /// so a cleared-all buffer regains defaults.
    fn seed_tabs(&mut self) {
        let cols = self.cols;
        for buf in [&mut self.normal, &mut self.alt] {
            let tabs = &mut buf.tabs;
            let mut at = cols;
            if !tabs.get(at).copied().unwrap_or(false) {
                at = (1..cols)
                    .rev()
                    .find(|&i| tabs.get(i).copied().unwrap_or(false))
                    .unwrap_or(0);
            }
            while at < cols {
                if tabs.len() <= at {
                    tabs.resize(at + 1, false);
                }
                tabs[at] = true;
                at += 8;
            }
        }
    }

    fn restrict_cursor(&mut self) {
        self.x = self.x.min(self.cols - 1);
        self.y = if self.origin {
            self.y.clamp(self.top(), self.bottom())
        } else {
            self.y.min(self.rows - 1)
        };
    }

    fn set_cursor(&mut self, x: usize, y: usize) {
        self.x = x;
        self.y = if self.origin { self.top() + y } else { y };
        self.restrict_cursor();
    }

    /// Relative cursor move (v1 `moveCursor`): restrict,
    /// then `setCursor` — so in origin mode the top
    /// margin is added again, as xterm.js does (v1
    /// vt.test 'origin mode relative moves').
    fn move_cursor(&mut self, dx: i64, dy: i64) {
        self.restrict_cursor();
        let x = i64::try_from(self.x).unwrap_or(0) + dx;
        let y = i64::try_from(self.y).unwrap_or(0) + dy;
        self.x = usize::try_from(x.max(0)).unwrap_or(0);
        let y = usize::try_from(y.max(0)).unwrap_or(0);
        self.y = if self.origin { self.top() + y } else { y };
        self.restrict_cursor();
    }

    /// Cursor up/down by `n`, clamped at the scroll
    /// margins (v1 CSI A/B/E/F): a cursor inside the
    /// region stops at its edge; outside it moves the
    /// full count.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    fn move_cursor_vertical(&mut self, n: usize, up: bool) {
        let n = i64::try_from(n).unwrap_or(i64::MAX);
        let diff = if up {
            i64::try_from(self.y).unwrap_or(0) - i64::try_from(self.top()).unwrap_or(0)
        } else {
            i64::try_from(self.bottom()).unwrap_or(0) - i64::try_from(self.y).unwrap_or(0)
        };
        let step = if diff >= 0 { diff.min(n) } else { n };
        self.move_cursor(0, if up { -step } else { step });
    }

    /// Push a scrolled-off row into history (v1
    /// `remember`): batch-trim to the caps only past the
    /// 128-row slack, so a fast producer drains in chunks,
    /// not per row.
    fn remember(&mut self, row: GridRow) {
        self.history_cells += row.cells.len();
        self.history.push(row);
        if self.base < MAX_HISTORY {
            self.base += 1;
        }
        if self.history.len() > MAX_HISTORY + 128 || self.history_cells > MAX_HISTORY_CELLS {
            self.trim_history();
        }
    }

    /// Drain oldest history down to both caps (v1
    /// `remember`'s trim + the resize cap).
    fn trim_history(&mut self) {
        let mut count = self.history.len().saturating_sub(MAX_HISTORY);
        let mut cells: usize = self.history[..count]
            .iter()
            .map(|row| row.cells.len())
            .sum();
        while self.history_cells - cells > MAX_HISTORY_CELLS && count < self.history.len() {
            cells += self.history[count].cells.len();
            count += 1;
        }
        if count > 0 {
            self.history.drain(..count);
            self.history_cells -= cells;
        }
    }

    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    fn scroll_region(&mut self, wrapped: bool) {
        let (top, bottom) = (self.top(), self.bottom());
        let blank = self.erase_blank_row(wrapped);
        if top == 0 {
            let removed = self.buf_mut().screen.remove(0);
            self.buf_mut().screen.insert(bottom, blank);
            if !self.alternate {
                self.remember(removed);
            }
        } else {
            self.buf_mut().screen.remove(top);
            self.buf_mut().screen.insert(bottom, blank);
        }
    }

    fn line_feed(&mut self) {
        if self.newline {
            self.x = 0;
        }
        self.y += 1;
        if self.y == self.bottom() + 1 {
            self.y -= 1;
            self.scroll_region(false);
        } else if self.y >= self.rows {
            self.y = self.rows - 1;
        } else {
            let y = self.y;
            self.buf_mut().screen[y].wrapped = false;
        }
        if self.x >= self.cols {
            self.x = self.cols - 1;
        }
    }

    fn index_down(&mut self) {
        self.restrict_cursor();
        self.y += 1;
        if self.y == self.bottom() + 1 {
            self.y -= 1;
            self.scroll_region(false);
        } else if self.y >= self.rows {
            self.y = self.rows - 1;
        }
        self.restrict_cursor();
    }

    fn reverse_index(&mut self) {
        self.restrict_cursor();
        if self.y == self.top() {
            let (top, bottom) = (self.top(), self.bottom());
            let blank = self.erase_blank_row(false);
            self.buf_mut().screen.remove(bottom);
            self.buf_mut().screen.insert(top, blank);
        } else {
            self.y = self.y.saturating_sub(1);
            self.restrict_cursor();
        }
    }

    /// Scroll the region up one row without feeding
    /// scrollback (v1 CSI `S` splice).
    fn scroll_up_region(&mut self) {
        let (top, bottom) = (self.top(), self.bottom());
        let blank = self.erase_blank_row(false);
        self.buf_mut().screen.remove(top);
        self.buf_mut().screen.insert(bottom, blank);
    }

    fn scroll_down_region(&mut self) {
        // v1 CSI `T` inserts `blank(0, cols)`, not
        // the erase style CSI `S` uses: the row
        // stays empty even with a background set.
        let (top, bottom) = (self.top(), self.bottom());
        let blank = self.blank_row(false);
        self.buf_mut().screen.remove(bottom);
        self.buf_mut().screen.insert(top, blank);
    }

    fn save_cursor(&mut self) {
        // v1 `saveCursor`: the saved row is absolute
        // (`base + y`) in the normal buffer, so a
        // restore after scrollback grew lands on the
        // same line, not the same screen row. The
        // alternate buffer saves its plain screen row.
        let saved = SavedCursor {
            x: self.x,
            y: if self.alternate {
                self.y
            } else {
                self.base + self.y
            },
            pen: self.pen.clone(),
            charset: self.charset,
        };
        self.buf_mut().saved = saved;
    }

    fn restore_cursor(&mut self) {
        let saved = self.buf().saved.clone();
        self.x = saved.x;
        self.y = if self.alternate {
            saved.y
        } else {
            saved.y.saturating_sub(self.base)
        };
        self.pen = saved.pen;
        // v1 `restoreCursor` sets the active charset
        // only; the G-level and its slots stand, so the
        // next locking shift re-reads the slot.
        self.charset = saved.charset;
        self.restrict_cursor();
    }

    /// Locking shift to a G-level (SI/SO, ESC `n`/`o`/
    /// `|`/`}`/`~`; v1 sets `glevel` + `charset`).
    fn lock_shift(&mut self, level: usize) {
        self.glevel = level;
        self.charset = self.charsets[level];
    }

    /// Designate a charset into a G-level slot (ESC
    /// `()*+-./` + final; v1 `escape`). A final with
    /// no `charsets.ts` table is ignored whole, slot
    /// and active charset alike; `B` designates the
    /// identity set. The active charset follows only
    /// when the slot is the locked level.
    fn designate(&mut self, intermediate: char, final_char: char) {
        let index = match intermediate {
            '(' => 0,
            ')' | '-' => 1,
            '*' | '.' => 2,
            '+' | '/' => 3,
            _ => return,
        };
        if !matches!(
            final_char,
            '0' | 'A'
                | 'B'
                | '4'
                | 'C'
                | '5'
                | 'R'
                | 'Q'
                | 'K'
                | 'Y'
                | 'E'
                | '6'
                | 'Z'
                | 'H'
                | '7'
                | '='
        ) {
            return;
        }
        let charset = (final_char != 'B').then_some(final_char);
        self.charsets[index] = charset;
        if self.glevel == index {
            self.charset = charset;
        }
    }

    fn print_char(&mut self, raw: char) {
        // v1 `print`: the active charset maps ASCII
        // below DEL only, and a mapping may be two
        // chars (`4` maps `[` to `ij`, one cell whose
        // width is the first char's).
        let mapped = if raw < '\u{7f}' {
            self.charset.and_then(|set| charset_map(set, raw))
        } else {
            None
        };
        let text: &str = mapped.unwrap_or("");
        let ch = text.chars().next().unwrap_or(raw);
        let glyph_width = char_width(ch);
        if glyph_width == 0 && self.join_width != 0 && self.x > 0 {
            // Combining mark joins the previous cell
            // only while the join state stands (v1
            // `join = width === 0 && previous !== 0`);
            // `joinWidth` keeps the base glyph's width
            // across the join. A lone mark (no join:
            // start of line, or any control sequence
            // since the base) falls through and prints
            // as its own cell below.
            let (x, y) = (self.x, self.y);
            let row = &mut self.buf_mut().screen[y];
            let at = if x > 0 && row.cells.get(x - 1).is_some_and(|c| c.width == 0) {
                x.checked_sub(2)
            } else {
                x.checked_sub(1)
            };
            if let Some(at) = at
                && let Some(cell) = row.cells.get_mut(at)
                && !cell.text.is_empty()
                && cell.text.len() < 64
            {
                if mapped.is_some() {
                    cell.text.push_str(text);
                } else {
                    cell.text.push(ch);
                }
            }
            return;
        }
        // A lone zero-width mark occupies one cell and
        // advances one column (v1 `setCell` + `x++`),
        // but its glyph width stays 0 for the wrap
        // check, insert count and join state: at
        // `x == cols` it lands past the edge instead
        // of wrapping, and insert mode overwrites.
        let width = glyph_width.max(1);
        self.join_width = glyph_width;
        if self.x + glyph_width > self.cols {
            if self.wrap {
                self.x = 0;
                self.y += 1;
                if self.y == self.bottom() + 1 {
                    self.y -= 1;
                    self.scroll_region(true);
                } else {
                    if self.y >= self.rows {
                        self.y = self.rows - 1;
                    }
                    let y = self.y;
                    self.buf_mut().screen[y].wrapped = true;
                }
            } else {
                self.x = self.cols - 1;
                if width == 2 {
                    return;
                }
            }
        }
        let (x, y) = (self.x, self.y);
        if self.insert && glyph_width > 0 {
            // v1 `print` inserts in the full pen style
            // (`insertCells(..., this.style)`); only
            // CSI `@` inserts in the erase style.
            let pen = self.pen.clone();
            self.insert_cells(y, x, glyph_width, pen);
        }
        let pen = self.pen.clone();
        let row = &mut self.buf_mut().screen[y];
        // Overwriting half of a wide glyph blanks the other.
        if x > 0 && row.cells.get(x - 1).is_some_and(|c| c.width == 2) {
            row.cells[x - 1] = Cell::blank(pen.clone());
        }
        if row.cells.get(x).is_some_and(|c| c.width == 0)
            && x > 0
            && row.cells.get(x - 1).is_some_and(|c| c.width == 2)
        {
            row.cells[x - 1] = Cell::blank(pen.clone());
        }
        while row.cells.len() <= x {
            row.cells.push(Cell::blank(Pen::default()));
        }
        row.cells[x] = Cell {
            text: if mapped.is_some() {
                text.to_string()
            } else {
                ch.to_string()
            },
            pen: pen.clone(),
            width: u8::try_from(width).unwrap_or(1),
        };
        if width == 2 {
            if row.cells.len() <= x + 1 {
                row.cells.push(Cell::blank(Pen::default()));
            }
            row.cells[x + 1] = Cell {
                text: String::new(),
                pen: pen.clone(),
                width: 0,
            };
        }
        self.x += width;
        // Orphaned second half under the cursor blanks
        // in the full pen style (v1 `print`).
        let (x, y) = (self.x, self.y);
        if x < self.cols {
            let row = &mut self.buf_mut().screen[y];
            if row.cells.get(x).is_some_and(|c| c.width == 0) {
                row.cells[x] = Cell::blank(pen);
            }
        }
    }

    /// CSI `b` (v1 `repeatPreceding`): reprint the
    /// cell text ending at the cursor `count` times
    /// through `print_char`, so a two-char `ij` cell
    /// repeats as separate `i`/`j` cells and a
    /// combining cluster repeats whole. `width` is
    /// the join width captured before the CSI
    /// cleared it; zero (any intervening control)
    /// repeats nothing.
    fn repeat_preceding(&mut self, count: usize, width: usize) {
        if width == 0 {
            return;
        }
        let Some(at) = self.x.checked_sub(width) else {
            return;
        };
        let text = self
            .buf()
            .screen
            .get(self.y)
            .and_then(|row| row.cells.get(at))
            .map(|cell| cell.text.clone())
            .unwrap_or_default();
        if text.is_empty() {
            return;
        }
        for _ in 0..count {
            for ch in text.chars() {
                self.print_char(ch);
            }
        }
    }

    /// v1 `insertCells(line, x, n, style)`: the
    /// caller picks the blank style — full pen from
    /// insert-mode printing, erase style from
    /// CSI `@`. It styles the inserted blanks, a
    /// wide glyph cut at `x - 1`, and a wide glyph
    /// truncated at the right edge.
    fn insert_cells(&mut self, y: usize, x: usize, n: usize, pen: Pen) {
        let cols = self.cols;
        let row = &mut self.buf_mut().screen[y];
        if x > 0 && row.cells.get(x - 1).is_some_and(|c| c.width == 2) {
            row.cells[x - 1] = Cell::blank(pen.clone());
        }
        while row.cells.len() < x {
            row.cells.push(Cell::blank(Pen::default()));
        }
        for _ in 0..n {
            row.cells.insert(x, Cell::blank(pen.clone()));
        }
        row.cells.truncate(cols);
        if row.cells.len() == cols
            && row.cells.last().is_some_and(|c| c.width == 2)
            && let Some(last) = row.cells.last_mut()
        {
            *last = Cell::blank(pen);
        }
    }

    fn delete_cells(&mut self, y: usize, x: usize, n: usize) {
        if x >= self.cols {
            return;
        }
        let n = n.min(self.cols - x);
        let pen = self.erase_pen();
        let cols = self.cols;
        let row = &mut self.buf_mut().screen[y];
        if x > 0 && row.cells.get(x - 1).is_some_and(|c| c.width == 2) {
            row.cells[x - 1] = Cell::blank(pen.clone());
        }
        if x < row.cells.len() {
            let end = (x + n).min(row.cells.len());
            row.cells.drain(x..end);
            if row.cells.get(x).is_some_and(|c| c.width == 0) {
                row.cells[x] = Cell::blank(pen.clone());
            }
        }
        if pen.bg.is_some() {
            while row.cells.len() < cols {
                row.cells.push(Cell::blank(pen.clone()));
            }
        }
    }

    fn replace_cells(&mut self, y: usize, start: usize, end: usize) {
        let pen = self.erase_pen();
        let cols = self.cols;
        let end = end.min(cols);
        let row = &mut self.buf_mut().screen[y];
        if start > 0 && row.cells.get(start - 1).is_some_and(|c| c.width == 2) {
            row.cells[start - 1] = Cell::blank(pen.clone());
        }
        if end < cols && end > 0 && row.cells.get(end - 1).is_some_and(|c| c.width == 2) {
            while row.cells.len() <= end {
                row.cells.push(Cell::blank(Pen::default()));
            }
            row.cells[end] = Cell::blank(pen.clone());
        }
        if pen.bg.is_none() && end >= row.cells.len() {
            row.cells.truncate(start);
        } else {
            for at in start..end {
                while row.cells.len() <= at {
                    row.cells.push(Cell::blank(Pen::default()));
                }
                row.cells[at] = Cell::blank(pen.clone());
            }
        }
    }

    fn reset_row(&mut self, y: usize) {
        // Identity survives (v1 resetLine); mark clears,
        // and a pending command on the cleared row stamps
        // nothing when its finish arrives after the clear.
        if self.pending_command == Some(self.buf().screen[y].id) {
            self.pending_command = None;
        }
        let pen = self.erase_pen();
        let cols = self.cols;
        let row = &mut self.buf_mut().screen[y];
        row.cells = if pen.bg.is_some() {
            vec![Cell::blank(pen); cols]
        } else {
            Vec::new()
        };
        row.wrapped = false;
        row.exit_code = None;
    }

    fn erase_display(&mut self, mode: i64) {
        if self.x > self.cols {
            self.x = self.cols;
        }
        match mode {
            0 => {
                let (x, y) = (self.x.min(self.cols), self.y);
                self.replace_cells(y, x, self.cols);
                if x == 0 {
                    self.buf_mut().screen[y].wrapped = false;
                }
                for r in y + 1..self.rows {
                    self.reset_row(r);
                }
            }
            1 => {
                let (x, y) = (self.x.min(self.cols - 1), self.y);
                self.replace_cells(y, 0, x + 1);
                self.buf_mut().screen[y].wrapped = false;
                for r in 0..y {
                    self.reset_row(r);
                }
            }
            2 => {
                for r in 0..self.rows {
                    self.reset_row(r);
                }
            }
            3 if !self.alternate => {
                self.history.clear();
                self.history_cells = 0;
                self.base = 0;
            }
            _ => {}
        }
    }

    fn erase_line(&mut self, mode: i64) {
        let (x, y) = (self.x.min(self.cols), self.y);
        match mode {
            0 => {
                self.replace_cells(y, x, self.cols);
                if x == 0 {
                    self.buf_mut().screen[y].wrapped = false;
                }
            }
            1 => self.replace_cells(y, 0, x.min(self.cols - 1) + 1),
            2 => {
                self.replace_cells(y, 0, self.cols);
                self.buf_mut().screen[y].wrapped = false;
            }
            _ => {}
        }
    }

    fn next_tab(&self, mut x: usize) -> usize {
        let tabs = &self.buf().tabs;
        loop {
            x += 1;
            if x >= self.cols {
                return self.cols - 1;
            }
            if tabs.get(x).copied().unwrap_or(false) {
                return x;
            }
        }
    }

    fn prev_tab(&self, mut x: usize) -> usize {
        let tabs = &self.buf().tabs;
        loop {
            if x == 0 {
                return 0;
            }
            x -= 1;
            if tabs.get(x).copied().unwrap_or(false) {
                return x;
            }
        }
    }

    fn control(&mut self, ch: char) {
        // v1 `control` clears the join width; DEL is
        // ignored in ground state there and keeps it.
        if ch != '\u{7f}' {
            self.join_width = 0;
        }
        match ch {
            '\u{8}' => {
                if self.x > 0 {
                    self.x -= 1;
                } else if self.reverse_wrap
                    && self.y > self.top()
                    && self.y <= self.bottom()
                    && self.buf().screen[self.y].wrapped
                {
                    let y = self.y;
                    self.buf_mut().screen[y].wrapped = false;
                    self.y -= 1;
                    self.x = self.cols - 1;
                }
                self.restrict_cursor();
            }
            '\t' => {
                if self.x < self.cols {
                    self.x = self.next_tab(self.x);
                }
            }
            '\n' | '\u{b}' | '\u{c}' => self.line_feed(),
            '\r' => self.x = 0,
            '\u{e}' => self.lock_shift(1),
            '\u{f}' => self.lock_shift(0),
            '\u{84}' => self.index_down(),
            '\u{85}' => {
                self.x = 0;
                self.index_down();
            }
            '\u{88}' => self.set_tab(TabStop::Set),
            _ => {}
        }
    }
}

/// One `charsets.ts` table entry (v1): the designate
/// final selects the table, `ch` the mapped text.
/// Unmapped chars print as themselves.
fn charset_map(set: char, ch: char) -> Option<&'static str> {
    Some(match (set, ch) {
        // DEC Special Character and Line Drawing (`0`).
        ('0', '`') => "\u{25c6}",
        ('0', 'a') => "\u{2592}",
        ('0', 'b') => "\u{2409}",
        ('0', 'c') => "\u{240c}",
        ('0', 'd') => "\u{240d}",
        ('0', 'e') => "\u{240a}",
        ('0', 'f') => "\u{b0}",
        ('0', 'g') => "\u{b1}",
        ('0', 'h') => "\u{2424}",
        ('0', 'i') => "\u{240b}",
        ('0', 'j') => "\u{2518}",
        ('0', 'k') => "\u{2510}",
        ('0', 'l') => "\u{250c}",
        ('0', 'm') => "\u{2514}",
        ('0', 'n') => "\u{253c}",
        ('0', 'o') => "\u{23ba}",
        ('0', 'p') => "\u{23bb}",
        ('0', 'q') => "\u{2500}",
        ('0', 'r') => "\u{23bc}",
        ('0', 's') => "\u{23bd}",
        ('0', 't') => "\u{251c}",
        ('0', 'u') => "\u{2524}",
        ('0', 'v') => "\u{2534}",
        ('0', 'w') => "\u{252c}",
        ('0', 'x') => "\u{2502}",
        ('0', 'y') => "\u{2264}",
        ('0', 'z') => "\u{2265}",
        ('0', '{') => "\u{3c0}",
        ('0', '|') => "\u{2260}",
        ('0', '}') => "\u{a3}",
        ('0', '~') => "\u{b7}",
        // UK (`A`).
        ('A', '#') => "\u{a3}",
        // Dutch (`4`).
        ('4', '#') => "\u{a3}",
        ('4', '@') => "\u{be}",
        ('4', '[') => "ij",
        ('4', '\\') => "\u{bd}",
        ('4', ']') => "|",
        ('4', '{') => "\u{a8}",
        ('4', '|') => "f",
        ('4', '}') => "\u{bc}",
        ('4', '~') => "\u{b4}",
        // Finnish (`C`/`5`).
        ('C' | '5', '[') => "\u{c4}",
        ('C' | '5', '\\') => "\u{d6}",
        ('C' | '5', ']') => "\u{c5}",
        ('C' | '5', '^') => "\u{dc}",
        ('C' | '5', '`') => "\u{e9}",
        ('C' | '5', '{') => "\u{e4}",
        ('C' | '5', '|') => "\u{f6}",
        ('C' | '5', '}') => "\u{e5}",
        ('C' | '5', '~') => "\u{fc}",
        // French (`R`).
        ('R', '#') => "\u{a3}",
        ('R', '@') => "\u{e0}",
        ('R', '[') => "\u{b0}",
        ('R', '\\') => "\u{e7}",
        ('R', ']') => "\u{a7}",
        ('R', '{') => "\u{e9}",
        ('R', '|') => "\u{f9}",
        ('R', '}') => "\u{e8}",
        ('R', '~') => "\u{a8}",
        // French Canadian (`Q`).
        ('Q', '@') => "\u{e0}",
        ('Q', '[') => "\u{e2}",
        ('Q', '\\') => "\u{e7}",
        ('Q', ']') => "\u{ea}",
        ('Q', '^') => "\u{ee}",
        ('Q', '`') => "\u{f4}",
        ('Q', '{') => "\u{e9}",
        ('Q', '|') => "\u{f9}",
        ('Q', '}') => "\u{e8}",
        ('Q', '~') => "\u{fb}",
        // German (`K`).
        ('K', '@') => "\u{a7}",
        ('K', '[') => "\u{c4}",
        ('K', '\\') => "\u{d6}",
        ('K', ']') => "\u{dc}",
        ('K', '{') => "\u{e4}",
        ('K', '|') => "\u{f6}",
        ('K', '}') => "\u{fc}",
        ('K', '~') => "\u{df}",
        // Italian (`Y`).
        ('Y', '#') => "\u{a3}",
        ('Y', '@') => "\u{a7}",
        ('Y', '[') => "\u{b0}",
        ('Y', '\\') => "\u{e7}",
        ('Y', ']') => "\u{e9}",
        ('Y', '`') => "\u{f9}",
        ('Y', '{') => "\u{e0}",
        ('Y', '|') => "\u{f2}",
        ('Y', '}') => "\u{e8}",
        ('Y', '~') => "\u{ec}",
        // Norwegian/Danish (`E`/`6`).
        ('E' | '6', '@') => "\u{c4}",
        ('E' | '6', '[') => "\u{c6}",
        ('E' | '6', '\\') => "\u{d8}",
        ('E' | '6', ']') => "\u{c5}",
        ('E' | '6', '^') => "\u{dc}",
        ('E' | '6', '`') => "\u{e9}",
        ('E' | '6', '{') => "\u{e4}",
        ('E' | '6', '|') => "\u{e6}",
        ('E' | '6', '}') => "\u{f8}",
        ('E' | '6', '~') => "\u{fc}",
        // Spanish (`Z`).
        ('Z', '#') => "\u{a3}",
        ('Z', '@') => "\u{a7}",
        ('Z', '[') => "\u{a1}",
        ('Z', '\\') => "\u{d1}",
        ('Z', ']') => "\u{bf}",
        ('Z', '{') => "\u{b0}",
        ('Z', '|') => "\u{f1}",
        ('Z', '}') => "\u{e7}",
        // Swedish (`H`/`7`).
        ('H' | '7', '@') => "\u{c9}",
        ('H' | '7', '[') => "\u{c4}",
        ('H' | '7', '\\') => "\u{d6}",
        ('H' | '7', ']') => "\u{c5}",
        ('H' | '7', '^') => "\u{dc}",
        ('H' | '7', '`') => "\u{e9}",
        ('H' | '7', '{') => "\u{e4}",
        ('H' | '7', '|') => "\u{f6}",
        ('H' | '7', '}') => "\u{e5}",
        ('H' | '7', '~') => "\u{fc}",
        // Swiss (`=`).
        ('=', '#') => "\u{f9}",
        ('=', '@') => "\u{e0}",
        ('=', '[') => "\u{e9}",
        ('=', '\\') => "\u{e7}",
        ('=', ']') => "\u{ea}",
        ('=', '^') => "\u{ee}",
        ('=', '_') => "\u{e8}",
        ('=', '`') => "\u{f4}",
        ('=', '{') => "\u{e4}",
        ('=', '|') => "\u{f6}",
        ('=', '}') => "\u{fc}",
        ('=', '~') => "\u{fb}",
        _ => return None,
    })
}

impl Grid {
    fn resize(&mut self, cols: u16, rows: u16) {
        let cols = usize::from(cols).clamp(2, 512);
        let rows = usize::from(rows).clamp(2, 200);
        if cols == self.cols && rows == self.rows {
            return;
        }
        if self.alternate {
            self.cols = cols;
            self.rows = rows;
            for buf in [&mut self.normal, &mut self.alt] {
                buf.screen.truncate(rows);
                while buf.screen.len() < rows {
                    buf.screen.push(GridRow {
                        id: 0,
                        cells: Vec::new(),
                        wrapped: false,
                        exit_code: None,
                    });
                }
                for row in &mut buf.screen {
                    row.cells.truncate(cols);
                }
                buf.top = 0;
                buf.bottom = rows - 1;
            }
            self.seed_tabs();
            self.base = self.history.len();
            self.restrict_cursor();
            return;
        }
        // Rewrap completed rows (history + above cursor) at
        // the new width; cursor row and below keep their
        // cells truncated (v1 resizeBuffer).
        let mut completed: Vec<GridRow> = std::mem::take(&mut self.history);
        completed.extend(self.normal.screen.drain(..self.y));
        let cursor_row = if self.normal.screen.is_empty() {
            self.blank_row(false)
        } else {
            self.normal.screen.remove(0)
        };
        let mut below: Vec<GridRow> = std::mem::take(&mut self.normal.screen);
        for row in &mut below {
            row.cells.truncate(cols);
        }
        let mut rewrapped: Vec<GridRow> = Vec::new();
        let mut group: Vec<GridRow> = Vec::new();
        let flush = |group: &mut Vec<GridRow>, out: &mut Vec<GridRow>, next_id: &mut u64| {
            if group.is_empty() {
                return;
            }
            let exit_code = group.first().and_then(|row| row.exit_code);
            let first_id = group.first().map_or(0, |row| row.id);
            let mut cells: Vec<Cell> = Vec::new();
            for row in group.drain(..) {
                cells.extend(row.cells);
            }
            while cells
                .last()
                .is_some_and(|c| c.text.is_empty() && c.width == 1)
            {
                cells.pop();
            }
            let mut at = 0;
            let mut first = true;
            loop {
                let mut chunk: Vec<Cell> = Vec::new();
                let mut used = 0;
                while at < cells.len() {
                    let width = usize::from(cells[at].width.max(1));
                    if used + width > cols {
                        break;
                    }
                    chunk.push(cells[at].clone());
                    used += width;
                    at += 1;
                }
                let wrapped = at < cells.len();
                let id = if first {
                    first_id
                } else {
                    *next_id += 1;
                    *next_id
                };
                out.push(GridRow {
                    id,
                    cells: chunk,
                    wrapped,
                    exit_code: if first { exit_code } else { None },
                });
                first = false;
                if at >= cells.len() {
                    break;
                }
            }
        };
        let completed_len = completed.len();
        let mut completed = completed.into_iter().peekable();
        while let Some(row) = completed.next() {
            group.push(row);
            if !completed.peek().is_some_and(|next| next.wrapped) {
                flush(&mut group, &mut rewrapped, &mut self.next_id);
            }
        }
        flush(&mut group, &mut rewrapped, &mut self.next_id);
        // Wrapped flags point backward (row continues the
        // one above): rewrite from the forward marks.
        for i in (1..rewrapped.len()).rev() {
            let continues = rewrapped[i - 1].wrapped;
            rewrapped[i].wrapped = continues;
        }
        if let Some(first) = rewrapped.first_mut() {
            first.wrapped = false;
        }
        let cursor_index = rewrapped.len();
        let mut total = rewrapped;
        total.push(cursor_row);
        total.extend(below);
        self.cols = cols;
        self.rows = rows;
        let history_len = if total.len() > rows {
            cursor_index
                .saturating_sub(rows - 1)
                .min(total.len() - rows)
        } else {
            0
        };
        self.history = total.drain(..history_len).collect();
        self.history_cells = self.history.iter().map(|row| row.cells.len()).sum();
        // The saved row is absolute (v1 `savedY`): shift
        // it by the reflow's net row change, then by
        // whatever the history trim drops from the top.
        let saved = &mut self.normal.saved.y;
        *saved = if cursor_index >= completed_len {
            *saved + (cursor_index - completed_len)
        } else {
            saved.saturating_sub(completed_len - cursor_index)
        };
        let before_trim = self.history.len();
        self.trim_history();
        self.normal.saved.y = self
            .normal
            .saved
            .y
            .saturating_sub(before_trim - self.history.len());
        self.base = self.history.len();
        total.truncate(rows);
        while total.len() < rows {
            total.push(self.blank_row(false));
        }
        self.y = cursor_index - history_len;
        self.x = self.x.min(cols - 1);
        self.normal.screen = total;
        self.normal.top = 0;
        self.normal.bottom = rows - 1;
        // v1: the hidden alternate buffer is recreated
        // fresh at the new size, then both buffers
        // seed tab stops from where they stand.
        self.alt = self.new_buffer();
        self.seed_tabs();
    }

    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    fn enter_alt(&mut self, save_cursor: bool) {
        if self.alternate {
            return;
        }
        if save_cursor {
            self.save_cursor();
        }
        self.alt = self.new_buffer();
        self.alternate = true;
    }

    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    fn leave_alt(&mut self, restore_cursor: bool) {
        if !self.alternate {
            return;
        }
        self.alternate = false;
        self.alt = self.new_buffer();
        // Only 1049 restores; 47/1047 leave the cursor
        // where the alternate screen left it (v1
        // `leaveAlternate` touches no cursor).
        if restore_cursor {
            self.restore_cursor();
        }
    }

    fn soft_reset(&mut self) {
        self.cursor_visible = true;
        self.cursor_shape = CursorShape::Default;
        self.cursor_blink = None;
        self.buf_mut().top = 0;
        self.buf_mut().bottom = self.rows - 1;
        self.pen = Pen::default();
        self.insert = false;
        self.origin = false;
        // v1 softReset leaves newline mode (LNM) alone.
        self.reverse_wrap = false;
        self.wrap = true;
        self.synchronized = false;
        self.application_keypad = false;
        self.charsets = [None; 4];
        self.glevel = 0;
        self.charset = None;
        // v1 softReset saved row is `base` in the
        // normal buffer (absolute row 0 of the screen),
        // plain 0 in the alternate.
        self.buf_mut().saved = SavedCursor {
            y: if self.alternate { 0 } else { self.base },
            ..SavedCursor::default()
        };
    }

    fn full_reset(&mut self) {
        let (cols, rows) = (self.cols, self.rows);
        let next_id = self.next_id;
        // v1 fullReset keeps the pane blink option, the
        // initialized flag, the title stack and the
        // terminal's own colours (only OSC overrides
        // clear); shape/blink clear.
        let blink_option = self.blink_option;
        let cursor_initialized = self.cursor_initialized;
        let title_stack = std::mem::take(&mut self.title_stack);
        let theme_ansi = self.theme_ansi;
        let theme_fg = self.theme_fg;
        let theme_cursor = self.theme_cursor;
        *self = Self::new(
            u16::try_from(cols).unwrap_or(COLS),
            u16::try_from(rows).unwrap_or(ROWS),
        );
        self.next_id = next_id;
        self.blink_option = blink_option;
        self.cursor_initialized = cursor_initialized;
        self.title_stack = title_stack;
        self.theme_ansi = theme_ansi;
        self.theme_fg = theme_fg;
        self.theme_cursor = theme_cursor;
    }

    /// Private mode set/reset (CSI ? Pm h/l). Returns a
    /// reply to write back, when the mode asks for one.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    fn private_mode(&mut self, mode: i64, on: bool, focused: bool) -> Option<String> {
        match mode {
            // v1 DECANM: setting clears every G slot;
            // either way the active charset re-reads
            // the locked slot (dropping a restored one).
            2 => {
                if on {
                    self.charsets = [None; 4];
                }
                self.charset = self.charsets[self.glevel];
            }
            6 => {
                self.origin = on;
                self.set_cursor(0, 0);
            }
            7 => self.wrap = on,
            9 => self.mouse_tracking = if on { 9 } else { 0 },
            12 => self.blink_option = on,
            25 => self.cursor_visible = on,
            45 => self.reverse_wrap = on,
            47 | 1047 => {
                if on {
                    self.enter_alt(false);
                } else {
                    self.leave_alt(false);
                }
                self.cursor_initialized = true;
            }
            66 => self.application_keypad = on,
            1000 => self.mouse_tracking = if on { 1000 } else { 0 },
            1002 => self.mouse_tracking = if on { 1002 } else { 0 },
            1003 => self.mouse_tracking = if on { 1003 } else { 0 },
            // v1 vt.ts: 1006 on drops pixels; 1016
            // on takes SGR with it, off leaves SGR.
            1006 => {
                self.mouse_sgr = on;
                if on {
                    self.mouse_pixels = false;
                }
            }
            1016 => {
                self.mouse_pixels = on;
                if on {
                    self.mouse_sgr = true;
                }
            }
            1004 => {
                // Focus reporting flag lives on the session;
                // enabling while focused replies at once.
                if on && focused {
                    return Some("\u{1b}[I".to_string());
                }
            }
            1048 => {
                if on {
                    self.save_cursor();
                } else {
                    self.restore_cursor();
                }
            }
            1049 => {
                if on {
                    self.enter_alt(true);
                } else {
                    self.leave_alt(true);
                }
                self.cursor_initialized = true;
            }
            2026 => self.synchronized = on,
            _ => {}
        }
        None
    }

    fn sgr(&mut self, params: &[i64]) {
        let params: &[i64] = if params.is_empty() { &[0] } else { params };
        let mut i = 0;
        while i < params.len() {
            let code = params[i];
            match code {
                0 => {
                    let link = self.pen.link.take();
                    self.pen = Pen {
                        link,
                        ..Pen::default()
                    };
                }
                1 => self.pen.bold = true,
                2 => self.pen.dim = true,
                3 => self.pen.italic = true,
                4 => {
                    self.pen.underline = true;
                    self.pen.underline_style = None;
                }
                // Internal encoding from `sgr_params`:
                // SGR 4:<style> arrives as 1000 + style.
                1000..=1005 => {
                    let style = u8::try_from(code - 1000).unwrap_or(1);
                    if style == 0 {
                        self.pen.underline = false;
                        self.pen.underline_style = None;
                    } else {
                        self.pen.underline = true;
                        self.pen.underline_style = if style == 1 { None } else { Some(style) };
                    }
                }
                // v1 sets blink on 5 only; 6 is inert.
                5 => self.pen.blink = true,
                7 => self.pen.inverse = true,
                8 => self.pen.hidden = true,
                9 => self.pen.strike = true,
                21 => {
                    self.pen.underline = true;
                    self.pen.underline_style = Some(2);
                }
                22 => {
                    self.pen.bold = false;
                    self.pen.dim = false;
                }
                23 => self.pen.italic = false,
                24 => {
                    self.pen.underline = false;
                    self.pen.underline_style = None;
                }
                25 => self.pen.blink = false,
                27 => self.pen.inverse = false,
                28 => self.pen.hidden = false,
                29 => self.pen.strike = false,
                30..=37 => {
                    self.pen.fg = Some(TermColor::Indexed(u8::try_from(code - 30).unwrap_or(0)));
                }
                38 | 48 | 58 => {
                    // `None` = invalid mode: v1 leaves
                    // the current colour standing.
                    let (color, used) = extended_color(&params[i + 1..]);
                    if let Some(color) = color {
                        match code {
                            38 => self.pen.fg = Some(color),
                            48 => self.pen.bg = Some(color),
                            _ => self.pen.underline_color = Some(color),
                        }
                    }
                    i += used;
                }
                39 => self.pen.fg = None,
                40..=47 => {
                    self.pen.bg = Some(TermColor::Indexed(u8::try_from(code - 40).unwrap_or(0)));
                }
                49 => self.pen.bg = None,
                53 => self.pen.overline = true,
                55 => self.pen.overline = false,
                59 => self.pen.underline_color = None,
                90..=97 => {
                    self.pen.fg =
                        Some(TermColor::Indexed(u8::try_from(code - 90 + 8).unwrap_or(8)));
                }
                100..=107 => {
                    self.pen.bg = Some(TermColor::Indexed(
                        u8::try_from(code - 100 + 8).unwrap_or(8),
                    ));
                }
                _ => {}
            }
            i += 1;
        }
    }

    fn shell_mark(&mut self, rest: &str) {
        if self.alternate {
            return;
        }
        let mut parts = rest.split(';');
        match parts.next() {
            Some("C") => {
                // Command row: cursor row when it holds the
                // command, else the row above; walk wrapped
                // rows up to the first.
                let screen_len = self.normal.screen.len();
                let total = self.history.len() + screen_len;
                let cursor_at = self.history.len() + self.y;
                fn row_at(at: usize, grid: &Grid) -> Option<&GridRow> {
                    if at < grid.history.len() {
                        grid.history.get(at)
                    } else {
                        grid.normal.screen.get(at - grid.history.len())
                    }
                }
                let mut at = cursor_at.min(total.saturating_sub(1));
                if !row_at(at, self).is_some_and(GridRow::has_content) {
                    // Blank row: the command row is the
                    // one above; on a blank first row
                    // there is none and v1 pends nothing
                    // (`start = -1`).
                    if at == 0 {
                        self.pending_command = None;
                        return;
                    }
                    at -= 1;
                }
                while at > 0 && row_at(at, self).is_some_and(|row| row.wrapped) {
                    at -= 1;
                }
                self.pending_command = row_at(at, self).map(|row| row.id);
            }
            Some("D") => {
                let Some(id) = self.pending_command.take() else {
                    return;
                };
                // No `;` at all marks nothing (v1
                // `split < 0` returns, pending already
                // cleared by the take); past it the
                // code is JS `Number(...)` gated by
                // `Number.isInteger`, so `D;` is 0 and
                // `D;0x10` is 16.
                let code = match parts.next() {
                    None => return,
                    Some(raw) => ExitCode::parse_js(raw),
                };
                let Some(code) = code else { return };
                for row in self.history.iter_mut().chain(self.normal.screen.iter_mut()) {
                    if row.id == id {
                        row.exit_code = Some(code);
                        return;
                    }
                }
            }
            _ => {}
        }
    }

    /// Mouse report bytes for one pointer event, when the
    /// program enabled tracking (v1 `mouse.ts` modes).
    /// `button` is the xterm code (0/1/2, 64/65 wheel).
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    #[expect(clippy::too_many_arguments, reason = "v1 terminalMouse event fields")]
    fn mouse_report(
        &self,
        button: u8,
        col: usize,
        row: usize,
        pressed: bool,
        motion: bool,
        mods: u8,
        px: f32,
        py: f32,
    ) -> Option<Vec<u8>> {
        let tracking = self.mouse_tracking;
        if tracking == 0 {
            return None;
        }
        if motion && tracking != 1002 && tracking != 1003 {
            return None;
        }
        if !pressed && !motion && tracking == 9 {
            return None;
        }
        // v1 `terminalMouse`: X10 (9) reports presses only
        // with no modifier bits; a legacy release is code 3
        // whatever button lifted; motion adds 32.
        let modifier = if tracking == 9 { 0 } else { mods };
        let base = if !pressed && !motion && !self.mouse_sgr {
            3
        } else {
            button
        };
        let code = base + if motion { 32 } else { 0 } + modifier;
        // SGR-pixels (1016): text-area pixel point
        // instead of the cell (v1 `terminalMouse`
        // px/py; v1 passes the window point, ours is
        // screen-relative as DECSET 1016 spells).
        #[expect(
            clippy::cast_possible_truncation,
            reason = "pixel point clamped non-negative"
        )]
        #[expect(clippy::cast_sign_loss, reason = "pixel point clamped non-negative")]
        let (x, y) = if self.mouse_pixels {
            (
                (px.max(0.0).floor() as usize) + 1,
                (py.max(0.0).floor() as usize) + 1,
            )
        } else {
            (col + 1, row + 1)
        };
        if self.mouse_sgr {
            let end = if pressed || motion { 'M' } else { 'm' };
            Some(format!("\u{1b}[<{code};{x};{y}{end}").into_bytes())
        } else {
            // The default encoding cannot address cells past
            // 223; xterm.js sends nothing then (v1).
            if code > 223 || x > 223 || y > 223 {
                return None;
            }
            Some(vec![
                0x1b,
                b'[',
                b'M',
                code + 32,
                u8::try_from(x + 32).unwrap_or(255),
                u8::try_from(y + 32).unwrap_or(255),
            ])
        }
    }

    /// Screen rows paint keeps: trailing blanks trimmed,
    /// the cursor row always kept.
    fn paint_screen_len(&self) -> usize {
        let screen = &self.buf().screen;
        let mut last = screen.len();
        while last > 0 {
            let row = &screen[last - 1];
            if !row.is_blank() || last - 1 == self.y {
                break;
            }
            last -= 1;
        }
        last
    }

    fn paint_row_count(&self) -> usize {
        let history = if self.alternate {
            0
        } else {
            self.history.len()
        };
        history + self.paint_screen_len()
    }

    fn paint_rows(&self) -> Vec<PaintRow> {
        self.paint_rows_range(0..usize::MAX)
    }

    /// Paint rows in `range` (history + trimmed screen);
    /// only those rows materialize runs.
    fn paint_rows_range(&self, range: std::ops::Range<usize>) -> Vec<PaintRow> {
        let history_len = if self.alternate {
            0
        } else {
            self.history.len()
        };
        let total = history_len + self.paint_screen_len();
        let start = range.start.min(total);
        let end = range.end.clamp(start, total);
        let mut rows: Vec<&GridRow> = Vec::with_capacity(end - start);
        for at in start..end {
            rows.push(if at < history_len {
                &self.history[at]
            } else {
                &self.buf().screen[at - history_len]
            });
        }
        rows.iter()
            .map(|row| {
                let mut runs: Vec<PaintRun> = Vec::new();
                for cell in &row.cells {
                    if cell.width == 0 {
                        if let Some(run) = runs.last_mut() {
                            run.columns += 1;
                        }
                        continue;
                    }
                    let text = if cell.text.is_empty() {
                        " ".to_string()
                    } else {
                        cell.text.clone()
                    };
                    match runs.last_mut() {
                        Some(run) if run.pen == cell.pen => {
                            run.text.push_str(&text);
                            run.columns += usize::from(cell.width);
                        }
                        _ => runs.push(PaintRun {
                            text,
                            pen: cell.pen.clone(),
                            columns: usize::from(cell.width),
                        }),
                    }
                }
                PaintRow {
                    runs,
                    exit_code: row.exit_code,
                }
            })
            .collect()
    }

    fn resolve(&self, color: TermColor) -> (u8, u8, u8) {
        match color {
            TermColor::Rgb(r, g, b) => (r, g, b),
            TermColor::Indexed(index) => self
                .palette_overrides
                .iter()
                .find(|(at, _)| *at == index)
                .map(|(_, rgb)| *rgb)
                .or_else(|| {
                    self.theme_ansi
                        .filter(|_| index < 16)
                        .map(|ansi| ansi[usize::from(index)])
                })
                .unwrap_or_else(|| palette_rgb(index)),
        }
    }
}

/// SGR extended colour tail: `5;n` or `2;r;g;b`.
/// Extended colour after SGR 38/48/58, v1
/// `extractColor`/`color`: modes 2 and 5 always
/// produce a colour (missing components read 0,
/// the palette index wraps `& 0xff`, RGB clamps at
/// 255); any other mode leaves the pen untouched
/// (`None`) but still consumes its tail — up to
/// five following params, six when the mode is 0
/// (v1's colour-space slot never opens). `-1` is
/// `sgr_params`' marker for a colon form whose
/// mode was already consumed there.
fn extended_color(params: &[i64]) -> (Option<TermColor>, usize) {
    let byte = |v: i64| u8::try_from(v.clamp(0, 255)).unwrap_or(0);
    match params {
        [-1, ..] => (None, 1),
        [5, n, ..] => (
            Some(TermColor::Indexed(u8::try_from(n & 0xff).unwrap_or(0))),
            2,
        ),
        [5] => (Some(TermColor::Indexed(0)), 2),
        [2, rest @ ..] => {
            let at = |i: usize| byte(rest.get(i).copied().unwrap_or(0));
            (
                Some(TermColor::Rgb(at(0), at(1), at(2))),
                if rest.len() >= 3 { 4 } else { params.len() + 1 },
            )
        }
        [0, ..] => (None, (params.len() + 1).min(6)),
        [_, ..] => (None, (params.len() + 1).min(5)),
        [] => (None, 1),
    }
}

/// CSI parameter list: `;` separated, empty = default 0
/// for SGR / 1 elsewhere handled by callers via `at`.
fn csi_params(raw: &str) -> Vec<i64> {
    if raw.is_empty() {
        return Vec::new();
    }
    raw.split(';')
        .map(|part| {
            part.split(':')
                .next()
                .and_then(|head| head.parse::<i64>().ok())
                .unwrap_or(0)
        })
        .collect()
}

fn param_at(params: &[i64], at: usize, default: i64) -> i64 {
    match params.get(at) {
        Some(0) | None => default,
        Some(value) => *value,
    }
}

/// SGR params with colon colour forms (`38:2::r:g:b`,
/// `38:5:n`) flattened; other colon subparams keep head.
fn sgr_params(raw: &str) -> Vec<i64> {
    let mut out = Vec::new();
    for part in raw.split(';') {
        let subs: Vec<&str> = part.split(':').collect();
        let head = subs
            .first()
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(0);
        if head == 4 && subs.len() > 1 {
            let style = subs[1].parse::<i64>().unwrap_or(1);
            out.push(1000 + if (0..=5).contains(&style) { style } else { 1 });
        } else if matches!(head, 38 | 48 | 58) && subs.len() > 1 {
            out.push(head);
            let nums: Vec<i64> = subs[1..]
                .iter()
                .map(|s| s.parse::<i64>().unwrap_or(0))
                .collect();
            match nums.first() {
                Some(5) => {
                    out.push(5);
                    out.push(nums.get(1).copied().unwrap_or(0));
                }
                Some(2) => {
                    out.push(2);
                    let rgb = if nums.len() >= 5 {
                        &nums[2..5]
                    } else {
                        &nums[1..]
                    };
                    for at in 0..3 {
                        out.push(rgb.get(at).copied().unwrap_or(0));
                    }
                }
                // Invalid colon mode: v1 consumes the
                // subparams and leaves the pen; `-1`
                // marks that for `extended_color` so
                // following `;` params still run.
                _ => out.push(-1),
            }
        } else {
            out.push(head);
        }
    }
    out
}

impl Session {
    fn reply(&mut self, text: &str) {
        self.pending_reply.extend_from_slice(text.as_bytes());
    }

    /// Answer a program query (DA, DSR, DECRQM, colours).
    /// Replayed scrollback never answers: the program
    /// that asked may be gone, and a stale reply lands
    /// as stray input at whatever runs now (v1
    /// `answer`). Focus reports are not answers and
    /// keep [`Self::reply`].
    fn answer(&mut self, text: &str) {
        if !self.replaying {
            self.reply(text);
        }
    }

    /// Applies one complete escape sequence (without the
    /// leading ESC) to the grid (v1 `vt.ts` dispatch).
    fn apply_escape(&mut self, sequence: &str) {
        if let Some(rest) = sequence.strip_prefix("\u{1b}[") {
            self.apply_csi(rest);
            return;
        }
        if let Some(rest) = sequence.strip_prefix("\u{1b}]") {
            // v1 clears the join width only when BEL
            // ends the OSC; ESC/ST termination leaves
            // it for what follows (CSI captures it in
            // `apply_csi`, an escape final clears it).
            if rest.ends_with('\u{7}') {
                self.grid.join_width = 0;
            }
            self.apply_osc(rest);
            return;
        }
        // v1 `escape` clears the join width.
        self.grid.join_width = 0;
        let mut chars = sequence.chars();
        chars.next(); // ESC
        match chars.next() {
            Some('7') => self.grid.save_cursor(),
            Some('8') => self.grid.restore_cursor(),
            Some('=') => self.grid.application_keypad = true,
            Some('>') => self.grid.application_keypad = false,
            Some('c') => {
                // RIS: v1 fullReset leaves the title (and
                // its stack, in the grid) standing.
                self.grid.full_reset();
                self.application_cursor = false;
                self.bracketed_paste = false;
                self.focus_reporting = false;
            }
            Some('D') => self.grid.index_down(),
            Some('E') => {
                self.grid.x = 0;
                self.grid.index_down();
            }
            Some('H') => self.grid.set_tab(TabStop::Set),
            Some('M') => self.grid.reverse_index(),
            // No ESC Z arm: v1 `escape` ignores it
            // (only CSI Z is cursor-back-tab there).
            Some('n') => self.grid.lock_shift(2),
            Some('o' | '|') => self.grid.lock_shift(3),
            Some('}') => self.grid.lock_shift(2),
            Some('~') => self.grid.lock_shift(1),
            Some(intermediate @ ('(' | ')' | '*' | '+' | '-' | '.' | '/')) => {
                if let Some(final_char) = chars.next() {
                    self.grid.designate(intermediate, final_char);
                }
            }
            Some('#') if chars.next() == Some('8') => {
                // DECALN (v1 `escape` '#8'): fill the
                // active screen's cells directly with
                // style-0 `E`, never through print, so
                // the pen, charset, insert mode and
                // history stand and no wrap/scroll can
                // fire. Row identity and exit marks
                // ride along (v1 rewrites chars/styles/
                // wrapped only); the active buffer's
                // scroll margins reset and the cursor
                // homes to (0, 0) even in origin mode.
                let cols = self.grid.cols;
                let rows = self.grid.rows;
                let buf = self.grid.buf_mut();
                for row in &mut buf.screen {
                    row.cells = vec![
                        Cell {
                            text: "E".to_owned(),
                            pen: Pen::default(),
                            width: 1,
                        };
                        cols
                    ];
                    row.wrapped = false;
                }
                buf.top = 0;
                buf.bottom = rows - 1;
                self.grid.x = 0;
                self.grid.y = 0;
            }
            _ => {}
        }
    }

    fn apply_csi(&mut self, rest: &str) {
        // v1 `csi`: capture then clear the join
        // width; only `b` reads the captured value.
        let joined = std::mem::take(&mut self.grid.join_width);
        let Some(final_byte) = rest.chars().last() else {
            return;
        };
        let body = &rest[..rest.len() - final_byte.len_utf8()];
        // v1 dispatch key is prefix + intermediates +
        // final (`?h`, `!p`, ` q`, `$p`, plain `m`):
        // a private prefix leads, parameter bytes
        // follow, intermediates trail them.
        let (prefix, body) = match body.strip_prefix(['<', '=', '>', '?']) {
            Some(stripped) => (&body[..1], stripped),
            None => ("", body),
        };
        let split = body
            .find(|ch| ('\u{20}'..='\u{2f}').contains(&ch))
            .unwrap_or(body.len());
        let (raw, inter) = body.split_at(split);
        let key = format!("{prefix}{inter}{final_byte}");
        let params = csi_params(raw);
        if key == "$p" || key == "?$p" {
            // v1 `requestMode`: flag = 1 set / 2 reset,
            // 3 permanently set, 4 permanently reset,
            // 0 unrecognised; ANSI `$p` has no `?`.
            let mode = param_at(&params, 0, 0);
            let flag = |on: bool| if on { 1 } else { 2 };
            let state = if prefix.is_empty() {
                match mode {
                    2 => 4,
                    4 => flag(self.grid.insert),
                    12 => 3,
                    20 => flag(self.grid.newline),
                    _ => 0,
                }
            } else {
                match mode {
                    1 => flag(self.application_cursor),
                    6 => flag(self.grid.origin),
                    7 => flag(self.grid.wrap),
                    8 => 3,
                    9 => flag(self.grid.mouse_tracking == 9),
                    12 => flag(self.grid.blink_option),
                    25 => flag(self.grid.cursor_visible),
                    45 => flag(self.grid.reverse_wrap),
                    47 | 1047 | 1049 => flag(self.grid.alternate),
                    66 => flag(self.grid.application_keypad),
                    67 => 4,
                    1000 => flag(self.grid.mouse_tracking == 1000),
                    1002 => flag(self.grid.mouse_tracking == 1002),
                    1003 => flag(self.grid.mouse_tracking == 1003),
                    1004 => flag(self.focus_reporting),
                    1005 => 4,
                    1006 => flag(self.grid.mouse_sgr),
                    1015 => 4,
                    1016 => flag(self.grid.mouse_pixels),
                    1048 => 1,
                    2004 => flag(self.bracketed_paste),
                    2026 => flag(self.grid.synchronized),
                    _ => 0,
                }
            };
            let mark = prefix;
            self.answer(&format!("\u{1b}[{mark}{mode};{state}$y"));
            return;
        }
        match key.as_str() {
            "?h" | "?l" => {
                let on = final_byte == 'h';
                for mode in &params {
                    match mode {
                        1 => self.application_cursor = on,
                        2004 => self.bracketed_paste = on,
                        1004 => {
                            self.focus_reporting = on;
                            if on {
                                self.reply(if self.focused { "\u{1b}[I" } else { "\u{1b}[O" });
                            }
                        }
                        _ => {
                            if let Some(reply) = self.grid.private_mode(*mode, on, self.focused) {
                                self.reply(&reply);
                            }
                        }
                    }
                }
            }
            "!p" => {
                self.grid.soft_reset();
                self.application_cursor = false;
                self.bracketed_paste = false;
            }
            " q" => {
                // DECSCUSR (v1 `cursorStyle`): 0 back to
                // the pane default, odd styles blink.
                let style = param_at(&params, 0, 0);
                if style == 0 {
                    self.grid.cursor_shape = CursorShape::Default;
                    self.grid.cursor_blink = None;
                } else {
                    self.grid.cursor_shape = if style <= 2 {
                        CursorShape::Block
                    } else if style <= 4 {
                        CursorShape::Underline
                    } else {
                        CursorShape::Bar
                    };
                    self.grid.cursor_blink = Some(style % 2 == 1);
                }
            }
            ">c" if params.first().copied().unwrap_or(0) == 0 => self.answer("\u{1b}[>0;276;0c"),
            "c" if params.first().copied().unwrap_or(0) == 0 => self.answer("\u{1b}[?1;2c"),
            // ICH/DCH/ECH (v1 `@`/`P`/`X`):
            // restrict first, so a pending-wrap
            // cursor lands on the last column and
            // stays there, not past the edge.
            "@" => {
                let n = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                self.grid.restrict_cursor();
                let (x, y) = (self.grid.x, self.grid.y);
                let pen = self.grid.erase_pen();
                self.grid.insert_cells(y, x, n, pen);
            }
            "A" => {
                let n = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                self.grid.move_cursor_vertical(n, true);
            }
            "B" => {
                let n = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                self.grid.move_cursor_vertical(n, false);
            }
            // VPA-relative (v1 `e`): plain moveCursor, no
            // margin clamp.
            "e" => {
                let n = param_at(&params, 0, 1);
                self.grid.move_cursor(0, n);
            }
            "C" | "a" => {
                let n = param_at(&params, 0, 1);
                self.grid.move_cursor(n, 0);
            }
            "D" => {
                let n = param_at(&params, 0, 1);
                self.grid.move_cursor(-n, 0);
            }
            "E" => {
                let n = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                self.grid.move_cursor_vertical(n, false);
                self.grid.x = 0;
            }
            "F" => {
                let n = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                self.grid.move_cursor_vertical(n, true);
                self.grid.x = 0;
            }
            "G" | "`" => {
                let n = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                let y = self.grid.y;
                self.grid.set_cursor(n.saturating_sub(1), y);
            }
            "H" | "f" => {
                let row = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                let col = usize::try_from(param_at(&params, 1, 1)).unwrap_or(1);
                self.grid
                    .set_cursor(col.saturating_sub(1), row.saturating_sub(1));
            }
            // CHT/CBT (v1 `I`/`Z`): a pending-wrap
            // cursor (`x == cols`) breaks without
            // moving; it is not clamped first.
            "I" => {
                if self.grid.x < self.grid.cols {
                    let n = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                    for _ in 0..n {
                        self.grid.x = self.grid.next_tab(self.grid.x);
                    }
                }
            }
            "Z" => {
                if self.grid.x < self.grid.cols {
                    let n = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                    for _ in 0..n {
                        self.grid.x = self.grid.prev_tab(self.grid.x);
                    }
                }
            }
            "J" | "?J" => self
                .grid
                .erase_display(params.first().copied().unwrap_or(0)),
            "K" | "?K" => self.grid.erase_line(params.first().copied().unwrap_or(0)),
            // IL/DL (v1 `L`/`M`): restrict first, inert
            // outside the margins, and the cursor homes
            // to column 0 after a line insert/delete.
            "L" | "M" => {
                self.grid.restrict_cursor();
                if self.grid.y >= self.grid.top() && self.grid.y <= self.grid.bottom() {
                    let n = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                    let bottom = self.grid.bottom();
                    for _ in 0..n {
                        let blank = self.grid.erase_blank_row(false);
                        if final_byte == 'L' {
                            self.grid.buf_mut().screen.remove(bottom);
                            let y = self.grid.y;
                            self.grid.buf_mut().screen.insert(y, blank);
                        } else {
                            let y = self.grid.y;
                            self.grid.buf_mut().screen.remove(y);
                            self.grid.buf_mut().screen.insert(bottom, blank);
                        }
                    }
                    self.grid.x = 0;
                }
            }
            "P" => {
                let n = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                self.grid.restrict_cursor();
                let (x, y) = (self.grid.x, self.grid.y);
                self.grid.delete_cells(y, x, n);
            }
            // SU (v1 `S`): splice inside the region;
            // scrolled-off rows do not enter scrollback
            // (only line-feed/index scrolling remembers).
            "S" => {
                let n = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                for _ in 0..n {
                    self.grid.scroll_up_region();
                }
            }
            // SD (v1 `T`): scrolls down however many
            // parameters ride along.
            "T" => {
                let n = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                for _ in 0..n {
                    self.grid.scroll_down_region();
                }
            }
            "X" => {
                let n = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                self.grid.restrict_cursor();
                let (x, y) = (self.grid.x, self.grid.y);
                self.grid.replace_cells(y, x, x + n);
            }
            "b" => {
                let n = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                self.grid.repeat_preceding(n, joined);
            }
            "d" => {
                let n = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                let y = if self.grid.origin {
                    self.grid.top() + n.saturating_sub(1)
                } else {
                    n.saturating_sub(1)
                };
                self.grid.y = y.min(self.grid.rows - 1);
                self.grid.restrict_cursor();
            }
            "g" => match params.first().copied().unwrap_or(0) {
                0 => self.grid.set_tab(TabStop::Clear),
                3 => {
                    // v1 `buf.tabs = []`, not a fill: the
                    // array itself goes, so a later
                    // resize seeds defaults from 0.
                    self.grid.buf_mut().tabs.clear();
                }
                _ => {}
            },
            "h" | "l" => {
                let on = final_byte == 'h';
                for mode in &params {
                    match mode {
                        4 => self.grid.insert = on,
                        20 => self.grid.newline = on,
                        _ => {}
                    }
                }
            }
            "m" => self.grid.sgr(&sgr_params(raw)),
            // DECXCPR (v1 `?n`): cursor position, raw
            // grid coordinates, `?` in the answer.
            "?n" => {
                if params.first().copied().unwrap_or(0) == 6 {
                    self.answer(&format!("\u{1b}[?{};{}R", self.grid.y + 1, self.grid.x + 1));
                }
            }
            "n" => match params.first().copied().unwrap_or(0) {
                5 => self.answer("\u{1b}[0n"),
                // DSR (v1 `n`): raw grid coordinates,
                // origin mode does not offset the row
                // (same answer as DECXCPR, minus `?`).
                6 => {
                    self.answer(&format!("\u{1b}[{};{}R", self.grid.y + 1, self.grid.x + 1));
                }
                _ => {}
            },
            "r" => {
                let top = usize::try_from(param_at(&params, 0, 1)).unwrap_or(1);
                // v1 `r`: a missing, zero, or past-screen
                // bottom means the last row, not no-op.
                let raw_bottom = param_at(&params, 1, 0);
                let bottom = if raw_bottom <= 0
                    || raw_bottom > i64::try_from(self.grid.rows).unwrap_or(24)
                {
                    self.grid.rows
                } else {
                    usize::try_from(raw_bottom).unwrap_or(self.grid.rows)
                };
                if top < bottom {
                    self.grid.buf_mut().top = top - 1;
                    self.grid.buf_mut().bottom = bottom - 1;
                    self.grid.set_cursor(0, 0);
                }
            }
            "s" => self.grid.save_cursor(),
            "u" => self.grid.restore_cursor(),
            // Window ops (v1 `windowOps`): only the
            // title forms (second param 0 or 2, missing
            // counts as 0) push/pop; the icon form (1)
            // and anything else is inert. Push records
            // the current title even when empty, capped
            // at 10 with the oldest dropped; pop on an
            // empty stack leaves the title alone.
            "t" => {
                let second = params.get(1).copied().unwrap_or(0);
                if matches!(second, 0 | 2) {
                    match params.first().copied().unwrap_or(0) {
                        22 => {
                            let title = self.title_override.clone().unwrap_or_default();
                            self.grid.title_stack.push(title);
                            if self.grid.title_stack.len() > 10 {
                                self.grid.title_stack.remove(0);
                            }
                        }
                        23 => {
                            if let Some(title) = self.grid.title_stack.pop() {
                                self.set_title(title);
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn apply_osc(&mut self, rest: &str) {
        let rest = rest.strip_suffix('\u{7}').unwrap_or(rest);
        let rest = rest.strip_suffix("\u{1b}\\").unwrap_or(rest);
        let (code, arg) = match rest.split_once(';') {
            Some((code, arg)) => (code, arg),
            None => (rest, ""),
        };
        match code {
            "0" | "2" => {
                self.set_title(arg.chars().take(200).collect());
            }
            // OSC 4 carries index;spec pairs, all of
            // them (v1 oscCommand loop), not just one.
            "4" => {
                let mut parts = arg.split(';');
                while let (Some(index), Some(spec)) = (parts.next(), parts.next()) {
                    let Ok(index) = index.parse::<u8>() else {
                        continue;
                    };
                    if spec == "?" {
                        let (r, g, b) = self.grid.resolve(TermColor::Indexed(index));
                        self.answer(&format!(
                            "\u{1b}]4;{index};rgb:{r:02x}{r:02x}/{g:02x}{g:02x}/{b:02x}{b:02x}\u{1b}\\"
                        ));
                    } else if let Some(rgb) = parse_xcolor(spec) {
                        self.grid.palette_overrides.retain(|(at, _)| *at != index);
                        self.grid.palette_overrides.push((index, rgb));
                    }
                }
            }
            "8" => {
                // OSC 8 ; params ; URI — empty URI clears.
                // No second `;` is inert in v1
                // (`oscCommand`: `at < 0` returns), so a
                // truncated form keeps the standing link
                // instead of clearing it.
                if let Some((_, uri)) = arg.split_once(';') {
                    self.grid.pen.link = if uri.is_empty() {
                        None
                    } else {
                        Some(uri.chars().take(2048).collect())
                    };
                }
            }
            // Successive specs walk 10 -> 11 -> 12
            // (v1 colorSlot loop): `OSC 10;fg;bg;cur`.
            "10" | "11" | "12" => {
                let first = code.parse::<u8>().unwrap_or(10);
                for (offset, spec) in arg.split(';').enumerate() {
                    let slot_code = first + u8::try_from(offset).unwrap_or(0);
                    if slot_code > 12 {
                        break;
                    }
                    let (slot, themed) = match slot_code {
                        10 => (&mut self.grid.fg_override, self.grid.theme_fg),
                        11 => (&mut self.grid.bg_override, None),
                        _ => (&mut self.grid.cursor_override, self.grid.theme_cursor),
                    };
                    if spec == "?" {
                        let (r, g, b) = slot.or(themed).unwrap_or(if slot_code == 11 {
                            (0, 0, 0)
                        } else {
                            (255, 255, 255)
                        });
                        self.answer(&format!(
                            "\u{1b}]{slot_code};rgb:{r:02x}{r:02x}/{g:02x}{g:02x}/{b:02x}{b:02x}\u{1b}\\"
                        ));
                    } else if let Some(rgb) = parse_xcolor(spec) {
                        *slot = Some(rgb);
                    }
                }
            }
            "104" => {
                if arg.is_empty() {
                    self.grid.palette_overrides.clear();
                } else {
                    // Every named index resets (v1 loop).
                    for part in arg.split(';') {
                        if let Ok(index) = part.parse::<u8>() {
                            self.grid.palette_overrides.retain(|(at, _)| *at != index);
                        }
                    }
                }
            }
            "110" => self.grid.fg_override = None,
            "111" => self.grid.bg_override = None,
            "112" => self.grid.cursor_override = None,
            "133" => self.grid.shell_mark(arg),
            _ => {}
        }
    }
}

/// X11 colour spec, v1 `parseColor`: `rgb:r/g/b`
/// (case-insensitive, 1-4 hex digits per channel,
/// exactly three) or `#rgb`/`#rrggbb`/`#rrrgggbbb`/
/// `#rrrrggggbbbb`. Each channel scales by its digit
/// count, rounded (`Math.round`), not truncated.
fn parse_xcolor(spec: &str) -> Option<(u8, u8, u8)> {
    fn scale(hex: &str) -> Option<u8> {
        if hex.is_empty() || hex.len() > 4 {
            return None;
        }
        let value = u32::from_str_radix(hex, 16).ok()?;
        let max = (1u32 << (hex.len() * 4)) - 1;
        u8::try_from((value * 255 + max / 2) / max).ok()
    }
    if let Some(hex) = spec.strip_prefix('#') {
        if hex.len() % 3 != 0 || hex.len() > 12 || hex.is_empty() {
            return None;
        }
        let size = hex.len() / 3;
        return Some((
            scale(hex.get(..size)?)?,
            scale(hex.get(size..size * 2)?)?,
            scale(hex.get(size * 2..)?)?,
        ));
    }
    let body = spec.get(4..).filter(|_| {
        spec.get(..4)
            .is_some_and(|head| head.eq_ignore_ascii_case("rgb:"))
    })?;
    let parts: Vec<&str> = body.split('/').collect();
    if parts.len() != 3 {
        return None;
    }
    Some((scale(parts[0])?, scale(parts[1])?, scale(parts[2])?))
}

/// Zero-width ranges, verbatim from v1 `width.ts`
/// (xterm.js Unicode 6 table).
const ZERO_WIDTH: &[(u32, u32)] = &[
    (0x0, 0x1f),
    (0x7f, 0x9f),
    (0x300, 0x36f),
    (0x483, 0x486),
    (0x488, 0x489),
    (0x591, 0x5bd),
    (0x5bf, 0x5bf),
    (0x5c1, 0x5c2),
    (0x5c4, 0x5c5),
    (0x5c7, 0x5c7),
    (0x600, 0x603),
    (0x610, 0x615),
    (0x64b, 0x65e),
    (0x670, 0x670),
    (0x6d6, 0x6e4),
    (0x6e7, 0x6e8),
    (0x6ea, 0x6ed),
    (0x70f, 0x70f),
    (0x711, 0x711),
    (0x730, 0x74a),
    (0x7a6, 0x7b0),
    (0x7eb, 0x7f3),
    (0x901, 0x902),
    (0x93c, 0x93c),
    (0x941, 0x948),
    (0x94d, 0x94d),
    (0x951, 0x954),
    (0x962, 0x963),
    (0x981, 0x981),
    (0x9bc, 0x9bc),
    (0x9c1, 0x9c4),
    (0x9cd, 0x9cd),
    (0x9e2, 0x9e3),
    (0xa01, 0xa02),
    (0xa3c, 0xa3c),
    (0xa41, 0xa42),
    (0xa47, 0xa48),
    (0xa4b, 0xa4d),
    (0xa70, 0xa71),
    (0xa81, 0xa82),
    (0xabc, 0xabc),
    (0xac1, 0xac5),
    (0xac7, 0xac8),
    (0xacd, 0xacd),
    (0xae2, 0xae3),
    (0xb01, 0xb01),
    (0xb3c, 0xb3c),
    (0xb3f, 0xb3f),
    (0xb41, 0xb43),
    (0xb4d, 0xb4d),
    (0xb56, 0xb56),
    (0xb82, 0xb82),
    (0xbc0, 0xbc0),
    (0xbcd, 0xbcd),
    (0xc3e, 0xc40),
    (0xc46, 0xc48),
    (0xc4a, 0xc4d),
    (0xc55, 0xc56),
    (0xcbc, 0xcbc),
    (0xcbf, 0xcbf),
    (0xcc6, 0xcc6),
    (0xccc, 0xccd),
    (0xce2, 0xce3),
    (0xd41, 0xd43),
    (0xd4d, 0xd4d),
    (0xdca, 0xdca),
    (0xdd2, 0xdd4),
    (0xdd6, 0xdd6),
    (0xe31, 0xe31),
    (0xe34, 0xe3a),
    (0xe47, 0xe4e),
    (0xeb1, 0xeb1),
    (0xeb4, 0xeb9),
    (0xebb, 0xebc),
    (0xec8, 0xecd),
    (0xf18, 0xf19),
    (0xf35, 0xf35),
    (0xf37, 0xf37),
    (0xf39, 0xf39),
    (0xf71, 0xf7e),
    (0xf80, 0xf84),
    (0xf86, 0xf87),
    (0xf90, 0xf97),
    (0xf99, 0xfbc),
    (0xfc6, 0xfc6),
    (0x102d, 0x1030),
    (0x1032, 0x1032),
    (0x1036, 0x1037),
    (0x1039, 0x1039),
    (0x1058, 0x1059),
    (0x1160, 0x11ff),
    (0x135f, 0x135f),
    (0x1712, 0x1714),
    (0x1732, 0x1734),
    (0x1752, 0x1753),
    (0x1772, 0x1773),
    (0x17b4, 0x17b5),
    (0x17b7, 0x17bd),
    (0x17c6, 0x17c6),
    (0x17c9, 0x17d3),
    (0x17dd, 0x17dd),
    (0x180b, 0x180d),
    (0x18a9, 0x18a9),
    (0x1920, 0x1922),
    (0x1927, 0x1928),
    (0x1932, 0x1932),
    (0x1939, 0x193b),
    (0x1a17, 0x1a18),
    (0x1b00, 0x1b03),
    (0x1b34, 0x1b34),
    (0x1b36, 0x1b3a),
    (0x1b3c, 0x1b3c),
    (0x1b42, 0x1b42),
    (0x1b6b, 0x1b73),
    (0x1dc0, 0x1dca),
    (0x1dfe, 0x1dff),
    (0x200b, 0x200f),
    (0x202a, 0x202e),
    (0x2060, 0x2063),
    (0x206a, 0x206f),
    (0x20d0, 0x20ef),
    (0x302a, 0x302f),
    (0x3099, 0x309a),
    (0xa806, 0xa806),
    (0xa80b, 0xa80b),
    (0xa825, 0xa826),
    (0xfb1e, 0xfb1e),
    (0xfe00, 0xfe0f),
    (0xfe20, 0xfe23),
    (0xfeff, 0xfeff),
    (0xfff9, 0xfffb),
    (0x10a01, 0x10a03),
    (0x10a05, 0x10a06),
    (0x10a0c, 0x10a0f),
    (0x10a38, 0x10a3a),
    (0x10a3f, 0x10a3f),
    (0x1d167, 0x1d169),
    (0x1d173, 0x1d182),
    (0x1d185, 0x1d18b),
    (0x1d1aa, 0x1d1ad),
    (0x1d242, 0x1d244),
    (0xe0001, 0xe0001),
    (0xe0020, 0xe007f),
    (0xe0100, 0xe01ef),
];
/// Double-width ranges (v1 `width.ts`).
const DOUBLE_WIDTH: &[(u32, u32)] = &[
    (0x1100, 0x115f),
    (0x2329, 0x232a),
    (0x2e80, 0x3029),
    (0x3030, 0x303e),
    (0x3040, 0x3098),
    (0x309b, 0xa4cf),
    (0xac00, 0xd7a3),
    (0xf900, 0xfaff),
    (0xfe10, 0xfe19),
    (0xfe30, 0xfe6f),
    (0xff00, 0xff60),
    (0xffe0, 0xffe6),
    (0x20000, 0x2fffd),
    (0x30000, 0x3fffd),
];

fn in_ranges(table: &[(u32, u32)], code: u32) -> bool {
    table
        .binary_search_by(|&(lo, hi)| {
            if code < lo {
                std::cmp::Ordering::Greater
            } else if code > hi {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

/// Cell width (v1 `codeWidth`): zero for marks/controls,
/// two for East Asian wide, one otherwise.
fn char_width(ch: char) -> usize {
    let code = ch as u32;
    if code < 127 {
        return usize::from(code >= 32);
    }
    if in_ranges(ZERO_WIDTH, code) {
        0
    } else if in_ranges(DOUBLE_WIDTH, code) {
        2
    } else {
        1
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
    /// Panel history asks not yet settled (v1
    /// `historySettled !== historyKey`): the announcer
    /// speaks searching while any stands, so a stale
    /// count never stands for the new filter.
    history_asks: usize,
    /// Requests queued for the daemon client.
    pub outbox: Vec<Out>,
    /// Thread scope the pane last listed for.
    scope: Option<Option<String>>,
    /// Seeded parity scene: never dial, never queue.
    seeded: bool,
    /// Screen holds keyboard focus (view-told); focus
    /// reporting answers against it.
    focused: bool,
    /// Wheel remainder toward the next reported notch
    /// (v1 `wheelDelta`).
    wheel_delta: f32,
    /// Alternate-screen wheel remainder toward the next
    /// arrow key (v1 `arrowDelta`).
    arrow_delta: f32,
    /// Fitted pane size from the last layout report;
    /// `(0, 0)` = not laid out yet, read as
    /// [`COLS`]/[`ROWS`] (the seeded geometry).
    pane: (u16, u16),
    /// Visibility vote last sent on this connection;
    /// `None` = fresh connection, nothing voted yet
    /// (the daemon starts a connection visible, v1).
    voted_visible: Option<bool>,
    /// Activity setting last sent on this connection.
    activity_applied: Option<bool>,
    /// Reader is looking at the active tab right now
    /// (pane open, window visible + focused; caller
    /// told). Viewing settles markers/notices silently.
    viewing: bool,
    /// Output episodes per terminal (v1 attention).
    episodes: Vec<(String, Episode)>,
    /// Unseen outcomes per terminal: the tab marker.
    unseen: Vec<(String, Outcome)>,
    /// Notices waiting for the caller to announce.
    pub notices: Vec<Notice>,
    /// Agent CLI (kind + display) per create in
    /// flight, FIFO: the settle stamps its session
    /// (v1 `kinds` map, set on create answer).
    pending_cli: std::collections::VecDeque<Option<(String, String)>>,
    /// Window occluded/minimized (caller told): the
    /// blink interval skips its toggle (v1
    /// `isWindowVisible` check inside the timer).
    window_hidden: bool,
    /// Paste-guard epoch (v1 `pasteGuard.ts`): a
    /// paste belongs to the moment and surface it
    /// was invoked on, so blur, window hide, or
    /// unmount while the clipboard read is pending
    /// drops the result instead of sending stale
    /// text into a terminal the person has left.
    /// Refocusing or showing again does not revive
    /// it; pasting again reads the clipboard fresh.
    paste_epoch: u64,
    /// Host reduced-motion preference (caller told
    /// from the view's `Cx`): the cursor stays solid
    /// and the blink timer stops (v1 `REDUCED_MOTION`).
    reduced_motion: bool,
    /// Tabs whose program exited, with the epoch-ms
    /// deadline they close themselves at (v1 Screen
    /// `closing` timer: 600 ms after `terminal.exited`
    /// the tab closes, last one reopening a fresh
    /// shell). Listed-dead tabs never queue here: v1
    /// only the notification arms the timer.
    exit_closes: Vec<(String, u64)>,
    /// Suggested commands inserted at a prompt without
    /// running, per terminal (v1 `suggestion.ts`
    /// registry): the bar names it until the line is
    /// edited, run, pasted over, picked over from
    /// history, or the terminal exits. Keyed by id,
    /// not held on the session: the insert arrives
    /// from outside the pane, before its tab lists.
    suggestions: Vec<(String, String)>,
}

/// One sustained-output episode (v1 attention
/// `Episode`): first/last report ms + byte total.
#[derive(Debug, Clone, Copy)]
struct Episode {
    first_ms: u64,
    last_ms: u64,
    bytes: u64,
}

/// v1 attention thresholds (`terminal/attention.ts`):
/// a shell command must run 30s to be news; output
/// must span 20s and 512 bytes, then stay quiet 10s.
const COMMAND_MIN_MS: u64 = 30_000;
const SUSTAINED_MS: u64 = 20_000;
const SUSTAINED_BYTES: u64 = 512;
const QUIET_MS: u64 = 10_000;
/// Exited-tab self-close delay (v1 Screen `closing`
/// timer, 600 ms: long enough to read the exit line).
const EXIT_CLOSE_MS: u64 = 600;

/// Columns/rows xterm.js picks for a host of this size
/// (v1 `fitTerminal`, CELL 7 / ROW 21.5): pane padding
/// 12, xterm padding 12/10, 14px scrollbar reserved.
pub fn fit_terminal(width: f32, height: f32) -> (u16, u16) {
    let host_w = (width - 24.0).round().max(0.0);
    let host_h = (height - 12.0).round();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "fitted size clamped to the grid range next"
    )]
    let cols = (((host_w - 24.0 - 14.0) / 7.0).floor() as i32).clamp(2, 512);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "fitted size clamped to the grid range next"
    )]
    let rows = (((host_h - 20.0) / 21.5).floor() as i32).clamp(1, 256);
    (
        u16::try_from(cols).unwrap_or(COLS),
        u16::try_from(rows).unwrap_or(ROWS),
    )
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
            // The recorded scene's tab reads `zsh`.
            tab_title: Some("zsh".to_owned()),
            grid: Grid::new(COLS, ROWS),
            decoder: Utf8Decoder::default(),
            pending_escape: String::new(),
            pending_reply: Vec::new(),
            focused: false,
            replaying: false,
            selection: None,
            selecting: false,
            find_match: None,
            pressed_button: None,
            held_frame: None,
            cli: None,
            blink_on: true,
            blink_at: 0.0,
            tick_now: 0.0,
            announced_up_to: 0,
            pending_announcement: Vec::new(),
            announcement: String::new(),
            announce_due: None,
            pending_recall: None,
            recall_due: None,
            write_notified: false,
        }];
        self.active = Some(String::new());
    }

    /// Thread scope the pane listed for, when scoped
    /// (v1 Terminal `threadId` prop).
    pub fn scope_thread(&self) -> Option<&str> {
        self.scope.as_ref().and_then(|scope| scope.as_deref())
    }

    /// Explain/fix staging context ask (v1
    /// `stageAsk` history leg). Seeded scenes never
    /// dial; the caller stages without context then.
    pub fn ask_staging_history(&mut self, thread_id: &str) {
        if self.seeded {
            return;
        }
        self.outbox.push(Out::AskHistory {
            thread_id: thread_id.to_owned(),
        });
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
    /// Fresh connection: it starts visible with reports
    /// on at the daemon, so both votes re-send (v1
    /// onOpen + link re-apply).
    pub fn connection_reset(&mut self) {
        self.voted_visible = None;
        self.activity_applied = None;
    }

    pub fn relist(&mut self) {
        self.connection_reset();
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
        self.connection_reset();
        for session in &mut self.sessions {
            session.subscribed = false;
        }
        // A create in flight died with the socket (v1
        // `busy` clears in `finally`): the next pick
        // must not stay blocked behind it.
        self.pending_cli.clear();
        self.loading = false;
    }

    /// New-terminal button: ask the daemon; the tab appears
    /// when it answers, never faked locally.
    pub fn create(&mut self) {
        self.create_command(None, None);
    }

    /// Agent-CLI menu pick (v1 `create([binary_path],
    /// kind)`): a new tab running that CLI.
    pub fn create_cli(&mut self, kind: &str, display_name: &str, binary_path: &str) {
        self.create_command(
            Some(vec![binary_path.to_owned()]),
            Some((kind.to_owned(), display_name.to_owned())),
        );
    }

    fn create_command(&mut self, command: Option<Vec<String>>, cli: Option<(String, String)>) {
        // One create in flight (v1 `busy`): a second
        // pick while the daemon answers opens no tab.
        if self.seeded || !self.pending_cli.is_empty() {
            return;
        }
        self.loading = true;
        self.error = None;
        let (cols, rows) = self.pane_size();
        self.pending_cli.push_back(cli);
        self.outbox.push(Out::Create {
            thread_id: self.scope.clone().flatten(),
            cols: cols.max(20),
            rows,
            command,
        });
    }

    /// Tab label at `index`: an agent-CLI tab reads
    /// `{display} {n}` among its kind (v1
    /// TerminalPane `label`); shells read through
    /// `Session::label_at`.
    pub fn tab_label(&self, index: usize) -> String {
        let Some(session) = self.sessions.get(index) else {
            return String::new();
        };
        match &session.cli {
            Some((kind, display)) => {
                let n = self.sessions[..=index]
                    .iter()
                    .filter(|s| s.cli.as_ref().is_some_and(|(k, _)| k == kind))
                    .count();
                format!("{display} {n}")
            }
            None => session.label_at(index),
        }
    }

    /// Tab picked. Looking at it clears its marker
    /// (v1 `terminalAttention.viewed`). The screen
    /// remounts per tab in v1, so its cursor starts
    /// uninitialized and solid until focus lands.
    pub fn select(&mut self, index: usize) {
        if let Some(session) = self.sessions.get(index) {
            // The screen remounts per tab in v1, so a
            // switch starts a fresh write-notice budget
            // (`createWriteNotice` per mount); picking
            // the tab already shown remounts nothing.
            let switched = self.active.as_deref() != Some(session.info.id.as_str());
            self.active = Some(session.info.id.clone());
            let id = session.info.id.clone();
            self.unseen.retain(|(seen, _)| *seen != id);
            if let Some(session) = self.sessions.get_mut(index) {
                if switched {
                    session.write_notified = false;
                }
                session.grid.cursor_initialized = false;
                session.restart_blink();
                session.reset_announcer();
            }
            // v1 fits the PTY to the pane before the
            // replay starts (`attach`), so scrollback
            // draws at the width it is shown at.
            self.ensure_pane_size(index);
            self.ensure_subscribed(index);
        }
    }

    /// Window visibility for the blink timer (v1
    /// `isWindowVisible` inside the interval).
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn set_window_visible(&mut self, visible: bool) {
        // Hiding drops a pending paste (v1
        // `onWindowVisibility` -> `pasteGuard.invalidate`);
        // showing again does not revive it. The caller
        // reports visibility every tick, so only the
        // transition into hidden invalidates.
        if !visible && !self.window_hidden {
            self.invalidate_pastes();
        }
        self.window_hidden = !visible;
    }

    /// Ticket for a paste starting now (v1
    /// `pasteGuard.run` captures the epoch): deliver
    /// only while [`Self::paste_fresh`] still holds.
    #[must_use]
    pub fn paste_ticket(&self) -> u64 {
        self.paste_epoch
    }

    /// Whether no blur/hide/unmount has dropped the
    /// paste `ticket` was taken for (v1 `stale()`).
    #[must_use]
    pub fn paste_fresh(&self, ticket: u64) -> bool {
        ticket == self.paste_epoch
    }

    /// Drop every paste started before this (v1
    /// `pasteGuard.invalidate`): blur, window hide,
    /// or the pane unmounting.
    pub fn invalidate_pastes(&mut self) {
        self.paste_epoch = self.paste_epoch.wrapping_add(1);
    }

    /// Whether the active cursor is blinking: the
    /// caller keeps polling while it is.
    pub fn blink_active(&self) -> bool {
        self.focused
            && self
                .active_session()
                .is_some_and(|session| session.cursor_blinking(true, self.reduced_motion))
    }

    /// Host reduced-motion preference, told by the
    /// view (the only place Rune's `Cx` signal
    /// exists): solid cursor, no blink timer.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn set_reduced_motion(&mut self, reduced_motion: bool) {
        self.reduced_motion = reduced_motion;
    }

    /// Blink tick for the active session; true when
    /// paint changed.
    pub fn tick_blink(&mut self, now: f64) -> bool {
        let focused = self.focused;
        let visible = !self.window_hidden;
        let reduced_motion = self.reduced_motion;
        match self.active_session_mut() {
            Some(session) => session.tick_blink(now, focused, visible, reduced_motion),
            None => false,
        }
    }

    /// The fitted pane size; seeded geometry until the
    /// first layout report lands.
    pub fn pane_size(&self) -> (u16, u16) {
        if self.pane.0 == 0 {
            (COLS, ROWS)
        } else {
            self.pane
        }
    }

    /// Host laid out at this size (v1 `fit()` on
    /// bounds change): refit the grid and tell the
    /// daemon, only when the fitted size changed.
    /// Seeded scenes never resize (parity geometry).
    pub fn resize_pane(&mut self, width: f32, height: f32) {
        if self.seeded || width <= 0.0 || height <= 0.0 {
            return;
        }
        let size = fit_terminal(width, height);
        if size == self.pane_size() {
            self.pane = size;
            return;
        }
        self.pane = size;
        if let Some(at) = self
            .active
            .as_ref()
            .and_then(|id| self.sessions.iter().position(|s| &s.info.id == id))
        {
            self.ensure_pane_size(at);
        }
    }

    /// Vote this window's visibility (v1
    /// `voteVisibility`): feature-gated by the caller,
    /// deduped per connection, re-sent after a
    /// reconnect clears the applied vote.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn vote_visibility(&mut self, visible: bool, supported: bool) {
        if self.seeded || !supported || self.voted_visible == Some(visible) {
            return;
        }
        self.voted_visible = Some(visible);
        self.outbox.push(Out::Visibility { visible });
    }

    /// Opt this connection into activity reports (v1
    /// `terminals.activity.set` gate): the local
    /// machine is always shown, so reports stay on;
    /// deduped per connection like the vote.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn set_activity(&mut self, enabled: bool, supported: bool) {
        if self.seeded || !supported || self.activity_applied == Some(enabled) {
            return;
        }
        self.activity_applied = Some(enabled);
        self.outbox.push(Out::ActivitySet { enabled });
    }

    /// Caller-told viewing state (pane open + window
    /// visible/focused). Becoming viewing clears the
    /// active tab's marker (v1 settle tick).
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn set_viewing(&mut self, viewing: bool) {
        self.viewing = viewing;
        if viewing && let Some(active) = self.active.clone() {
            self.unseen.retain(|(id, _)| *id != active);
        }
    }

    /// The marker a tab carries until viewed, if any.
    pub fn marker(&self, terminal_id: &str) -> Option<&'static str> {
        self.unseen
            .iter()
            .find(|(id, _)| id == terminal_id)
            .map(|(_, outcome)| outcome.marker())
    }

    /// An output episode is open or an exited tab is
    /// counting down to its self-close: poll must keep
    /// ticking for the quiet / exit-close checks.
    pub fn needs_attention_tick(&self) -> bool {
        !self.episodes.is_empty() || !self.exit_closes.is_empty()
    }

    /// Exited tabs close themselves at their deadline
    /// (v1 `onExit` -> `close(id)`, last tab reopening
    /// a fresh shell through [`Self::close_tab`]).
    /// True when a tab closed, so the caller repaints.
    pub fn tick_exit_closes(&mut self, now_ms: u64) -> bool {
        let mut closed = false;
        let mut keep = Vec::new();
        for (id, deadline) in std::mem::take(&mut self.exit_closes) {
            if now_ms < deadline {
                keep.push((id, deadline));
                continue;
            }
            if let Some(at) = self.sessions.iter().position(|s| s.info.id == id) {
                closed |= self.close_tab(at);
            }
        }
        self.exit_closes = keep;
        closed
    }

    /// Quiet check (v1 attention `tick`, 1s timer):
    /// sustained output gone quiet announces once per
    /// episode; the viewed terminal settles silently.
    pub fn tick_attention(&mut self, now_ms: u64) {
        let mut notices = Vec::new();
        let mut keep = Vec::new();
        for (id, episode) in std::mem::take(&mut self.episodes) {
            if now_ms.saturating_sub(episode.last_ms) < QUIET_MS {
                keep.push((id, episode));
                continue;
            }
            let viewing = self.viewing && self.active.as_deref() == Some(&id);
            if viewing
                || episode.last_ms.saturating_sub(episode.first_ms) < SUSTAINED_MS
                || episode.bytes < SUSTAINED_BYTES
            {
                continue;
            }
            if let Some(notice) = self.announce(
                &id,
                Outcome::Idle,
                "Output stopped. It may have finished.".to_owned(),
            ) {
                notices.push(notice);
            }
        }
        self.episodes = keep;
        self.notices.extend(notices);
    }

    /// Record an unseen outcome + build its notice,
    /// unless the reader is looking at that terminal
    /// (then it settles silently, marker included).
    fn announce(&mut self, terminal_id: &str, outcome: Outcome, body: String) -> Option<Notice> {
        let session = self.sessions.iter().find(|s| s.info.id == terminal_id)?;
        let notice = Notice {
            terminal_id: terminal_id.to_owned(),
            thread_id: session.info.thread_id.clone(),
            title: session.notice_name(),
            body,
        };
        if self.viewing && self.active.as_deref() == Some(terminal_id) {
            self.unseen.retain(|(id, _)| id != terminal_id);
            return None;
        }
        self.unseen.retain(|(id, _)| id != terminal_id);
        self.unseen.push((terminal_id.to_owned(), outcome));
        Some(notice)
    }

    /// Fold one activity report (v1 `onActivity`):
    /// unknown terminals (sign-in sheet, agent runs)
    /// never announce; there is no tab to focus.
    fn apply_activity(&mut self, terminal_id: &str, kind: ActivityKind, now_ms: u64) {
        if !self.sessions.iter().any(|s| s.info.id == terminal_id) {
            return;
        }
        match kind {
            ActivityKind::Output { bytes } => {
                match self.episodes.iter_mut().find(|(id, _)| id == terminal_id) {
                    // Output extends the open episode,
                    // unless the gap already reached the
                    // quiet window: then it starts a new
                    // episode (v1 `output`), so a program
                    // logging every quarter minute never
                    // accumulates a span even when the 1s
                    // quiet tick was paused (hidden window).
                    Some((_, episode)) if now_ms.saturating_sub(episode.last_ms) >= QUIET_MS => {
                        *episode = Episode {
                            first_ms: now_ms,
                            last_ms: now_ms,
                            bytes,
                        };
                    }
                    Some((_, episode)) => {
                        episode.last_ms = now_ms;
                        episode.bytes = episode.bytes.saturating_add(bytes);
                    }
                    None => self.episodes.push((
                        terminal_id.to_owned(),
                        Episode {
                            first_ms: now_ms,
                            last_ms: now_ms,
                            bytes,
                        },
                    )),
                }
            }
            ActivityKind::CommandFinished {
                exit_code,
                duration_ms,
            } => {
                self.episodes.retain(|(id, _)| id != terminal_id);
                if duration_ms < COMMAND_MIN_MS {
                    return;
                }
                let failed = exit_code.is_some_and(|code| code != 0);
                let body = if failed {
                    format!(
                        "Command failed with exit code {}.",
                        exit_code.unwrap_or_default()
                    )
                } else {
                    "Command finished.".to_owned()
                };
                let outcome = if failed {
                    Outcome::Failed
                } else {
                    Outcome::Done
                };
                if let Some(notice) = self.announce(terminal_id, outcome, body) {
                    self.notices.push(notice);
                }
            }
            ActivityKind::Exited { exit_code } => {
                self.episodes.retain(|(id, _)| id != terminal_id);
                if let Some(session) = self.sessions.iter_mut().find(|s| s.info.id == terminal_id)
                    && session.info.alive
                {
                    session.info.alive = false;
                    session.info.exit_code = exit_code;
                    session.exit_line(exit_code);
                }
                let failed = exit_code.is_some_and(|code| code != 0);
                let body = match (failed, exit_code) {
                    (true, Some(code)) => format!("Failed with exit code {code}."),
                    (false, None) => "Exited.".to_owned(),
                    _ => "Finished.".to_owned(),
                };
                let outcome = if failed {
                    Outcome::Failed
                } else {
                    Outcome::Done
                };
                if let Some(notice) = self.announce(terminal_id, outcome, body) {
                    self.notices.push(notice);
                }
            }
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

    /// Raw bytes for one named alive session (Paste
    /// from… settles after the pick, so the tab active
    /// then may not be the one the menu opened on).
    /// False when that session is gone or exited.
    pub fn send_raw_to(&mut self, terminal_id: &str, bytes: &[u8]) -> bool {
        if bytes.is_empty() || self.seeded || terminal_id.is_empty() {
            return false;
        }
        let alive = self
            .sessions
            .iter()
            .any(|s| s.info.id == terminal_id && s.info.alive);
        if !alive {
            return false;
        }
        self.queue_input(terminal_id, bytes, None);
        true
    }

    /// Bracketed-paste mode of one named session.
    pub fn bracketed_paste_of(&self, terminal_id: &str) -> bool {
        self.sessions
            .iter()
            .find(|s| s.info.id == terminal_id)
            .is_some_and(|s| s.bracketed_paste)
    }

    /// Remember a suggested command now sitting
    /// un-run at `terminal_id`'s prompt, replacing any
    /// earlier suggestion there (v1
    /// `noteInsertedSuggestion`). Nothing is sent;
    /// the insert path types the line itself.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "v1 suggestion insert surface wiring owed; bar and clearing landed r93"
        )
    )]
    pub fn note_inserted_suggestion(&mut self, terminal_id: &str, text: &str) {
        if let Some(slot) = self
            .suggestions
            .iter_mut()
            .find(|(id, _)| id == terminal_id)
        {
            slot.1 = text.to_owned();
        } else {
            self.suggestions
                .push((terminal_id.to_owned(), text.to_owned()));
        }
    }

    /// The un-run suggestion at `terminal_id`'s
    /// prompt, if one is still marked (v1
    /// `suggestionFor`).
    #[must_use]
    pub fn suggestion_for(&self, terminal_id: &str) -> Option<&str> {
        self.suggestions
            .iter()
            .find(|(id, _)| id == terminal_id)
            .map(|(_, text)| text.as_str())
    }

    /// Drop the marker: the line was edited, run,
    /// pasted over, or the terminal exited (v1
    /// `clearSuggestion`).
    pub fn clear_suggestion(&mut self, terminal_id: &str) {
        self.suggestions.retain(|(id, _)| id != terminal_id);
    }

    /// The active terminal's marked suggestion while
    /// it still runs: what the bar paints (v1
    /// `suggestion && exit === null`).
    #[must_use]
    pub fn active_suggestion(&self) -> Option<&str> {
        let session = self.active_session()?;
        if !session.info.alive {
            return None;
        }
        self.suggestion_for(&session.info.id)
    }

    /// One pointer event against the active session,
    /// encoded when the program enabled mouse tracking
    /// (v1 `terminalMouse`); the pane's drag/hover/wheel
    /// handlers feed it cell coordinates (round10). Shift
    /// and ⌘ never reach here: shift selects text instead
    /// (v1 override), ⌘ is the app's. `mods` carries the
    /// xterm modifier bits (Alt 8, Ctrl 16).
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    #[expect(clippy::too_many_arguments, reason = "v1 terminalMouse event fields")]
    pub fn send_mouse(
        &mut self,
        button: u8,
        col: usize,
        row: usize,
        pressed: bool,
        motion: bool,
        mods: u8,
        px: f32,
        py: f32,
    ) -> bool {
        let Some(bytes) = self.active_session().and_then(|session| {
            session.mouse_report(button, col, row, pressed, motion, mods, px, py)
        }) else {
            return false;
        };
        self.send_raw(&bytes)
    }

    /// Wheel over the screen (v1 `reportMouse` wheel leg):
    /// alternate screen without tracking turns the wheel
    /// into cursor keys (three lines a notch, trackpad
    /// bursts softened, cap 20); tracking reports wheel
    /// buttons 64/65, one report per accumulated notch
    /// (precise deltas by row height, line deltas by the
    /// bridge's 20px line, cap 20). True when consumed;
    /// false lets the pane scroll its scrollback. `dy` is
    /// Rune's content delta (positive = content moves
    /// down = wheel up toward older output); v1's DOM
    /// deltaY is the opposite sign, flipped here once.
    pub fn send_wheel(&mut self, wheel: Wheel) -> bool {
        let Wheel {
            col,
            row,
            dy,
            precise,
            shift,
            mods,
            px,
            py,
        } = wheel;
        let Some((alternate, tracking, application_cursor)) =
            self.active_session().map(|session| {
                (
                    session.alternate_screen(),
                    session.mouse_tracking(),
                    session.application_cursor,
                )
            })
        else {
            return false;
        };
        let delta_y = -dy;
        if delta_y == 0.0 || shift {
            return false;
        }
        if alternate && tracking == 0 {
            // v1: pixels = precise ? deltaY : deltaY * 20;
            // amount = pixels / ROW (21.5), softened under
            // 50px; whole arrows sent, remainder kept.
            let pixels = if precise { delta_y } else { delta_y * 20.0 };
            let mut amount = pixels / 21.5;
            if pixels.abs() < 50.0 {
                amount *= 0.3;
            }
            self.arrow_delta += amount;
            #[expect(clippy::cast_possible_truncation, reason = "notch count, capped next")]
            let count = (self.arrow_delta.abs().floor() as i32).min(20);
            self.arrow_delta %= 1.0;
            if count > 0 {
                let prefix: &[u8] = if application_cursor {
                    b"\x1bO"
                } else {
                    b"\x1b["
                };
                let arrow = if pixels > 0.0 { b'B' } else { b'A' };
                let mut bytes = Vec::new();
                for _ in 0..count {
                    bytes.extend_from_slice(prefix);
                    bytes.push(arrow);
                }
                self.send_raw(&bytes);
            }
            return true;
        }
        if tracking == 0 {
            return false;
        }
        let button = if delta_y > 0.0 { 64 } else { 65 };
        self.wheel_delta += delta_y / if precise { 21.5 } else { 20.0 };
        #[expect(clippy::cast_possible_truncation, reason = "notch count, capped next")]
        let count = (self.wheel_delta.abs().floor() as i32).min(20);
        self.wheel_delta -=
            self.wheel_delta.signum() * f32::from(i16::try_from(count).unwrap_or(0));
        if count > 0
            && let Some(bytes) = self
                .active_session()
                .and_then(|s| s.mouse_report(button, col, row, true, false, mods, px, py))
        {
            let repeated = bytes.repeat(usize::try_from(count).unwrap_or(0));
            self.send_raw(&repeated);
        }
        true
    }

    /// Active session's selected text, for copy (v1
    /// `copy`: empty selection copies nothing).
    pub fn selected_text(&self) -> String {
        self.active_session()
            .map_or_else(String::new, Session::selected_text)
    }

    /// Synchronized-hold guard (v1: at most a
    /// second): a hold older than 1s releases —
    /// the mode clears and paint catches up. True
    /// when a frame changed.
    pub fn tick_sync(&mut self) -> bool {
        let mut changed = false;
        for session in &mut self.sessions {
            if session
                .held_frame
                .as_ref()
                .is_some_and(|held| held.since.elapsed().as_secs_f64() >= 1.0)
            {
                session.held_frame = None;
                session.grid.synchronized = false;
                changed = true;
            }
        }
        changed
    }

    /// A synchronized hold is up: poll must keep
    /// ticking for the guard.
    pub fn sync_held(&self) -> bool {
        self.sessions.iter().any(|s| s.held_frame.is_some())
    }

    /// Select all rows of the active session.
    pub fn select_all(&mut self) {
        if let Some(session) = self.active_session_mut() {
            session.select_all();
        }
    }

    /// Drop the active session's selection.
    pub fn clear_selection(&mut self) {
        if let Some(session) = self.active_session_mut() {
            session.clear_selection();
        }
    }

    /// The active session, mutably.
    pub fn active_session_mut(&mut self) -> Option<&mut Session> {
        let active = self.active.clone()?;
        self.sessions.iter_mut().find(|s| s.info.id == active)
    }

    /// Screen focus changed (v1 onFocus/onBlur): when the
    /// program asked for focus reporting (`CSI ?1004h`),
    /// tell it `ESC[I` / `ESC[O` through the same ordered
    /// input stream as keys and paste.
    pub fn focus_in(&mut self) {
        self.focused = true;
        if let Some(session) = self.active_session_mut() {
            session.note_focus();
        }
        if self
            .active_session()
            .is_some_and(|session| session.focus_reporting)
        {
            self.send_raw(b"\x1b[I");
        }
    }

    /// Screen lost focus; see [`Self::focus_in`].
    pub fn focus_out(&mut self) {
        // Blur drops a pending paste (v1 onBlur ->
        // `pasteGuard.invalidate`); refocusing does
        // not revive it.
        self.invalidate_pastes();
        self.focused = false;
        if let Some(session) = self.active_session_mut() {
            session.note_blur();
        }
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
        // Typing restarts the cursor solid (v1).
        // Editing or running the line ends the
        // suggestion marker; moving the caret keeps
        // it (v1 `keyEndsSuggestion`).
        if key_ends_suggestion(event)
            && let Some(active) = self.active.clone()
        {
            self.clear_suggestion(&active);
        }
        if let Some(session) = self.active_session_mut() {
            session.restart_blink();
            // Plain Up/Down recalls history at a shell
            // prompt; the redraw announces for screen
            // readers. Full-screen programs keep theirs.
            if matches!(event.key, rune::Key::Up | rune::Key::Down)
                && !event.mods.shift
                && !event.mods.alt
                && !event.mods.ctrl
                && !session.grid.alternate
                && session.grid.mouse_tracking == 0
                && session.info.alive
            {
                session.note_recall_key();
            }
        }
        self.send_raw(&bytes)
    }

    /// Header ✕ (v1 dock-tab close, `closeTab` +
    /// `closeTerminal`): the active session's shell is
    /// closed with its tab — removed now, daemon told,
    /// markers forgotten, the last remaining tab is the
    /// fallback selection. Unlike the per-tab ✕
    /// (`close_tab`) no fresh shell opens: the caller
    /// hides the pane. False = no session to close.
    pub fn close_active(&mut self) -> bool {
        let Some(active) = self.active.clone() else {
            return false;
        };
        let Some(at) = self.sessions.iter().position(|s| s.info.id == active) else {
            return false;
        };
        self.sessions.remove(at);
        self.unseen.retain(|(seen, _)| *seen != active);
        self.episodes.retain(|(seen, _)| *seen != active);
        self.exit_closes.retain(|(seen, _)| *seen != active);
        self.suggestions.retain(|(seen, _)| *seen != active);
        self.active = self.sessions.last().map(|s| s.info.id.clone());
        if !active.is_empty() && !self.seeded {
            self.outbox.push(Out::Close {
                terminal_id: active,
            });
        }
        true
    }

    /// Per-tab close (v1 tab ✕ / `close(id)`): remove
    /// now, tell the daemon, forget its marker; closing
    /// the selected tab selects none, so the last
    /// remaining tab shows (v1 `current` fallback);
    /// closing the last tab opens a fresh shell (the
    /// pane always shows a live terminal). A refusal
    /// is named and the next list restores it.
    pub fn close_tab(&mut self, index: usize) -> bool {
        let Some(session) = self.sessions.get(index) else {
            return false;
        };
        let id = session.info.id.clone();
        let was_active = self.active.as_deref() == Some(&id);
        self.sessions.remove(index);
        self.unseen.retain(|(seen, _)| *seen != id);
        self.episodes.retain(|(seen, _)| *seen != id);
        self.exit_closes.retain(|(seen, _)| *seen != id);
        self.suggestions.retain(|(seen, _)| *seen != id);
        if was_active {
            self.active = self.sessions.last().map(|s| s.info.id.clone());
            if let Some(at) = self
                .active
                .as_ref()
                .and_then(|active| self.sessions.iter().position(|s| &s.info.id == active))
            {
                self.ensure_pane_size(at);
                self.ensure_subscribed(at);
            }
        }
        if !id.is_empty() && !self.seeded {
            self.outbox.push(Out::Close { terminal_id: id });
            if self.sessions.is_empty() {
                self.create();
            }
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

    /// A panel history read is still out (v1 pending).
    #[must_use]
    pub fn history_pending(&self) -> bool {
        self.history_asks > 0
    }

    fn ask_history(&mut self) {
        if self.seeded {
            return;
        }
        self.history_asks += 1;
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
        let command = entry.command.clone();
        // Picking over the line ends any suggestion
        // marker standing on it (v1 `pickHistory`).
        if let Some(active) = self.active.clone() {
            self.clear_suggestion(&active);
        }
        let text = match run {
            HistoryPick::Insert => command.replace("\r\n", " ").replace(['\r', '\n'], " "),
            HistoryPick::Run => format!("{}\r", command.replace("\r\n", "\r").replace('\n', "\r")),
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
            // The subscribe replays scrollback: start
            // from a fresh screen (v1 `attach`), so a
            // reconnect / lag resubscribe never doubles
            // the lines already painted.
            session.reset_for_replay();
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
        let (cols, rows) = self.pane_size();
        if let Some(session) = self.sessions.get_mut(index)
            && !session.info.id.is_empty()
            && (session.info.cols != cols || session.info.rows != rows)
        {
            session.resize_grid(cols, rows);
            session.info.cols = cols;
            session.info.rows = rows;
            self.outbox.push(Out::Resize {
                terminal_id: session.info.id.clone(),
                cols,
                rows,
            });
        }
    }

    /// Folds one daemon settle/notification. Returns a typed
    /// line to restore into the input box on input failure.
    pub fn apply(&mut self, incoming: In) -> Option<String> {
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
            .unwrap_or_default();
        self.apply_at(incoming, now_ms)
    }

    /// [`Self::apply`] with the attention clock fed by
    /// the caller (v1 attention is clock-fed/testable).
    pub fn apply_at(&mut self, incoming: In, now_ms: u64) -> Option<String> {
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
                            let (cols, rows) = (info.cols, info.rows);
                            session.info = info;
                            session.resize_grid(cols, rows);
                            sessions.push(session);
                        }
                        None => sessions.push(Session::new(info)),
                    }
                }
                self.sessions = sessions;
                self.unseen
                    .retain(|(id, _)| self.sessions.iter().any(|s| &s.info.id == id));
                self.episodes
                    .retain(|(id, _)| self.sessions.iter().any(|s| &s.info.id == id));
                self.exit_closes
                    .retain(|(id, _)| self.sessions.iter().any(|s| &s.info.id == id));
                if self
                    .active
                    .as_ref()
                    .is_none_or(|id| !self.sessions.iter().any(|s| &s.info.id == id))
                {
                    self.active = self.sessions.first().map(|s| s.info.id.clone());
                }
                // Fit before replay for the shown tab
                // (v1 `attach`); background tabs fit on
                // select, as their screens mount then.
                if let Some(at) = self
                    .active
                    .as_ref()
                    .and_then(|id| self.sessions.iter().position(|s| &s.info.id == id))
                {
                    self.ensure_pane_size(at);
                }
                for index in 0..self.sessions.len() {
                    self.ensure_subscribed(index);
                }
                // The connection listed live again: v1
                // `writeNotice.recovered()` on reconnect,
                // so the next write outage notifies.
                for session in &mut self.sessions {
                    session.write_notified = false;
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
                let cli = self.pending_cli.pop_front().flatten();
                if info.id.trim().is_empty() {
                    self.error = Some("Daemon created a terminal without an id".to_owned());
                    return None;
                }
                let id = info.id.clone();
                match self.sessions.iter_mut().find(|s| s.info.id == id) {
                    Some(session) => {
                        session.info = info;
                        session.cli = cli;
                    }
                    None => {
                        let mut session = Session::new(info);
                        session.cli = cli;
                        self.sessions.push(session);
                    }
                }
                self.active = Some(id.clone());
                let at = self
                    .sessions
                    .iter()
                    .position(|s| s.info.id == id)
                    .unwrap_or(self.sessions.len() - 1);
                // Fit before replay (v1 `attach`): a
                // create clamped to 20 cols, or answered
                // at another size, resizes to the pane
                // before its scrollback draws.
                self.ensure_pane_size(at);
                self.ensure_subscribed(at);
                // Screen already focused (menu pick
                // focuses it): the new tab's cursor
                // initializes like v1's attach focus.
                if self.focused
                    && let Some(session) = self.active_session_mut()
                {
                    session.note_focus();
                }
                None
            }
            In::Created(Err(reason)) => {
                self.loading = false;
                self.pending_cli.pop_front();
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
                terminal_id,
                restore,
                result,
            } => match result {
                Ok(()) => {
                    // A write landed: the outage is over
                    // and the notice re-arms (v1
                    // `notice.recovered()` per write).
                    if let Some(session) =
                        self.sessions.iter_mut().find(|s| s.info.id == terminal_id)
                    {
                        session.write_notified = false;
                    }
                    self.error = None;
                    None
                }
                Err(reason) => {
                    // One notice per outage per terminal
                    // (v1 `writeNotice.ts`): repeats keep
                    // the first failure standing instead
                    // of restacking it per keystroke. A
                    // terminal already gone stays silent,
                    // as v1's closed stream suppresses
                    // `onError`; the typed line still
                    // restores either way.
                    if let Some(session) =
                        self.sessions.iter_mut().find(|s| s.info.id == terminal_id)
                        && !session.write_notified
                    {
                        session.write_notified = true;
                        self.error = Some(format!("Terminal input failed: {reason}"));
                    }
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
            In::VisibilitySettled { visible, result } => {
                if result.is_err() && self.voted_visible == Some(visible) {
                    self.voted_visible = None;
                }
                None
            }
            In::ActivitySettled { enabled, result } => {
                if result.is_err() && self.activity_applied == Some(enabled) {
                    self.activity_applied = None;
                }
                None
            }
            In::Activity { terminal_id, kind } => {
                self.apply_activity(&terminal_id, kind, now_ms);
                None
            }
            In::History(Ok(page)) => {
                self.history_asks = self.history_asks.saturating_sub(1);
                self.history = page.entries;
                self.history_total = Some((page.total, page.cap));
                self.history_error = None;
                self.history_index = 0;
                None
            }
            In::History(Err(reason)) => {
                self.history_asks = self.history_asks.saturating_sub(1);
                self.history_error = Some(format!("Command history failed: {reason}"));
                None
            }
            In::AskHistory(_) => None,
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
            In::Output {
                terminal_id,
                bytes,
                replay,
            } => {
                let focused = self.focused && self.active.as_deref() == Some(&terminal_id);
                let reply = match self.sessions.iter_mut().find(|s| s.info.id == terminal_id) {
                    Some(session) => {
                        session.focused = focused;
                        session.replaying = replay;
                        session.push_bytes(&bytes);
                        session.replaying = false;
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
                let was_alive = self
                    .sessions
                    .iter()
                    .any(|s| s.info.id == terminal_id && s.info.alive);
                if let Some(session) = self.sessions.iter_mut().find(|s| s.info.id == terminal_id) {
                    session.exited(exit_code);
                }
                // The suggestion died with its terminal
                // (v1 exited handler `clearSuggestion`).
                self.clear_suggestion(&terminal_id);
                // A tab whose program ended closes itself
                // after 600 ms (v1 Screen `closing`); the
                // embedded login terminal keeps its tab,
                // and seeded scenes never dial or close.
                if was_alive
                    && !self.seeded
                    && !terminal_id.is_empty()
                    && !self.exit_closes.iter().any(|(id, _)| id == &terminal_id)
                {
                    self.exit_closes
                        .push((terminal_id, now_ms.saturating_add(EXIT_CLOSE_MS)));
                }
                None
            }
            In::Lagged { terminal_id } => {
                // Output was dropped for this client:
                // reset and replay from a fresh subscribe
                // (v1 `terminal.lagged` -> `\x1bc` + attach).
                if let Some(at) = self.sessions.iter().position(|s| s.info.id == terminal_id) {
                    self.sessions[at].subscribed = false;
                    self.ensure_pane_size(at);
                    self.ensure_subscribed(at);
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
                        terminal_id: text("terminal_id"),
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
/// Whether a key press that sends input to the
/// shell edits or runs the line, ending the
/// suggestion marker (v1 `keyEndsSuggestion`):
/// caret-only keys and Ctrl-A/E/B/F keep it,
/// everything else that reaches the shell ends it.
fn key_ends_suggestion(event: &rune::KeyEvent) -> bool {
    use rune::Key;
    if matches!(
        event.key,
        Key::Left | Key::Right | Key::Home | Key::End | Key::PageUp | Key::PageDown
    ) {
        return false;
    }
    // Ctrl-A and Ctrl-E only move to the start or
    // end of the line, Ctrl-B and Ctrl-F one
    // character (v1 2f5f43a `keyEndsSuggestion`).
    if event.mods.ctrl
        && !event.mods.alt
        && matches!(event.key, Key::Command('a' | 'e' | 'b' | 'f'))
    {
        return false;
    }
    true
}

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
    fn utf8_decoder_drops_invalid_like_v1() {
        // v1 utf8.test.ts: invalid bytes drop, never
        // paint U+FFFD (vim in a latin-1 locale, stray
        // continuation, overlong NUL, surrogate, BOM).
        let mut decoder = Utf8Decoder::default();
        assert_eq!(
            decoder.decode(&[0xe6, 0x7e, 0x57, 0x20, 0xff, 0x41]),
            "~W A"
        );
        assert_eq!(decoder.decode(&[0x80, 0x41]), "A");
        assert_eq!(decoder.decode(&[0xc0, 0x80, 0x41]), "A");
        assert_eq!(decoder.decode(&[0xed, 0xa0, 0x80, 0x41]), "A");
        assert_eq!(decoder.decode(&[0xef, 0xbb, 0xbf, 0x41]), "A");
        assert_eq!(decoder.decode("a\u{feff}b".as_bytes()), "ab");
        // A sequence split across chunks waits for the
        // rest, one byte at a time included.
        let mut decoder = Utf8Decoder::default();
        let mut out = String::new();
        for byte in "a🙂b漢".as_bytes() {
            out.push_str(&decoder.decode(&[*byte]));
        }
        assert_eq!(out, "a🙂b漢");
        // Through a session the dropped bytes never reach
        // the grid, and the interim survives the replay
        // reset (v1 writes RIS past the decoder).
        let mut session = Session::new(info("term-1"));
        session.push_bytes(&[0xe6, 0x7e, 0x57, 0x20, 0xff, 0x41]);
        assert_eq!(session.partial, "~W A");
        let mut session = Session::new(info("term-1"));
        session.push_bytes(&[0xe6]);
        session.reset_for_replay();
        session.push_bytes(&[0xbc, 0xa2]);
        assert_eq!(session.partial, "漢");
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
            Out::Create {
                thread_id: None,
                cols: COLS,
                rows: ROWS,
                command: None,
            }
            .call(),
            ("terminals.create", json!({ "cols": COLS, "rows": ROWS }))
        );
        // Agent CLI create carries the argv (v1
        // `create([binary_path], kind)`).
        assert_eq!(
            Out::Create {
                thread_id: Some("t1".into()),
                cols: COLS,
                rows: ROWS,
                command: Some(vec!["/usr/bin/codex".into()]),
            }
            .call(),
            (
                "terminals.create",
                json!({
                    "thread_id": "t1",
                    "cols": COLS,
                    "rows": ROWS,
                    "command": ["/usr/bin/codex"],
                })
            )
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
            replay: false,
        });
        let session = term.active_session().unwrap();
        assert_eq!(session.lines, ["ok", "done"]);
        assert_eq!(session.partial, "prompt % ");
        // Split multi-byte char completes on the next chunk.
        let bytes = "caf\u{e9}\n".as_bytes();
        term.apply(In::Output {
            terminal_id: "term-1".into(),
            bytes: bytes[..4].to_vec(),
            replay: false,
        });
        term.apply(In::Output {
            terminal_id: "term-1".into(),
            bytes: bytes[4..].to_vec(),
            replay: false,
        });
        let session = term.active_session().unwrap();
        assert_eq!(session.lines.last().unwrap(), "prompt % caf\u{e9}");
        // Unknown terminal output drops, never phantoms.
        term.apply(In::Output {
            terminal_id: "nope".into(),
            bytes: b"boo\n".to_vec(),
            replay: false,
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
                .filter_map(|line| {
                    line.exit_code
                        .map(|code| (line.text.clone(), code.to_string()))
                })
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
            [
                ("$ true".to_owned(), "0".to_owned()),
                ("$ false".to_owned(), "1".to_owned())
            ]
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
        assert_eq!(marked(&session), [("$ make".to_owned(), "0".to_owned())]);
        // Mark before the newline stamps the partial line and
        // rides its completion; ST terminator works too.
        let mut session = Session::new(info("term-1"));
        session.push_bytes(b"$ false\x1b]133;C\x1b\\\x1b]133;D;2\x1b\\\r\n$ ");
        assert_eq!(marked(&session), [("$ false".to_owned(), "2".to_owned())]);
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
                .filter_map(|line| {
                    line.exit_code
                        .map(|code| (line.text.clone(), code.to_string()))
                })
                .collect::<Vec<_>>()
        };
        let mut session = Session::new(Info {
            cols: 10,
            rows: 6,
            ..info("term-1")
        });
        session.push_bytes(b"$ echo aaaa bbbb\r\n\x1b]133;C\x07aaaa bbbb\r\n\x1b]133;D;2\x07$ ");
        assert_eq!(
            marked(&session),
            [("$ echo aaa".to_owned(), "2".to_owned())]
        );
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
        assert_eq!(
            marked(&session),
            [("$ echo aaaa bbbb".to_owned(), "2".to_owned())]
        );
        session.reflow(8);
        assert_eq!(marked(&session), [("$ echo a".to_owned(), "2".to_owned())]);
        // Mark before the newline on a wrapped partial row
        // stamps the first row, never the continuation.
        let mut session = Session::new(Info {
            cols: 10,
            rows: 6,
            ..info("term-1")
        });
        session.push_bytes(b"$ echo aaaa bbbb\x1b]133;C\x07\x1b]133;D;1\x07\r\n$ ");
        assert_eq!(
            marked(&session),
            [("$ echo aaa".to_owned(), "1".to_owned())]
        );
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
    fn custom_glyph_rects_fill_the_cell() {
        // v1 glyphs.test.ts at 9f61367, plus the paint
        // split: custom cells blank in the plain text,
        // diagonals and hidden runs stay font-drawn.
        assert!(is_custom_glyph(0x2502));
        assert!(!is_custom_glyph(0x41));
        assert!(!is_custom_glyph(0x2571));
        let vertical = glyph_rects(0x2502, 7.0, 21.5);
        assert_eq!(vertical.len(), 2);
        assert_eq!(vertical.iter().map(|r| r.y).fold(f32::MAX, f32::min), 0.0);
        assert_eq!(vertical.iter().map(|r| r.y + r.h).fold(0.0, f32::max), 21.5);
        assert_eq!(vertical[0].w, 1.0);
        assert_eq!(
            glyph_rects(0x2588, 7.0, 21.5),
            [GlyphRect {
                x: 0.0,
                y: 0.0,
                w: 7.0,
                h: 21.5,
                alpha: 1.0
            }]
        );
        assert_eq!(glyph_rects(0x2584, 8.0, 16.0)[0].y, 8.0);
        assert_eq!(glyph_rects(0x259a, 8.0, 16.0).len(), 2);
        assert_eq!(glyph_rects(0x2593, 8.0, 16.0)[0].alpha, 0.75);
        assert!(
            glyph_rects(0x250c, 7.0, 21.5)
                .iter()
                .all(|r| r.x >= 0.0 && r.w > 0.0)
        );
        // Double lines paint two offset strokes.
        assert_eq!(glyph_rects(0x2550, 7.0, 21.0).len(), 4);
        let (plain, glyphs) = plain_and_glyphs("a\u{2500}\u{2588}\u{2571}b", &Pen::default(), 21.0);
        assert_eq!(plain, "a  \u{2571}b");
        assert_eq!(
            glyphs.iter().map(|(col, _)| *col).collect::<Vec<_>>(),
            [1, 1, 2]
        );
        let hidden = Pen {
            hidden: true,
            ..Pen::default()
        };
        let (plain, glyphs) = plain_and_glyphs("\u{2500}", &hidden, 21.0);
        assert_eq!(plain, "\u{2500}");
        assert!(glyphs.is_empty());
    }

    #[test]
    fn underline_style_colour_and_width_table() {
        // v1 vt.ts sgr/underline + underline.ts: 4:3 curly,
        // 58 sets the underline colour, 59 clears it, 21 is
        // double, 24 clears style, reset keeps the OSC 8 link.
        let mut session = Session::new(info("term-1"));
        session.push_bytes(
            b"\x1b]8;;https://example.test\x07\x1b[4:3;58;2;10;20;30ma\x1b[59mb\x1b[21mc\x1b[24md\x1b[0me",
        );
        let runs = &session.paint_rows()[0].runs;
        let pens: Vec<(&str, Option<u8>, Option<TermColor>, bool)> = runs
            .iter()
            .map(|run| {
                (
                    run.text.as_str(),
                    run.pen.underline_style,
                    run.pen.underline_color,
                    run.pen.link.is_some(),
                )
            })
            .collect();
        assert_eq!(
            pens,
            [
                ("a", Some(3), Some(TermColor::Rgb(10, 20, 30)), true),
                ("b", Some(3), None, true),
                ("c", Some(2), None, true),
                // d/e share one pen (reset kept the link),
                // so they paint as one run.
                ("de", None, None, true),
            ]
        );
        assert!(!runs[3].pen.underline);
        // Full xterm width table (v1 width.ts): Devanagari
        // nukta and variation selector are zero, the
        // angle brackets and CJK are double, emoji-plane
        // code points outside the table stay single.
        assert_eq!(char_width('\u{93c}'), 0);
        assert_eq!(char_width('\u{fe0f}'), 0);
        assert_eq!(char_width('\u{2329}'), 2);
        assert_eq!(char_width('\u{754c}'), 2);
        assert_eq!(char_width('\u{1f600}'), 1);
        assert_eq!(char_width('\u{7f}'), 0);
        // A zero-width mark at the wrap edge joins the
        // last cell instead of starting a continuation row.
        let mut session = Session::new(Info {
            cols: 3,
            rows: 4,
            ..info("term-1")
        });
        session.push_bytes("abc\u{301}d\r\n".as_bytes());
        let rows: Vec<(&str, bool)> = session
            .lines
            .iter()
            .map(|line| (line.text.as_str(), line.wrapped))
            .collect();
        assert_eq!(rows, [("abc\u{301}", false), ("d", true)]);
    }

    #[test]
    fn cleared_screen_loses_marks_history_keeps_them() {
        // v1 vt.test.ts "a cleared line loses its mark",
        // VT(40, 4): 2J blanks the screen rows. The fold
        // collapses them; history above the screen is v1's
        // untouched scrollback.
        // Marks read off paint rows (the surface that
        // paints them, history included); the legacy
        // lines view no longer copies history.
        let marked = |session: &Session| {
            session
                .paint_rows()
                .iter()
                .filter_map(|row| {
                    row.exit_code.map(|code| {
                        let text: String = row.runs.iter().map(|run| run.text.as_str()).collect();
                        (text.trim().to_owned(), code.to_string())
                    })
                })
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
        assert_eq!(marked(&session), [("$ true".to_owned(), "0".to_owned())]);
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
            [
                ("$ old".to_owned(), "0".to_owned()),
                ("$ new".to_owned(), "1".to_owned())
            ]
        );
        session.push_bytes(b"\x1b[2J\x1b[H$ ");
        assert_eq!(marked(&session), [("$ old".to_owned(), "0".to_owned())]);
        session.push_bytes(b"x\r\ny\r\nz\r\n$ true\r\n\x1b]133;C\x07\x1b]133;D;0\x07$ \x1b[3J");
        assert_eq!(marked(&session), [("$ true".to_owned(), "0".to_owned())]);
        // 2J inside the alternate screen never touches
        // scrollback; 2K clears the cursor row's text but,
        // unlike 2J, keeps its mark (v1 eraseLine).
        let mut session = Session::new(info("term-1"));
        session.push_bytes(
            b"$ make\r\n\x1b]133;C\x07\x1b]133;D;0\x07$ \x1b[?1049h\x1b[2Jeditor\x1b[?1049l",
        );
        assert_eq!(marked(&session), [("$ make".to_owned(), "0".to_owned())]);
        let mut session = Session::new(info("term-1"));
        session.push_bytes(b"$ true\x1b]133;C\x07\x1b]133;D;0\x07\x1b[2K$ \r\n");
        assert_eq!(marked(&session), [("$".to_owned(), "0".to_owned())]);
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
                thread_id: Some("t1".into()),
                cols: COLS,
                rows: ROWS,
                command: None,
            }]
        );
        term.outbox.clear();
        term.apply(In::Created(Ok(info("term-9"))));
        assert!(!term.loading);
        assert_eq!(term.active.as_deref(), Some("term-9"));
        assert_eq!(term.active_session().unwrap().label_at(0), "alpha-service");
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
            ["", "[process exited with 2]"],
            "v1 exit line once, CRLF first"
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
    fn cursor_blink_outline_and_agent_cli_create() {
        let mut term = Terminals::default();
        term.open(Some("t1".into()));
        term.outbox.clear();
        term.apply(In::Listed(Ok(vec![info("term-1")])));
        term.outbox.clear();
        let out = |term: &mut Terminals, bytes: &[u8]| {
            term.apply(In::Output {
                terminal_id: "term-1".into(),
                bytes: bytes.to_vec(),
                replay: false,
            });
        };
        out(&mut term, b"$ ls");
        // Uninitialized: no cursor until first focus
        // (v1 `cursorInitialized`).
        assert_eq!(
            term.active_session().unwrap().cursor_paint(false, false),
            None
        );
        term.focus_in();
        let session = term.active_session().unwrap();
        assert_eq!(
            session.cursor_paint(true, false).map(|(_, _, shape)| shape),
            Some(CursorShape::Default),
            "focused bar (default shape)"
        );
        assert_eq!(
            session
                .cursor_paint(false, false)
                .map(|(_, _, shape)| shape),
            Some(CursorShape::Outline),
            "unfocused outline"
        );
        // Blink: 600 ms toggle while focused, solid
        // on blur, hidden window skips the toggle.
        assert!(term.blink_active());
        assert!(!term.tick_blink(0.5));
        assert!(term.tick_blink(0.6), "blink off");
        assert_eq!(
            term.active_session().unwrap().cursor_paint(true, false),
            None
        );
        // Reduced motion: solid even in a blink-off
        // phase, timer stopped (v1 `!REDUCED_MOTION`).
        assert!(
            term.active_session()
                .unwrap()
                .cursor_paint(true, true)
                .is_some(),
            "reduced motion paints solid"
        );
        term.set_reduced_motion(true);
        assert!(!term.blink_active(), "no blink timer under reduced motion");
        assert!(term.tick_blink(0.6), "tick settles solid");
        term.set_reduced_motion(false);
        assert!(
            term.active_session()
                .unwrap()
                .cursor_paint(false, false)
                .is_some(),
            "outline never blinks"
        );
        term.set_window_visible(false);
        assert!(!term.tick_blink(1.2), "hidden window skips");
        term.set_window_visible(true);
        assert!(term.tick_blink(1.2), "blink back on");
        term.tick_blink(1.8);
        term.focus_out();
        assert!(
            term.active_session()
                .unwrap()
                .cursor_paint(false, false)
                .is_some(),
            "blur restarts solid"
        );
        assert!(!term.blink_active());
        // DECSCUSR steady block (2) stops the blink;
        // the glyph under it paints over the block.
        term.focus_in();
        out(&mut term, b"\x1b[2 q\x1b[1;3H");
        let session = term.active_session().unwrap();
        assert!(
            !session.cursor_blinking(true, false),
            "even style is steady"
        );
        assert_eq!(
            session.cursor_paint(true, false).map(|(_, _, shape)| shape),
            Some(CursorShape::Block)
        );
        assert_eq!(session.cursor_char(), "l");
        // DECSCUSR 0 returns to the pane option;
        // DECSET 12 turns that option off.
        out(&mut term, b"\x1b[0 q");
        assert!(term.active_session().unwrap().cursor_blinking(true, false));
        out(&mut term, b"\x1b[?12l");
        assert!(!term.active_session().unwrap().cursor_blinking(true, false));
        out(&mut term, b"\x1b[?12h\x1b[5 q");
        assert!(term.active_session().unwrap().cursor_blinking(true, false));
        // OSC 12 cursor colour wins over the palette.
        out(&mut term, b"\x1b]12;rgb:ff/00/00\x07");
        assert_eq!(
            term.active_session().unwrap().cursor_color(),
            Some((255, 0, 0))
        );
        // Agent CLI create: argv on the wire, kind
        // stamped on the settle, numbered tab label.
        term.outbox.clear();
        term.create_cli("codex", "Codex", "/usr/bin/codex");
        assert_eq!(
            term.outbox,
            [Out::Create {
                thread_id: Some("t1".into()),
                cols: COLS,
                rows: ROWS,
                command: Some(vec!["/usr/bin/codex".into()]),
            }]
        );
        term.apply(In::Created(Ok(info("term-2"))));
        assert_eq!(term.tab_label(1), "Codex 1");
        term.create_cli("codex", "Codex", "/usr/bin/codex");
        term.apply(In::Created(Ok(info("term-3"))));
        assert_eq!(term.tab_label(2), "Codex 2");
        assert_eq!(term.tab_label(1), "Codex 1");
        // A failed create consumes its pending kind:
        // the next shell tab is not stamped.
        term.create_cli("codex", "Codex", "/usr/bin/codex");
        term.apply(In::Created(Err("no binary".into())));
        term.create();
        term.apply(In::Created(Ok(info("term-4"))));
        assert_eq!(term.active_session().unwrap().cli, None);
        // One create in flight (v1 `busy`): a second
        // pick queues nothing until the first settles;
        // a disconnect clears the block.
        term.outbox.clear();
        term.create_cli("codex", "Codex", "/usr/bin/codex");
        term.create();
        term.create_cli("pi", "Pi", "/usr/bin/pi");
        assert_eq!(term.outbox.len(), 1, "busy create guard");
        term.disconnected();
        term.outbox.clear();
        term.create();
        assert_eq!(term.outbox.len(), 1, "disconnect unblocks create");
        // Created at another size fits the pane before
        // subscribing (v1 `attach` fit-then-replay).
        term.outbox.clear();
        let mut wide = info("term-5");
        wide.cols = 120;
        wide.rows = 32;
        term.apply(In::Created(Ok(wide)));
        assert_eq!(
            term.outbox,
            [
                Out::Resize {
                    terminal_id: "term-5".into(),
                    cols: COLS,
                    rows: ROWS,
                },
                Out::Subscribe {
                    terminal_id: "term-5".into()
                },
            ],
            "created terminal resizes before replay"
        );
    }

    #[test]
    fn relist_resets_for_replay_and_resubscribes() {
        let mut term = Terminals::default();
        term.open(Some("t1".into()));
        term.outbox.clear();
        term.apply(In::Listed(Ok(vec![info("term-1")])));
        term.outbox.clear();
        term.apply(In::Output {
            terminal_id: "term-1".into(),
            bytes: b"hello\n".to_vec(),
            replay: false,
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
        assert!(
            session.lines.is_empty(),
            "screen resets so the replay never doubles it (v1 attach)"
        );
        assert_eq!(
            term.outbox,
            [
                Out::Resize {
                    terminal_id: "term-1".into(),
                    cols: COLS,
                    rows: ROWS,
                },
                Out::Subscribe {
                    terminal_id: "term-1".into()
                },
            ],
            "pane size fits before the replay subscribe (v1 attach)"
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
            replay: false,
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
            replay: false,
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
    fn history_announcer_matches_v1() {
        // v1 history.test.ts spoken cases, verbatim.
        let spoken = |query, failures, pending, failed, count| {
            history_spoken(
                query,
                failures,
                pending,
                failed,
                count,
                "No commands match.",
            )
        };
        assert_eq!(spoken("", false, false, false, 3), "");
        assert_eq!(spoken("  ", false, false, false, 3), "");
        assert_eq!(
            spoken("git", false, true, false, 3),
            "Searching command history."
        );
        assert_eq!(spoken("git", false, false, true, 3), "");
        assert_eq!(
            spoken(" git ", false, false, false, 1),
            "1 command matches \u{201c}git\u{201d}."
        );
        assert_eq!(
            spoken("git", true, false, false, 2),
            "2 failed commands match \u{201c}git\u{201d}."
        );
        assert_eq!(spoken("", true, false, false, 1), "1 failed command.");
        assert_eq!(
            spoken("git", false, false, false, 100),
            "Showing 100 commands matching \u{201c}git\u{201d}. More may be available."
        );
        assert_eq!(
            spoken("", true, false, false, 100),
            "Showing 100 failed commands. More may be available."
        );
        assert_eq!(spoken("git", false, false, false, 0), "No commands match.");
        // Pending tracks unsettled panel asks, in order:
        // two asks out, the first answer still leaves one.
        let mut term = Terminals::default();
        assert!(!term.history_pending());
        term.load_history();
        term.set_history_query("git");
        assert!(term.history_pending());
        term.apply(In::History(Ok(HistoryPage {
            entries: Vec::new(),
            total: 0,
            cap: 500,
        })));
        assert!(term.history_pending(), "second ask still out");
        term.apply(In::History(Err("down".into())));
        assert!(!term.history_pending());
    }

    #[test]
    fn screen_reader_matches_v1() {
        // v1 screenReader.test.ts cases, through a live
        // session: mirror, announcer, caret, concealed.
        let sized = |cols, rows| {
            let mut info = info("term-1");
            info.cols = cols;
            info.rows = rows;
            Session::new(info)
        };
        let texts = |session: &Session| {
            session
                .readable_lines(0..usize::MAX)
                .into_iter()
                .map(|(_, text)| text)
                .collect::<Vec<_>>()
        };
        let mut session = sized(20, 4);
        session.push_bytes(b"bun test\r\n 3 pass\r\n$ ");
        assert_eq!(texts(&session), ["bun test", " 3 pass", "$"]);
        // Only newly completed lines announce, coalesced
        // 600 ms after the batch; the prompt never does,
        // and re-ticking the same screen stays silent.
        assert_eq!(session.announcement(), "");
        assert!(session.tick_announcements(0.6));
        assert_eq!(session.announcement(), "bun test\n 3 pass");
        session.push_bytes(b"ls\r\nfile.txt\r\n$ ");
        assert!(session.tick_announcements(1.2));
        assert_eq!(session.announcement(), "$ ls\nfile.txt");
        assert!(!session.tick_announcements(2.0));
        // Bulk output announces only its tail, capped.
        let bulk: Vec<String> = (0..500)
            .map(|i| format!("line {i} {}", "x".repeat(100)))
            .collect();
        let said = announcement_text(&bulk);
        assert!(said.encode_utf16().count() <= 600);
        assert!(said.contains("line 499") && !said.contains("line 400"));
        // The caret line joins wrapped rows and counts
        // characters before the caret.
        let mut session = sized(10, 4);
        session.push_bytes(b"$ echo abcdefghij");
        assert_eq!(
            session.caret_line(),
            CaretLine {
                text: "$ echo abcdefghij".into(),
                offset: 17,
            }
        );
        // Concealed cells read as blank everywhere.
        let mut session = sized(20, 4);
        session.push_bytes(b"Password: \x1b[8msecret\x1b[28m\r\n$ ");
        assert_eq!(texts(&session), ["Password:", "$"]);
        assert!(session.tick_announcements(0.6));
        assert_eq!(session.announcement(), "Password:");
        let mut session = sized(20, 4);
        session.push_bytes(b"$ \x1b[8msecret");
        assert_eq!(
            session.caret_line(),
            CaretLine {
                text: "$".into(),
                offset: 8,
            }
        );
        // A finished command row names its exit code.
        let mut session = sized(40, 4);
        session.push_bytes(b"$ false\r\n\x1b]133;C\x07\x1b]133;D;1\x07$ ");
        assert_eq!(texts(&session), ["$ false (exit code 1)", "$"]);
        // A recall announces the redrawn line once; an
        // unchanged redraw stays silent.
        let mut session = sized(20, 4);
        session.push_bytes(b"$ ");
        session.note_recall_key();
        session.push_bytes(b"git status");
        assert!(session.tick_announcements(0.12));
        assert_eq!(session.announcement(), "$ git status");
        session.note_recall_key();
        session.push_bytes(b"");
        assert!(!session.tick_announcements(1.0));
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
                replay: false,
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
        assert_eq!(session.label_at(0), "koko");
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
        // v1 `fullReset` leaves the title standing
        // (r70, c90d53b); only modes/grid reset.
        assert_eq!(session.label_at(0), "koko", "title stands across RIS");
        // Shell-executable titles shorten (v1 title.ts).
        assert_eq!(short_title(r"C:\WINDOWS\system32\cmd.exe"), "cmd");
        assert_eq!(short_title("Administrator: pwsh.exe"), "PowerShell");
        assert_eq!(short_title("foo cmd.exe"), "foo cmd.exe");
        assert_eq!(short_title("vim"), "vim");
    }

    #[test]
    fn terminal_tab_titles_match_v1() {
        // v1 `shortTitle`: only the last `/` segment of an
        // OSC title stands, `user@host:` dropped first,
        // cut at 32 UTF-16 units.
        assert_eq!(short_title("grope@host:~/koko"), "koko");
        assert_eq!(short_title("~/projects/koko/"), "koko");
        assert_eq!(short_title("a/b/c"), "c");
        assert_eq!(short_title("/"), "/");
        assert_eq!(short_title("//"), "//");
        assert_eq!(short_title("title I set"), "title I set");
        assert_eq!(short_title("foo cmd.exe"), "foo cmd.exe");
        assert_eq!(short_title("user@host:"), "user@host:");
        assert_eq!(short_title(&"a".repeat(32)), "a".repeat(32));
        assert_eq!(short_title(&"a".repeat(33)), format!("{}…", "a".repeat(31)));
        // v1 `shellExecutableLabel` regex, backtracking
        // included.
        assert_eq!(
            shell_executable_label(r"C:\WINDOWS\system32\cmd.exe").as_deref(),
            Some("cmd")
        );
        assert_eq!(
            shell_executable_label(
                r"Administrator: C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe"
            )
            .as_deref(),
            Some("PowerShell")
        );
        assert_eq!(
            shell_executable_label(r#""C:\Program Files\PowerShell\7\pwsh.exe""#).as_deref(),
            Some("PowerShell")
        );
        assert_eq!(
            shell_executable_label(r"C:\tools\ssh.exe").as_deref(),
            Some("ssh")
        );
        assert_eq!(
            shell_executable_label("a.exe.exe").as_deref(),
            Some("a.exe")
        );
        assert_eq!(
            shell_executable_label("CC:cmd.exe").as_deref(),
            Some("CC:cmd")
        );
        assert_eq!(shell_executable_label("C:cmd.exe").as_deref(), Some("cmd"));
        assert_eq!(
            shell_executable_label("cmd.exe /c dir").as_deref(),
            Some("cmd")
        );
        assert_eq!(shell_executable_label("cmd.exee"), None);
        assert_eq!(shell_executable_label("foo cmd.exe"), None);
        assert_eq!(shell_executable_label("~/projects/koko"), None);
        assert_eq!(shell_executable_label("mac@host:/srv"), None);
        // Daemon-title fallback (v1 TerminalPane `label`):
        // a bare shell name reads as the cwd segment, any
        // other title stands whole, empty tabs number.
        let mut term = Terminals::default();
        term.apply(In::Listed(Ok(vec![info("term-1"), info("term-2")])));
        term.sessions[0].info.title = "zsh".to_owned();
        term.sessions[0].info.cwd = "/work/alpha-service/".to_owned();
        assert_eq!(term.tab_label(0), "alpha-service");
        term.sessions[0].info.title = "~/projects/koko".to_owned();
        assert_eq!(term.tab_label(0), "~/projects/koko");
        term.sessions[0].info.title = r"C:\WINDOWS\system32\cmd.exe".to_owned();
        assert_eq!(term.tab_label(0), "cmd");
        assert_eq!(term.tab_label(1), "Terminal 2");
        // A notice names the daemon title only (v1
        // `terminalTabLabel`), never the cwd.
        assert_eq!(term.sessions[1].notice_name(), "Terminal");
        assert_eq!(term.sessions[0].notice_name(), "cmd");
        // An empty OSC title keeps the standing tab label
        // (v1 `titleChanged` only records non-empty).
        let out = |term: &mut Terminals, bytes: &[u8]| {
            term.apply(In::Output {
                terminal_id: "term-1".into(),
                bytes: bytes.to_vec(),
                replay: false,
            });
        };
        out(&mut term, b"\x1b]2;~/projects/koko\x07");
        assert_eq!(term.tab_label(0), "koko");
        out(&mut term, b"\x1b]2;\x07");
        assert_eq!(term.tab_label(0), "koko");
    }

    #[test]
    fn vt_grid_cursor_sgr_scroll_alt_mouse() {
        let mut term = Terminals::default();
        term.apply(In::Listed(Ok(vec![info("term-1")])));
        term.outbox.clear();
        let out = |term: &mut Terminals, bytes: &[u8]| {
            term.apply(In::Output {
                terminal_id: "term-1".into(),
                bytes: bytes.to_vec(),
                replay: false,
            });
        };
        let sent = |term: &Terminals| -> Vec<u8> {
            term.outbox
                .iter()
                .filter_map(|queued| match queued {
                    Out::Input { bytes, .. } => Some(bytes.clone()),
                    _ => None,
                })
                .flatten()
                .collect()
        };
        // Cursor addressing overwrites in place.
        out(&mut term, b"hello\r\nworld\x1b[1;2HX\x1b[2;6H!");
        let session = term.active_session().unwrap();
        assert_eq!(session.lines[0], "hXllo");
        assert_eq!(session.partial, "world!");
        // SGR runs carry pens; reset clears.
        out(
            &mut term,
            b"\r\n\x1b[1;31mred\x1b[0m plain \x1b[38;2;1;2;3mtrue\x1b[m",
        );
        let rows = term.active_session().unwrap().paint_rows();
        let row = rows.last().unwrap();
        assert_eq!(row.runs[0].text, "red");
        assert!(row.runs[0].pen.bold);
        assert_eq!(row.runs[0].pen.fg, Some(TermColor::Indexed(1)));
        assert_eq!(row.runs[1].text, " plain ");
        assert_eq!(row.runs[1].pen, Pen::default());
        assert_eq!(row.runs[2].pen.fg, Some(TermColor::Rgb(1, 2, 3)));
        // Insert/delete chars and erase-to-end.
        out(&mut term, b"\r\nabcdef\x1b[3D\x1b[@\x1b[2P\x1b[K");
        assert_eq!(term.active_session().unwrap().partial, "abc");
        // Scroll region: LF inside scrolls region only.
        out(
            &mut term,
            b"\x1b[2J\x1b[2;4r\x1b[2;1Hone\r\ntwo\r\nthree\r\nfour",
        );
        let session = term.active_session().unwrap();
        let texts: Vec<String> = session
            .paint_rows()
            .iter()
            .map(|row| row.runs.iter().map(|run| run.text.as_str()).collect())
            .collect();
        assert_eq!(texts[1], "two");
        assert_eq!(texts[2], "three");
        assert_eq!(texts[3], "four");
        // Alternate screen saves/restores content + cursor.
        out(&mut term, b"\x1b[r\x1b[1;1Hmain\x1b[?1049h\x1b[1;1Heditor");
        let session = term.active_session().unwrap();
        assert!(session.alternate_screen());
        assert_eq!(session.partial, "editor");
        out(&mut term, b"\x1b[?1049l");
        let session = term.active_session().unwrap();
        assert!(!session.alternate_screen());
        assert!(
            session.lines.iter().any(|line| line == "main") || session.partial.starts_with("main")
        );
        // Save/restore cursor + pen.
        out(&mut term, b"\x1b[2J\x1b[1;1H\x1b[32mA\x1b7\x1b[31mB\x1b8C");
        let rows = term.active_session().unwrap().paint_rows();
        assert_eq!(rows[0].runs[0].text, "AC");
        // DEC charset line drawing + tab stop.
        out(&mut term, b"\r\n\x1b(0lqk\x1b(B\tend");
        assert_eq!(
            term.active_session().unwrap().partial,
            "\u{250c}\u{2500}\u{2510}     end"
        );
        // DA / DSR replies ride the input stream.
        term.outbox.clear();
        out(&mut term, b"\x1b[c\x1b[6n");
        let sent_bytes = sent(&term);
        assert!(sent_bytes.starts_with(b"\x1b[?1;2c\x1b["), "{sent_bytes:?}");
        assert!(sent_bytes.ends_with(b"R"), "{sent_bytes:?}");
        // Mouse: SGR press/release, legacy, mode gates.
        out(&mut term, b"\x1b[?1000h\x1b[?1006h");
        let session = term.active_session().unwrap();
        assert_eq!(
            session.mouse_report(0, 4, 2, true, false, 0, 0.0, 0.0),
            Some(b"\x1b[<0;5;3M".to_vec())
        );
        assert_eq!(
            session.mouse_report(0, 4, 2, false, false, 0, 0.0, 0.0),
            Some(b"\x1b[<0;5;3m".to_vec())
        );
        out(&mut term, b"\x1b[?1006l");
        let session = term.active_session().unwrap();
        assert_eq!(
            session.mouse_report(0, 4, 2, true, false, 0, 0.0, 0.0),
            Some(vec![0x1b, b'[', b'M', 32, 37, 35])
        );
        out(&mut term, b"\x1b[?1000l");
        assert_eq!(
            term.active_session()
                .unwrap()
                .mouse_report(0, 0, 0, true, false, 0, 0.0, 0.0),
            None
        );
        // Synchronized + cursor visibility modes: the
        // hold keeps the previous frame (cursor still
        // painted) until it ends.
        out(&mut term, b"\x1b[?2026h\x1b[?25l");
        let session = term.active_session().unwrap();
        assert!(session.synchronized_output());
        assert!(session.cursor_paint(false, false).is_some(), "held frame");
        out(&mut term, b"\x1b[?2026l");
        assert!(!term.active_session().unwrap().synchronized_output());
        assert_eq!(
            term.active_session().unwrap().cursor_paint(false, false),
            None
        );
        out(&mut term, b"\x1b[?25h");
        // OSC 8 link pen + palette override query.
        out(
            &mut term,
            b"\r\n\x1b]8;;https://example.com\x07link\x1b]8;;\x07",
        );
        let rows = term.active_session().unwrap().paint_rows();
        assert_eq!(
            rows.last().unwrap().runs[0].pen.link.as_deref(),
            Some("https://example.com")
        );
        term.outbox.clear();
        out(&mut term, b"\x1b]4;1;rgb:ff/00/00\x07\x1b]4;1;?\x07");
        assert_eq!(sent(&term), b"\x1b]4;1;rgb:ffff/0000/0000\x1b\\");
    }

    #[test]
    fn replayed_scrollback_answers_no_queries() {
        // v1 52d4680 `answer`: DA/DSR/DECRQM/colour
        // queries in replayed scrollback stay silent (a
        // stale reply lands as stray input); live output
        // answers, and the focus report keeps its path
        // even in replay.
        let mut term = Terminals::default();
        term.open(Some("t1".into()));
        term.apply(In::Listed(Ok(vec![info("term-1")])));
        term.outbox.clear();
        let queries: &[u8] =
            b"\x1b[c\x1b[>c\x1b[5n\x1b[6n\x1b[?6n\x1b[?25$p\x1b[4$p\x1b]4;1;?\x07\x1b]11;?\x07";
        term.apply(In::Output {
            terminal_id: "term-1".into(),
            bytes: queries.to_vec(),
            replay: true,
        });
        let sent = |term: &Terminals| -> Vec<u8> {
            term.outbox
                .iter()
                .flat_map(|out| match out {
                    Out::Input { bytes, .. } => bytes.clone(),
                    _ => Vec::new(),
                })
                .collect()
        };
        assert!(sent(&term).is_empty(), "replay silent: {:?}", sent(&term));
        // Focus reporting enabled inside replay still
        // reports (v1: not an answer).
        term.apply(In::Output {
            terminal_id: "term-1".into(),
            bytes: b"\x1b[?1004h".to_vec(),
            replay: true,
        });
        assert_eq!(sent(&term), b"\x1b[O", "replay focus report");
        term.outbox.clear();
        term.apply(In::Output {
            terminal_id: "term-1".into(),
            bytes: queries.to_vec(),
            replay: false,
        });
        let live = sent(&term);
        assert!(
            live.starts_with(b"\x1b[?1;2c\x1b[>0;276;0c\x1b[0n"),
            "{live:?}"
        );
        assert!(
            live.windows(5).any(|w| w == b"\x1b[?1;"),
            "DECXCPR: {live:?}"
        );
        assert!(
            live.windows(9).any(|w| w == b"\x1b[?25;1$y"),
            "DECRQM set: {live:?}"
        );
        assert!(
            live.windows(7).any(|w| w == b"\x1b[4;2$y"),
            "ANSI DECRQM reset: {live:?}"
        );
    }

    #[test]
    fn word_selection_backslash_is_no_separator_like_v1() {
        // v1 selection.ts WORD_SEPARATORS is
        // ' ()[]{}\',"`' — the \' is an escaped quote,
        // not a backslash separator (r89 misread it).
        // A double click anywhere in a Windows path,
        // backslashes included, takes the whole run;
        // a real separator still selects itself alone.
        let mut session = Session::new(info("term-1"));
        session.push_bytes(br"C:\Users\grope\koko-rune");
        session.select_cell(0, 5, true, false, 2, false);
        assert_eq!(session.selected_text(), r"C:\Users\grope\koko-rune");
        session.select_cell(0, 2, true, false, 2, false);
        assert_eq!(session.selected_text(), r"C:\Users\grope\koko-rune");
        session.push_bytes(b" 'x'");
        session.select_cell(0, 25, true, false, 2, false);
        assert_eq!(session.selected_text(), "'");
    }

    #[test]
    fn word_selection_wide_tail_and_blank_cells_like_v1() {
        // v1 selection.ts keeps a wide glyph's second
        // half (`''`) distinct from a never-written cell
        // (`NULL`): `leadCell` backs up only from the
        // second half, so a drag starting on blank cells
        // after text selects no text, not the last
        // character; and the word tail loop joins only
        // that second half, so a word at the end of the
        // text does not highlight the blank cells after
        // it. The word itself stops at the second half
        // (`WORD_SEPARATORS.includes('')` in v1).
        let mut session = Session::new(info("term-1"));
        session.push_bytes("a\u{754c}b c".as_bytes());
        session.select_cell(0, 0, true, false, 2, false);
        assert_eq!(session.selected_text(), "a\u{754c}");
        assert_eq!(session.selection_columns(0), Some((0, 3)));
        session.select_cell(0, 3, true, false, 2, false);
        assert_eq!(session.selected_text(), "b");
        session.select_cell(0, 5, true, false, 2, false);
        assert_eq!(session.selected_text(), "c");
        assert_eq!(session.selection_columns(0), Some((5, 6)));
        session.select_cell(0, 6, true, false, 1, false);
        session.select_cell(0, 9, false, true, 1, false);
        assert_eq!(session.selected_text(), "");
    }

    #[test]
    fn write_notice_once_per_outage_matches_v1() {
        // v1 writeNotice.test.ts: one notice per
        // outage, re-armed by recovery; a fresh notice
        // per terminal, and switching tabs (the screen
        // remounts) starts a new budget.
        let mut term = Terminals::default();
        term.apply(In::Listed(Ok(vec![info("term-1"), info("term-2")])));
        term.outbox.clear();
        let fail = |term: &mut Terminals, id: &str, reason: &str| {
            term.apply(In::InputSettled {
                terminal_id: id.into(),
                restore: Some("ls".into()),
                result: Err(reason.into()),
            })
        };
        assert_eq!(fail(&mut term, "term-1", "down").as_deref(), Some("ls"));
        assert_eq!(term.error.as_deref(), Some("Terminal input failed: down"));
        // Repeats stay quiet and keep the first failure
        // standing; the typed line still restores.
        assert_eq!(
            fail(&mut term, "term-1", "still down").as_deref(),
            Some("ls")
        );
        assert_eq!(term.error.as_deref(), Some("Terminal input failed: down"));
        // Another terminal has its own budget.
        fail(&mut term, "term-2", "other down");
        assert_eq!(
            term.error.as_deref(),
            Some("Terminal input failed: other down")
        );
        // A successful write recovers: the next outage
        // on that terminal notifies again.
        term.apply(In::InputSettled {
            terminal_id: "term-1".into(),
            restore: None,
            result: Ok(()),
        });
        assert_eq!(term.error, None);
        fail(&mut term, "term-1", "down again");
        assert_eq!(
            term.error.as_deref(),
            Some("Terminal input failed: down again")
        );
        // Picking the shown tab remounts nothing;
        // switching away and back starts fresh.
        term.select(0);
        fail(&mut term, "term-1", "quiet");
        assert_eq!(
            term.error.as_deref(),
            Some("Terminal input failed: down again")
        );
        term.select(1);
        term.select(0);
        fail(&mut term, "term-1", "after switch");
        assert_eq!(
            term.error.as_deref(),
            Some("Terminal input failed: after switch")
        );
        // The connection listing live again re-arms
        // every terminal (v1 reconnect `recovered()`).
        term.apply(In::Listed(Ok(vec![info("term-1"), info("term-2")])));
        assert_eq!(term.error, None);
        fail(&mut term, "term-1", "post reconnect");
        assert_eq!(
            term.error.as_deref(),
            Some("Terminal input failed: post reconnect")
        );
        // A terminal already gone stays silent.
        term.error = None;
        fail(&mut term, "term-gone", "gone");
        assert_eq!(term.error, None);
    }

    #[test]
    fn selection_copy_find_and_mouse_wiring() {
        let mut term = Terminals::default();
        term.apply(In::Listed(Ok(vec![info("term-1")])));
        term.outbox.clear();
        let out = |term: &mut Terminals, bytes: &[u8]| {
            term.apply(In::Output {
                terminal_id: "term-1".into(),
                bytes: bytes.to_vec(),
                replay: false,
            });
        };
        let sent = |term: &Terminals| -> Vec<u8> {
            term.outbox
                .iter()
                .filter_map(|queued| match queued {
                    Out::Input { bytes, .. } => Some(bytes.clone()),
                    _ => None,
                })
                .flatten()
                .collect()
        };
        // v1 selection.test.ts: chosen cells across rows,
        // either drag direction.
        out(&mut term, b"first line\r\nsecond line");
        let session = term.active_session_mut().unwrap();
        session.select_cell(0, 6, true, false, 1, false);
        session.select_cell(1, 6, false, true, 1, false);
        assert_eq!(session.selected_text(), "line\nsecond");
        session.select_cell(1, 6, true, false, 1, false);
        session.select_cell(0, 6, false, true, 1, false);
        assert_eq!(session.selected_text(), "line\nsecond");
        assert_eq!(session.selection_columns(0), Some((6, 69)));
        assert_eq!(session.selection_columns(1), Some((0, 6)));
        // Double click = word, triple = logical line,
        // select-all spans every row, typing clears.
        session.select_cell(0, 2, true, false, 2, false);
        assert_eq!(session.selected_text(), "first");
        session.select_cell(1, 2, true, false, 3, false);
        assert_eq!(session.selected_text(), "second line");
        session.select_all();
        assert_eq!(session.selected_text(), "first line\nsecond line");
        session.clear_selection();
        assert_eq!(session.selected_text(), "");
        // Wide glyph: selection from its trailing cell
        // keeps the whole character (v1 test).
        out(&mut term, b"\r\nab\xe7\x95\x8ccd");
        let session = term.active_session_mut().unwrap();
        session.select_cell(2, 3, true, false, 1, false);
        session.select_cell(2, 5, false, true, 1, false);
        assert_eq!(session.selected_text(), "\u{754c}c");
        // Find: fresh from top, step wraps, backwards
        // wraps the other way, empty/no-hit clear.
        let session = term.active_session_mut().unwrap();
        assert_eq!(
            session.find_in_scrollback("LINE", FindDir::Forward, None),
            Some(0)
        );
        assert_eq!(
            session.find_in_scrollback("line", FindDir::Forward, Some(0)),
            Some(1)
        );
        assert_eq!(
            session.find_in_scrollback("line", FindDir::Forward, Some(1)),
            Some(0)
        );
        assert_eq!(
            session.find_in_scrollback("line", FindDir::Backward, None),
            Some(1)
        );
        assert_eq!(
            session.find_in_scrollback("nope", FindDir::Forward, None),
            None
        );
        assert_eq!(session.find_match, None);
        assert_eq!(session.find_in_scrollback("", FindDir::Forward, None), None);
        // Mouse: legacy release is code 3, cells past 223
        // report nothing, X10 presses only, no modifiers.
        out(&mut term, b"\x1b[?1000h");
        let session = term.active_session().unwrap();
        assert_eq!(session.mouse_tracking(), 1000);
        assert_eq!(
            session.mouse_report(2, 4, 2, false, false, 0, 0.0, 0.0),
            Some(vec![0x1b, b'[', b'M', 35, 37, 35])
        );
        assert_eq!(
            session.mouse_report(0, 300, 2, true, false, 0, 0.0, 0.0),
            None
        );
        out(&mut term, b"\x1b[?1000l\x1b[?9h");
        let session = term.active_session().unwrap();
        assert_eq!(
            session.mouse_report(0, 0, 0, true, false, 24, 0.0, 0.0),
            Some(vec![0x1b, b'[', b'M', 32, 33, 33]),
            "X10 drops modifier bits"
        );
        assert_eq!(
            session.mouse_report(0, 0, 0, false, false, 0, 0.0, 0.0),
            None
        );
        // send_mouse queues through the ordered stream.
        out(&mut term, b"\x1b[?9l\x1b[?1002h\x1b[?1006h");
        term.outbox.clear();
        assert!(term.send_mouse(0, 4, 2, true, false, 0, 0.0, 0.0));
        assert!(term.send_mouse(0, 5, 2, true, true, 8, 0.0, 0.0));
        assert!(term.send_mouse(0, 5, 2, false, false, 0, 0.0, 0.0));
        assert_eq!(sent(&term), b"\x1b[<0;5;3M\x1b[<40;6;3M\x1b[<0;6;3m");
        // Wheel under tracking: one report per notch,
        // remainder kept; shift declines (scrollback).
        term.outbox.clear();
        assert!(term.send_wheel(Wheel {
            col: 4,
            row: 2,
            dy: -20.0,
            precise: false,
            shift: false,
            mods: 0,
            px: 0.0,
            py: 0.0
        }));
        assert_eq!(sent(&term), b"\x1b[<64;5;3M");
        term.outbox.clear();
        assert!(term.send_wheel(Wheel {
            col: 4,
            row: 2,
            dy: 10.0,
            precise: false,
            shift: false,
            mods: 0,
            px: 0.0,
            py: 0.0
        }));
        assert!(sent(&term).is_empty(), "half notch held");
        assert!(term.send_wheel(Wheel {
            col: 4,
            row: 2,
            dy: 10.0,
            precise: false,
            shift: false,
            mods: 0,
            px: 0.0,
            py: 0.0
        }));
        assert_eq!(sent(&term), b"\x1b[<65;5;3M");
        assert!(!term.send_wheel(Wheel {
            col: 4,
            row: 2,
            dy: -20.0,
            precise: false,
            shift: true,
            mods: 0,
            px: 0.0,
            py: 0.0
        }));
        // Alternate screen without tracking: wheel becomes
        // cursor keys; shift scrolls instead.
        out(&mut term, b"\x1b[?1002l\x1b[?1049h");
        term.outbox.clear();
        assert!(term.send_wheel(Wheel {
            col: 0,
            row: 0,
            dy: -60.0,
            precise: true,
            shift: false,
            mods: 0,
            px: 0.0,
            py: 0.0
        }));
        assert_eq!(sent(&term), b"\x1b[B\x1b[B");
        term.outbox.clear();
        assert!(!term.send_wheel(Wheel {
            col: 0,
            row: 0,
            dy: -60.0,
            precise: true,
            shift: true,
            mods: 0,
            px: 0.0,
            py: 0.0
        }));
        assert!(sent(&term).is_empty());
        out(&mut term, b"\x1b[?1049l");
        assert!(
            !term.send_wheel(Wheel {
                col: 0,
                row: 0,
                dy: -60.0,
                precise: true,
                shift: false,
                mods: 0,
                px: 0.0,
                py: 0.0
            }),
            "normal screen, no tracking: scrollback scrolls"
        );
    }

    #[test]
    fn sgr_pixels_and_synchronized_hold() {
        let mut term = Terminals::default();
        term.apply(In::Listed(Ok(vec![info("term-1")])));
        term.outbox.clear();
        let out = |term: &mut Terminals, bytes: &[u8]| {
            term.apply(In::Output {
                terminal_id: "term-1".into(),
                bytes: bytes.to_vec(),
                replay: false,
            });
        };
        // SGR-pixels (1016): pixel point, not the
        // cell; 1006 on drops back to cells, 1016
        // off leaves SGR (v1 vt.ts).
        out(&mut term, b"\x1b[?1000h\x1b[?1016h");
        let session = term.active_session().unwrap();
        assert_eq!(
            session.mouse_report(0, 4, 2, true, false, 0, 30.7, 45.2),
            Some(b"\x1b[<0;31;46M".to_vec())
        );
        out(&mut term, b"\x1b[?1016l");
        let session = term.active_session().unwrap();
        assert_eq!(
            session.mouse_report(0, 4, 2, true, false, 0, 30.7, 45.2),
            Some(b"\x1b[<0;5;3M".to_vec()),
            "1016 off keeps SGR cells"
        );
        out(&mut term, b"\x1b[?1016h\x1b[?1006h");
        let session = term.active_session().unwrap();
        assert_eq!(
            session.mouse_report(0, 4, 2, true, false, 0, 30.7, 45.2),
            Some(b"\x1b[<0;5;3M".to_vec()),
            "1006 on drops pixels"
        );
        // Synchronized output: paint holds the frame
        // from before the hold until it ends; the
        // grid keeps folding underneath.
        out(&mut term, b"before\r\n");
        out(&mut term, b"\x1b[?2026hheld text");
        let session = term.active_session().unwrap();
        assert!(session.synchronized_output());
        assert!(
            session
                .paint_rows()
                .iter()
                .all(|row| !row.runs.iter().any(|run| run.text.contains("held"))),
            "held frame paints"
        );
        assert!(term.sync_held());
        out(&mut term, b" more\x1b[?2026l");
        let session = term.active_session().unwrap();
        assert!(
            session.paint_rows().iter().any(|row| row
                .runs
                .iter()
                .any(|run| run.text.contains("held text more"))),
            "release paints whole"
        );
        assert!(!term.sync_held());
        // The 1s guard releases a stuck hold.
        out(&mut term, b"\x1b[?2026hstuck");
        assert!(term.sync_held());
        if let Some(session) = term.active_session_mut()
            && let Some(held) = &mut session.held_frame
        {
            held.since -= std::time::Duration::from_secs(2);
        }
        assert!(term.tick_sync());
        assert!(!term.sync_held());
        assert!(!term.active_session().unwrap().synchronized_output());
    }

    #[test]
    fn votes_dedupe_rollback_and_resend_on_reconnect() {
        let mut term = Terminals::default();
        term.vote_visibility(true, false);
        term.set_activity(true, false);
        assert!(term.outbox.is_empty(), "unsupported daemon: no votes");
        term.vote_visibility(true, true);
        term.vote_visibility(true, true);
        term.set_activity(true, true);
        assert_eq!(
            term.outbox,
            [
                Out::Visibility { visible: true },
                Out::ActivitySet { enabled: true },
            ]
        );
        assert_eq!(
            Out::Visibility { visible: false }.call(),
            ("terminals.visibility", json!({ "visible": false }))
        );
        assert_eq!(
            Out::ActivitySet { enabled: false }.call(),
            ("terminals.activity.set", json!({ "enabled": false }))
        );
        // A refused vote rolls back so the next sync retries.
        term.apply(In::VisibilitySettled {
            visible: true,
            result: Err("nope".into()),
        });
        term.outbox.clear();
        term.vote_visibility(true, true);
        assert_eq!(term.outbox, [Out::Visibility { visible: true }]);
        // Reconnect: fresh connection re-votes both.
        term.connection_reset();
        term.outbox.clear();
        term.vote_visibility(true, true);
        term.set_activity(true, true);
        assert_eq!(term.outbox.len(), 2);
    }

    #[test]
    fn close_tab_removes_marker_and_last_tab_recreates() {
        let mut term = Terminals::default();
        term.apply(In::Listed(Ok(vec![info("term-1"), info("term-2")])));
        term.outbox.clear();
        // Background finish marks term-2.
        term.apply_at(
            In::Activity {
                terminal_id: "term-2".into(),
                kind: ActivityKind::CommandFinished {
                    exit_code: Some(1),
                    duration_ms: 60_000,
                },
            },
            1_000,
        );
        assert_eq!(term.marker("term-2"), Some("Failed"));
        assert_eq!(term.notices.len(), 1);
        assert_eq!(term.notices[0].body, "Command failed with exit code 1.");
        // Selecting it clears the marker; closing the
        // background tab keeps the active one.
        term.select(1);
        assert_eq!(term.marker("term-2"), None);
        term.outbox.clear();
        assert!(term.close_tab(0));
        assert_eq!(term.active.as_deref(), Some("term-2"));
        assert_eq!(
            term.outbox,
            [Out::Close {
                terminal_id: "term-1".into()
            }]
        );
        // Last tab: close + fresh shell (v1).
        term.outbox.clear();
        assert!(term.close_tab(0));
        assert!(term.sessions.is_empty());
        assert!(matches!(term.outbox[0], Out::Close { .. }));
        assert!(matches!(term.outbox[1], Out::Create { .. }));
        assert!(!term.close_tab(0));
    }

    #[test]
    fn lagged_and_reconnect_replay_never_doubles_and_exited_tabs_close() {
        let mut term = Terminals::default();
        term.open(Some("t1".into()));
        term.apply(In::Listed(Ok(vec![
            info("term-1"),
            info("term-2"),
            info("term-3"),
        ])));
        term.outbox.clear();
        let output = |term: &mut Terminals, id: &str| {
            term.apply(In::Output {
                terminal_id: id.into(),
                bytes: b"$ ls\r\nfile\r\n$ ".to_vec(),
                replay: false,
            });
        };
        output(&mut term, "term-1");
        assert_eq!(term.sessions[0].lines, ["$ ls", "file"]);
        // Lagged: screen resets, fresh subscribe replays,
        // the replayed bytes paint once (v1 `\x1bc`+attach).
        term.apply(In::Lagged {
            terminal_id: "term-1".into(),
        });
        assert_eq!(
            term.outbox,
            [Out::Subscribe {
                terminal_id: "term-1".into()
            }]
        );
        assert!(term.sessions[0].lines.is_empty());
        term.outbox.clear();
        output(&mut term, "term-1");
        assert_eq!(term.sessions[0].lines, ["$ ls", "file"]);
        // Reconnect relist: resubscribe replay also starts
        // from a fresh screen, never doubles scrollback.
        term.relist();
        term.outbox.clear();
        term.apply(In::Listed(Ok(vec![
            info("term-1"),
            info("term-2"),
            info("term-3"),
        ])));
        assert!(term.sessions[0].lines.is_empty());
        output(&mut term, "term-1");
        assert_eq!(term.sessions[0].lines, ["$ ls", "file"]);
        // Closing the selected tab shows the last one
        // (v1 `select(null)` + `current` fallback).
        term.outbox.clear();
        assert_eq!(term.active.as_deref(), Some("term-1"));
        assert!(term.close_tab(0));
        assert_eq!(term.active.as_deref(), Some("term-3"));
        // Exited tab closes itself at +600 ms, not before;
        // the last exited tab reopens a fresh shell.
        term.outbox.clear();
        term.apply_at(
            In::Exited {
                terminal_id: "term-3".into(),
                exit_code: Some(0),
            },
            1_000,
        );
        assert!(term.needs_attention_tick());
        assert!(!term.tick_exit_closes(1_599));
        assert_eq!(term.sessions.len(), 2);
        assert!(term.tick_exit_closes(1_600));
        assert_eq!(term.active.as_deref(), Some("term-2"));
        assert_eq!(
            term.outbox,
            [Out::Close {
                terminal_id: "term-3".into()
            }]
        );
        term.outbox.clear();
        term.apply_at(
            In::Exited {
                terminal_id: "term-2".into(),
                exit_code: None,
            },
            2_000,
        );
        assert!(term.tick_exit_closes(2_600));
        assert!(term.sessions.is_empty());
        assert!(matches!(term.outbox[0], Out::Close { .. }));
        assert!(matches!(term.outbox[1], Out::Create { .. }));
        assert!(!term.needs_attention_tick());
    }

    #[test]
    fn attention_thresholds_viewing_and_quiet() {
        let mut term = Terminals::default();
        term.apply(In::Listed(Ok(vec![info("term-1"), info("term-2")])));
        term.outbox.clear();
        // Short command: silent. Unknown terminal: silent.
        for (id, duration_ms) in [("term-2", 5_000), ("ghost", 90_000)] {
            term.apply_at(
                In::Activity {
                    terminal_id: id.into(),
                    kind: ActivityKind::CommandFinished {
                        exit_code: Some(0),
                        duration_ms,
                    },
                },
                0,
            );
        }
        assert!(term.notices.is_empty() && term.marker("term-2").is_none());
        // Sustained output (heartbeats inside the quiet
        // window) then quiet: one Idle notice.
        for at_ms in [0, 7_000, 14_000, 21_000] {
            term.apply_at(
                In::Activity {
                    terminal_id: "term-2".into(),
                    kind: ActivityKind::Output { bytes: 150 },
                },
                at_ms,
            );
        }
        term.tick_attention(30_000);
        assert!(term.notices.is_empty(), "not quiet yet");
        term.tick_attention(31_000);
        assert_eq!(term.marker("term-2"), Some("Idle"));
        assert_eq!(term.notices.len(), 1);
        term.tick_attention(60_000);
        assert_eq!(term.notices.len(), 1, "once per episode");
        // Sparse output a quiet window apart starts a
        // new episode each time (v1 `output`): it never
        // accumulates a sustained span, tick or no tick.
        for at_ms in [40_000, 55_000, 70_000] {
            term.apply_at(
                In::Activity {
                    terminal_id: "term-2".into(),
                    kind: ActivityKind::Output { bytes: 600 },
                },
                at_ms,
            );
        }
        term.tick_attention(85_000);
        assert_eq!(term.notices.len(), 1, "sparse logs stay silent");
        // Viewing the active tab settles its exit silently
        // but still marks it exited.
        term.set_viewing(true);
        term.apply_at(
            In::Activity {
                terminal_id: "term-1".into(),
                kind: ActivityKind::Exited { exit_code: Some(0) },
            },
            70_000,
        );
        assert_eq!(term.notices.len(), 1);
        assert_eq!(term.marker("term-1"), None);
        assert!(!term.sessions[0].info.alive);
    }

    #[test]
    fn pane_fit_and_resize_propagation() {
        // v1 fitTerminal at the 538-wide dock host.
        assert_eq!(fit_terminal(538.0, 800.0), (68, 35));
        assert_eq!(fit_terminal(10.0, 10.0), (2, 1));
        let mut term = Terminals::default();
        term.apply(In::Listed(Ok(vec![info("term-1")])));
        term.outbox.clear();
        term.resize_pane(538.0, 800.0);
        assert_eq!(term.pane_size(), (68, 35));
        assert_eq!(
            term.outbox,
            [Out::Resize {
                terminal_id: "term-1".into(),
                cols: 68,
                rows: 35,
            }]
        );
        // Same fitted size: no repeat resize.
        term.resize_pane(540.0, 805.0);
        assert_eq!(term.outbox.len(), 1);
        // Create uses the fitted size.
        term.outbox.clear();
        term.create();
        assert!(matches!(
            term.outbox[0],
            Out::Create {
                cols: 68,
                rows: 35,
                ..
            }
        ));
        // Seeded scenes never resize.
        let mut seeded = Terminals::default();
        seeded.seed(vec!["hi".into()]);
        seeded.resize_pane(538.0, 800.0);
        assert_eq!(seeded.pane_size(), (COLS, ROWS));
        assert!(seeded.outbox.is_empty());
    }

    #[test]
    fn mouse_screen_row_clamps_to_fitted_rows_like_v1() {
        // Tall pane (fit_terminal 538x800 -> 35 rows):
        // rows past the 24-row create height report as
        // themselves, bottom clamps at 34, not 23.
        let mut session = Session::new(info("term-1"));
        session.resize(68, 35);
        assert_eq!(session.rows(), 35);
        assert_eq!(mouse_screen_row(30, 0, session.rows()), 30);
        assert_eq!(mouse_screen_row(99, 0, session.rows()), 34);
        // History rows above the screen clamp to its top;
        // the offset shifts screen rows down first.
        assert_eq!(mouse_screen_row(2, 5, session.rows()), 0);
        assert_eq!(mouse_screen_row(40, 5, session.rows()), 34);
        // Short pane: never report past its last row,
        // even though the create height would allow it.
        session.resize(68, 10);
        assert_eq!(mouse_screen_row(20, 0, session.rows()), 9);
    }

    #[test]
    fn scrollback_cap_and_paint_window() {
        // Daemon replay scale (5,000 lines) survives whole:
        // the old 1,000-row cap truncated it.
        let mut session = Session::new(info("term-1"));
        let mut replay = String::new();
        for n in 0..5_000 {
            replay.push_str(&format!("line {n}\r\n"));
        }
        session.push_bytes(replay.as_bytes());
        let total = session.paint_row_count();
        assert!(total >= 5_000, "replay kept: {total}");
        assert_eq!(total, session.paint_rows().len());
        // Window ranges: head+tail before an offset lands,
        // one window around the anchor after, whole when short.
        assert_eq!(
            paint_window_ranges(total, None),
            vec![0..PAINT_WINDOW / 2, total - PAINT_WINDOW / 2..total]
        );
        assert_eq!(
            paint_window_ranges(total, Some(2_000)),
            vec![2_000..2_000 + PAINT_WINDOW]
        );
        assert_eq!(paint_window_ranges(10, None), vec![0..10]);
        assert_eq!(paint_anchor(0.0), 0);
        assert_eq!(paint_anchor(ROW_PX * 1_000.0), 1_000 - PAINT_WINDOW / 4);
        // A window materializes only its rows, in order.
        let window = session.paint_window(100..103);
        let texts: Vec<String> = window
            .iter()
            .map(|row| row.runs.iter().map(|run| run.text.as_str()).collect())
            .collect();
        assert!(texts[0].starts_with("line 100"), "{texts:?}");
        assert!(texts[2].starts_with("line 102"), "{texts:?}");
        // Row cap: batch trim past the 128 slack lands on
        // v1's 24,000, oldest drained first.
        let mut grid = Grid::new(COLS, ROWS);
        for id in 0..(MAX_HISTORY + 200) {
            grid.remember(GridRow {
                id: id as u64,
                cells: vec![Cell::blank(Pen::default())],
                wrapped: false,
                exit_code: None,
            });
        }
        assert!(grid.history.len() <= MAX_HISTORY + 128);
        assert_eq!(grid.history_cells, grid.history.len());
        grid.trim_history();
        assert_eq!(grid.history.len(), MAX_HISTORY);
        assert_eq!(grid.history[0].id, 200);
        // Cell cap: wide rows drain to 6M cells.
        let mut grid = Grid::new(COLS, ROWS);
        for id in 0..21_u64 {
            grid.remember(GridRow {
                id,
                cells: vec![Cell::blank(Pen::default()); 300_000],
                wrapped: false,
                exit_code: None,
            });
        }
        assert!(grid.history_cells <= MAX_HISTORY_CELLS);
        assert_eq!(grid.history[0].id, 1);
    }

    #[test]
    fn margin_clamp_scroll_up_and_osc_colour_pairs() {
        let mut session = Session::new(info("term-1"));
        // Region 2..4 (rows 1..=3): cursor inside stops
        // at the margins on CSI A/B/E/F (v1 vt.ts).
        session.push_bytes(b"\x1b[2;4r\x1b[3;1H\x1b[99A");
        assert_eq!(session.grid.y, 1);
        session.push_bytes(b"\x1b[99B");
        assert_eq!(session.grid.y, 3);
        session.push_bytes(b"\x1b[5;5H\x1b[99F");
        assert_eq!((session.grid.x, session.grid.y), (0, 1));
        // Origin mode: relative move re-adds the margin
        // (v1 vt.test: 99B lands row 3, then 99A row 2).
        session.push_bytes(b"\x1b[?6h\x1b[1;1H\x1b[99B");
        assert_eq!(session.grid.y, 3);
        session.push_bytes(b"\x1b[99A");
        assert_eq!(session.grid.y, 2);
        session.push_bytes(b"\x1b[?6l");
        // Past-screen region bottom means last row.
        session.push_bytes(b"\x1b[2;999r");
        assert_eq!(
            (session.grid.top(), session.grid.bottom()),
            (1, usize::from(ROWS) - 1)
        );
        session.push_bytes(b"\x1b[r");
        // CSI S scrolls the screen, not into scrollback.
        // Cursor is homed, so the legacy `lines` view
        // (rows above the cursor) is empty and the
        // scrolled-up row is the cursor row/`partial`.
        let mut session = Session::new(info("term-1"));
        session.push_bytes(b"one\r\ntwo\r\nthree\x1b[1;1H\x1b[S");
        assert!(session.grid.history.is_empty());
        assert_eq!(session.grid.buf().screen[0].text(), "two");
        assert_eq!(session.grid.buf().screen[1].text(), "three");
        assert_eq!(session.partial, "two");
        // Soft reset keeps newline mode (v1 softReset).
        session.push_bytes(b"\x1b[20h\x1b[!p");
        assert!(session.grid.newline);
        // OSC 4 pairs and OSC 10 successive slots all
        // land; queries answer rgb16 + ST (v1 rgb16).
        session.push_bytes(
            b"\x1b]4;1;rgb:ff/00/00;2;#00ff00\x07\x1b]10;rgb:01/02/03;rgb:04/05/06\x07",
        );
        assert_eq!(session.grid.resolve(TermColor::Indexed(1)), (255, 0, 0));
        assert_eq!(session.grid.resolve(TermColor::Indexed(2)), (0, 255, 0));
        assert_eq!(session.grid.fg_override, Some((1, 2, 3)));
        assert_eq!(session.grid.bg_override, Some((4, 5, 6)));
        session.pending_reply.clear();
        session.push_bytes(b"\x1b]10;?;?\x07");
        assert_eq!(
            session.pending_reply,
            b"\x1b]10;rgb:0101/0202/0303\x1b\\\x1b]11;rgb:0404/0505/0606\x1b\\".to_vec()
        );
        // OSC 104 resets every named index.
        session.push_bytes(b"\x1b]104;1;2\x07");
        assert!(session.grid.palette_overrides.is_empty());
    }

    #[test]
    fn title_stack_gate_cap_and_empty_push() {
        let mut session = Session::new(info("term-1"));
        // Empty title pushes too (v1 title starts ''),
        // so pop restores empty over a later OSC title.
        session.push_bytes(b"\x1b[22t\x1b]2;later\x07\x1b[23t");
        assert_eq!(session.title_override.as_deref(), Some(""));
        // Icon form (second param 1) and other seconds
        // are inert for both push and pop.
        session.push_bytes(b"\x1b]2;kept\x07\x1b[22;1t\x1b[22;3t");
        assert!(session.grid.title_stack.is_empty());
        session.push_bytes(b"\x1b[22;2t\x1b]2;other\x07\x1b[23;1t");
        assert_eq!(session.title_override.as_deref(), Some("other"));
        assert_eq!(session.grid.title_stack, ["kept"]);
        session.push_bytes(b"\x1b[23;0t");
        assert_eq!(session.title_override.as_deref(), Some("kept"));
        // Pop on an empty stack leaves the title alone.
        session.push_bytes(b"\x1b[23t");
        assert_eq!(session.title_override.as_deref(), Some("kept"));
        // Cap 10: the eleventh push drops the oldest.
        for at in 0..11 {
            session.push_bytes(format!("\x1b]2;t{at}\x07\x1b[22t").as_bytes());
        }
        assert_eq!(session.grid.title_stack.len(), 10);
        assert_eq!(
            session.grid.title_stack.first().map(String::as_str),
            Some("t1")
        );
        assert_eq!(
            session.grid.title_stack.last().map(String::as_str),
            Some("t10")
        );
    }

    #[test]
    fn ris_keeps_title_stack_and_theme_palette() {
        let mut session = Session::new(info("term-1"));
        session.set_theme_palette(Some([(9, 8, 7); 16]), Some((1, 2, 3)), Some((4, 5, 6)));
        // OSC fg override, pushed title, then a new title.
        session.push_bytes(b"\x1b]10;rgb:0a/0b/0c\x07\x1b]2;kept\x07\x1b[22t\x1b]2;other\x07");
        // RIS clears grid/modes and OSC overrides, but v1
        // fullReset leaves title, title stack and the
        // terminal's own colours standing.
        session.push_bytes(b"junk\x1bc");
        assert_eq!(session.title_override.as_deref(), Some("other"));
        assert_eq!(session.grid.title_stack, ["kept"]);
        assert_eq!(session.grid.theme_fg, Some((1, 2, 3)));
        assert_eq!(session.grid.theme_cursor, Some((4, 5, 6)));
        assert_eq!(session.grid.theme_ansi, Some([(9, 8, 7); 16]));
        assert_eq!(session.grid.fg_override, None);
        // A same-chunk OSC 10 query after RIS reports the
        // theme fg again, not the override or a default.
        session.pending_reply.clear();
        session.push_bytes(b"\x1b]10;?\x07");
        assert_eq!(
            session.pending_reply,
            b"\x1b]10;rgb:0101/0202/0303\x1b\\".to_vec()
        );
        // The surviving stack still pops.
        session.push_bytes(b"\x1b[23t");
        assert_eq!(session.title_override.as_deref(), Some("kept"));
    }

    #[test]
    fn saved_cursor_tracks_scrollback_and_alt_leave_keeps_cursor() {
        let mut session = Session::new(info("term-1"));
        for at in 0..30 {
            session.push_bytes(format!("line{at}\r\n").as_bytes());
        }
        assert_eq!(session.grid.history.len(), 7);
        assert_eq!(session.grid.base, 7);
        // Save at screen row 4, scroll three more rows
        // into history, restore: v1's absolute saved row
        // lands on the same line (row 1), not row 4.
        session.push_bytes(b"\x1b[5;3H\x1b7\x1b[24;1H\r\n\r\n\r\n\x1b8");
        assert_eq!(session.grid.base, 10);
        assert_eq!((session.grid.x, session.grid.y), (2, 1));
        // Soft reset's saved cursor is the screen top
        // even with scrollback standing (v1 `base`).
        session.push_bytes(b"\x1b[!p\x1b[10;5H\x1b8");
        assert_eq!((session.grid.x, session.grid.y), (0, 0));
        // ED 3 clears history and base together.
        session.push_bytes(b"\x1b[3J");
        assert!(session.grid.history.is_empty());
        assert_eq!(session.grid.base, 0);
        // 47 leaves the cursor where the alternate
        // screen left it; only 1049 restores (v1
        // `leaveAlternate` vs the 1049 save/restore).
        session.push_bytes(b"\x1b[3;4H\x1b[?47h\x1b[6;7H\x1b[?47l");
        assert_eq!((session.grid.x, session.grid.y), (6, 5));
        session.push_bytes(b"\x1b[2;2H\x1b[?1049h\x1b[8;8H\x1b[?1049l");
        assert_eq!((session.grid.x, session.grid.y), (1, 1));
        // IL/DL home the column; outside the margins
        // they are inert and keep it (v1 `L`/`M`).
        session.push_bytes(b"\x1b[5;10H\x1b[L");
        assert_eq!((session.grid.x, session.grid.y), (0, 4));
        session.push_bytes(b"\x1b[5;10H\x1b[M");
        assert_eq!((session.grid.x, session.grid.y), (0, 4));
        session.push_bytes(b"\x1b[2;4r\x1b[1;10H\x1b[L");
        assert_eq!((session.grid.x, session.grid.y), (9, 0));
    }

    #[test]
    fn charsets_g2_g3_locking_shifts_and_saved_active() {
        let mut session = Session::new(info("term-1"));
        let row0 = |session: &Session| -> String {
            session.grid.buf().screen[0]
                .cells
                .iter()
                .map(|cell| cell.text.as_str())
                .collect()
        };
        // G2/G3 designate + locking shifts (ESC n/o/}/~);
        // designating a non-locked slot leaves the
        // active charset alone (v1 `escape`).
        session.push_bytes(b"\x1b*0\x1b+A");
        assert_eq!(session.grid.charset, None);
        session.push_bytes(b"\x1bnlq");
        assert_eq!(row0(&session), "\u{250c}\u{2500}");
        session.push_bytes(b"\x1b[2J\x1b[H\x1bo#");
        assert_eq!(row0(&session), "\u{a3}");
        session.push_bytes(b"\x1b[2J\x1b[H\x1b}q\x1b~q\x0fq");
        assert_eq!(row0(&session), "\u{2500}qq");
        // `-`/`./` designate G1/G2/G3 (v1 group - 3).
        session.push_bytes(b"\x1b-0\x0eq");
        assert_eq!(row0(&session), "\u{2500}qq\u{2500}");
        session.push_bytes(b"\x1b[2J\x1b[H\x1b.A\x1bn#\x1b/=\x1bo#");
        assert_eq!(row0(&session), "\u{a3}\u{f9}");
        // Unknown designate final is ignored whole;
        // `B` is the identity set; DEC b/h/i glyphs and
        // a national table (`4`: `[` is one `ij` cell).
        session.push_bytes(b"\x1b[2J\x1b[H\x0f\x1b(0\x1b(1bhi");
        assert_eq!(row0(&session), "\u{2409}\u{2424}\u{240b}");
        session.push_bytes(b"\x1b[2J\x1b[H\x1b(4[#");
        assert_eq!(row0(&session), "ij\u{a3}");
        assert_eq!(session.grid.x, 2);
        // Saved charset is the active set itself (v1
        // `saved.charset`): restore revives DEC while
        // the G0 slot holds `B`, and SI re-reads the
        // slot and drops it again.
        session.push_bytes(b"\x1b[2J\x1b[H\x1b(Bq\x1b(0\x1b7\x1b(Bq\x1b8q\x0fq");
        assert_eq!(row0(&session), "q\u{2500}q");
        assert_eq!(session.grid.charsets[0], None);
        // DECANM set clears every slot and re-reads the
        // locked one; soft reset clears all charset
        // state (v1 `privateMode` 2 / `softReset`).
        session.push_bytes(b"\x1b[?2h");
        assert_eq!(session.grid.charsets, [None; 4]);
        assert_eq!(session.grid.charset, None);
        session.push_bytes(b"\x1b*0\x1bn\x1b[!p");
        assert_eq!(session.grid.charsets, [None; 4]);
        assert_eq!((session.grid.glevel, session.grid.charset), (0, None));
    }

    #[test]
    fn repeat_preceding_reprints_cell_text_only_when_joined() {
        fn run(bytes: &[u8]) -> Session {
            let mut session = Session::new(info("term-1"));
            session.push_bytes(bytes);
            session
        }
        fn row0(session: &Session) -> String {
            session.grid.buf().screen[0]
                .cells
                .iter()
                .map(|cell| cell.text.as_str())
                .collect()
        }
        // Cell text, not the raw char: DEC `q` printed
        // as U+2500 repeats as U+2500 (v1
        // `repeatPreceding` reads `line.chars[at]`).
        let session = run(b"\x1b(0q\x1b[2b");
        assert_eq!(row0(&session), "\u{2500}\u{2500}\u{2500}");
        // A two-char `ij` cell repeats through `print`
        // as separate `i`/`j` cells: 1 + 2*2 columns.
        let session = run(b"\x1b(4[\x1b[2b");
        assert_eq!(row0(&session), "ijijij");
        assert_eq!(session.grid.x, 5);
        assert_eq!(session.grid.buf().screen[0].cells.len(), 5);
        // Wide glyph plus combining mark repeats whole;
        // the join width survives the combining print.
        let session = run("\u{3042}\u{301}\u{1b}[2b".as_bytes());
        assert_eq!(
            row0(&session),
            "\u{3042}\u{301}\u{3042}\u{301}\u{3042}\u{301}"
        );
        assert_eq!(session.grid.x, 6);
        // Chained repeats keep joining (the repeat's
        // own prints set the join width again).
        let session = run(b"a\x1b[2b\x1b[2b");
        assert_eq!(row0(&session), "aaaaa");
        // DEL is ignored in ground state and keeps the
        // join (v1 `writeInner` ground branch).
        let session = run(b"a\x7f\x1b[2b");
        assert_eq!(row0(&session), "aaa");
        // Any intervening control sequence clears the
        // join width: SGR, cursor move, charset
        // designate, OSC, ESC, BEL and LF all repeat
        // nothing (v1 `csi`/`escape`/`control`).
        for bytes in [
            &b"a\x1b[31m\x1b[3b"[..],
            &b"ab\x1b[D\x1b[3b"[..],
            &b"q\x1b(0\x1b[3b"[..],
            &b"a\x1b]2;t\x07\x1b[3b"[..],
            &b"a\x1b7\x1b[3b"[..],
            &b"a\x07\x1b[3b"[..],
            &b"\x1b[3b"[..],
        ] {
            let session = run(bytes);
            assert!(
                !row0(&session).contains("aaa"),
                "{bytes:?} repeated: {:?}",
                row0(&session)
            );
        }
        assert_eq!(row0(&run(b"a\x1b[31m\x1b[3b")), "a");
        assert_eq!(row0(&run(b"ab\x1b[D\x1b[3b")), "ab");
        assert_eq!(row0(&run(b"\x1b[3b")), "");
        // LF clears too, and the repeat does not land
        // on the next row.
        let session = run(b"a\n\x1b[3b");
        assert_eq!(row0(&session), "a");
        assert!(session.grid.buf().screen[1].cells.is_empty());
    }

    #[test]
    fn parser_interruptions_and_c1_match_v1_write_inner() {
        fn run(bytes: &[u8]) -> Session {
            let mut session = Session::new(info("term-1"));
            session.push_bytes(bytes);
            session
        }
        fn row(session: &Session, at: usize) -> String {
            session.grid.buf().screen[at].text()
        }
        fn fg(session: &Session, y: usize, x: usize) -> Option<TermColor> {
            session.grid.buf().screen[y].cells[x].pen.fg
        }
        // CAN/SUB cancel a CSI whole: no SGR, and the
        // join is cleared so a following repeat is inert.
        let session = run(b"ab\x1b[31\x18c");
        assert_eq!(row(&session, 0), "abc");
        assert_eq!(fg(&session, 0, 2), None);
        assert_eq!(row(&run(b"a\x1b[31\x1a\x1b[2b"), 0), "a");
        // A control inside CSI executes first, then the
        // CSI completes: LF moves, SGR still lands, and
        // a DSR after an in-CSI LF reports the new row.
        let session = run(b"ab\x1b[31\nmc");
        // LF keeps column 2, so `c` lands at (1, 2)
        // behind two blank cells. `GridRow::text` is
        // the legacy lines view and skips leading
        // unwritten blanks, so probe the cells.
        let cells = &session.grid.buf().screen[1].cells;
        assert!(cells[..2].iter().all(|cell| cell.text.is_empty()));
        assert_eq!(cells[2].text, "c");
        assert_eq!(fg(&session, 1, 2), Some(TermColor::Indexed(1)));
        assert_eq!(run(b"\x1b[6\nn").pending_reply, b"\x1b[2;1R".to_vec());
        // ESC inside CSI cancels it; ESC inside OSC
        // executes the OSC and keeps the join for a
        // following CSI b, where BEL clears it.
        let session = run(b"ab\x1b[31\x1b[32mc");
        assert_eq!(fg(&session, 0, 2), Some(TermColor::Indexed(2)));
        let session = run(b"a\x1b]2;t\x1b[2b");
        assert_eq!(session.title_override.as_deref(), Some("t"));
        assert_eq!(row(&session, 0), "aaa");
        assert_eq!(row(&run(b"a\x1b]2;t\x07\x1b[2b"), 0), "a");
        // String sequences ignore BEL and text until
        // ST/CAN, across chunk boundaries too.
        assert_eq!(row(&run(b"a\x1bPzz\x07zz\x1b\\b"), 0), "ab");
        assert_eq!(row(&run(b"a\x1b_zz\x18b"), 0), "ab");
        let mut session = Session::new(info("term-1"));
        session.push_bytes(b"a\x1bPzz");
        session.push_bytes(b"\x07z\x1b\\b");
        assert_eq!(row(&session, 0), "ab");
        // Controls inside OSC are dropped, not executed.
        let session = run(b"\x1b]2;a\nb\x07");
        assert_eq!(session.title_override.as_deref(), Some("ab"));
        assert_eq!(session.grid.y, 0);
        // C1 starters and ST act as their ESC forms;
        // ST keeps the join, another C1 discards an
        // OSC in progress and executes as a control.
        let session = run("\u{9b}31mc".as_bytes());
        assert_eq!(fg(&session, 0, 0), Some(TermColor::Indexed(1)));
        let session = run("a\u{9d}2;t\u{9c}\x1b[2b".as_bytes());
        assert_eq!(session.title_override.as_deref(), Some("t"));
        assert_eq!(row(&session, 0), "aaa");
        assert_eq!(row(&run("\u{90}zz\u{9c}b".as_bytes()), 0), "b");
        let session = run("\x1b]2;bad\u{84}x".as_bytes());
        assert_eq!(session.title_override, None);
        assert_eq!(row(&session, 1), "x");
        let mut session = Session::new(info("term-1"));
        session.push_bytes("\u{9b}3".as_bytes());
        session.push_bytes(b"1mc");
        assert_eq!(fg(&session, 0, 0), Some(TermColor::Indexed(1)));
        // Malformed CSI is discarded whole (join kept):
        // a second prefix, or a parameter byte after
        // an intermediate. DEL inside CSI/escape is
        // ignored and the sequence continues.
        assert_eq!(row(&run(b"a\x1b[?1?2m\x1b[2b"), 0), "aaa");
        let session = run(b"\x1b[31\"5mc");
        assert_eq!(fg(&session, 0, 0), None);
        let session = run(b"\x1b[31\x7fmc");
        assert_eq!(fg(&session, 0, 0), Some(TermColor::Indexed(1)));
        let session = run(b"\x1b\x7f[31mc");
        assert_eq!(fg(&session, 0, 0), Some(TermColor::Indexed(1)));
        // Dispatch key is prefix+intermediates+final:
        // ?J erases, !p soft-resets with a parameter,
        // DA answers only parameter 0, ESC Z is inert.
        // ?J erases but keeps the cursor at column 2,
        // so `c` lands behind two blank cells (same
        // leading-blank probe caveat as above).
        let session = run(b"ab\x1b[?2Jc");
        let cells = &session.grid.buf().screen[0].cells;
        assert!(cells[..2].iter().all(|cell| cell.text.is_empty()));
        assert_eq!(cells[2].text, "c");
        let session = run(b"\x1b[31m\x1b[1!pc");
        assert_eq!(fg(&session, 0, 0), None);
        assert!(run(b"\x1b[1c").pending_reply.is_empty());
        assert_eq!(run(b"\x1b[c").pending_reply, b"\x1b[?1;2c".to_vec());
        assert_eq!(row(&run(b"ab\x1bZc"), 0), "abc");
    }

    #[test]
    fn decaln_fills_cells_directly_like_v1_escape() {
        // v1 `escape` '#8': chars `E`, styles 0,
        // wrapped cleared, margins reset, cursor
        // (0, 0); pen/charset/insert/history stand.
        let mut session = Session::new(Info {
            cols: 5,
            rows: 4,
            ..info("term-1")
        });
        // Scroll two rows into history, leave a wrapped
        // row on screen, then narrow the margins, turn
        // origin on, and arm a red bold pen, the DEC
        // charset and insert mode.
        session.push_bytes(b"h1\r\nh2\r\nh3\r\nh4\r\nh5\r\nabcdefghij\r\n");
        session.push_bytes(b"\x1b[2;3r\x1b[?6h\x1b[41;1m\x1b(0\x1b[4h");
        session.grid.buf_mut().screen[1].exit_code = Some(3.into());
        let history: Vec<String> = session.grid.history.iter().map(|row| row.text()).collect();
        assert!(!history.is_empty());
        assert!(session.grid.buf().screen.iter().any(|row| row.wrapped));
        session.push_bytes(b"\x1b#8");
        let buf = session.grid.buf();
        assert_eq!((buf.top, buf.bottom), (0, 3), "margins reset");
        for row in &buf.screen {
            assert_eq!(row.text(), "EEEEE");
            assert!(!row.wrapped);
            assert_eq!(row.cells.len(), 5);
            assert!(
                row.cells
                    .iter()
                    .all(|cell| cell.pen == Pen::default() && cell.width == 1),
                "style 0, not the armed pen"
            );
        }
        assert_eq!(buf.screen[1].exit_code, Some(3.into()), "mark rides along");
        assert_eq!(
            (session.grid.x, session.grid.y),
            (0, 0),
            "origin mode does not offset the home"
        );
        assert_eq!(
            session
                .grid
                .history
                .iter()
                .map(|row| row.text())
                .collect::<Vec<_>>(),
            history,
            "history untouched"
        );
        // The armed state still applies to the next
        // print: DEC `q` is a line glyph in the red
        // bold pen, inserted ahead of the `E`s.
        session.push_bytes(b"q");
        let first = &session.grid.buf().screen[0].cells[0];
        assert_eq!(first.text, "\u{2500}");
        assert_eq!(first.pen.bg, Some(TermColor::Indexed(1)));
        assert!(first.pen.bold);
        assert_eq!(session.grid.buf().screen[0].text(), "\u{2500}EEEE");
        // In the alternate buffer only that buffer
        // fills and resets; the normal screen stands.
        let mut session = Session::new(Info {
            cols: 5,
            rows: 4,
            ..info("term-1")
        });
        session.push_bytes(b"keep\x1b[?1049h\x1b[2;3r\x1b#8");
        assert_eq!(session.grid.buf().screen[3].text(), "EEEEE");
        assert_eq!((session.grid.buf().top, session.grid.buf().bottom), (0, 3));
        session.push_bytes(b"\x1b[?1049l");
        assert_eq!(session.grid.buf().screen[0].text(), "keep");
    }

    #[test]
    fn erase_blank_rows_carry_background_like_v1() {
        // v1 `blank(this.erase, cols)`: scrollRegion,
        // RI, CSI `S` and IL/DL insert a row of
        // erase-style cells (background only, no
        // other pen attributes); CSI `T` inserts
        // `blank(0, cols)` and stays empty; with no
        // background the erase style is 0 and v1
        // `blank` materializes no cells at all.
        let erase_pen = Pen {
            bg: Some(TermColor::Indexed(1)),
            ..Pen::default()
        };
        // (sequence after the armed pen, row the
        // blank lands on, filled with erase cells?)
        let cases: &[(&[u8], usize, bool)] = &[
            (b"\n\n\n\n", 3, true), // line-feed scroll
            (b"\x1bM", 0, true),    // reverse index
            (b"\x1b[S", 3, true),   // scroll up
            (b"\x1b[T", 0, false),  // scroll down: style 0
            (b"\x1b[L", 0, true),   // insert lines
            (b"\x1b[M", 3, true),   // delete lines
        ];
        for (sequence, at, filled) in cases {
            let mut session = Session::new(Info {
                cols: 5,
                rows: 4,
                ..info("term-1")
            });
            // Red background + bold: only the
            // background may ride into the blank row.
            session.push_bytes(b"\x1b[41;1m");
            session.push_bytes(sequence);
            let row = &session.grid.buf().screen[*at];
            if *filled {
                assert_eq!(row.cells.len(), 5, "{sequence:?}");
                assert!(
                    row.cells
                        .iter()
                        .all(|cell| cell.text.is_empty() && cell.pen == erase_pen),
                    "{sequence:?}"
                );
            } else {
                assert!(row.cells.is_empty(), "{sequence:?}");
            }
        }
        // No background set: the scrolled-in row is
        // empty, exactly as v1 `blank(0, cols)`.
        let mut session = Session::new(Info {
            cols: 5,
            rows: 4,
            ..info("term-1")
        });
        session.push_bytes(b"\x1b[S");
        assert!(session.grid.buf().screen[3].cells.is_empty());
    }

    #[test]
    fn print_blank_cells_carry_full_pen_like_v1() {
        // v1 `print` inserts in the full pen style
        // (`insertCells(..., this.style)`) and blanks
        // an orphaned wide second half in it too;
        // only CSI `@` inserts in the erase style
        // (background only).
        let full_pen = Pen {
            fg: Some(TermColor::Indexed(1)),
            bg: Some(TermColor::Indexed(1)),
            bold: true,
            ..Pen::default()
        };
        let erase_pen = Pen {
            bg: Some(TermColor::Indexed(1)),
            ..Pen::default()
        };
        let session = |tail: &[u8]| {
            let mut session = Session::new(Info {
                cols: 5,
                rows: 2,
                ..info("term-1")
            });
            // `abc` + a wide glyph filling cols 3-4,
            // red fg/bg + bold armed, cursor home.
            session.push_bytes(b"\x1b[31;41;1mabc\xe3\x81\x82\x1b[H");
            session.push_bytes(tail);
            session
        };
        // Insert-mode print shifts the wide glyph
        // off the right edge; the truncated cell
        // blanks in the full pen, not erase style.
        let printed = session(b"\x1b[4hX");
        let row = &printed.grid.buf().screen[0];
        assert_eq!(row.text(), "Xabc ");
        assert_eq!(row.cells[4].text, "");
        assert_eq!(row.cells[4].pen, full_pen);
        // CSI `@` on the same row: inserted and
        // truncated blanks carry erase style only.
        let inserted = session(b"\x1b[@");
        let row = &inserted.grid.buf().screen[0];
        assert_eq!(row.text(), "abc ");
        assert_eq!(row.cells[0].pen, erase_pen);
        assert_eq!(row.cells[4].text, "");
        assert_eq!(row.cells[4].pen, erase_pen);
        // Overwriting a wide glyph's first half
        // orphans its second half under the cursor;
        // that blank carries the full pen.
        let mut orphan = Session::new(Info {
            cols: 5,
            rows: 2,
            ..info("term-1")
        });
        orphan.push_bytes(b"\x1b[31;41;1m\xe3\x81\x82\x1b[HX");
        let row = &orphan.grid.buf().screen[0];
        assert_eq!(row.cells[1].text, "");
        assert_eq!(row.cells[1].pen, full_pen);
    }
    #[test]
    fn pending_wrap_cursor_and_dsr_match_v1() {
        // v1 `csi` at 4dcaca7: `I`/`Z` break without
        // moving at `x == cols`, `g`/HTS write
        // `tabs[x]` raw (past the edge), `@`/`P`/`X`
        // restrict first, and DSR `6n` answers raw
        // `y + 1` even in origin mode.
        let session = |tail: &[u8]| {
            let mut session = Session::new(Info {
                cols: 10,
                rows: 5,
                ..info("term-1")
            });
            session.push_bytes(b"0123456789");
            assert_eq!(session.grid.x, 10, "pending wrap");
            session.push_bytes(tail);
            session
        };
        // CHT/CBT do not move a pending-wrap cursor.
        assert_eq!(session(b"\x1b[I").grid.x, 10);
        assert_eq!(session(b"\x1b[Z").grid.x, 10);
        assert_eq!(session(b"\x1b[3Z").grid.x, 10);
        // ICH/DCH/ECH restrict to the last column
        // and act there; the cursor stays put. ICH
        // materializes its inserted blank cell;
        // DCH/ECH with no erase background leave the
        // row sparse (v1 `blank(0, cols)` makes no
        // cells), so no trailing blank cell exists.
        for (tail, text, cells) in [
            (&b"\x1b[@"[..], "012345678 ", 10),
            (b"\x1b[P", "012345678", 9),
            (b"\x1b[X", "012345678", 9),
        ] {
            let acted = session(tail);
            assert_eq!(acted.grid.x, 9, "{tail:?}");
            let row = &acted.grid.buf().screen[0];
            assert_eq!(row.text(), text, "{tail:?}");
            assert_eq!(row.cells.len(), cells, "{tail:?}");
            if cells == 10 {
                assert!(row.cells[9].text.is_empty(), "{tail:?}");
            }
        }
        // HTS in pending wrap sets tabs[cols], not
        // tabs[cols - 1]; CSI g clears tabs[cols]
        // and leaves a stop at cols - 1 standing.
        let mut hts = Session::new(Info {
            cols: 10,
            rows: 5,
            ..info("term-1")
        });
        hts.push_bytes(b"\x1b[9G\x1b[g\x1b[H0123456789\x1bH");
        assert_eq!(hts.grid.buf().tabs.get(9), Some(&false));
        assert_eq!(hts.grid.buf().tabs.get(10), Some(&true));
        // C1 HTS (0x88) takes the same raw column.
        hts.grid.control('\u{88}');
        assert_eq!(hts.grid.buf().tabs.get(10), Some(&true));
        let mut clear = Session::new(Info {
            cols: 10,
            rows: 5,
            ..info("term-1")
        });
        clear.push_bytes(b"\x1b[10G\x1bH\x1b[H0123456789\x1b[g");
        assert_eq!(clear.grid.buf().tabs.get(9), Some(&true));
        assert_eq!(clear.grid.buf().tabs.get(10), Some(&false));
        clear.push_bytes(b"\x1b[9G\t");
        assert_eq!(clear.grid.x, 9, "stop at cols - 1 survived");
        // DSR in origin mode: scroll region rows
        // 2-4, origin on, cursor to origin row 2
        // col 3 (raw row 3); v1 answers 3;3, not
        // the origin-relative 2;3.
        let mut dsr = Session::new(Info {
            cols: 10,
            rows: 5,
            ..info("term-1")
        });
        dsr.push_bytes(b"\x1b[2;4r\x1b[?6h\x1b[2;3H\x1b[6n");
        assert_eq!(dsr.pending_reply, b"\x1b[3;3R");
    }
    #[test]
    fn sgr_blink_and_extended_colour_match_v1() {
        // v1 `sgr`/`extractColor`/`color` at 4dcaca7:
        // blink on 5 only, invalid colour modes leave
        // the pen and eat their tail, missing colour
        // components read 0, index wraps `& 0xff`.
        let pen = |bytes: &[u8]| {
            let mut session = Session::new(info("term-1"));
            session.push_bytes(bytes);
            session.grid.pen.clone()
        };
        assert!(!pen(b"\x1b[6m").blink, "SGR 6 inert");
        assert!(pen(b"\x1b[5m").blink);
        // Invalid mode keeps fg and consumes the 1.
        let kept = pen(b"\x1b[31m\x1b[38;7;1m");
        assert_eq!(kept.fg, Some(TermColor::Indexed(1)));
        assert!(!kept.bold);
        // Long invalid tail: five params eaten, the
        // sixth (bold) still runs; mode 0 eats six.
        let tail = pen(b"\x1b[38;7;1;3;4;9;1m");
        assert!(tail.bold && !tail.italic && !tail.strike);
        let zero = pen(b"\x1b[38;0;1;3;4;9;7;1m");
        assert!(zero.bold && !zero.inverse);
        // Bare 38 and colon-invalid leave fg; the
        // param after a colon form still runs.
        assert_eq!(pen(b"\x1b[31m\x1b[38m").fg, Some(TermColor::Indexed(1)));
        let colon = pen(b"\x1b[31m\x1b[38:7:1;3m");
        assert_eq!(colon.fg, Some(TermColor::Indexed(1)));
        assert!(colon.italic && !colon.bold);
        // Missing components default 0, index wraps,
        // RGB clamps; bg/underline share the rules.
        assert_eq!(pen(b"\x1b[38;5m").fg, Some(TermColor::Indexed(0)));
        assert_eq!(pen(b"\x1b[38;5;300m").fg, Some(TermColor::Indexed(44)));
        assert_eq!(pen(b"\x1b[38:5:256m").fg, Some(TermColor::Indexed(0)));
        assert_eq!(pen(b"\x1b[38;2m").fg, Some(TermColor::Rgb(0, 0, 0)));
        assert_eq!(pen(b"\x1b[38;2;10;20m").fg, Some(TermColor::Rgb(10, 20, 0)));
        assert_eq!(
            pen(b"\x1b[38;2;300;0;0m").fg,
            Some(TermColor::Rgb(255, 0, 0))
        );
        assert_eq!(pen(b"\x1b[42m\x1b[48;7m").bg, Some(TermColor::Indexed(2)));
        assert_eq!(
            pen(b"\x1b[58;5;9m\x1b[58;7m").underline_color,
            Some(TermColor::Indexed(9))
        );
    }

    #[test]
    fn osc8_and_xcolor_match_v1() {
        // v1 `oscCommand`/`parseColor` at 4dcaca7:
        // OSC 8 without its second `;` is inert, and
        // `#rgb` forms scale per digit count, rounded.
        let mut session = Session::new(info("term-1"));
        session.push_bytes(b"\x1b]8;;https://example.com\x07");
        assert_eq!(
            session.grid.pen.link.as_deref(),
            Some("https://example.com")
        );
        // Truncated forms keep the standing link;
        // only an empty URI after `;;` clears it.
        session.push_bytes(b"\x1b]8;id=1\x07\x1b]8\x07");
        assert_eq!(
            session.grid.pen.link.as_deref(),
            Some("https://example.com"),
            "no second ; is inert"
        );
        session.push_bytes(b"\x1b]8;;\x07");
        assert_eq!(session.grid.pen.link, None);
        // Hash forms: 3, 6, 9 and 12 digits.
        let fg = |bytes: &[u8]| {
            let mut session = Session::new(info("term-1"));
            session.push_bytes(bytes);
            session.grid.fg_override
        };
        assert_eq!(fg(b"\x1b]10;#f80\x07"), Some((255, 136, 0)));
        assert_eq!(fg(b"\x1b]10;#ff8800\x07"), Some((255, 136, 0)));
        assert_eq!(fg(b"\x1b]10;#123456789\x07"), Some((18, 69, 120)));
        assert_eq!(fg(b"\x1b]10;#ffff00000000\x07"), Some((255, 0, 0)));
        // Other lengths leave the colour standing.
        assert_eq!(
            fg(b"\x1b]10;#f00\x07\x1b]10;#ff\x07\x1b]10;#ffff\x07\x1b]10;#123456789012345\x07"),
            Some((255, 0, 0)),
            "invalid # lengths inert"
        );
        // rgb: rounds (0x010/0xfff -> 1, not 0), is
        // case-insensitive, and wants exactly three
        // 1-4 digit channels.
        assert_eq!(fg(b"\x1b]10;rgb:010/000/000\x07"), Some((1, 0, 0)));
        assert_eq!(fg(b"\x1b]10;RGB:FF/80/00\x07"), Some((255, 128, 0)));
        assert_eq!(
            fg(b"\x1b]10;#f00\x07\x1b]10;rgb:fffff/0/0\x07\x1b]10;rgb:ff/00\x07\x1b]10;rgb:ff/00/00/00\x07"),
            Some((255, 0, 0)),
            "malformed rgb: inert"
        );
        // OSC 4 shares the parser.
        let mut palette = Session::new(info("term-1"));
        palette.push_bytes(b"\x1b]4;1;#0f0\x07");
        assert_eq!(palette.grid.palette_overrides, vec![(1, (0, 255, 0))]);
    }

    #[test]
    fn osc133_exit_code_js_number_match_v1() {
        // v1 `shellMark` at 4dcaca7: `Number(...)`
        // gated by `Number.isInteger`, stored as a JS
        // number and printed by `Number::toString`.
        let marked = |raw: &str| {
            let mut session = Session::new(info("term-1"));
            session.push_bytes(format!("$ cmd\r\n\x1b]133;C\x07\x1b]133;D;{raw}\x07$ ").as_bytes());
            session
                .lines
                .iter()
                .filter_map(|line| line.exit_code.map(|code| code.to_string()))
                .collect::<Vec<_>>()
        };
        for (raw, want) in [
            ("", "0"),
            (" 7 ", "7"),
            ("\u{a0}7\u{feff}", "7"),
            ("+7", "7"),
            ("-0", "0"),
            ("007", "7"),
            ("08", "8"),
            ("7.0", "7"),
            ("7.", "7"),
            (".5e1", "5"),
            ("1e2", "100"),
            ("1E+2", "100"),
            ("0x10", "16"),
            ("0Xff", "255"),
            ("0o17", "15"),
            ("0b101", "5"),
            ("3000000000", "3000000000"),
            ("9007199254740993", "9007199254740992"),
            ("0x20000000000001", "9007199254740992"),
            ("0x20000000000003", "9007199254740996"),
            ("1e20", "100000000000000000000"),
            ("1e21", "1e+21"),
            ("-1.23e25", "-1.23e+25"),
        ] {
            if want.is_empty() {
                assert!(marked(raw).is_empty(), "{raw:?} marks nothing");
            } else {
                assert_eq!(marked(raw), [want], "{raw:?}");
            }
        }
        for raw in [
            "1.5",
            "abc",
            "Infinity",
            "-Infinity",
            "1e400",
            "-0x10",
            "+0x10",
            "1_000",
            "0x",
            "0b2",
            "0o8",
            ".",
            "+",
            "1e",
            "1e+",
            "0x1.8",
            "7 7",
            "\u{85}7",
            "NaN",
            "1,000",
        ] {
            assert!(marked(raw).is_empty(), "{raw:?} marks nothing");
        }
        // Extra `;` fields after the code are v1's
        // `split(';')[0]`: ignored, code still stamps.
        let mut session = Session::new(info("term-1"));
        session.push_bytes(b"$ cmd\r\n\x1b]133;C\x07\x1b]133;D;3;aid=9\x07$ ");
        assert_eq!(
            session.lines[0].exit_code.map(|code| code.to_string()),
            Some("3".to_owned())
        );
        // A rejected code still consumes the pending
        // command (v1 clears it before the gate).
        let mut session = Session::new(info("term-1"));
        session.push_bytes(b"$ cmd\r\n\x1b]133;C\x07\x1b]133;D;1.5\x07\x1b]133;D;0\x07$ ");
        assert!(session.lines.iter().all(|line| line.exit_code.is_none()));
    }

    #[test]
    fn resize_tab_seeding_lone_marks_osc133_match_v1() {
        // The r81 left list, against v1 `vt.ts` at
        // 4dcaca7 (`resize`, `print`, `shellMark`).
        fn sized(cols: u16) -> Session {
            Session::new(Info {
                cols,
                rows: 5,
                ..info("term-1")
            })
        }
        fn row_text(session: &Session, row: usize) -> String {
            session.grid.buf().screen[row]
                .cells
                .iter()
                .map(|cell| cell.text.as_str())
                .collect()
        }
        fn stops(tabs: &[bool]) -> Vec<usize> {
            tabs.iter()
                .enumerate()
                .filter_map(|(at, &set)| set.then_some(at))
                .collect()
        }

        // Lone combining marks print as their own
        // cell and advance; only a standing join
        // state joins them to the base glyph.
        let mut session = sized(20);
        session.push_bytes("\u{301}ab".as_bytes());
        assert_eq!(row_text(&session, 0), "\u{301}ab");
        assert_eq!(session.grid.x, 3);
        assert_eq!(session.grid.buf().screen[0].cells[0].width, 1);
        let mut session = sized(20);
        session.push_bytes("a\x1b[31m\u{301}b".as_bytes());
        assert_eq!(row_text(&session, 0), "a\u{301}b", "SGR broke the join");
        assert_eq!(session.grid.x, 3);
        let mut session = sized(20);
        session.push_bytes("\u{301}\u{302}".as_bytes());
        assert_eq!(session.grid.x, 2, "second lone mark is its own cell");
        let mut session = sized(20);
        session.push_bytes("a\u{301}\u{302}b".as_bytes());
        assert_eq!(row_text(&session, 0), "a\u{301}\u{302}b");
        assert_eq!(session.grid.x, 2, "joined marks share the base cell");
        // Insert mode: a lone mark inserts nothing,
        // it overwrites (v1 `insertCells(…, 0)`).
        let mut session = sized(20);
        session.push_bytes("ab\r\x1b[4h\u{301}".as_bytes());
        assert_eq!(row_text(&session, 0), "\u{301}b");
        assert_eq!(session.grid.x, 1);
        // Pending wrap with the join broken by OSC:
        // the mark lands past the edge, the next
        // glyph wraps (v1 width-0 wrap check).
        let mut session = sized(4);
        session.push_bytes("abcd\x1b]2;t\x07\u{301}e".as_bytes());
        assert_eq!(row_text(&session, 0), "abcd\u{301}");
        assert_eq!(row_text(&session, 1), "e");
        assert_eq!((session.grid.x, session.grid.y), (1, 1));

        // OSC 133: C on a blank first row pends
        // nothing; D with no `;` marks nothing and
        // still consumes the pending command; `D;`
        // is exit code 0.
        let marked = |session: &Session| {
            session
                .lines
                .iter()
                .filter_map(|line| {
                    line.exit_code
                        .map(|code| (line.text.clone(), code.to_string()))
                })
                .collect::<Vec<_>>()
        };
        let mut session = sized(20);
        session.push_bytes(b"\x1b]133;C\x07\x1b]133;D;0\x07");
        assert!(marked(&session).is_empty(), "blank first row");
        let mut session = sized(20);
        session.push_bytes(b"$ false\r\n\x1b]133;C\x07\x1b]133;D\x07\x1b]133;D;1\x07");
        assert!(marked(&session).is_empty(), "bare D consumes, marks none");
        let mut session = sized(20);
        session.push_bytes(b"$ true\r\n\x1b]133;C\x07\x1b]133;D;\x07");
        assert_eq!(marked(&session), [("$ true".to_owned(), "0".to_owned())]);

        // Tab stops across resize: kept as they
        // stand, new stops seeded every 8 from the
        // last stop below the new width.
        let mut session = sized(20);
        session.resize(40, 5);
        assert_eq!(stops(&session.grid.normal.tabs), [0, 8, 16, 24, 32]);
        let mut session = sized(20);
        session.push_bytes(b"\x1b[3g\x1b[4G\x1bH");
        session.resize(40, 5);
        assert_eq!(
            stops(&session.grid.normal.tabs),
            [3, 11, 19, 27, 35],
            "custom phase continues"
        );
        session.push_bytes(b"\x1b[H\t");
        assert_eq!(session.grid.x, 3);
        session.push_bytes(b"\t");
        assert_eq!(session.grid.x, 11);
        let mut session = sized(20);
        session.push_bytes(b"\x1b[3g");
        session.resize(40, 5);
        assert_eq!(
            stops(&session.grid.normal.tabs),
            [0, 8, 16, 24, 32],
            "cleared-all regains defaults from 0"
        );
        // Shrink keeps stops past the edge; a stop
        // exactly at the new width seeds nothing.
        let mut session = sized(40);
        session.resize(24, 5);
        assert_eq!(stops(&session.grid.normal.tabs), [0, 8, 16, 24, 32]);
        session.resize(40, 5);
        assert_eq!(stops(&session.grid.normal.tabs), [0, 8, 16, 24, 32]);
        // A stop at the old `cols` (pending-wrap HTS)
        // is the seed phase on widening.
        let mut session = sized(20);
        session.push_bytes(b"\x1b[3g01234567890123456789\x1bH");
        assert_eq!(stops(&session.grid.normal.tabs), [20]);
        session.resize(28, 5);
        assert_eq!(stops(&session.grid.normal.tabs), [20]);
        session.resize(36, 5);
        assert_eq!(stops(&session.grid.normal.tabs), [20, 28]);
        // Alternate screen: both buffers keep and
        // seed their own stops.
        let mut session = sized(20);
        session.push_bytes(b"\x1b[?1049h\x1b[3g\x1b[4G\x1bH");
        session.resize(40, 5);
        assert_eq!(stops(&session.grid.alt.tabs), [3, 11, 19, 27, 35]);
        assert_eq!(stops(&session.grid.normal.tabs), [0, 8, 16, 24, 32]);
    }

    #[test]
    fn paste_guard_matches_v1() {
        // v1 pasteGuard.test.ts: a paste resolving
        // while focused delivers; blur or hide before
        // the clipboard resolves drops it, refocus /
        // show does not revive it, pasting again
        // reads fresh.
        let mut term = Terminals::default();
        let ticket = term.paste_ticket();
        assert!(term.paste_fresh(ticket), "focused paste delivers");
        // Blur drops the pending paste.
        term.focus_out();
        assert!(!term.paste_fresh(ticket), "blur drops");
        term.focus_in();
        assert!(!term.paste_fresh(ticket), "refocus does not revive");
        // Pasting again after refocus is fresh.
        let ticket = term.paste_ticket();
        assert!(term.paste_fresh(ticket));
        // Hide drops it; show does not revive; the
        // per-tick visibility report must not drop a
        // paste started while already hidden/shown.
        term.set_window_visible(false);
        assert!(!term.paste_fresh(ticket), "hide drops");
        term.set_window_visible(true);
        assert!(!term.paste_fresh(ticket), "show does not revive");
        let ticket = term.paste_ticket();
        term.set_window_visible(true);
        assert!(term.paste_fresh(ticket), "steady visible keeps");
        term.set_window_visible(false);
        term.set_window_visible(false);
        let ticket = term.paste_ticket();
        term.set_window_visible(false);
        assert!(term.paste_fresh(ticket), "steady hidden keeps");
    }

    #[test]
    fn suggested_command_bar_marker_matches_v1() {
        // v1 suggestion.test.ts + Terminal.tsx: the
        // marker notes, replaces, and clears per
        // terminal; caret keys keep it, editing keys
        // end it; a history pick and the exit clear
        // it too.
        let mut term = Terminals::default();
        term.apply(In::Listed(Ok(vec![info("term-1"), info("term-2")])));
        term.outbox.clear();
        term.note_inserted_suggestion("term-1", "git status");
        term.note_inserted_suggestion("term-2", "ls -la");
        assert_eq!(term.suggestion_for("term-1"), Some("git status"));
        term.note_inserted_suggestion("term-1", "git diff");
        assert_eq!(term.suggestion_for("term-1"), Some("git diff"));
        assert_eq!(term.active_suggestion(), Some("git diff"));
        // Caret movement and Ctrl-A/E/B/F keep the marker.
        for key in [
            rune::Key::Left,
            rune::Key::Right,
            rune::Key::Home,
            rune::Key::End,
            rune::Key::PageUp,
            rune::Key::PageDown,
        ] {
            assert!(term.send_key(&ev(key, rune::Mods::default())));
            assert_eq!(term.active_suggestion(), Some("git diff"));
        }
        for ch in ['a', 'e', 'b', 'f'] {
            assert!(term.send_key(&ev(rune::Key::Command(ch), mods(4))));
            assert_eq!(term.active_suggestion(), Some("git diff"));
        }
        // Typing ends it; the other terminal's stands.
        assert!(term.send_key(&ev(rune::Key::Text("x".into()), rune::Mods::default())));
        assert_eq!(term.suggestion_for("term-1"), None);
        assert_eq!(term.suggestion_for("term-2"), Some("ls -la"));
        // Enter, Backspace, Tab, Up and Ctrl-C end it
        // too (each re-noted first).
        for event in [
            ev(rune::Key::Enter, rune::Mods::default()),
            ev(rune::Key::Backspace, rune::Mods::default()),
            ev(rune::Key::Tab, rune::Mods::default()),
            ev(rune::Key::Up, rune::Mods::default()),
            ev(rune::Key::Command('c'), mods(4)),
        ] {
            term.note_inserted_suggestion("term-1", "pwd");
            assert!(term.send_key(&event));
            assert_eq!(term.suggestion_for("term-1"), None);
        }
        // A history pick clears the active marker.
        term.history = vec![HistoryEntry {
            terminal_id: "term-1".into(),
            command: "ls".into(),
            display_command: "ls".into(),
            exit_code: Some(0),
            project_name: None,
            cwd: String::new(),
            secret_like: false,
            started_at: String::new(),
            finished: true,
        }];
        term.note_inserted_suggestion("term-1", "pwd");
        assert!(term.pick_history(0, HistoryPick::Insert));
        assert_eq!(term.suggestion_for("term-1"), None);
        // The exit clears it, and the bar never paints
        // for a dead terminal.
        term.note_inserted_suggestion("term-1", "pwd");
        term.apply(In::Exited {
            terminal_id: "term-1".into(),
            exit_code: Some(0),
        });
        assert_eq!(term.suggestion_for("term-1"), None);
        term.note_inserted_suggestion("term-1", "pwd");
        assert_eq!(term.active_suggestion(), None, "dead: no bar");
        assert_eq!(term.suggestion_for("term-2"), Some("ls -la"));
    }
}
