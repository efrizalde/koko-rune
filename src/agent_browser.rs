//! Agent browser panel + corner view (v1 `fcd3d08`
//! `apps/gpuix/src/agentBrowser/{Panel,View,CornerView,
//! store,keys}` + koko-client `browserLive.ts`): the page
//! an agent has open in a chat, watched in the dock or the
//! corner, driven by the user after Take control.
//! Protocol: `browser.{setup,status,frame,command,input}`
//! (additive at `fcd3d08`; the daemon side rides in the
//! bundled kokod). Settings > Browser is a separate lane;
//! this module only decodes `browser.status`/`setup` so
//! the wire shapes have one home.
//!
//! Deviations, named: the daemon client here is one
//! sequential socket, so the feed holds `browser.frame`
//! for 250 ms instead of v1's 8 s (a held frame would
//! stall every other RPC behind it); remote-machine
//! threads read the local daemon (v1 `callThread` relay
//! not wired for browser calls yet); the corner card is
//! pinned bottom-right, not v1's draggable `Floating`
//! with persisted position; group-chat Pal corner
//! (`GroupBrowserCorner`) is not ported.

use std::collections::HashMap;
use std::sync::Arc;

use rune::{
    Color, El, Icon, ImageCache, Key, KeyEvent, Pixels, SurfaceFit, TextEdit, col, el, icon, row,
    text_input,
};
use serde_json::{Value, json};

use crate::{State, Tokens, font, glyph, label};

macro_rules! glyphs {
    ($($name:ident = $body:literal;)*) => {$(
        static $name: Icon = glyph(stringify!($name), $body);
    )*};
}

glyphs! {
    GLOBE = r#"<circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M3 12h18M12 3c2.5 2.6 3.8 5.7 3.8 9S14.5 18.4 12 21c-2.5-2.6-3.8-5.7-3.8-9S9.5 5.6 12 3Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>"#;
    SHIELD = r#"<path d="M12 3l7 2.5V11c0 4.6-3 8.1-7 10-4-1.9-7-5.4-7-10V5.5Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/><path d="m9 11.5 2.2 2.2L15.5 9.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#;
    BACK = r#"<path d="M15 5.5 8.5 12l6.5 6.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#;
    FWD = r#"<path d="m9 5.5 6.5 6.5L9 18.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#;
    RELOAD = r#"<path d="M20 12a8 8 0 1 1-2.3-5.6M20 3.5V8h-4.5" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#;
    PLUS = r#"<path d="M12 5v14M5 12h14" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#;
    X = r#"<path d="m6 6 12 12M18 6 6 18" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/>"#;
    MORE = r#"<path d="M5 12h.01M12 12h.01M19 12h.01" fill="none" stroke="currentColor" stroke-width="3.2" stroke-linecap="round"/>"#;
    ALERT = r#"<path d="M12 4 21 20H3Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><path d="M12 10v4.5" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><circle cx="12" cy="17.2" r="1" fill="currentColor"/>"#;
    EXPAND = r#"<path d="M9 4H4v5M15 4h5v5M9 20H4v-5M15 20h5v-5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#;
}

// --- protocol types (v1 koko-client types.ts) -----------

/// `browser.status` / `browser.setup` answer
/// (`BrowserStatus`); painted by Settings > Browser.
#[derive(Debug, Clone, PartialEq)]
pub struct Status {
    pub enabled: bool,
    /// `unsupported`/`missing`/`installing`/`installed`/`failed`.
    pub install: String,
    pub progress: Option<f64>,
    pub error: Option<String>,
    pub version: String,
    pub download_bytes: u64,
    pub ready: bool,
    pub open_chats: u64,
}

impl Status {
    pub fn parse(v: &Value) -> Self {
        Self {
            enabled: flag(v, "enabled"),
            install: text(v, "install"),
            progress: v.get("progress").and_then(Value::as_f64),
            error: opt_text(v, "error"),
            version: text(v, "version"),
            download_bytes: v
                .get("download_bytes")
                .and_then(Value::as_u64)
                .unwrap_or_default(),
            ready: flag(v, "ready"),
            open_chats: v
                .get("open_chats")
                .and_then(Value::as_u64)
                .unwrap_or_default(),
        }
    }
}

/// One tab (`BrowserTab`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab {
    pub id: u64,
    pub url: String,
    pub title: String,
    pub loading: bool,
}

/// A page dialog (`BrowserDialog`): `confirm`/`prompt`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialog {
    pub kind: String,
    pub message: String,
}

/// Who drives the page (`BrowserView.driver`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Driver {
    #[default]
    Agent,
    User,
}

/// A chat's browser as the live view shows it
/// (`BrowserView`); transient, never stored.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct View {
    pub rev: u64,
    pub tabs: Vec<Tab>,
    pub active: Option<u64>,
    pub driver: Driver,
    pub busy: bool,
    pub stopped: bool,
    pub hand_over: Option<String>,
    pub action: Option<String>,
    /// Where the last step acted, 0..1 across/down.
    pub point: Option<(f64, f64)>,
    pub width: u32,
    pub height: u32,
    pub touch: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub problem: Option<String>,
    pub dialog: Option<Dialog>,
    /// `text`/`secret` while a field has focus.
    pub typing: Option<String>,
}

impl View {
    pub fn parse(v: &Value) -> Self {
        let tabs = v
            .get("tabs")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .map(|row| Tab {
                        id: row.get("id").and_then(Value::as_u64).unwrap_or_default(),
                        url: text(row, "url"),
                        title: text(row, "title"),
                        loading: flag(row, "loading"),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            rev: v.get("rev").and_then(Value::as_u64).unwrap_or_default(),
            tabs,
            active: v.get("active").and_then(Value::as_u64),
            driver: if text(v, "driver") == "user" {
                Driver::User
            } else {
                Driver::Agent
            },
            busy: flag(v, "busy"),
            stopped: flag(v, "stopped"),
            hand_over: opt_text(v, "hand_over"),
            action: opt_text(v, "action"),
            point: v
                .get("point")
                .and_then(Value::as_array)
                .and_then(|pair| Some((pair.first()?.as_f64()?, pair.get(1)?.as_f64()?))),
            width: num(v, "width"),
            height: num(v, "height"),
            touch: flag(v, "touch"),
            can_go_back: flag(v, "can_go_back"),
            can_go_forward: flag(v, "can_go_forward"),
            problem: opt_text(v, "problem"),
            dialog: v.get("dialog").filter(|d| d.is_object()).map(|d| Dialog {
                kind: text(d, "kind"),
                message: text(d, "message"),
            }),
            typing: opt_text(v, "typing"),
        }
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|tab| Some(tab.id) == self.active)
    }

    pub fn driving(&self) -> bool {
        self.driver == Driver::User
    }
}

/// One picture (`BrowserPicture`); `data` is base64.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub seq: u64,
    pub media_type: String,
    pub data: String,
    pub captured_at: String,
}

/// `browser.frame` / `browser.command` answer
/// (`BrowserFrameResult`); absent view = no browser open.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FrameResult {
    pub view: Option<View>,
    pub picture: Option<Picture>,
}

impl FrameResult {
    pub fn parse(v: &Value) -> Self {
        Self {
            view: v
                .get("view")
                .filter(|view| view.is_object())
                .map(View::parse),
            picture: v
                .get("picture")
                .filter(|pic| pic.is_object())
                .map(|pic| Picture {
                    seq: pic.get("seq").and_then(Value::as_u64).unwrap_or_default(),
                    media_type: text(pic, "media_type"),
                    data: text(pic, "data"),
                    captured_at: text(pic, "captured_at"),
                }),
        }
    }
}

/// What a person does with a chat's browser
/// (`BrowserCommand`, tagged by `type`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Take,
    Release,
    Stop,
    Close,
    NewTab,
    Back,
    Forward,
    Reload,
    Tab(u64),
    CloseTab(u64),
    Go(String),
    Dialog { accept: bool, text: Option<String> },
}

impl Command {
    fn wire(&self) -> Value {
        match self {
            Self::Take => json!({ "type": "take" }),
            Self::Release => json!({ "type": "release" }),
            Self::Stop => json!({ "type": "stop" }),
            Self::Close => json!({ "type": "close" }),
            Self::NewTab => json!({ "type": "new_tab" }),
            Self::Back => json!({ "type": "back" }),
            Self::Forward => json!({ "type": "forward" }),
            Self::Reload => json!({ "type": "reload" }),
            Self::Tab(id) => json!({ "type": "tab", "id": id }),
            Self::CloseTab(id) => json!({ "type": "close_tab", "id": id }),
            Self::Go(url) => json!({ "type": "go", "url": url }),
            Self::Dialog { accept, text } => {
                json!({ "type": "dialog", "accept": accept, "text": text })
            }
        }
    }

    /// v1 store `DOING`: the verb a failure toast names.
    fn doing(&self) -> &'static str {
        match self {
            Self::Take => "take control of the browser",
            Self::Release => "hand the browser back",
            Self::Stop => "stop the browser",
            Self::Close => "close the browser",
            Self::Tab(_) => "switch tabs",
            Self::CloseTab(_) => "close the tab",
            Self::NewTab => "open a tab",
            Self::Go(_) => "open that address",
            Self::Back => "go back",
            Self::Forward => "go forward",
            Self::Reload => "reload the page",
            Self::Dialog { .. } => "answer the page",
        }
    }
}

/// Pointer phase (`BrowserInput` pointer).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Move,
    Down,
    Up,
}

/// One gesture of a person who has control
/// (`BrowserInput`); places are 0..1 across/down.
#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    Pointer {
        phase: Phase,
        x: f64,
        y: f64,
        button: &'static str,
        count: Option<u32>,
    },
    Wheel {
        x: f64,
        y: f64,
        dx: f64,
        dy: f64,
    },
    Text(String),
    Key(String),
}

impl Input {
    fn wire(&self) -> Value {
        match self {
            Self::Pointer {
                phase,
                x,
                y,
                button,
                count,
            } => {
                let phase = match phase {
                    Phase::Move => "move",
                    Phase::Down => "down",
                    Phase::Up => "up",
                };
                let mut wire = json!({
                    "type": "pointer", "phase": phase,
                    "x": x, "y": y, "button": button,
                });
                if let Some(count) = count {
                    wire["count"] = json!(count);
                }
                wire
            }
            Self::Wheel { x, y, dx, dy } => {
                json!({ "type": "wheel", "x": x, "y": y, "dx": dx, "dy": dy })
            }
            Self::Text(text) => json!({ "type": "text", "text": text }),
            Self::Key(key) => json!({ "type": "key", "key": key }),
        }
    }
}

/// One `browser.*` call the store queues; the daemon
/// client runs it and echoes it back on settle.
#[derive(Debug, Clone, PartialEq)]
pub enum Call {
    Status,
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "browser setup call queued by the settings lane surface"
        )
    )]
    Setup,
    Frame {
        thread_id: String,
        after: Option<u64>,
        rev: Option<u64>,
        wait_ms: Option<u64>,
        edge: u32,
    },
    Command {
        thread_id: String,
        command: Command,
    },
    Input {
        thread_id: String,
        events: Vec<Input>,
    },
}

impl Call {
    /// Wire method + params, exactly as v1 sends them.
    pub fn rpc(&self) -> (&'static str, Value) {
        match self {
            Self::Status => ("browser.status", json!({})),
            Self::Setup => ("browser.setup", json!({ "action": "install" })),
            Self::Frame {
                thread_id,
                after,
                rev,
                wait_ms,
                edge,
            } => (
                "browser.frame",
                json!({
                    "thread_id": thread_id, "after": after,
                    "rev": rev, "wait_ms": wait_ms, "edge": edge,
                }),
            ),
            Self::Command { thread_id, command } => (
                "browser.command",
                json!({ "thread_id": thread_id, "command": command.wire() }),
            ),
            Self::Input { thread_id, events } => (
                "browser.input",
                json!({
                    "thread_id": thread_id,
                    "events": events.iter().map(Input::wire).collect::<Vec<_>>(),
                }),
            ),
        }
    }
}

fn flag(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn text(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn opt_text(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn num(v: &Value, key: &str) -> u32 {
    v.get(key)
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or_default()
}

// --- browserLive.ts pure logic --------------------------

/// Picture longest edges v1 asks for.
const EDGES: [u32; 3] = [720, 1080, 1600];
/// Most input events the daemon takes in one call.
const MAX_EVENTS: usize = 64;
/// Rest between looks with no browser / after a failure.
const REST_SECS: f64 = 2.0;
/// Held frame wait (v1 8 s; shortened, see module doc).
const HOLD_MS: u64 = 250;
/// Corner linger after the agent is done (v1 12 s).
const LINGER_SECS: f64 = 12.0;

/// The picture size to ask for (v1 `pictureEdge`).
pub fn picture_edge(pixels: f32) -> u32 {
    EDGES
        .into_iter()
        .find(|edge| f64::from(*edge) >= f64::from(pixels))
        .unwrap_or(1600)
}

/// Whether there is a browser to show (v1 `browserOpen`).
pub fn browser_open(view: Option<&View>) -> bool {
    view.is_some_and(|view| !view.tabs.is_empty() || view.driving())
}

/// One line saying what is going on (v1
/// `browserStatusLine`), pinned under the page.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn status_line(view: &View, working: bool) -> String {
    if view.driving() {
        return view
            .hand_over
            .clone()
            .unwrap_or_else(|| "You have control. The agent waits.".to_owned());
    }
    if view.stopped {
        return "Stopped. The agent can use the browser again after your next message.".to_owned();
    }
    if let Some(hand_over) = &view.hand_over {
        return hand_over.clone();
    }
    view.action
        .clone()
        .unwrap_or_else(|| if working { "Working" } else { "Done" }.to_owned())
}

/// v1 `shortAddress`: scheme/www/query stripped, 60 cap.
pub fn short_address(address: &str) -> String {
    let bare = address.trim();
    let bare = match bare.split_once("://") {
        Some((scheme, rest))
            if scheme
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic())
                && scheme
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c)) =>
        {
            rest
        }
        _ => bare,
    };
    let bare = bare.strip_prefix("www.").unwrap_or(bare);
    let bare = bare.split(['?', '#']).next().unwrap_or(bare);
    let bare = bare.strip_suffix('/').unwrap_or(bare);
    if bare.chars().count() > 60 {
        let cut: String = bare.chars().take(59).collect();
        format!("{cut}\u{2026}")
    } else {
        bare.to_owned()
    }
}

/// Joins what a newer event makes needless (v1 `joined`):
/// last move wins, wheel turns add, text concatenates.
fn joined(events: &mut Vec<Input>, next: Input) {
    match (events.last_mut(), &next) {
        (
            Some(Input::Pointer {
                phase: Phase::Move, ..
            }),
            Input::Pointer {
                phase: Phase::Move, ..
            },
        ) => {
            if let Some(last) = events.last_mut() {
                *last = next;
            }
        }
        (
            Some(Input::Wheel { dx, dy, .. }),
            Input::Wheel {
                dx: ndx, dy: ndy, ..
            },
        ) => {
            *dx += ndx;
            *dy += ndy;
        }
        (Some(Input::Text(text)), Input::Text(more)) => text.push_str(more),
        _ => events.push(next),
    }
}

// --- keys.ts ---------------------------------------------

/// What a key press on the page becomes.
#[derive(Debug, Clone, PartialEq)]
pub enum KeyAction {
    /// Ask for the clipboard's text (primary+V).
    Paste,
    Send(Input),
}

/// Editing chords the page gets; every other primary
/// chord stays Koko's own (v1 `EDITING`).
const EDITING: [&str; 11] = [
    "a",
    "z",
    "y",
    "x",
    "c",
    "backspace",
    "delete",
    "left",
    "right",
    "up",
    "down",
];

/// A key press while the user has control, as the
/// browser takes it (v1 `browserKey`). `mac` picks the
/// primary modifier (Cmd vs Ctrl); Rune reports Cmd as
/// `mods.cmd` on macOS and Ctrl as `mods.cmd`+`ctrl`
/// elsewhere, so primary is `mods.cmd` either way and
/// the non-primary control key is what stays Koko's.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn browser_key(ev: &KeyEvent, mac: bool) -> Option<KeyAction> {
    let mods = ev.mods;
    // F6 moves between Koko's areas: the way out.
    if ev.key == Key::Function(6) {
        return None;
    }
    let named: Option<(&str, &str)> = match &ev.key {
        Key::Enter => Some(("enter", "Enter")),
        Key::Tab => Some(("tab", "Tab")),
        Key::Escape => Some(("escape", "Escape")),
        Key::Backspace => Some(("backspace", "Backspace")),
        Key::Delete => Some(("delete", "Delete")),
        Key::Insert => Some(("insert", "Insert")),
        Key::Left => Some(("left", "ArrowLeft")),
        Key::Right => Some(("right", "ArrowRight")),
        Key::Up => Some(("up", "ArrowUp")),
        Key::Down => Some(("down", "ArrowDown")),
        Key::Home => Some(("home", "Home")),
        Key::End => Some(("end", "End")),
        Key::PageUp => Some(("pageup", "PageUp")),
        Key::PageDown => Some(("pagedown", "PageDown")),
        _ => None,
    };
    if mods.cmd {
        // AltGr text (Ctrl+Alt off macOS) types.
        if !mac
            && mods.ctrl
            && mods.alt
            && let Key::Text(text) = &ev.key
            && !text.is_empty()
        {
            return Some(KeyAction::Send(Input::Text(text.clone())));
        }
        let (word, name) = match (&ev.key, named) {
            (Key::Text(text), _) => {
                let word = text.to_ascii_lowercase();
                if word == "v" {
                    return Some(KeyAction::Paste);
                }
                (word.clone(), word)
            }
            (_, Some((word, name))) => (word.to_owned(), name.to_owned()),
            _ => return None,
        };
        if !EDITING.contains(&word.as_str()) {
            return None;
        }
        let mut parts = vec!["primary".to_owned()];
        if mods.shift {
            parts.push("shift".to_owned());
        }
        if mods.alt {
            parts.push("alt".to_owned());
        }
        parts.push(name);
        return Some(KeyAction::Send(Input::Key(parts.join("+"))));
    }
    if mods.ctrl {
        return None;
    }
    if let Some((_, name)) = named {
        let mut parts = Vec::new();
        if mods.shift {
            parts.push("shift".to_owned());
        }
        if mods.alt {
            parts.push("alt".to_owned());
        }
        parts.push(name.to_owned());
        return Some(KeyAction::Send(Input::Key(parts.join("+"))));
    }
    if let Key::Function(n) = ev.key {
        let mut parts = Vec::new();
        if mods.shift {
            parts.push("shift".to_owned());
        }
        if mods.alt {
            parts.push("alt".to_owned());
        }
        parts.push(format!("F{n}"));
        return Some(KeyAction::Send(Input::Key(parts.join("+"))));
    }
    if let Key::Text(text) = &ev.key
        && !text.is_empty()
    {
        return Some(KeyAction::Send(Input::Text(text.clone())));
    }
    None
}

// --- store.ts + BrowserFeed/BrowserHands -----------------

/// One chat's browser entry (v1 store `Entry` + feed
/// numbers + hands queue).
#[derive(Default)]
struct Entry {
    enabled: bool,
    view: Option<View>,
    picture: Option<Pixels>,
    rev: Option<u64>,
    after: Option<u64>,
    edge: u32,
    frame_in_flight: bool,
    input_in_flight: bool,
    waiting: Vec<Input>,
    rest_until: f64,
    peeked: bool,
    /// Held pointer place, for a release outside the page.
    held: Option<(f64, f64)>,
}

/// The agent-browser store: one entry per thread, the
/// queued `browser.*` calls, and the panel/corner local
/// state (address draft, dialog answer, menu, corner
/// dismissal/linger). Lives in the dock so the pane
/// paints from `&Dock` like every other pane.
#[derive(Default)]
pub struct Store {
    entries: HashMap<String, Entry>,
    /// Calls for the main poll to drain into the daemon.
    pub outbox: Vec<Call>,
    /// Last `browser.status` answer (Settings lane reads).
    pub status: Option<Status>,
    status_asked: bool,
    address_draft: Option<TextEdit>,
    dialog_text: TextEdit,
    menu_open: bool,
    corner_dismissed: Option<String>,
    corner_until: f64,
}

impl Store {
    fn entry(&mut self, thread_id: &str) -> &mut Entry {
        self.entries.entry(thread_id.to_owned()).or_default()
    }

    pub fn enabled(&self, thread_id: &str) -> bool {
        self.entries.get(thread_id).is_some_and(|e| e.enabled)
    }

    pub fn view(&self, thread_id: &str) -> Option<&View> {
        self.entries.get(thread_id).and_then(|e| e.view.as_ref())
    }

    /// Keep the machine setting current (v1
    /// `useBrowserSetting`): turning on peeks once to
    /// learn whether a quiet chat has a browser open,
    /// and reads `browser.status` once.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn set_enabled(&mut self, thread_id: &str, enabled: bool) {
        if thread_id.is_empty() {
            return;
        }
        let peek = {
            let entry = self.entry(thread_id);
            let peek = enabled && !entry.enabled && !entry.peeked && !entry.frame_in_flight;
            if peek {
                entry.peeked = true;
                entry.frame_in_flight = true;
            }
            entry.enabled = enabled;
            peek
        };
        if peek {
            self.outbox.push(Call::Frame {
                thread_id: thread_id.to_owned(),
                after: None,
                rev: None,
                wait_ms: None,
                edge: 0,
            });
        }
        if enabled && !self.status_asked {
            self.status_asked = true;
            self.outbox.push(Call::Status);
        }
    }

    /// Follow the feed while someone looks (v1
    /// `BrowserFeed.show/size` + `look`): one frame call
    /// at a time, held briefly once a view is known,
    /// resting 2 s with no browser or after a failure.
    /// Returns whether a call was queued (poll wake).
    pub fn follow(&mut self, thread_id: &str, edge: u32, now: f64) -> bool {
        if thread_id.is_empty() {
            return false;
        }
        let entry = self.entry(thread_id);
        if !entry.enabled || entry.frame_in_flight || now < entry.rest_until {
            return false;
        }
        if entry.edge != edge {
            entry.edge = edge;
            entry.after = None;
        }
        entry.frame_in_flight = true;
        let call = Call::Frame {
            thread_id: thread_id.to_owned(),
            after: entry.after,
            rev: entry.rev,
            wait_ms: entry.rev.map(|_| HOLD_MS),
            edge,
        };
        self.outbox.push(call);
        true
    }

    /// Run a command (v1 `browserCommand`); its answer
    /// lands through `apply` at once.
    pub fn command(&mut self, thread_id: &str, command: Command) {
        if thread_id.is_empty() {
            return;
        }
        self.menu_open = false;
        self.outbox.push(Call::Command {
            thread_id: thread_id.to_owned(),
            command,
        });
    }

    /// Queue one gesture (v1 `BrowserHands.push`):
    /// joined, in order, one request at a time.
    pub fn push_input(&mut self, thread_id: &str, event: Input) {
        if thread_id.is_empty() {
            return;
        }
        let entry = self.entry(thread_id);
        joined(&mut entry.waiting, event);
        self.flush_input(thread_id);
    }

    fn flush_input(&mut self, thread_id: &str) {
        let entry = self.entry(thread_id);
        if entry.input_in_flight || entry.waiting.is_empty() {
            return;
        }
        let take = entry.waiting.len().min(MAX_EVENTS);
        let events: Vec<Input> = entry.waiting.drain(..take).collect();
        entry.input_in_flight = true;
        self.outbox.push(Call::Input {
            thread_id: thread_id.to_owned(),
            events,
        });
    }

    /// A queued call settled. Returns a problem line for
    /// the notice pill (v1 `toastProblem`), if any.
    pub fn apply(
        &mut self,
        call: &Call,
        result: Result<Value, String>,
        now: f64,
    ) -> Option<String> {
        match call {
            Call::Status | Call::Setup => match result {
                Ok(value) => {
                    self.status = Some(Status::parse(&value));
                    None
                }
                Err(_) => {
                    self.status_asked = false;
                    None
                }
            },
            Call::Frame { thread_id, .. } => {
                let entry = self.entry(thread_id);
                entry.frame_in_flight = false;
                match result {
                    Ok(value) => {
                        let frame = FrameResult::parse(&value);
                        let had_picture = frame.picture.is_some();
                        self.take(thread_id, frame);
                        let entry = self.entry(thread_id);
                        entry.rest_until = if entry.view.is_none() {
                            now + REST_SECS
                        } else if had_picture {
                            now
                        } else {
                            now + 0.05
                        };
                        None
                    }
                    Err(_) => {
                        self.entry(thread_id).rest_until = now + REST_SECS;
                        None
                    }
                }
            }
            Call::Command { thread_id, command } => match result {
                Ok(value) => {
                    self.take(thread_id, FrameResult::parse(&value));
                    None
                }
                Err(error) => Some(format!("Couldn't {}: {error}", command.doing())),
            },
            Call::Input { thread_id, .. } => {
                self.entry(thread_id).input_in_flight = false;
                match result {
                    Ok(_) => {
                        self.flush_input(thread_id);
                        None
                    }
                    Err(error) => {
                        // What was typed after a failure
                        // would land in the wrong place.
                        self.entry(thread_id).waiting.clear();
                        Some(format!("Couldn't use the browser: {error}"))
                    }
                }
            }
        }
    }

    /// What a frame/command answered (v1 `BrowserFeed.
    /// take`): no view forgets, a stale rev never
    /// rewinds, a broken picture leaves the last one.
    fn take(&mut self, thread_id: &str, frame: FrameResult) {
        let entry = self.entry(thread_id);
        match frame.view {
            None => {
                entry.view = None;
                entry.picture = None;
                entry.rev = None;
                entry.after = None;
            }
            Some(view) => {
                if entry.rev.is_none_or(|rev| view.rev >= rev) {
                    entry.rev = Some(view.rev);
                    entry.view = Some(view);
                }
            }
        }
        if let Some(picture) = frame.picture
            && let Some(pixels) = decode_picture(&picture.data)
        {
            let entry = self.entry(thread_id);
            entry.after = Some(picture.seq);
            entry.picture = Some(pixels);
        }
    }

    /// Offline: in-flight flags clear so a reconnect
    /// re-asks; queued calls drop (the poll owns that).
    pub fn offline(&mut self) {
        for entry in self.entries.values_mut() {
            entry.frame_in_flight = false;
            entry.input_in_flight = false;
            entry.waiting.clear();
        }
        self.outbox.clear();
        self.status_asked = false;
    }

    /// Corner linger bookkeeping (v1 `Corner`): running
    /// re-arms and un-dismisses; done lingers 12 s.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn note_running(&mut self, thread_id: &str, running: bool, now: f64) {
        if running {
            if self.corner_dismissed.as_deref() == Some(thread_id) {
                self.corner_dismissed = None;
            }
            self.corner_until = now + LINGER_SECS;
        }
    }

    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    fn corner_wanted(&self, thread_id: &str, running: bool, now: f64) -> bool {
        let Some(entry) = self.entries.get(thread_id) else {
            return false;
        };
        entry.enabled
            && self.corner_dismissed.as_deref() != Some(thread_id)
            && (running
                || now < self.corner_until
                || entry.view.as_ref().is_some_and(View::driving))
            && entry
                .view
                .as_ref()
                .is_some_and(|view| !view.tabs.is_empty())
    }

    /// Seeded snap scene: the v1 fixture `watch` view,
    /// no picture (white page + agent point), never
    /// fetched.
    pub fn seed(&mut self, thread_id: &str) {
        let entry = self.entry(thread_id);
        entry.enabled = true;
        entry.peeked = true;
        entry.rev = Some(1);
        entry.view = Some(View {
            rev: 1,
            tabs: vec![Tab {
                id: 1,
                url: "https://greenleaf.example/search?q=monstera".to_owned(),
                title: "Results for monstera".to_owned(),
                loading: false,
            }],
            active: Some(1),
            driver: Driver::Agent,
            busy: true,
            action: Some("Pressed \u{201c}Add to cart\u{201d}".to_owned()),
            point: Some((0.16, 0.6)),
            width: 1280,
            height: 800,
            can_go_back: true,
            ..View::default()
        });
    }
}

/// Decode a base64 picture (Rune `ImageCache`, the
/// portrait path); broken leaves the last picture.
fn decode_picture(data: &str) -> Option<Pixels> {
    if data.is_empty() {
        return None;
    }
    let bytes = crate::terminal::base64_decode(data)?;
    let cache = ImageCache::new(Arc::new(|| {}));
    let image = cache.load(Arc::<[u8]>::from(bytes));
    image.wait().ok().map(|_| image.pixels().clone())
}

// --- Panel.tsx / View.tsx / CornerView.tsx paint --------

/// Dock panel width (v1 dock default; `dock::WIDTH`).
const PANEL_W: f32 = 538.0;

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn icon_btn(
    key: &str,
    glyph: &'static Icon,
    name: &str,
    t: Tokens,
    enabled: bool,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let mut btn = el()
        .key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .size(28.0, 28.0)
        .radius(8.0)
        .center()
        .child(icon(glyph, 16.0).color(t.dim(if enabled { 0.72 } else { 0.3 })));
    if enabled {
        btn = btn.hover(t.wash(0.06)).on_press(on_press);
    }
    btn
}

/// Kit sm button: h28 here (v1 bar buttons), radius 8.
fn bar_button(
    key: &str,
    text: &str,
    t: Tokens,
    kind: BarKind,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let (fill, ink) = match kind {
        BarKind::Primary => (t.accent(), t.on_accent()),
        BarKind::Secondary => (t.wash(if t.dark { 0.075 } else { 0.05 }), t.text),
        BarKind::Ghost => (Color::TRANSPARENT, t.dim(0.8)),
    };
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .px(10.0)
        .radius(8.0)
        .fill(fill)
        .hover(t.wash(0.08))
        .on_press(on_press)
        .child(label(text, 12.0, 500.0, ink))
}

#[derive(Clone, Copy)]
enum BarKind {
    Primary,
    Secondary,
    Ghost,
}

fn empty_state(key: &str, glyph: &'static Icon, title: &str, body: &str, t: Tokens) -> El {
    col()
        .key(key.to_owned())
        .grow(1.0)
        .w_full()
        .items_center()
        .center()
        .gap(8.0)
        .px(32.0)
        .child(icon(glyph, 20.0).color(t.dim(0.5)))
        .child(label(title, 13.0, 500.0, t.text))
        .child(label(body, 12.0, 400.0, t.dim(0.65)).wrap().center())
}

/// The dock panel (v1 `AgentBrowserPanel`): bar, tabs,
/// page stage, status pinned under the page.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn panel(store: &Store, thread_id: &str, working: bool, t: Tokens) -> El {
    let view = store.view(thread_id);
    if !browser_open(view) {
        return empty_state(
            "agent-browser-empty",
            &GLOBE,
            "No page open",
            "When the agent opens a page in this chat, it shows here.",
            t,
        );
    }
    let Some(view) = view else {
        return empty_state("agent-browser-empty", &GLOBE, "No page open", "", t);
    };
    let driving = view.driving();
    let grouped = !view.tabs.is_empty() && view.problem.is_none();
    let tabs_bar = driving || view.tabs.len() > 1;
    #[expect(
        clippy::cast_precision_loss,
        reason = "page dimensions fit f32 paint precision"
    )]
    let stage_h = (PANEL_W * view.height.max(1) as f32 / view.width.max(1) as f32).min(560.0);
    let mut pane = col()
        .key("agent-browser")
        .grow(1.0)
        .min_h(0.0)
        .fill(t.content)
        .child(bar(store, thread_id, view, working, t));
    if tabs_bar {
        pane = pane.child(tabs_row(thread_id, view, t));
    }
    if grouped {
        pane = pane.child(el().grow(1.0).min_h(0.0));
    }
    pane = pane.child(stage(store, thread_id, view, stage_h, grouped, t));
    pane = pane.child(status_row(view, working, t));
    if grouped {
        pane = pane.child(el().grow(1.0).min_h(0.0));
    }
    if store.menu_open {
        pane = pane.child(menu(thread_id, view, t));
    }
    pane
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn bar(store: &Store, thread_id: &str, view: &View, working: bool, t: Tokens) -> El {
    let driving = view.driving();
    let tid = thread_id.to_owned();
    let mut bar = row()
        .key("agent-browser-bar")
        .h(40.0)
        .items_center()
        .gap(4.0)
        .px(8.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], t.border_light());
    if driving {
        let (back, fwd, reload) = (tid.clone(), tid.clone(), tid.clone());
        bar = bar
            .child(icon_btn(
                "agent-browser-back",
                &BACK,
                "Back",
                t,
                view.can_go_back,
                move |s: &mut State| s.dock.browser.command(&back, Command::Back),
            ))
            .child(icon_btn(
                "agent-browser-forward",
                &FWD,
                "Forward",
                t,
                view.can_go_forward,
                move |s: &mut State| s.dock.browser.command(&fwd, Command::Forward),
            ))
            .child(icon_btn(
                "agent-browser-reload",
                &RELOAD,
                "Reload",
                t,
                true,
                move |s: &mut State| s.dock.browser.command(&reload, Command::Reload),
            ));
    }
    bar = bar.child(address(store, thread_id, view, t));
    if !driving && working && !view.stopped {
        let stop = tid.clone();
        bar = bar.child(bar_button(
            "agent-browser-stop",
            "Stop",
            t,
            BarKind::Ghost,
            move |s: &mut State| s.dock.browser.command(&stop, Command::Stop),
        ));
    }
    let take = tid;
    bar = bar.child(if driving {
        bar_button(
            "agent-browser-release",
            "Hand back",
            t,
            BarKind::Primary,
            move |s: &mut State| s.dock.browser.command(&take, Command::Release),
        )
    } else {
        bar_button(
            "agent-browser-take",
            "Take control",
            t,
            if view.hand_over.is_some() {
                BarKind::Primary
            } else {
                BarKind::Secondary
            },
            move |s: &mut State| s.dock.browser.command(&take, Command::Take),
        )
    });
    bar.child(icon_btn(
        "agent-browser-menu-btn",
        &MORE,
        "Browser actions",
        t,
        true,
        |s: &mut State| {
            s.dock.browser.menu_open = !s.dock.browser.menu_open;
        },
    ))
}

/// Address box (v1 `Address`): rest row, or the draft
/// field while driving and editing.
fn address(store: &Store, thread_id: &str, view: &View, t: Tokens) -> El {
    let url = view
        .active_tab()
        .map_or_else(String::new, |tab| tab.url.clone());
    let glyph = if url.starts_with("https:") {
        &SHIELD
    } else {
        &GLOBE
    };
    if let Some(draft) = &store.address_draft {
        let tid = thread_id.to_owned();
        return row()
            .key("agent-browser-address-edit")
            .grow(1.0)
            .shrink()
            .h(28.0)
            .items_center()
            .gap(6.0)
            .px(8.0)
            .radius(8.0)
            .fill(t.wash(0.05))
            .child(icon(glyph, 14.0).color(t.dim(0.62)))
            .child(
                text_input(draft, font(12.0, 400.0))
                    .key("agent-browser-address")
                    .label("Address")
                    .color(t.text)
                    .placeholder("Enter an address", t.dim(0.45))
                    .on_edit(|s: &mut State| {
                        s.dock
                            .browser
                            .address_draft
                            .get_or_insert_with(TextEdit::default)
                    })
                    .on_submit(move |s: &mut State, _tx: &mut rune::Tx| {
                        let next = s
                            .dock
                            .browser
                            .address_draft
                            .as_ref()
                            .map_or_else(String::new, |d| d.text.trim().to_owned());
                        s.dock.browser.address_draft = None;
                        if !next.is_empty() {
                            s.dock.browser.command(&tid, Command::Go(next));
                        }
                    })
                    .on_key_preview(|s: &mut State, ev: &KeyEvent, _tx: &mut rune::Tx| {
                        if ev.key == Key::Escape {
                            s.dock.browser.address_draft = None;
                            true
                        } else {
                            false
                        }
                    })
                    .grow(1.0)
                    .shrink(),
            );
    }
    let shown = if url.is_empty() {
        "New tab".to_owned()
    } else {
        url.trim_start_matches("https://")
            .trim_start_matches("http://")
            .to_owned()
    };
    let mut rest = row()
        .key("agent-browser-address-rest")
        .grow(1.0)
        .shrink()
        .h(28.0)
        .items_center()
        .gap(6.0)
        .px(8.0)
        .radius(8.0)
        .child(icon(glyph, 14.0).color(t.dim(0.62)))
        .child(label(&shown, 12.0, 400.0, t.dim(0.72)).truncate().shrink());
    if view.driving() {
        rest = rest
            .role("button")
            .label(format!(
                "Address, {}",
                if url.is_empty() { "empty" } else { &url }
            ))
            .hover(t.wash(0.05))
            .on_press(move |s: &mut State| {
                s.dock.browser.address_draft = Some(TextEdit::new(&url));
            });
    }
    rest
}

fn tabs_row(thread_id: &str, view: &View, t: Tokens) -> El {
    let driving = view.driving();
    let mut bar = row()
        .key("agent-browser-tabs")
        .h(32.0)
        .items_center()
        .gap(4.0)
        .pl(8.0)
        .pr(6.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], t.border_light());
    for tab in &view.tabs {
        let active = Some(tab.id) == view.active;
        let name = if !tab.title.is_empty() {
            tab.title.clone()
        } else {
            let short = short_address(&tab.url);
            if short.is_empty() {
                "New tab".to_owned()
            } else {
                short
            }
        };
        let (tid, id) = (thread_id.to_owned(), tab.id);
        let mut chip = row()
            .key(format!("agent-browser-tab-{id}"))
            .role("button")
            .label(name.clone())
            .h(24.0)
            .items_center()
            .gap(4.0)
            .px(8.0)
            .radius(7.0)
            .fill(if active {
                t.wash(0.07)
            } else {
                Color::TRANSPARENT
            })
            .child(
                label(&name, 12.0, 400.0, t.dim(if active { 0.95 } else { 0.62 }))
                    .truncate()
                    .shrink(),
            );
        if driving && !active {
            chip = chip
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| s.dock.browser.command(&tid, Command::Tab(id)));
        }
        if driving {
            let (tid, id) = (thread_id.to_owned(), tab.id);
            chip = chip.child(
                el().key(format!("agent-browser-tab-close-{id}"))
                    .role("button")
                    .label("Close tab")
                    .size(16.0, 16.0)
                    .radius(4.0)
                    .center()
                    .hover(t.wash(0.08))
                    .on_press(move |s: &mut State| {
                        s.dock.browser.command(&tid, Command::CloseTab(id));
                    })
                    .child(icon(&X, 11.0).color(t.dim(0.55))),
            );
        }
        bar = bar.child(chip);
    }
    if driving {
        let tid = thread_id.to_owned();
        bar = bar.child(icon_btn(
            "agent-browser-new-tab",
            &PLUS,
            "New tab",
            t,
            true,
            move |s: &mut State| s.dock.browser.command(&tid, Command::NewTab),
        ));
    }
    bar
}

/// Page stage (v1 `BrowserPage` in the panel): picture
/// at the page's shape, agent point dot, dialog card,
/// problem/empty states in place of the picture.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn stage(
    store: &Store,
    thread_id: &str,
    view: &View,
    stage_h: f32,
    grouped: bool,
    t: Tokens,
) -> El {
    let mut stage = col()
        .key("agent-browser-stage")
        .w_full()
        .fill(t.content)
        .clip_rounded(0.0);
    stage = if grouped {
        stage.h(stage_h)
    } else {
        stage.grow(1.0).min_h(0.0)
    };
    if view.tabs.is_empty() {
        return stage.child(empty_state(
            "agent-browser-no-tab",
            &GLOBE,
            "No page open",
            "Enter an address, or hand the browser back.",
            t,
        ));
    }
    if let Some(problem) = &view.problem {
        return stage.child(empty_state(
            "agent-browser-problem",
            &ALERT,
            "This page did not open",
            problem,
            t,
        ));
    }
    let picture = store.entries.get(thread_id).and_then(|e| e.picture.clone());
    stage = stage.child(page_surface(
        thread_id,
        view,
        picture.as_ref(),
        PANEL_W,
        stage_h,
        0.0,
        t,
    ));
    if let Some(dialog) = &view.dialog {
        stage = stage.child(dialog_card(store, thread_id, dialog, view.driving(), t));
    }
    stage
}

/// The page picture + input surface (v1 `BrowserPage`):
/// driving takes pointer/wheel/keys/paste; watching
/// shows the agent's point dot.
fn page_surface(
    thread_id: &str,
    view: &View,
    picture: Option<&Pixels>,
    width: f32,
    height: f32,
    radius: f32,
    t: Tokens,
) -> El {
    let driving = view.driving();
    let mut surface = el()
        .key("agent-browser-page-surface")
        .role(if driving { "application" } else { "img" })
        .label(page_label(view))
        .size(width, height)
        .radius(radius)
        .fill(Color::WHITE)
        .clip_rounded(radius);
    if let Some(pixels) = picture {
        surface = surface.pixels_fit(pixels, SurfaceFit::Fill);
    }
    if driving {
        let (drag_tid, move_tid, wheel_tid, key_tid, paste_tid) = (
            thread_id.to_owned(),
            thread_id.to_owned(),
            thread_id.to_owned(),
            thread_id.to_owned(),
            thread_id.to_owned(),
        );
        #[expect(
            clippy::cast_precision_loss,
            reason = "page dimensions fit f32 paint precision"
        )]
        let scale = view.width.max(1) as f32 / width.max(1.0);
        surface = surface
            .focusable(true)
            .pointer_buttons([rune::PointerButton::Secondary, rune::PointerButton::Middle])
            .on_drag(
                move |s: &mut State, drag: &mut rune::Drag, tx: &mut rune::Tx| {
                    tx.focus("agent-browser-page-surface", false);
                    let button = match tx.button() {
                        rune::PointerButton::Middle => "middle",
                        rune::PointerButton::Secondary => "right",
                        _ => "left",
                    };
                    let at = place(drag.x, drag.y, drag.w, drag.h);
                    let entry = s.dock.browser.entry(&drag_tid);
                    let event = match drag.phase {
                        rune::Phase::Down => {
                            entry.held = at;
                            at.map(|(x, y)| Input::Pointer {
                                phase: Phase::Down,
                                x,
                                y,
                                button,
                                count: Some(drag.clicks.max(1)),
                            })
                        }
                        rune::Phase::Move => {
                            if at.is_some() {
                                entry.held = at;
                            }
                            at.map(|(x, y)| Input::Pointer {
                                phase: Phase::Move,
                                x,
                                y,
                                button,
                                count: None,
                            })
                        }
                        rune::Phase::Up => {
                            let at = at.or(entry.held);
                            entry.held = None;
                            at.map(|(x, y)| Input::Pointer {
                                phase: Phase::Up,
                                x,
                                y,
                                button,
                                count: Some(drag.clicks.max(1)),
                            })
                        }
                    };
                    if let Some(event) = event {
                        s.dock.browser.push_input(&drag_tid, event);
                    }
                },
            )
            .on_pointer_move_local(
                move |s: &mut State, e: rune::PointerEvent, _tx: &mut rune::Tx| {
                    if e.pressing {
                        return;
                    }
                    if let Some((x, y)) = place(e.x, e.y, e.w, e.h) {
                        s.dock.browser.push_input(
                            &move_tid,
                            Input::Pointer {
                                phase: Phase::Move,
                                x,
                                y,
                                button: "left",
                                count: None,
                            },
                        );
                    }
                },
            )
            .on_wheel(
                move |s: &mut State, e: rune::WheelEvent, _tx: &mut rune::Tx| {
                    let Some((x, y)) = place(e.x, e.y, width, height) else {
                        return false;
                    };
                    // One wheel notch in pixels for line mice.
                    let step = if e.precise { scale } else { 40.0 };
                    s.dock.browser.push_input(
                        &wheel_tid,
                        Input::Wheel {
                            x,
                            y,
                            dx: f64::from(-e.dx * step),
                            dy: f64::from(-e.dy * step),
                        },
                    );
                    true
                },
            )
            .on_key_preview(move |s: &mut State, ev: &KeyEvent, _tx: &mut rune::Tx| {
                match browser_key(ev, cfg!(target_os = "macos")) {
                    // Paste falls through to on_input_paste.
                    Some(KeyAction::Paste) | None => false,
                    Some(KeyAction::Send(event)) => {
                        s.dock.browser.push_input(&key_tid, event);
                        true
                    }
                }
            })
            .on_input_paste(move |s: &mut State, content, _tx: &mut rune::Tx| {
                let text = content.text();
                if text.is_empty() {
                    return false;
                }
                s.dock
                    .browser
                    .push_input(&paste_tid, Input::Text(text.to_owned()));
                true
            });
    } else if let Some((px, py)) = view.point {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "point is 0..1 of the painted page"
        )]
        let (x, y) = (
            (px.clamp(0.0, 1.0) as f32) * width,
            (py.clamp(0.0, 1.0) as f32) * height,
        );
        surface = surface.child(
            el().key("agent-browser-point")
                .size(14.0, 14.0)
                .radius(7.0)
                .border(2.0, Color::WHITE)
                .fill(Color::srgb(0x0028_6EF5).alpha(0.6))
                .absolute(x - 7.0, y - 7.0),
        );
    }
    let _ = t;
    surface
}

/// Screen point as a place on the page, 0..1 each way;
/// `None` outside it (v1 `placeOnPage`).
fn place(x: f32, y: f32, w: f32, h: f32) -> Option<(f64, f64)> {
    let (px, py) = (x / w.max(1.0), y / h.max(1.0));
    ((0.0..=1.0).contains(&px) && (0.0..=1.0).contains(&py)).then(|| (f64::from(px), f64::from(py)))
}

fn page_label(view: &View) -> String {
    match view.active_tab() {
        Some(tab) => {
            let name = if tab.title.is_empty() {
                &tab.url
            } else {
                &tab.title
            };
            if name.is_empty() {
                "The agent's browser: empty page".to_owned()
            } else {
                format!("The agent's browser: {name}")
            }
        }
        None => "The agent's browser".to_owned(),
    }
}

/// Status line pinned under the page (v1 `Status`):
/// min-h 30, hairlines top and bottom, 12px.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn status_row(view: &View, working: bool, t: Tokens) -> El {
    let line = status_line(view, working);
    let agent = !view.driving() && !view.stopped && view.hand_over.is_none();
    row()
        .key("agent-browser-status")
        .role("status")
        .label(line.clone())
        .items_center()
        .gap(5.0)
        .min_h(30.0)
        .px(12.0)
        .py(6.0)
        .border_sides([1.0, 0.0, 1.0, 0.0], t.border_light())
        .child(
            label(&line, 12.0, 400.0, if agent { t.dim(0.72) } else { t.text })
                .truncate()
                .shrink(),
        )
}

/// Page dialog card (v1 `PageDialog`).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn dialog_card(store: &Store, thread_id: &str, dialog: &Dialog, can_answer: bool, t: Tokens) -> El {
    let mut card = col()
        .key("agent-browser-dialog")
        .role("alertdialog")
        .label(format!("The page asks: {}", dialog.message))
        .gap(8.0)
        .padding(14.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .child(label("The page asks", 12.0, 400.0, t.dim(0.72)))
        .child(label(&dialog.message, 13.0, 400.0, t.text).wrap());
    if can_answer && dialog.kind == "prompt" {
        let tid = thread_id.to_owned();
        card = card.child(
            text_input(&store.dialog_text, font(13.0, 400.0))
                .key("agent-browser-dialog-text")
                .label("Your answer")
                .color(t.text)
                .on_edit(|s: &mut State| &mut s.dock.browser.dialog_text)
                .on_submit(move |s: &mut State, _tx: &mut rune::Tx| {
                    let text = s.dock.browser.dialog_text.text.clone();
                    s.dock.browser.dialog_text = TextEdit::default();
                    s.dock.browser.command(
                        &tid,
                        Command::Dialog {
                            accept: true,
                            text: Some(text),
                        },
                    );
                }),
        );
    }
    if can_answer {
        let (cancel, ok) = (thread_id.to_owned(), thread_id.to_owned());
        let prompt = dialog.kind == "prompt";
        card = card.child(
            row()
                .gap(8.0)
                .child(el().grow(1.0))
                .child(bar_button(
                    "agent-browser-dialog-cancel",
                    "Cancel",
                    t,
                    BarKind::Ghost,
                    move |s: &mut State| {
                        s.dock.browser.dialog_text = TextEdit::default();
                        s.dock.browser.command(
                            &cancel,
                            Command::Dialog {
                                accept: false,
                                text: None,
                            },
                        );
                    },
                ))
                .child(bar_button(
                    "agent-browser-dialog-ok",
                    "OK",
                    t,
                    BarKind::Secondary,
                    move |s: &mut State| {
                        let text = prompt.then(|| s.dock.browser.dialog_text.text.clone());
                        s.dock.browser.dialog_text = TextEdit::default();
                        s.dock
                            .browser
                            .command(&ok, Command::Dialog { accept: true, text });
                    },
                )),
        );
    }
    card.absolute(16.0, 16.0)
}

/// Bar overflow menu (v1 `Menu`): copy address, open in
/// your browser, close browser and sign out.
fn menu(thread_id: &str, view: &View, t: Tokens) -> El {
    let url = view
        .active_tab()
        .map_or_else(String::new, |tab| tab.url.clone());
    let web = url.starts_with("http:") || url.starts_with("https:");
    let (copy, external, close) = (url.clone(), url, thread_id.to_owned());
    let item = |key: &str, text: &str, enabled: bool, on_press: Box<dyn Fn(&mut State)>| {
        let mut row_ = row()
            .key(key.to_owned())
            .role("button")
            .label(text.to_owned())
            .h(28.0)
            .items_center()
            .px(8.0)
            .radius(6.0)
            .child(label(
                text,
                13.0,
                400.0,
                t.dim(if enabled { 0.95 } else { 0.35 }),
            ));
        if enabled {
            row_ = row_.hover(t.wash(0.05)).on_press(on_press);
        }
        row_
    };
    col()
        .key("agent-browser-menu")
        .w(232.0)
        .padding(6.0)
        .gap(2.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
        .child(item(
            "agent-browser-copy",
            "Copy address",
            web,
            Box::new(move |s: &mut State| {
                s.dock.browser.menu_open = false;
                // v1 977ea21: success silent, a failed
                // copy says so in the notice pill.
                let result = crate::copy_file::write_clipboard_text(&copy);
                if let Some(notice) = crate::copy_file::copy_failure_notice("the address", result) {
                    s.rest.notice = Some(notice);
                }
            }),
        ))
        .child(item(
            "agent-browser-external",
            "Open in your browser",
            web,
            Box::new(move |s: &mut State| {
                s.dock.browser.menu_open = false;
                s.dock.open_url_pending = Some(external.clone());
            }),
        ))
        .child(el().h(1.0).mx(4.0).my(4.0).fill(t.border_light()))
        .child(item(
            "agent-browser-close",
            "Close browser and sign out",
            true,
            Box::new(move |s: &mut State| {
                s.dock.browser.command(&close, Command::Close);
            }),
        ))
        .absolute(PANEL_W - 240.0, 44.0)
}

/// Corner view (v1 `BrowserCornerView`/`Corner`): the
/// page, caption/status pinned bottom over a scrim, host
/// at the right, close + expand into the dock panel.
/// Pinned bottom-right of the default window (see
/// module doc); `None` when not wanted.
pub fn corner(s: &State, t: Tokens, now: f64) -> Option<El> {
    let thread_id = crate::current_thread_id(s);
    if thread_id.is_empty() || s.settings.open || s.new_chat {
        return None;
    }
    let store = &s.dock.browser;
    let running = s.dock.thread_busy;
    let in_dock = s.dock.open && s.dock.active == Some(crate::dock::Tab::AgentBrowser);
    if in_dock || !store.corner_wanted(&thread_id, running, now) {
        return None;
    }
    let view = store.view(&thread_id)?;
    #[expect(
        clippy::cast_precision_loss,
        reason = "page dimensions fit f32 paint precision"
    )]
    let (vw, vh) = (view.width.max(1) as f32, view.height.max(1) as f32);
    let page = (360.0 * vw / vh).min(320.0);
    let width = page.max(208.0);
    let height = (width * vh / vw).min(360.0);
    let picture = store
        .entries
        .get(&thread_id)
        .and_then(|e| e.picture.clone());
    let caption = status_line(view, running);
    let host = view
        .active_tab()
        .map(|tab| {
            let short = short_address(&tab.url);
            let host = short.split('/').next().unwrap_or_default().to_owned();
            if host.is_empty() {
                tab.title.clone()
            } else {
                host
            }
        })
        .unwrap_or_default();
    let close_tid = thread_id.clone();
    let dock_offset = if s.dock.open { 539.0 } else { 0.0 };
    let card = col()
        .key("browser-live")
        .role("button")
        .label("Show the browser in the panel")
        .size(width, height)
        .radius(16.0)
        .fill(Color::WHITE)
        .border(1.0, t.wash(0.12))
        .shadow(6.0, 28.0, Color::BLACK.alpha(0.22))
        .clip_rounded(16.0)
        .on_press(|s: &mut State| s.dock.open_agent_browser())
        .child(page_surface(
            &thread_id,
            view,
            picture.as_ref(),
            width,
            height,
            16.0,
            t,
        ))
        .child(
            row()
                .key("browser-live-caption")
                .h(36.0)
                .items_center()
                .gap(10.0)
                .px(12.0)
                .fill(Color::BLACK.alpha(0.55))
                .child(
                    label(&caption, 11.0, 400.0, Color::WHITE)
                        .truncate()
                        .grow(1.0)
                        .shrink(),
                )
                .child(
                    label(&host, 10.0, 500.0, Color::WHITE.alpha(0.86))
                        .truncate()
                        .shrink(),
                )
                .absolute(0.0, height - 36.0),
        )
        .child(
            el().key("browser-live-close")
                .role("button")
                .label("Dismiss")
                .size(24.0, 24.0)
                .radius(12.0)
                .center()
                .fill(Color::BLACK.alpha(0.45))
                .on_press(move |s: &mut State| {
                    s.dock.browser.corner_dismissed = Some(close_tid.clone());
                })
                .child(icon(&X, 12.0).color(Color::WHITE))
                .absolute(width - 32.0, 8.0),
        )
        .child(
            el().key("browser-live-expand")
                .size(24.0, 24.0)
                .radius(12.0)
                .center()
                .fill(Color::BLACK.alpha(0.45))
                .child(icon(&EXPAND, 12.0).color(Color::WHITE))
                .absolute(width - 64.0, 8.0),
        );
    Some(card.absolute(1280.0 - 16.0 - width - dock_offset, 820.0 - 16.0 - height))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::Mods;

    fn key(key: Key, mods: Mods) -> KeyEvent {
        KeyEvent { key, mods }
    }

    #[test]
    fn keys_type_press_and_keep_koko_chords() {
        // v1 keys.test.ts, ported.
        let none = Mods::NONE;
        let primary = Mods {
            cmd: true,
            ctrl: true,
            ..Mods::NONE
        };
        assert_eq!(
            browser_key(
                &key(
                    Key::Text("A".into()),
                    Mods {
                        shift: true,
                        ..none
                    }
                ),
                false
            ),
            Some(KeyAction::Send(Input::Text("A".into())))
        );
        assert_eq!(
            browser_key(&key(Key::Text(" ".into()), none), false),
            Some(KeyAction::Send(Input::Text(" ".into())))
        );
        assert_eq!(
            browser_key(
                &key(
                    Key::Tab,
                    Mods {
                        shift: true,
                        ..none
                    }
                ),
                false
            ),
            Some(KeyAction::Send(Input::Key("shift+Tab".into())))
        );
        assert_eq!(
            browser_key(&key(Key::Escape, none), false),
            Some(KeyAction::Send(Input::Key("Escape".into())))
        );
        assert_eq!(
            browser_key(&key(Key::Function(5), none), false),
            Some(KeyAction::Send(Input::Key("F5".into())))
        );
        assert_eq!(
            browser_key(&key(Key::Text("a".into()), primary), false),
            Some(KeyAction::Send(Input::Key("primary+a".into())))
        );
        assert_eq!(
            browser_key(
                &key(
                    Key::Left,
                    Mods {
                        shift: true,
                        ..primary
                    }
                ),
                false
            ),
            Some(KeyAction::Send(Input::Key(
                "primary+shift+ArrowLeft".into()
            )))
        );
        assert_eq!(
            browser_key(&key(Key::Text("v".into()), primary), false),
            Some(KeyAction::Paste)
        );
        assert_eq!(
            browser_key(&key(Key::Text("k".into()), primary), false),
            None
        );
        assert_eq!(
            browser_key(&key(Key::Text("w".into()), primary), false),
            None
        );
        assert_eq!(browser_key(&key(Key::Function(6), none), false), None);
        // Down is in v1 EDITING via 'down' too.
        assert_eq!(
            browser_key(&key(Key::Down, primary), false),
            Some(KeyAction::Send(Input::Key("primary+ArrowDown".into())))
        );
    }

    #[test]
    fn decode_frame_status_and_wire_shapes() {
        let frame = FrameResult::parse(&json!({
            "view": {
                "rev": 7, "tabs": [{ "id": 2, "url": "https://x.example/", "title": "X", "loading": true }],
                "active": 2, "driver": "user", "busy": false, "stopped": false,
                "hand_over": "Sign in", "action": "Pressed", "point": [0.5, 0.25],
                "width": 1280, "height": 800, "touch": false,
                "can_go_back": true, "can_go_forward": false,
                "dialog": { "kind": "prompt", "message": "Size?" }, "typing": "secret"
            },
            "picture": { "seq": 3, "media_type": "image/jpeg", "data": "AA==", "captured_at": "t" }
        }));
        let view = frame.view.expect("view");
        assert_eq!(view.rev, 7);
        assert!(view.driving());
        assert_eq!(view.active_tab().map(|tab| tab.id), Some(2));
        assert_eq!(view.point, Some((0.5, 0.25)));
        assert_eq!(view.dialog.map(|d| d.kind), Some("prompt".into()));
        assert_eq!(frame.picture.map(|p| p.seq), Some(3));
        assert_eq!(FrameResult::parse(&json!({})), FrameResult::default());

        let status = Status::parse(&json!({
            "enabled": true, "install": "installing", "progress": 42,
            "version": "154.0", "download_bytes": 118000000,
            "ready": false, "open_chats": 1
        }));
        assert_eq!(status.install, "installing");
        assert_eq!(status.progress, Some(42.0));

        assert_eq!(
            Call::Setup.rpc(),
            ("browser.setup", json!({ "action": "install" }))
        );
        assert_eq!(
            Call::Command {
                thread_id: "t1".into(),
                command: Command::Go("localhost:5173".into()),
            }
            .rpc(),
            (
                "browser.command",
                json!({ "thread_id": "t1", "command": { "type": "go", "url": "localhost:5173" } })
            )
        );
        assert_eq!(
            Call::Input {
                thread_id: "t1".into(),
                events: vec![Input::Key("shift+Tab".into())],
            }
            .rpc()
            .1["events"][0],
            json!({ "type": "key", "key": "shift+Tab" })
        );
    }

    #[test]
    fn store_feed_take_hands_and_status_line() {
        let mut store = Store::default();
        store.set_enabled("t1", true);
        // Peek (edge 0) + status queued once.
        assert_eq!(store.outbox.len(), 2);
        let peek = store.outbox.remove(0);
        store.outbox.clear();
        let frame = json!({ "view": {
            "rev": 1, "tabs": [{ "id": 1, "url": "https://a.example/", "title": "A", "loading": false }],
            "active": 1, "driver": "agent", "busy": true, "stopped": false,
            "action": "Pressed", "width": 1280, "height": 800, "touch": false,
            "can_go_back": false, "can_go_forward": false
        }});
        assert_eq!(store.apply(&peek, Ok(frame), 0.0), None);
        assert!(browser_open(store.view("t1")));
        assert_eq!(
            status_line(store.view("t1").expect("view"), true),
            "Pressed"
        );
        // A stale rev never rewinds (command answer race).
        let stale = json!({ "view": {
            "rev": 0, "tabs": [], "active": null, "driver": "agent",
            "busy": false, "stopped": false, "width": 1, "height": 1,
            "touch": false, "can_go_back": false, "can_go_forward": false
        }});
        store.take("t1", FrameResult::parse(&stale));
        assert_eq!(store.view("t1").map(|v| v.rev), Some(1));
        // No view forgets.
        store.take("t1", FrameResult::default());
        assert!(store.view("t1").is_none());

        // Hands: moves join, wheel adds, text concatenates,
        // one request at a time, failure drops the queue.
        store.push_input(
            "t1",
            Input::Pointer {
                phase: Phase::Move,
                x: 0.1,
                y: 0.1,
                button: "left",
                count: None,
            },
        );
        store.push_input(
            "t1",
            Input::Pointer {
                phase: Phase::Move,
                x: 0.2,
                y: 0.2,
                button: "left",
                count: None,
            },
        );
        store.push_input("t1", Input::Text("a".into()));
        store.push_input("t1", Input::Text("b".into()));
        assert_eq!(store.outbox.len(), 1, "one input request in flight");
        let first = store.outbox.remove(0);
        let Call::Input { events, .. } = &first else {
            panic!("input call");
        };
        assert_eq!(events.len(), 1, "first move sent alone");
        assert_eq!(store.apply(&first, Ok(json!({})), 0.0), None);
        let second = store.outbox.remove(0);
        let Call::Input { events, .. } = &second else {
            panic!("input call");
        };
        assert_eq!(
            events,
            &[
                Input::Pointer {
                    phase: Phase::Move,
                    x: 0.2,
                    y: 0.2,
                    button: "left",
                    count: None,
                },
                Input::Text("ab".into()),
            ]
        );
        let problem = store.apply(&second, Err("gone".into()), 0.0);
        assert_eq!(problem.as_deref(), Some("Couldn't use the browser: gone"));
    }

    #[test]
    fn short_address_and_picture_edge_match_v1() {
        assert_eq!(
            short_address("https://www.greenleaf.example/care?x=1#top"),
            "greenleaf.example/care"
        );
        assert_eq!(short_address("http://localhost:5173/"), "localhost:5173");
        assert_eq!(picture_edge(100.0), 720);
        assert_eq!(picture_edge(721.0), 1080);
        assert_eq!(picture_edge(4000.0), 1600);
    }
}
