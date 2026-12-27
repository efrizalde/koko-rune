//! Machine-network intro dialog (v1 `7d6028d`,
//! `machines/NetworkIntro.tsx` + `machines/intro.ts`):
//! the network is off until the user turns it on, so the
//! first time this device reaches a daemon that has it,
//! off, a dialog over the Gargantua banner says what it
//! unlocks and offers Turn on / Not now; either answer
//! is remembered in `network-intro.json` beside the
//! other device prefs, so it never comes back by itself.
//! Settings > Machines "What is this?" reopens it
//! (closing records nothing). It waits for onboarding
//! to end, settles 1200ms after connect, and never
//! shows while the network is already on (that answer
//! is recorded silently). Turning it on queues the real
//! `network.set_enabled`; the settle moves to the "on"
//! step (machines as they join) or names the refusal on
//! the notice pill (v1 `toastProblem`).
//! `KOKO_NETWORK_INTRO=1` opens it once per run
//! whatever was answered, `=on` on the second step.
//!
//! Owed, named: rise/stagger motion, the machine-setup
//! runtime v1 starts on enable (`setupRuntime.ts`),
//! artwork radial scrim. No v1 ref frame; seeded
//! `network-intro{,-dark}` scenes paint the intro step.

use std::path::PathBuf;

use rune::{Color, El, Icon, ScrollSpec, col, el, icon, row};

use crate::gargantua::BannerKind;
use crate::gargantua_paint::banner_el;
use crate::machines_rpc::{MachineAction, TailscaleState};
use crate::settings::On;
use crate::{State, Tokens, glyph, label};

static CLOSE: Icon = glyph(
    "network-intro-close-glyph",
    r#"<path d="M6 6l12 12M18 6L6 18" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
);
static ARROW_UP: Icon = glyph(
    "network-intro-arrow-up",
    r#"<path d="M12 19V5M5 12l7-7 7 7" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);
static ARROW_RIGHT: Icon = glyph(
    "network-intro-arrow-right",
    r#"<path d="M5 12h14M12 5l7 7-7 7" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);
static ARROW_UP_RIGHT: Icon = glyph(
    "network-intro-arrow-up-right",
    r#"<path d="M7 17L17 7M9 7h8v8" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);
static TERMINAL: Icon = glyph(
    "network-intro-terminal",
    r#"<rect x="3" y="4" width="18" height="16" rx="2" stroke="currentColor" stroke-width="1.8" fill="none"/><path d="m7 9 3 3-3 3M12 15h5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);
static FORK: Icon = glyph(
    "network-intro-fork",
    r#"<circle cx="6" cy="5" r="2.5" stroke="currentColor" stroke-width="1.8" fill="none"/><circle cx="6" cy="19" r="2.5" stroke="currentColor" stroke-width="1.8" fill="none"/><circle cx="18" cy="7" r="2.5" stroke="currentColor" stroke-width="1.8" fill="none"/><path d="M6 7.5v9M18 9.5c0 4-5 3.5-8 5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" fill="none"/>"#,
);

/// v1 `INTRO_FILE`.
const INTRO_FILE: &str = "network-intro.json";

/// How the intro was answered (v1 `IntroChoice`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Choice {
    On,
    Later,
    AlreadyOn,
}

impl Choice {
    fn as_str(self) -> &'static str {
        match self {
            Self::On => "on",
            Self::Later => "later",
            Self::AlreadyOn => "already-on",
        }
    }
}

/// What the daemon said about the network (v1
/// `IntroInput.status`): not answered yet, no network
/// on this daemon, or its enabled flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NetStatus {
    Unknown,
    Unavailable,
    Enabled(bool),
}

/// What to do now (v1 `IntroAction`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    Show,
    RecordOn,
    Wait,
    None,
}

/// Decide once per connection (v1 `introAction`).
pub(crate) fn intro_action(decided: On, status: NetStatus, onboarding: On) -> Action {
    if decided == On::Yes {
        return Action::None;
    }
    // An older daemon without the network: nothing to
    // turn on yet. Asked again after an update.
    if status == NetStatus::Unavailable {
        return Action::None;
    }
    let NetStatus::Enabled(enabled) = status else {
        return Action::Wait;
    };
    if enabled {
        return Action::RecordOn;
    }
    if onboarding == On::Yes {
        Action::Wait
    } else {
        Action::Show
    }
}

/// The recorded answer, if any (v1 `introChoice`): a
/// missing folder or a damaged file reads as not
/// answered.
pub(crate) fn intro_choice(dir: &std::path::Path) -> Option<Choice> {
    let text = std::fs::read_to_string(dir.join(INTRO_FILE)).ok()?;
    let doc: serde_json::Value = serde_json::from_str(&text).ok()?;
    match doc.get("choice").and_then(serde_json::Value::as_str) {
        Some("on") => Some(Choice::On),
        Some("later") => Some(Choice::Later),
        Some("already-on") => Some(Choice::AlreadyOn),
        _ => None,
    }
}

/// Remember the answer (v1 `recordIntroChoice`): temp
/// file + rename; a read-only config folder only means
/// it is offered again next time.
pub(crate) fn record_choice(dir: &std::path::Path, choice: Choice) {
    let saved = std::fs::create_dir_all(dir).and_then(|()| {
        let file = dir.join(INTRO_FILE);
        let temp = dir.join(format!("{INTRO_FILE}.{}.tmp", std::process::id()));
        let at = crate::daemon::now_unix();
        std::fs::write(
            &temp,
            serde_json::json!({ "choice": choice.as_str(), "at": at }).to_string(),
        )?;
        std::fs::rename(&temp, &file)
    });
    let _ = saved;
}

/// Tailscale setup state (v1 `tailscaleNote`): older
/// daemons sent only a sentence, sometimes with
/// installed=true even for a missing CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Note {
    Failed,
    Checking,
    Missing,
    Unresponsive,
    Stopped,
    SignIn,
    Approval,
    Starting,
    Offline,
    Unknown,
    Connected,
}

pub(crate) fn tailscale_note(state: Option<&TailscaleState>, failed: On) -> Note {
    if failed == On::Yes {
        return Note::Failed;
    }
    let Some(state) = state else {
        return Note::Checking;
    };
    if !state.installed {
        return Note::Missing;
    }
    if state.running {
        return Note::Connected;
    }
    if let Some(issue) = &state.issue {
        return match issue.as_str() {
            "missing" => Note::Missing,
            "unresponsive" => Note::Unresponsive,
            "stopped" => Note::Stopped,
            "sign_in" => Note::SignIn,
            "approval" => Note::Approval,
            "starting" => Note::Starting,
            "offline" => Note::Offline,
            _ => Note::Unknown,
        };
    }
    match state.detail.as_deref() {
        Some("Tailscale is not installed on this machine") => Note::Missing,
        Some("Tailscale needs you to sign in") => Note::SignIn,
        Some("Tailscale is NeedsMachineAuth") => Note::Approval,
        Some("Tailscale is turned off") => Note::Stopped,
        Some("Tailscale is Starting") => Note::Starting,
        Some("Tailscale is Running") => Note::Offline,
        Some("Tailscale did not answer") => Note::Unresponsive,
        _ => Note::Unknown,
    }
}

/// Requirement copy per note (v1 `tailscaleGuide`,
/// verbatim).
pub(crate) fn tailscale_guide(note: Note) -> (&'static str, &'static str) {
    match note {
        Note::Failed => (
            "Couldn\u{2019}t check Tailscale",
            "Check that Koko is connected and try again.",
        ),
        Note::Checking => (
            "Checking Tailscale on this computer\u{2026}",
            "Tailscale lets Koko find your other computers over a private connection.",
        ),
        Note::Missing => (
            "Koko couldn\u{2019}t find Tailscale",
            "Download and install Tailscale on this computer. Open it and sign in to create a private connection between your computers.",
        ),
        Note::Unresponsive => (
            "Tailscale isn\u{2019}t responding",
            "Open Tailscale on this computer. If it\u{2019}s already open, quit and reopen it, then check again.",
        ),
        Note::Stopped => (
            "Tailscale is installed but turned off",
            "Open Tailscale on this computer and choose Connect.",
        ),
        Note::SignIn => (
            "Sign in to Tailscale",
            "Open Tailscale and sign in with the same account you use on your other computers.",
        ),
        Note::Approval => (
            "This computer needs approval",
            "Ask your Tailscale administrator to approve this computer. If you manage the network, approve it in the Tailscale admin console.",
        ),
        Note::Starting => (
            "Tailscale is starting",
            "Give it a moment to connect. If it stays here, reopen Tailscale and check your internet connection.",
        ),
        Note::Offline => (
            "Tailscale is offline",
            "Check your internet connection, then reopen Tailscale.",
        ),
        Note::Unknown => (
            "Tailscale is installed but isn\u{2019}t ready",
            "Open Tailscale and check that you\u{2019}re signed in and connected. If it\u{2019}s still starting, wait a moment and check again.",
        ),
        Note::Connected => (
            "Tailscale is connected",
            "Install Tailscale and sign in with the same account. Open Koko and turn on the network in Settings \u{2192} Machines.",
        ),
    }
}

/// `intro`: what it is and Turn on. `on`: it is on, and
/// what happens next (v1 `IntroStep`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    Intro,
    On,
}

/// Dialog + launch-decision state.
#[derive(Debug, Default)]
pub(crate) struct Intro {
    pub(crate) open: Option<Step>,
    from_settings: bool,
    settled: bool,
    due: Option<f64>,
    forced_shown: bool,
    elapsed: f32,
    /// A Turn-on press is in flight (v1
    /// `busy === 'enabled'`).
    turn_on_pending: bool,
    /// Where the answer persists; `None` seeded/tests
    /// (nothing is written, nothing auto-shows).
    dir: Option<PathBuf>,
    /// Next Tailscale re-read while open (v1
    /// `useTailscaleSetup` poll clock seconds).
    next_poll: Option<f64>,
}

/// One poll tick's asks of the shell.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Tick {
    pub(crate) changed: bool,
    /// Queue a fresh `network.status` read.
    pub(crate) refresh: bool,
}

impl Intro {
    /// Seeded scene: intro step open, nothing recorded
    /// (v1 `KOKO_NETWORK_INTRO=1` paint).
    pub(crate) fn seeded() -> Self {
        Self {
            open: Some(Step::Intro),
            settled: true,
            ..Self::default()
        }
    }

    /// Arm the launch decision (live setup).
    pub(crate) fn arm(&mut self, dir: PathBuf) {
        self.dir = Some(dir);
        if !self.settled {
            self.due = Some(f64::NAN);
        }
    }

    /// Settings > Machines "What is this?" (v1
    /// `openIntro(true)`): closing records nothing.
    pub(crate) fn open_from_settings(&mut self) {
        self.open = Some(Step::Intro);
        self.from_settings = true;
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Escape, a press outside and the X are "Not now"
    /// when it opened by itself (v1 `dismiss`).
    pub(crate) fn dismiss(&mut self) {
        if !self.from_settings
            && self.open == Some(Step::Intro)
            && let Some(dir) = &self.dir
        {
            record_choice(dir, Choice::Later);
        }
        self.open = None;
        self.from_settings = false;
    }

    /// Done / Open Machines: no answer recorded beyond
    /// what turn-on already wrote.
    pub(crate) fn close(&mut self) {
        self.open = None;
        self.from_settings = false;
    }

    /// Turn-on press: queue the real enable; the settle
    /// moves to the on step. False when the
    /// single-flight guard drops the press.
    pub(crate) fn turn_on(&mut self, s: &mut State) -> bool {
        if self.turn_on_pending || !s.rest.queue_machine(MachineAction::SetEnabled(true)) {
            return false;
        }
        self.turn_on_pending = true;
        true
    }

    pub(crate) fn turn_on_busy(&self) -> bool {
        self.turn_on_pending
    }

    /// Settle of a machines call: only our own enable
    /// moves the dialog (v1 `setNetworkEnabled` then /
    /// catch). Returns a refusal line for the notice
    /// pill, if any.
    pub(crate) fn on_settle(
        &mut self,
        action: &MachineAction,
        result: Result<(), &str>,
    ) -> Option<String> {
        if !self.turn_on_pending || *action != MachineAction::SetEnabled(true) {
            return None;
        }
        self.turn_on_pending = false;
        match result {
            Ok(()) => {
                if !self.from_settings
                    && let Some(dir) = &self.dir
                {
                    record_choice(dir, Choice::On);
                }
                if self.open.is_some() {
                    self.open = Some(Step::On);
                }
                None
            }
            Err(reason) => Some(format!("Unable to turn on the network: {reason}")),
        }
    }

    /// Poll tick: the 1200ms settle after connect +
    /// onboarding end, then the decision; while open,
    /// the Tailscale re-read cadence (6s until
    /// connected, 30s after; paused while a mutation
    /// runs or the last read failed, v1
    /// `useTailscaleSetup`).
    #[expect(
        clippy::too_many_arguments,
        reason = "poll inputs are the shell's live facts, as whats_new::tick"
    )]
    pub(crate) fn tick(
        &mut self,
        now: f64,
        connected: On,
        onboarding: On,
        status: NetStatus,
        tailscale_running: On,
        poll_paused: On,
        dt: f32,
    ) -> Tick {
        let mut tick = Tick::default();
        if self.open.is_some() {
            self.elapsed += dt;
            tick.changed = true;
            if self.dir.is_some() && poll_paused == On::No {
                let cadence = if tailscale_running == On::Yes {
                    30.0
                } else {
                    6.0
                };
                match self.next_poll {
                    None => self.next_poll = Some(now + cadence),
                    Some(due) if now >= due => {
                        self.next_poll = Some(now + cadence);
                        tick.refresh = true;
                    }
                    Some(_) => {}
                }
            }
            return tick;
        }
        self.next_poll = None;
        let Some(due) = self.due else {
            return tick;
        };
        if connected == On::No || onboarding == On::Yes {
            // v1 effect cleanup: the settle restarts when
            // the shell is up and onboarding has handed
            // off.
            self.due = Some(f64::NAN);
            tick.changed = true;
            return tick;
        }
        if due.is_nan() {
            self.due = Some(now + 1.2);
            tick.changed = true;
            return tick;
        }
        if now < due {
            tick.changed = true;
            return tick;
        }
        // Due: decide. An unanswered status re-reads
        // until the daemon answers (v1 reads
        // `network.status` in the check itself).
        let Some(dir) = self.dir.clone() else {
            self.due = None;
            return tick;
        };
        if !self.forced_shown
            && let Some(step) = forced()
        {
            self.forced_shown = true;
            self.settled = true;
            self.due = None;
            self.open = Some(step);
            self.from_settings = false;
            tick.changed = true;
            return tick;
        }
        match intro_action(intro_choice(&dir).is_some().into(), status, onboarding) {
            Action::Show => {
                self.settled = true;
                self.due = None;
                self.open = Some(Step::Intro);
                self.from_settings = false;
            }
            Action::RecordOn => {
                self.settled = true;
                self.due = None;
                record_choice(&dir, Choice::AlreadyOn);
            }
            Action::None => {
                self.settled = true;
                self.due = None;
            }
            Action::Wait => {
                tick.refresh = status == NetStatus::Unknown;
            }
        }
        tick.changed = true;
        tick
    }
}

fn forced() -> Option<Step> {
    match std::env::var_os("KOKO_NETWORK_INTRO")?.to_str()? {
        "on" => Some(Step::On),
        "" => None,
        _ => Some(Step::Intro),
    }
}

/// Machine badge (v1 `MachineBadge`): monogram letter
/// tinted from the machine id, as the sidebar paints
/// it.
fn badge(id: &str, name: &str, size: f32, t: Tokens) -> El {
    let (glyphs, _) = crate::merged::machine_glyphs(&[(id, name)], &Default::default());
    let glyph = glyphs.get(id);
    let hue = glyph.map_or(0.0, |g| f64::from(g.hue));
    let letter = glyph.map_or("?", |g| g.letter.as_str());
    let letter_size = if letter.chars().count() > 1 {
        size * 0.5
    } else {
        size * 0.64
    };
    el().label(name.to_owned())
        .size(size, size)
        .radius(size * 0.28)
        .center()
        .fill(crate::pals_ui::oklch(
            if t.dark { 0.36 } else { 0.92 },
            if t.dark { 0.07 } else { 0.05 },
            hue,
        ))
        .child(label(
            letter,
            letter_size,
            600.0,
            crate::pals_ui::oklch(if t.dark { 0.84 } else { 0.42 }, 0.12, hue),
        ))
}

fn status_dot(good: On, t: Tokens) -> El {
    el().size(8.0, 8.0).radius(4.0).fill(if good == On::Yes {
        t.green
    } else {
        t.dim(0.45)
    })
}

/// One hero machine line (v1 `MachineLine`).
fn machine_line(id: &str, name: &str, note: &str, t: Tokens) -> El {
    row()
        .items_center()
        .gap(10.0)
        .h(34.0)
        .pl(10.0)
        .pr(12.0)
        .child(badge(id, name, 18.0, t))
        .child(
            label(name, 13.0, 500.0, t.text)
                .truncate()
                .grow(1.0)
                .shrink()
                .min_w(0.0),
        )
        .child(
            row()
                .items_center()
                .gap(6.0)
                .child(status_dot(On::Yes, t))
                .child(label(note, 12.0, 400.0, t.muted(1.0))),
        )
}

/// Example machines for the pictures (v1 `EXAMPLE`).
const EXAMPLE_WINDOWS: (&str, &str) = ("example-windows-pc", "Windows PC");
const EXAMPLE_SERVER: (&str, &str) = ("example-linux-server", "Linux server");
const EXAMPLE_LAPTOP: (&str, &str) = ("example-macbook", "MacBook");

/// The Gargantua artwork with a machine list over it
/// (v1 `Hero`): self first, examples on the intro
/// step, joined members (or the looking line) on the
/// on step.
fn hero(s: &State, step: Step, t: Tokens) -> El {
    let rest = &s.rest;
    let self_machine = rest.machines.iter().find(|m| m.local);
    let (self_id, self_name) = match self_machine {
        Some(m) => (m.id.as_str(), m.name.as_str()),
        None => (EXAMPLE_LAPTOP.0, "This computer"),
    };
    let mut rows = vec![machine_line(self_id, self_name, "This computer", t)];
    match step {
        Step::Intro => {
            rows.push(machine_line(
                EXAMPLE_WINDOWS.0,
                EXAMPLE_WINDOWS.1,
                "Online",
                t,
            ));
            rows.push(machine_line(
                EXAMPLE_SERVER.0,
                EXAMPLE_SERVER.1,
                "Online",
                t,
            ));
        }
        Step::On => {
            let others: Vec<_> = rest.machines.iter().filter(|m| !m.local).collect();
            if others.is_empty() {
                let running = rest
                    .tailscale_state
                    .as_ref()
                    .is_some_and(|state| state.running);
                if running && !rest.network_status_failed {
                    rows.push(
                        row()
                            .key("network-intro-waiting")
                            .items_center()
                            .gap(10.0)
                            .h(34.0)
                            .pl(10.0)
                            .pr(12.0)
                            .child(
                                el().size(18.0, 18.0)
                                    .center()
                                    .child(crate::spinner(s, t, 14.0)),
                            )
                            .child(label(
                                "Looking for your other machines",
                                13.0,
                                400.0,
                                t.muted(1.0),
                            )),
                    );
                }
            } else {
                for member in others.iter().take(3) {
                    rows.push(machine_line(&member.id, &member.name, "Joined", t));
                }
            }
        }
    }
    #[expect(clippy::cast_precision_loss, reason = "hero rows are at most four")]
    let card_h = 34.0 * rows.len() as f32 + 8.0;
    let mut card = col()
        .w(264.0)
        .px(4.0)
        .py(4.0)
        .radius(14.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.08));
    for row_el in rows {
        card = card.child(row_el);
    }
    let (width, height) = (560.0 - 24.0, 176.0);
    col()
        .key("network-intro-hero")
        .mx(12.0)
        .mt(12.0)
        .size(width, height)
        .radius(16.0)
        .clip_rounded(16.0)
        .child(banner_el(
            "network-intro-artwork",
            t,
            width,
            height,
            BannerKind::Regular,
            s.network_intro.elapsed,
            0.0,
        ))
        .child(card.absolute((width - 264.0) / 2.0, (height - card_h) / 2.0))
}

/// A small pill like the composer's machine chip (v1
/// `Pill`/`PillText`/`PieceIcon`).
fn pill(parts: Vec<El>, t: Tokens) -> El {
    let mut pill = row()
        .items_center()
        .gap(6.0)
        .h(24.0)
        .pl(6.0)
        .pr(8.0)
        .radius(7.0)
        .fill(t.wash(0.07));
    for part in parts {
        pill = pill.child(part);
    }
    pill
}

fn pill_text(text: &str, strong: On, t: Tokens) -> El {
    label(
        text,
        12.0,
        if strong == On::Yes { 500.0 } else { 400.0 },
        if strong == On::Yes {
            t.text
        } else {
            t.muted(1.0)
        },
    )
}

fn piece_icon(source: &'static Icon, t: Tokens) -> El {
    icon(source, 13.0).color(t.muted(1.0))
}

/// One feature card (v1 `Feature` + `FEATURES`).
fn feature(title: &str, description: &str, piece: El, t: Tokens) -> El {
    col()
        .gap(10.0)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .px(14.0)
        .py(14.0)
        .radius(13.0)
        .fill(t.wash(0.035))
        .child(row().items_center().h(24.0).child(piece))
        .child(
            col()
                .gap(2.0)
                .child(label(title, 13.0, 500.0, t.text).wrap())
                .child(label(description, 12.0, 400.0, t.muted(1.0)).wrap()),
        )
}

fn features(t: Tokens) -> El {
    let agents = feature(
        "Run agents on any machine",
        "Start a chat or hand off a task to whichever machine fits it.",
        pill(
            vec![
                badge(EXAMPLE_WINDOWS.0, EXAMPLE_WINDOWS.1, 14.0, t),
                pill_text(EXAMPLE_WINDOWS.1, On::Yes, t),
                piece_icon(&ARROW_UP, t),
            ],
            t,
        ),
        t,
    );
    let fork = feature(
        "Fork or continue elsewhere",
        "Take a thread, with its changes, to another machine.",
        pill(
            vec![
                piece_icon(&FORK, t),
                pill_text("Continue on", On::No, t),
                badge(EXAMPLE_SERVER.0, EXAMPLE_SERVER.1, 14.0, t),
                pill_text(EXAMPLE_SERVER.1, On::Yes, t),
            ],
            t,
        ),
        t,
    );
    let terminals = feature(
        "Terminals and previews",
        "Open a shell or a dev server running on another machine.",
        pill(
            vec![
                piece_icon(&TERMINAL, t),
                pill_text("zsh", On::Yes, t),
                pill_text("on", On::No, t),
                badge(EXAMPLE_LAPTOP.0, EXAMPLE_LAPTOP.1, 14.0, t),
            ],
            t,
        ),
        t,
    );
    let projects = feature(
        "Projects, files and sign-ins",
        "Add a project to another machine. Env files travel encrypted.",
        pill(
            vec![
                badge(EXAMPLE_LAPTOP.0, EXAMPLE_LAPTOP.1, 14.0, t),
                piece_icon(&ARROW_RIGHT, t),
                badge(EXAMPLE_SERVER.0, EXAMPLE_SERVER.1, 14.0, t),
                pill_text("Koko", On::Yes, t),
            ],
            t,
        ),
        t,
    );
    col()
        .gap(8.0)
        .child(row().gap(8.0).child(agents).child(fork))
        .child(row().gap(8.0).child(terminals).child(projects))
}

/// The one requirement, and what this computer has of
/// it (v1 `Requirement`).
fn requirement(s: &State, t: Tokens) -> El {
    let note = tailscale_note(
        s.rest.tailscale_state.as_ref(),
        s.rest.network_status_failed.into(),
    );
    let guide = tailscale_guide(note);
    let here = if note == Note::Connected {
        "Use the same Tailscale account on each computer."
    } else {
        guide.1
    };
    let mut row_el = row()
        .key("network-intro-requirement")
        .items_center()
        .gap(12.0)
        .pl(14.0)
        .pr(10.0)
        .py(10.0)
        .radius(13.0)
        .border(1.0, t.wash(0.08))
        .child(status_dot((note == Note::Connected).into(), t))
        .child(
            col()
                .gap(2.0)
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .child(label(guide.0, 13.0, 500.0, t.text).wrap())
                .child(label(here, 12.0, 400.0, t.muted(1.0)).wrap()),
        );
    if note == Note::Missing {
        row_el = row_el.child(
            row()
                .key("network-intro-tailscale")
                .role("button")
                .label("Get Tailscale".to_owned())
                .items_center()
                .gap(6.0)
                .h(28.0)
                .px(10.0)
                .radius(7.0)
                .fill(t.wash(0.06))
                .hover(t.wash(0.09))
                .child(label("Get Tailscale", 13.0, 500.0, t.text))
                .child(icon(&ARROW_UP_RIGHT, 13.0).color(t.muted(1.0)))
                .on_press(|s: &mut State| {
                    s.rest.open_url_pending = Some(crate::rest::TAILSCALE_DOWNLOAD.to_owned());
                }),
        );
    }
    row_el
}

/// Kit button, lg (v1 `Button size="lg"`): primary ink
/// fill, ghost plain; busy dims and refuses presses.
fn dialog_button(
    key: &str,
    text: &str,
    primary: On,
    busy: On,
    t: Tokens,
    press: fn(&mut State),
) -> El {
    let primary = primary == On::Yes;
    let mut button = row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(36.0)
        .items_center()
        .px(16.0)
        .radius(10.0)
        .fill(if primary { t.text } else { Color::TRANSPARENT })
        .hover(t.wash(0.07))
        .child(label(
            text,
            14.0,
            500.0,
            if primary { t.content } else { t.text },
        ));
    if busy == On::Yes {
        button = button.opacity(0.55);
    } else {
        button = button.on_press(press);
    }
    button
}

fn footer(buttons: Vec<El>) -> El {
    let mut footer = row()
        .items_center()
        .gap(8.0)
        .px(24.0)
        .pt(16.0)
        .pb(20.0)
        .child(el().grow(1.0));
    for button in buttons {
        footer = footer.child(button);
    }
    footer
}

fn intro_step(s: &State, t: Tokens) -> El {
    let busy = s.network_intro.turn_on_busy();
    let body = col()
        .gap(16.0)
        .px(24.0)
        .pt(20.0)
        .pb(4.0)
        .child(
            col()
                .gap(8.0)
                .child(label("New \u{b7} Machines", 12.0, 500.0, t.muted(1.0)))
                .child(
                    label(
                        "Use all your computers from one window",
                        20.0,
                        500.0,
                        t.text,
                    )
                    .wrap(),
                )
                .child(
                    label(
                        "Tailscale creates a private connection between your computers. Turn on the Koko network to see them together in one sidebar.",
                        14.0,
                        400.0,
                        t.muted(1.0),
                    )
                    .wrap(),
                ),
        )
        .child(features(t))
        .child(requirement(s, t));
    let buttons = if s.rest.network_enabled {
        vec![dialog_button(
            "network-intro-done",
            "Done",
            On::Yes,
            On::No,
            t,
            |s: &mut State| s.network_intro.close(),
        )]
    } else {
        vec![
            dialog_button(
                "network-intro-later",
                if s.network_intro.from_settings {
                    "Close"
                } else {
                    "Not now"
                },
                On::No,
                On::No,
                t,
                |s: &mut State| s.network_intro.dismiss(),
            ),
            dialog_button(
                "network-intro-on",
                "Turn on Koko network",
                On::Yes,
                busy.into(),
                t,
                |s: &mut State| {
                    // Split borrow: the press queues on
                    // rest through the intro's guard.
                    let mut intro = std::mem::take(&mut s.network_intro);
                    intro.turn_on(s);
                    s.network_intro = intro;
                },
            ),
        ]
    };
    col()
        .child(col().max_h(500.0).child(body).scroll(ScrollSpec::default()))
        .child(footer(buttons))
}

fn on_step(s: &State, t: Tokens) -> El {
    let note = tailscale_note(
        s.rest.tailscale_state.as_ref(),
        s.rest.network_status_failed.into(),
    );
    let guide = tailscale_guide(note);
    let joined = s.rest.machines.iter().filter(|m| !m.local).count();
    let title = if joined > 0 {
        format!("{} machines are connected", joined + 1)
    } else {
        "Your network is on".to_owned()
    };
    let body = if note != Note::Connected {
        guide.1.to_owned()
    } else if joined > 0 {
        "Open Machines to manage your computers or add another one.".to_owned()
    } else {
        format!("Next, set up your other computer. {}", guide.1)
    };
    col()
        .child(
            col()
                .gap(8.0)
                .px(24.0)
                .pt(20.0)
                .pb(4.0)
                .child(label("Machines", 12.0, 500.0, t.muted(1.0)))
                .child(label(&title, 20.0, 500.0, t.text).wrap())
                .child(label(&body, 14.0, 400.0, t.muted(1.0)).wrap()),
        )
        .child(footer(vec![
            dialog_button(
                "network-intro-settings",
                "Open Machines",
                On::No,
                On::No,
                t,
                |s: &mut State| {
                    s.network_intro.close();
                    crate::rest::open_machines(s);
                },
            ),
            dialog_button(
                "network-intro-done",
                "Done",
                On::Yes,
                On::No,
                t,
                |s: &mut State| s.network_intro.close(),
            ),
        ]))
}

/// Round close over the hero (v1 shared Dialog X).
fn hero_close(t: Tokens) -> El {
    let (ink, fill) = if t.dark {
        (Color::WHITE, Color::WHITE.alpha(0.12))
    } else {
        (Color::srgb(0x0014_1414), Color::BLACK.alpha(0.08))
    };
    el().key("network-intro-close")
        .role("button")
        .label("Close".to_owned())
        .size(32.0, 32.0)
        .radius(16.0)
        .center()
        .fill(fill)
        .hover(fill.alpha(0.2))
        .child(icon(&CLOSE, 16.0).color(ink))
        .on_press(|s: &mut State| s.network_intro.dismiss())
        .absolute(560.0 - 20.0 - 32.0, 20.0)
}

/// The dialog (v1 `NetworkIntro`): 560 wide, radius 24,
/// hero artwork, step body; Escape and scrim press
/// dismiss (nav Dialog host).
pub(crate) fn overlay(s: &State, t: Tokens) -> Option<El> {
    let step = s.network_intro.open?;
    if s.rest.onboard.is_some() {
        return None;
    }
    let dialog = col()
        .key("network-intro")
        .w(560.0)
        .radius(24.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.08))
        .clip_rounded(24.0)
        .child(hero(s, step, t))
        .child(hero_close(t))
        .child(match step {
            Step::Intro => intro_step(s, t),
            Step::On => on_step(s, t),
        });
    Some(
        col()
            .key("network-intro-overlay")
            .w_full()
            .h_full()
            .center()
            .items_center()
            .fill(Color::BLACK.alpha(0.32))
            .on_background_press(|s: &mut State| s.network_intro.dismiss())
            .child(dialog.on_background_press(|_: &mut State| {}))
            .absolute(0.0, 0.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("koko-rune-intro-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn action_matches_v1_cases() {
        let off = NetStatus::Enabled(false);
        let on = NetStatus::Enabled(true);
        assert_eq!(intro_action(On::No, off, On::No), Action::Show);
        assert_eq!(intro_action(On::No, off, On::Yes), Action::Wait);
        assert_eq!(
            intro_action(On::No, NetStatus::Unknown, On::No),
            Action::Wait
        );
        assert_eq!(intro_action(On::Yes, off, On::No), Action::None);
        assert_eq!(intro_action(On::No, on, On::No), Action::RecordOn);
        assert_eq!(intro_action(On::No, on, On::Yes), Action::RecordOn);
        assert_eq!(
            intro_action(On::No, NetStatus::Unavailable, On::No),
            Action::None
        );
    }

    #[test]
    fn either_answer_is_remembered() {
        let dir = temp_dir("choice");
        assert_eq!(intro_choice(&dir), None);
        record_choice(&dir, Choice::Later);
        assert_eq!(intro_choice(&dir), Some(Choice::Later));
        record_choice(&dir, Choice::On);
        assert_eq!(intro_choice(&dir), Some(Choice::On));
        std::fs::write(dir.join(INTRO_FILE), "{\"choice\":\"maybe\"}").unwrap();
        assert_eq!(intro_choice(&dir), None);
        std::fs::write(dir.join(INTRO_FILE), "not json").unwrap();
        assert_eq!(intro_choice(&dir), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tailscale_note_matches_v1_cases() {
        let idle = TailscaleState {
            installed: true,
            running: false,
            issue: None,
            detail: None,
        };
        assert_eq!(tailscale_note(None, On::No), Note::Checking);
        assert_eq!(
            tailscale_note(
                Some(&TailscaleState {
                    running: true,
                    ..idle.clone()
                }),
                On::Yes
            ),
            Note::Failed
        );
        assert_eq!(
            tailscale_note(
                Some(&TailscaleState {
                    installed: false,
                    ..idle.clone()
                }),
                On::No
            ),
            Note::Missing
        );
        assert_eq!(
            tailscale_note(
                Some(&TailscaleState {
                    running: true,
                    ..idle.clone()
                }),
                On::No
            ),
            Note::Connected
        );
        for (issue, note) in [
            ("missing", Note::Missing),
            ("unresponsive", Note::Unresponsive),
            ("stopped", Note::Stopped),
            ("sign_in", Note::SignIn),
            ("approval", Note::Approval),
            ("starting", Note::Starting),
            ("offline", Note::Offline),
            ("unknown", Note::Unknown),
        ] {
            let state = TailscaleState {
                issue: Some(issue.to_owned()),
                ..idle.clone()
            };
            assert_eq!(tailscale_note(Some(&state), On::No), note);
            assert!(!tailscale_guide(note).1.is_empty());
        }
        for (detail, note) in [
            ("Tailscale is not installed on this machine", Note::Missing),
            ("Tailscale needs you to sign in", Note::SignIn),
            ("Tailscale is turned off", Note::Stopped),
            ("Tailscale is NoState", Note::Unknown),
        ] {
            let state = TailscaleState {
                detail: Some(detail.to_owned()),
                ..idle.clone()
            };
            assert_eq!(tailscale_note(Some(&state), On::No), note);
        }
        let state = TailscaleState {
            issue: Some("offline".to_owned()),
            detail: Some("Tailscale is NoState".to_owned()),
            ..idle
        };
        assert_eq!(tailscale_note(Some(&state), On::No), Note::Offline);
    }

    #[test]
    fn dismiss_records_later_only_when_self_opened() {
        let dir = temp_dir("dismiss");
        let mut intro = Intro {
            open: Some(Step::Intro),
            dir: Some(dir.clone()),
            ..Intro::default()
        };
        intro.dismiss();
        assert_eq!(intro_choice(&dir), Some(Choice::Later));
        record_choice(&dir, Choice::On);
        intro.open_from_settings();
        intro.dismiss();
        assert_eq!(intro_choice(&dir), Some(Choice::On));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn turn_on_settle_moves_to_on_step_and_records() {
        let dir = temp_dir("settle");
        let mut intro = Intro {
            open: Some(Step::Intro),
            dir: Some(dir.clone()),
            turn_on_pending: true,
            ..Intro::default()
        };
        assert_eq!(intro.on_settle(&MachineAction::Refresh, Ok(())), None);
        assert_eq!(intro.open, Some(Step::Intro));
        assert_eq!(
            intro.on_settle(&MachineAction::SetEnabled(true), Ok(())),
            None
        );
        assert_eq!(intro.open, Some(Step::On));
        assert_eq!(intro_choice(&dir), Some(Choice::On));
        intro.open = Some(Step::Intro);
        intro.turn_on_pending = true;
        let notice = intro.on_settle(&MachineAction::SetEnabled(true), Err("nope"));
        assert_eq!(
            notice.as_deref(),
            Some("Unable to turn on the network: nope")
        );
        assert_eq!(intro.open, Some(Step::Intro));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
