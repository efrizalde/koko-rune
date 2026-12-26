//! Pal transfer (v1 `6b5042c` v0.5.0, #248):
//! `pals/transfer/{logic,store,remote,TransferDialogs,
//! ComputerPals}.tsx` — export a Pal to a `.kokopal`
//! file, inspect a package before installing/updating
//! it, move a Pal to another computer, and the sidebar
//! computer filter with another computer's Pals.
//!
//! This module holds the pure rules/words (v1
//! `logic.ts`, tested alone like v1's `logic.test.ts`),
//! the open-dialog state (v1 `store.ts` `TransferUi`),
//! and the three dialogs' paint (v1
//! `TransferDialogs.tsx`). The feed + settle wiring
//! lives in `crate::pals_ui` (local outbox + remote
//! outbox over the daemon relay); the file pick/save
//! panels are driven from `crate::main`'s poll, which
//! owns the `Tx`.

use rune::{Color, El, Icon, ScrollSpec, col, el, icon, row};

use crate::pals_rpc::{
    PAL_PACKAGE_MAX_BYTES, PALS_TRANSFER_V1, PalPackageRoutine, PalPackageSummary, PalStatus,
    PalTransferGap, PalsMoveResult, transfer_heartbeat_supported,
};
use crate::pals_ui::{Avatar, Mark, Pal};
use crate::settings::On;
use crate::{State, Tokens, glyph, label};

static CLOSE: Icon = glyph(
    "pals-transfer-close",
    r#"<path d="M6 6l12 12M18 6L6 18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
);
static CHECK: Icon = glyph(
    "pals-transfer-check",
    r#"<path d="M5.252 12.7 10.2 18.63 18.748 5.37" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>"#,
);

// ---- logic (v1 transfer/logic.ts) ----

/// The Pals one other computer publishes; `None` until
/// read, or when it has no Pals (v1 `ComputerPals`).
#[derive(Debug, Clone, Default)]
pub struct ComputerPals {
    /// Member id of that computer.
    pub machine_id: String,
    /// Its display name.
    pub name: String,
    /// Its Pals, `None` while unread / unsupported.
    pub pals: Option<Vec<Pal>>,
}

/// A computer in the filter (v1 `ComputerChoice`);
/// `machine_id` is `None` for this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComputerChoice {
    /// Member id, `None` for this computer.
    pub machine_id: Option<String>,
    /// Display name.
    pub name: String,
    /// Pals shown in the list (not hidden).
    pub count: usize,
    /// One of its Pals waits on the user.
    pub waiting: bool,
}

fn live(pals: &[Pal]) -> impl Iterator<Item = &Pal> {
    pals.iter().filter(|pal| pal.status != PalStatus::Deleting)
}

fn waits(pal: &Pal) -> bool {
    pal.has_attention && pal.status != PalStatus::Deleting
}

/// This computer first, then each other computer that
/// publishes Pals, and the selected one while it is
/// connected (v1 `computerChoices`).
pub fn computer_choices(
    local_name: &str,
    local_pals: &[Pal],
    remotes: &[ComputerPals],
    selected: Option<&str>,
) -> Vec<ComputerChoice> {
    let mut choices = vec![ComputerChoice {
        machine_id: None,
        name: local_name.to_owned(),
        count: live(local_pals).filter(|pal| !pal.hidden).count(),
        waiting: local_pals.iter().any(waits),
    }];
    for remote in remotes {
        let pals: &[Pal] = remote.pals.as_deref().unwrap_or(&[]);
        if pals.is_empty() && Some(remote.machine_id.as_str()) != selected {
            continue;
        }
        choices.push(ComputerChoice {
            machine_id: Some(remote.machine_id.clone()),
            name: remote.name.clone(),
            count: live(pals).filter(|pal| !pal.hidden).count(),
            waiting: pals.iter().any(waits),
        });
    }
    choices
}

/// The filter shows only while another computer is in
/// it (v1 `showComputerFilter`).
pub fn show_computer_filter(choices: &[ComputerChoice]) -> bool {
    choices.len() > 1
}

/// The selected computer while it is offered, else this
/// computer (v1 `selectedChoice`).
pub fn selected_choice<'a>(
    choices: &'a [ComputerChoice],
    selected: Option<&str>,
) -> &'a ComputerChoice {
    choices
        .iter()
        .find(|choice| choice.machine_id.as_deref() == selected)
        .unwrap_or(&choices[0])
}

/// Why a computer's list is empty (v1 `PalsEmpty`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PalsEmpty {
    /// Nobody there yet.
    Nobody,
    /// Only the built-in Pal lives there.
    BuiltInOnly,
}

/// v1 `palsEmptyState`.
pub fn pals_empty_state(pals: &[Pal]) -> Option<PalsEmpty> {
    let mut shown = live(pals).peekable();
    if shown.peek().is_none() {
        return Some(PalsEmpty::Nobody);
    }
    if shown.all(|pal| pal.built_in) {
        return Some(PalsEmpty::BuiltInOnly);
    }
    None
}

/// v1 `emptyStateLine`.
pub fn empty_state_line(state: PalsEmpty, computer: &str, built_in_name: Option<&str>) -> String {
    match state {
        PalsEmpty::Nobody => format!("No Pals on {computer} yet"),
        PalsEmpty::BuiltInOnly => format!(
            "Only {} lives on {computer}",
            built_in_name
                .filter(|name| !name.is_empty())
                .unwrap_or("the built-in Pal")
        ),
    }
}

/// The New Pal action's label, naming the selected
/// computer when it is another one (v1 `newPalLabel`).
pub fn new_pal_label(choice: &ComputerChoice) -> String {
    if choice.machine_id.is_some() {
        format!("New Pal on {}", choice.name)
    } else {
        "New Pal".to_owned()
    }
}

/// "2h", "3d": how long since a remote Pal was last
/// active (v1 `activityAgo`; `now_unix` injected).
pub fn activity_ago(at: &str, now_unix: i64) -> String {
    if at.is_empty() {
        return String::new();
    }
    let Some(then) = crate::features::parse_iso_unix(at) else {
        return String::new();
    };
    // JS Math.round on non-negative values.
    let minutes = ((now_unix - then).max(0) + 30) / 60;
    if minutes < 1 {
        return "now".to_owned();
    }
    if minutes < 60 {
        return format!("{minutes}m");
    }
    let hours = (minutes + 30) / 60;
    if hours < 24 {
        return format!("{hours}h");
    }
    let days = (hours + 12) / 24;
    if days < 7 {
        format!("{days}d")
    } else {
        format!("{}w", (days + 3) / 7)
    }
}

/// A computer a Pal can move to (v1 `MoveTarget`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveTarget {
    /// Member id.
    pub machine_id: String,
    /// Display name.
    pub name: String,
    /// It is online and takes Pals.
    pub ready: bool,
    /// Why it is not ready.
    pub reason: Option<String>,
    /// It imports a moved Pal's heartbeat settings
    /// (`pals.transfer.heartbeat.v1`, v1 9f61367); false
    /// still takes the Pal, heartbeat left behind.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "model for the heartbeat lane; v1 client paints no label"
        )
    )]
    pub heartbeat_import: bool,
}

/// What a move needs to know about one computer (v1
/// `MachineFacts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineFacts {
    /// Member id.
    pub machine_id: String,
    /// Display name.
    pub name: String,
    /// Not reachable now.
    pub offline: bool,
    /// A network member (this computer counts).
    pub member: bool,
    /// Its daemon's features, when known.
    pub features: Option<Vec<String>>,
}

/// Every other member of the network, the ready ones
/// first (v1 `moveTargets`). `home` is the computer
/// the Pal lives on.
pub fn move_targets(machines: &[MachineFacts], home: &str) -> Vec<MoveTarget> {
    let mut targets: Vec<MoveTarget> = machines
        .iter()
        .filter(|machine| machine.member && machine.machine_id != home)
        .map(|machine| {
            if machine.offline {
                MoveTarget {
                    machine_id: machine.machine_id.clone(),
                    name: machine.name.clone(),
                    ready: false,
                    reason: Some("Offline".to_owned()),
                    heartbeat_import: transfer_heartbeat_supported(machine.features.as_deref()),
                }
            } else if machine
                .features
                .as_ref()
                .is_some_and(|features| !features.iter().any(|f| f == PALS_TRANSFER_V1))
            {
                MoveTarget {
                    machine_id: machine.machine_id.clone(),
                    name: machine.name.clone(),
                    ready: false,
                    reason: Some("Update Koko there first".to_owned()),
                    heartbeat_import: transfer_heartbeat_supported(machine.features.as_deref()),
                }
            } else {
                MoveTarget {
                    machine_id: machine.machine_id.clone(),
                    name: machine.name.clone(),
                    ready: true,
                    reason: None,
                    heartbeat_import: transfer_heartbeat_supported(machine.features.as_deref()),
                }
            }
        })
        .collect();
    targets.sort_by(|a, b| b.ready.cmp(&a.ready).then_with(|| a.name.cmp(&b.name)));
    targets
}

/// What a package asks to do, from its capability
/// switches (v1 `packageAsks`).
pub fn package_asks(summary: &PalPackageSummary) -> Vec<String> {
    let caps = &summary.capabilities;
    let mut asks = Vec::new();
    if caps.memory {
        asks.push("Keeps its own memory".to_owned());
    }
    if caps.tasks {
        asks.push("Starts tasks and messages other Pals".to_owned());
    }
    if caps.automations {
        asks.push("Proposes routines for you to approve".to_owned());
    }
    if caps.own_skills {
        asks.push("Saves methods as its own skills".to_owned());
    }
    asks
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// What a package brings, one short line each (v1
/// `packageContents`).
pub fn package_contents(summary: &PalPackageSummary) -> Vec<String> {
    let mut lines = Vec::new();
    if !summary.skills.is_empty() {
        let names: Vec<&str> = summary
            .skills
            .iter()
            .map(|skill| {
                if skill.name.is_empty() {
                    skill.slug.as_str()
                } else {
                    skill.name.as_str()
                }
            })
            .collect();
        lines.push(format!(
            "{}: {}",
            plural(summary.skills.len(), "skill", "skills"),
            names.join(", ")
        ));
    }
    if !summary.knowledge.is_empty() {
        lines.push(format!(
            "{}: {}",
            plural(
                summary.knowledge.len(),
                "knowledge document",
                "knowledge documents"
            ),
            summary.knowledge.join(", ")
        ));
    }
    if summary.memories > 0 {
        lines.push(plural(summary.memories as usize, "memory", "memories"));
    }
    if summary.includes_user_context {
        lines.push("What the Pal knew about the person who exported it".to_owned());
    }
    if summary.has_system_prompt {
        lines.push("Its own system prompt".to_owned());
    }
    if summary.has_image {
        lines.push("An avatar picture".to_owned());
    }
    lines
}

/// A routine a package brings, which arrives off (v1
/// `routineLine` over the schedules `timingPhrase`).
pub fn routine_line(routine: &PalPackageRoutine) -> String {
    format!(
        "{}, {}",
        routine.name,
        crate::settings::timing_phrase(&routine.timing.to_json())
    )
}

/// A toast's second line after an export, install,
/// update or move that left something out (v1
/// `gapSummary`).
pub fn gap_summary(gaps: &[PalTransferGap]) -> Option<String> {
    let first = gaps.first()?;
    Some(if gaps.len() == 1 {
        format!("Left out {}. {}", first.item, first.reason)
    } else {
        format!(
            "{} left out, starting with {}. {}",
            plural(gaps.len(), "item", "items"),
            first.item,
            first.reason
        )
    })
}

/// The toast after a move (v1 `moveSummary`): title +
/// optional second line.
pub fn move_summary(name: &str, result: &PalsMoveResult) -> (String, Option<String>) {
    let carried = result.carried_messages;
    let mut lines = Vec::new();
    if carried > 0 {
        lines.push(format!(
            "{} went along. The earlier conversation stays here as a chat.",
            plural(carried as usize, "recent message", "recent messages")
        ));
    }
    if let Some(gaps) = gap_summary(&result.gaps) {
        lines.push(gaps);
    }
    let description = (!lines.is_empty()).then(|| lines.join(" "));
    (
        format!("{name} now lives on {}", result.machine_name),
        description,
    )
}

/// The update toast's second line (v1 `updateSummary`).
pub fn update_summary(updated: &[String], kept: &[String], routines_added: u32) -> Option<String> {
    let mut parts = Vec::new();
    if !updated.is_empty() {
        parts.push(format!(
            "{} applied",
            plural(updated.len(), "change", "changes")
        ));
    }
    if !kept.is_empty() {
        parts.push(format!(
            "{} of yours kept",
            plural(kept.len(), "edit", "edits")
        ));
    }
    if routines_added > 0 {
        parts.push(format!(
            "{}, off until you turn {} on",
            plural(routines_added as usize, "new routine", "new routines"),
            if routines_added == 1 { "it" } else { "them" }
        ));
    }
    (!parts.is_empty()).then(|| format!("{}.", parts.join(", ")))
}

/// Read a picked `.kokopal` file (v1
/// `inspectPalPackageFile`): the size cap is checked
/// before the read, the daemon parses the text.
pub fn read_package_file(path: &std::path::Path) -> Result<String, String> {
    let info =
        std::fs::metadata(path).map_err(|err| format!("Could not read the Pal package: {err}"))?;
    if info.len() > PAL_PACKAGE_MAX_BYTES as u64 {
        return Err("This file is larger than a Pal package can be (12 MB).".to_owned());
    }
    std::fs::read_to_string(path).map_err(|err| format!("Could not read the Pal package: {err}"))
}

// ---- dialog state (v1 transfer/store.ts) ----

/// The Pal a transfer dialog acts on, snapshotted at
/// open (v1 holds the whole `Pal`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferPal {
    /// Pal id.
    pub id: String,
    /// Display name (empty falls back in paint).
    pub name: String,
    /// Version the user saw (move's expected version).
    pub version: u32,
    /// The built-in Pal never moves (v1 menu gate).
    pub built_in: bool,
}

impl TransferPal {
    /// v1 `pal.profile.name || 'this Pal'`.
    pub fn display_name(&self) -> &str {
        if self.name.is_empty() {
            "this Pal"
        } else {
            &self.name
        }
    }
}

/// Which inspect action is in flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectBusy {
    /// `pals.packages.install`.
    Install,
    /// `pals.packages.update`.
    Update,
}

/// One open transfer dialog (v1 `TransferUi` slots;
/// only one paints at a time here).
#[derive(Debug, Clone)]
pub enum Dialog {
    /// Export: memory / about-you choices, then save.
    Export {
        /// Pal being exported.
        pal: TransferPal,
        /// Computer it lives on (`None` = this one).
        machine_id: Option<String>,
        /// Include its memory (off unless chosen).
        memory: bool,
        /// Include what it knows about you (off).
        about_you: bool,
        /// Export/save in flight.
        busy: bool,
        /// Failure line, dialog stays open.
        error: Option<String>,
    },
    /// A package read from a file, shown before it is
    /// installed on `machine_id`.
    Inspect {
        /// Package file text, held for install/update.
        text: String,
        /// What it holds and asks for.
        summary: Box<PalPackageSummary>,
        /// Computer it installs on (`None` = this one).
        machine_id: Option<String>,
        /// Install/update in flight.
        busy: Option<InspectBusy>,
        /// Failure line, sheet stays open.
        error: Option<String>,
    },
    /// Move to another computer.
    Move {
        /// Pal being moved.
        pal: TransferPal,
        /// Computer it lives on (`None` = this one).
        machine_id: Option<String>,
        /// Target machine id in flight.
        busy: Option<String>,
        /// Failure line, dialog stays open.
        error: Option<String>,
    },
}

impl Dialog {
    /// Any call in flight (dismiss is blocked, v1).
    pub fn busy(&self) -> bool {
        match self {
            Self::Export { busy, .. } => *busy,
            Self::Inspect { busy, .. } => busy.is_some(),
            Self::Move { busy, .. } => busy.is_some(),
        }
    }
}

/// An exported package waiting for the save panel
/// (v1 `exportPalPackage`'s `saveAppFile` half; the
/// poll owns the `Tx` that shows it).
#[derive(Debug, Clone)]
pub struct PendingSave {
    /// Suggested file name (`.kokopal`).
    pub file_name: String,
    /// Package text to write as-is.
    pub package: String,
    /// Pal name for the success toast.
    pub pal_name: String,
    /// Gap line for the toast, when any.
    pub gap_line: Option<String>,
}

/// Open transfer dialogs + the pending save (v1
/// `TransferUi`).
#[derive(Debug, Default)]
pub struct TransferUi {
    /// The one open dialog, if any.
    pub dialog: Option<Dialog>,
    /// Export answered; show the save panel next poll.
    pub pending_save: Option<PendingSave>,
    /// Package text + target computer while
    /// `pals.packages.inspect` is in flight (the sheet
    /// opens on its answer, v1 `inspectPalPackageFile`).
    pub inspecting: Option<(String, Option<String>)>,
}

// ---- dialogs (v1 TransferDialogs.tsx) ----

fn button(
    key: &str,
    text: String,
    primary: On,
    disabled: On,
    t: Tokens,
    act: impl Fn(&mut State) + 'static,
) -> El {
    let primary = primary == On::Yes;
    let disabled = disabled == On::Yes;
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.clone())
        .h(32.0)
        .items_center()
        .px(14.0)
        .radius(9.0)
        .fill(if primary {
            t.text
        } else {
            t.wash(if t.dark { 0.075 } else { 0.05 })
        })
        .hover(t.wash(0.10))
        .press_fill(t.wash(0.14))
        .opacity(if disabled { 0.55 } else { 1.0 })
        .on_press(move |s: &mut State| {
            if !disabled {
                act(s);
            }
        })
        .child(label(
            &text,
            13.0,
            if primary { 600.0 } else { 400.0 },
            if primary { t.composer } else { t.text },
        ))
}

fn header(title: String, description: String, t: Tokens) -> El {
    row()
        .items_start()
        .pl(16.0)
        .pr(8.0)
        .pt(16.0)
        .pb(8.0)
        .child(
            col()
                .gap(6.0)
                .grow(1.0)
                .child(label(&title, 18.0, 600.0, t.text))
                .child(label(&description, 14.0, 400.0, t.dim(0.68)).wrap()),
        )
        .child(
            el().key("transfer-dialog-close")
                .role("button")
                .label("Close")
                .size(32.0, 32.0)
                .radius(10.0)
                .center()
                .hover(t.wash(0.06))
                .on_press(|s: &mut State| s.pals_ui.close_transfer())
                .child(icon(&CLOSE, 16.0).color(t.dim(0.72))),
        )
}

fn panel(key: &str, width: f32, t: Tokens, body: El) -> El {
    col()
        .key("transfer-scrim")
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK.alpha(0.6))
        .child(
            col()
                .key(key.to_owned())
                .w(width)
                .radius(24.0)
                .fill(t.popover)
                .border(1.0, t.border_light())
                .shadow(
                    16.0,
                    50.0,
                    Color::BLACK.alpha(if t.dark { 0.7 } else { 0.34 }),
                )
                .clip_rounded(24.0)
                .child(body),
        )
        .absolute(0.0, 0.0)
}

fn problem(error: &Option<String>, t: Tokens) -> Option<El> {
    error.as_ref().map(|error| {
        label(error, 13.0, 400.0, t.red)
            .key("transfer-problem")
            .wrap()
    })
}

fn footer(buttons: Vec<El>) -> El {
    let mut footer = row()
        .items_center()
        .justify_end()
        .gap(8.0)
        .px(16.0)
        .pt(4.0)
        .pb(16.0);
    for btn in buttons {
        footer = footer.child(btn);
    }
    footer
}

fn choice(key: &str, checked: On, title: &str, detail: &str, t: Tokens, act: fn(&mut State)) -> El {
    let box_el = if checked == On::Yes {
        el().size(16.0, 16.0)
            .radius(5.0)
            .fill(t.accent())
            .center()
            .child(icon(&CHECK, 12.0).color(Color::WHITE))
    } else {
        el().size(16.0, 16.0).radius(5.0).border(1.5, t.dim(0.45))
    };
    row()
        .key(key.to_owned())
        .role("checkbox")
        .label(title.to_owned())
        .items_start()
        .gap(10.0)
        .on_press(act)
        .child(col().pt(2.0).child(box_el))
        .child(
            col()
                .gap(2.0)
                .grow(1.0)
                .child(label(title, 14.0, 400.0, t.text))
                .child(label(detail, 13.0, 400.0, t.dim(0.68)).wrap()),
        )
}

fn export_dialog(
    pal: &TransferPal,
    memory: On,
    about_you: On,
    busy: On,
    error: &Option<String>,
    t: Tokens,
) -> El {
    let busy = busy == On::Yes;
    let name = pal.display_name();
    let mut body = col()
        .child(header(
            format!("Export {name}"),
            "A .kokopal file with its personality, skills and routines. \
             Routines arrive off wherever it is installed. Models stay \
             with each computer."
                .to_owned(),
            t,
        ))
        .child(
            col()
                .gap(12.0)
                .px(16.0)
                .pt(8.0)
                .pb(12.0)
                .child(choice(
                    "export-pal-memory",
                    memory,
                    "Include its memory",
                    "What it has saved while working with you.",
                    t,
                    |s| {
                        if let Some(Dialog::Export { memory, .. }) = &mut s.pals_ui.transfer.dialog
                        {
                            *memory = !*memory;
                        }
                    },
                ))
                .child(choice(
                    "export-pal-about-you",
                    about_you,
                    "Include what it knows about you",
                    "Only for a copy you keep. Anyone with the file can read it.",
                    t,
                    |s| {
                        if let Some(Dialog::Export { about_you, .. }) =
                            &mut s.pals_ui.transfer.dialog
                        {
                            *about_you = !*about_you;
                        }
                    },
                )),
        );
    if let Some(line) = problem(error, t) {
        body = body.child(col().px(16.0).pb(12.0).child(line));
    }
    body = body.child(footer(vec![
        button(
            "export-pal-cancel",
            "Cancel".into(),
            false.into(),
            busy.into(),
            t,
            |s| {
                s.pals_ui.close_transfer();
            },
        ),
        button(
            "export-pal-save",
            if busy { "Saving\u{2026}" } else { "Save file" }.into(),
            true.into(),
            busy.into(),
            t,
            |s| s.pals_ui.submit_export(),
        ),
    ]));
    panel("export-pal", 480.0, t, body)
}

fn section(title: &str, lines: &[String], key: &str, t: Tokens) -> Option<El> {
    if lines.is_empty() {
        return None;
    }
    let mut out = col()
        .key(key.to_owned())
        .gap(4.0)
        .child(label(title, 12.0, 600.0, t.dim(0.7)));
    for line in lines {
        out = out.child(label(line, 14.0, 400.0, t.text).wrap());
    }
    Some(out)
}

/// The package summary's avatar as a card fold, for
/// the shared avatar paint.
fn summary_pal(summary: &PalPackageSummary) -> Pal {
    use crate::pals_rpc::PalAvatar;
    Pal {
        id: summary.package_id.clone(),
        name: summary.name.clone(),
        avatar: match &summary.avatar {
            Some(PalAvatar::Emoji { emoji }) => Avatar::Emoji(emoji.clone()),
            Some(PalAvatar::Preset { id }) => Avatar::Preset(id.clone()),
            Some(PalAvatar::Image { revision }) => Avatar::Image(*revision),
            _ => Avatar::Initial,
        },
        hue: summary.hue.and_then(|hue| i32::try_from(hue).ok()),
        pinned: false,
        hidden: false,
        status: PalStatus::Active,
        mark: Mark::None,
        created_at: String::new(),
        last_activity_at: String::new(),
        description: summary.description.clone(),
        built_in: false,
        canonical_thread_id: None,
        thread_ids: Vec::new(),
        attention_blocked: false,
        attention_message: String::new(),
        has_attention: false,
        model_ready: false,
        model_label: String::new(),
        draft: String::new(),
    }
}

fn inspect_dialog(
    summary: &PalPackageSummary,
    busy: Option<InspectBusy>,
    error: &Option<String>,
    t: Tokens,
) -> El {
    let installed = summary.installed.as_ref();
    let newer = installed.is_some_and(|i| i.package_version != summary.package_version);
    let routines: Vec<String> = summary.routines.iter().map(routine_line).collect();
    let mut inner = col().gap(14.0).px(16.0).pt(8.0).pb(12.0).child(
        row()
            .items_center()
            .gap(12.0)
            .child(crate::pals_ui::avatar(&summary_pal(summary), 40.0, None, t))
            .child(
                label(
                    if summary.description.is_empty() {
                        "No introduction."
                    } else {
                        &summary.description
                    },
                    14.0,
                    400.0,
                    t.dim(0.85),
                )
                .wrap()
                .grow(1.0),
            ),
    );
    for part in [
        section(
            "It brings",
            &package_contents(summary),
            "inspect-pal-package-contents",
            t,
        ),
        section(
            "It asks to",
            &package_asks(summary),
            "inspect-pal-package-asks",
            t,
        ),
        section(
            "Routines, off until you turn them on",
            &routines,
            "inspect-pal-package-routines",
            t,
        ),
        summary.welcome.as_ref().and_then(|welcome| {
            section(
                "Its first words",
                std::slice::from_ref(welcome),
                "inspect-pal-package-welcome",
                t,
            )
        }),
    ]
    .into_iter()
    .flatten()
    {
        inner = inner.child(part);
    }
    if let Some(installed) = installed {
        inner = inner.child(
            label(
                &if newer {
                    format!(
                        "{} came from version {}. Update keeps your edits, \
                         its memory and your routine choices.",
                        installed.name, installed.package_version
                    )
                } else {
                    format!("{} already has this version.", installed.name)
                },
                13.0,
                400.0,
                t.dim(0.8),
            )
            .wrap(),
        );
    }
    if let Some(line) = problem(error, t) {
        inner = inner.child(line);
    }
    let mut buttons = vec![button(
        "inspect-pal-package-cancel",
        "Cancel".into(),
        false.into(),
        busy.is_some().into(),
        t,
        |s| s.pals_ui.close_transfer(),
    )];
    if newer {
        buttons.push(button(
            "inspect-pal-package-update",
            format!("Update {}", installed.map_or("", |i| i.name.as_str())),
            false.into(),
            busy.is_some().into(),
            t,
            |s| s.pals_ui.submit_update(),
        ));
    }
    buttons.push(button(
        "inspect-pal-package-install",
        if installed.is_some() {
            "Install a copy"
        } else {
            "Install"
        }
        .into(),
        (!newer).into(),
        busy.is_some().into(),
        t,
        |s| s.pals_ui.submit_install(),
    ));
    let body = col()
        .child(header(
            format!("Install {}?", summary.name),
            format!(
                "Version {} \u{b7} {}. Nothing is installed until you choose.",
                summary.package_version,
                crate::storage_rpc::format_bytes(summary.content_bytes)
            ),
            t,
        ))
        .child(inner.scroll(ScrollSpec::default()).max_h(520.0).shrink())
        .child(footer(buttons));
    panel("inspect-pal-package", 520.0, t, body)
}

fn move_dialog(
    pal: &TransferPal,
    targets: &[MoveTarget],
    busy: &Option<String>,
    error: &Option<String>,
    t: Tokens,
) -> El {
    let name = pal.display_name();
    let mut inner = col().gap(8.0).px(16.0).pt(8.0).pb(12.0);
    if targets.is_empty() {
        inner = inner.child(label(
            "Add another computer to your network to move Pals there.",
            14.0,
            400.0,
            t.dim(0.85),
        ));
    }
    for target in targets {
        let machine_id = target.machine_id.clone();
        let target_name = target.name.clone();
        let mut text = col().gap(0.0).grow(1.0).child(
            label(
                &target.name,
                14.0,
                400.0,
                if target.ready { t.text } else { t.dim(0.6) },
            )
            .truncate(),
        );
        if let Some(reason) = &target.reason {
            text = text.child(label(reason, 12.0, 400.0, t.dim(0.6)));
        }
        inner = inner.child(
            row()
                .key(format!("move-pal-target-{}", target.machine_id))
                .items_center()
                .gap(10.0)
                .min_h(36.0)
                .child(text)
                .child(button(
                    &format!("move-pal-here-{}", target.machine_id),
                    if busy.as_deref() == Some(target.machine_id.as_str()) {
                        "Moving\u{2026}".into()
                    } else {
                        "Move here".into()
                    },
                    false.into(),
                    (!target.ready || busy.is_some()).into(),
                    t,
                    move |s: &mut State| {
                        s.pals_ui.submit_move(&machine_id, &target_name);
                    },
                )),
        );
    }
    if let Some(line) = problem(error, t) {
        inner = inner.child(line);
    }
    let body = col()
        .child(header(
            format!("Move {name} to another computer"),
            "Its personality, memory, skills, routines and what it knows \
             about you go along with its latest messages. The earlier \
             conversation stays here as a chat."
                .to_owned(),
            t,
        ))
        .child(inner)
        .child(footer(vec![button(
            "move-pal-close",
            "Close".into(),
            false.into(),
            busy.is_some().into(),
            t,
            |s| s.pals_ui.close_transfer(),
        )]));
    panel("move-pal", 480.0, t, body)
}

/// The open transfer dialog, or `None` (v1
/// `TransferDialogs`, mounted once over the workspace).
pub fn overlay(s: &State, t: Tokens) -> Option<El> {
    match &s.pals_ui.transfer.dialog {
        None => None,
        Some(Dialog::Export {
            pal,
            memory,
            about_you,
            busy,
            error,
            ..
        }) => Some(export_dialog(
            pal,
            (*memory).into(),
            (*about_you).into(),
            (*busy).into(),
            error,
            t,
        )),
        Some(Dialog::Inspect {
            summary,
            busy,
            error,
            ..
        }) => Some(inspect_dialog(summary, *busy, error, t)),
        Some(Dialog::Move {
            pal,
            machine_id,
            busy,
            error,
        }) => {
            let home = machine_id
                .clone()
                .or_else(|| s.pals_ui.local_machine_id.clone())
                .unwrap_or_default();
            let targets = move_targets(&s.pals_ui.machine_facts, &home);
            Some(move_dialog(pal, &targets, busy, error, t))
        }
    }
}

/// Seeded inspect summary (snap scene): v1
/// `logic.test.ts` Scout package, fleshed out.
pub fn seeded_summary() -> PalPackageSummary {
    use crate::pals_rpc::{
        PalAvatar, PalPackageCapabilities, PalPackageInstalled, PalPackageSkillInfo, ScheduleTiming,
    };
    PalPackageSummary {
        package_id: "pal-scout".to_owned(),
        package_version: "1.0.0".to_owned(),
        format_version: 1,
        name: "Scout".to_owned(),
        description: "Digs into a question across sources.".to_owned(),
        avatar: Some(PalAvatar::Emoji {
            emoji: "\u{1f9ed}".to_owned(),
        }),
        hue: Some(160),
        has_image: false,
        soul_chars: 420,
        has_system_prompt: false,
        includes_user_context: true,
        capabilities: PalPackageCapabilities {
            memory: true,
            tasks: false,
            automations: true,
            own_skills: false,
        },
        skills: vec![PalPackageSkillInfo {
            slug: "find".to_owned(),
            name: "Find".to_owned(),
            description: "Find sources".to_owned(),
            files: 1,
        }],
        knowledge: vec!["Sources".to_owned()],
        memories: 1,
        routines: vec![PalPackageRoutine {
            name: "Morning note".to_owned(),
            prompt: "p".to_owned(),
            timing: ScheduleTiming::Daily {
                time: "09:00".to_owned(),
            },
            time_zone: String::new(),
            enabled: false,
        }],
        welcome: Some("Point me at a question.".to_owned()),
        file_count: 3,
        content_bytes: 300,
        installed: Some(PalPackageInstalled {
            pal_id: "scout".to_owned(),
            name: "Scout".to_owned(),
            package_version: "0.9.0".to_owned(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pals_rpc::PalGapKind;

    fn pal(id: &str) -> Pal {
        Pal {
            id: id.to_owned(),
            name: id.to_owned(),
            avatar: Avatar::Emoji("\u{1f642}".to_owned()),
            hue: None,
            pinned: false,
            hidden: false,
            status: PalStatus::Active,
            mark: Mark::None,
            created_at: "2026-12-01T00:00:00Z".to_owned(),
            last_activity_at: "2026-12-01T00:00:00Z".to_owned(),
            description: String::new(),
            built_in: false,
            canonical_thread_id: None,
            thread_ids: Vec::new(),
            attention_blocked: false,
            attention_message: String::new(),
            has_attention: false,
            model_ready: true,
            model_label: String::new(),
            draft: String::new(),
        }
    }

    // v1 logic.test.ts, ported case for case.
    #[test]
    fn computer_filter_shows_only_while_another_publishes() {
        let local = [pal("mira")];
        let quiet = computer_choices(
            "This Mac",
            &local,
            &[
                ComputerPals {
                    machine_id: "b".into(),
                    name: "Studio".into(),
                    pals: Some(vec![]),
                },
                ComputerPals {
                    machine_id: "c".into(),
                    name: "Laptop".into(),
                    pals: None,
                },
            ],
            None,
        );
        assert_eq!(
            quiet.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
            ["This Mac"]
        );
        assert!(!show_computer_filter(&quiet));

        let mut nova = pal("nova");
        nova.has_attention = true;
        let mut iris = pal("iris");
        iris.hidden = true;
        let busy = computer_choices(
            "This Mac",
            &local,
            &[ComputerPals {
                machine_id: "b".into(),
                name: "Studio".into(),
                pals: Some(vec![nova, iris]),
            }],
            None,
        );
        assert!(show_computer_filter(&busy));
        assert_eq!(
            busy[1],
            ComputerChoice {
                machine_id: Some("b".into()),
                name: "Studio".into(),
                count: 1,
                waiting: true,
            }
        );
    }

    #[test]
    fn selected_empty_computer_stays_and_names_new_pal() {
        let choices = computer_choices(
            "This Mac",
            &[pal("mira")],
            &[ComputerPals {
                machine_id: "b".into(),
                name: "Studio".into(),
                pals: Some(vec![]),
            }],
            Some("b"),
        );
        assert_eq!(choices.len(), 2);
        assert_eq!(
            new_pal_label(selected_choice(&choices, Some("b"))),
            "New Pal on Studio"
        );
        assert_eq!(
            new_pal_label(selected_choice(&choices, Some("gone"))),
            "New Pal"
        );
    }

    #[test]
    fn empty_states_tell_nobody_from_built_in_only() {
        assert_eq!(pals_empty_state(&[]), Some(PalsEmpty::Nobody));
        let mut riri = pal("riri");
        riri.built_in = true;
        assert_eq!(
            pals_empty_state(std::slice::from_ref(&riri)),
            Some(PalsEmpty::BuiltInOnly)
        );
        assert_eq!(pals_empty_state(&[riri, pal("mira")]), None);
        assert_eq!(
            empty_state_line(PalsEmpty::Nobody, "Studio", None),
            "No Pals on Studio yet"
        );
        assert_eq!(
            empty_state_line(PalsEmpty::BuiltInOnly, "Studio", Some("Riri")),
            "Only Riri lives on Studio"
        );
    }

    #[test]
    fn move_targets_are_other_members_ready_first() {
        let facts =
            |id: &str, name: &str, offline: bool, member: bool, features: Option<Vec<&str>>| {
                MachineFacts {
                    machine_id: id.into(),
                    name: name.into(),
                    offline,
                    member,
                    features: features.map(|rows| rows.into_iter().map(str::to_owned).collect()),
                }
            };
        let targets = move_targets(
            &[
                facts("a", "This Mac", false, true, Some(vec![PALS_TRANSFER_V1])),
                facts("b", "Studio", true, true, None),
                facts("c", "Laptop", false, true, Some(vec!["network.v1"])),
                facts(
                    "d",
                    "Desk",
                    false,
                    true,
                    Some(vec![
                        PALS_TRANSFER_V1,
                        crate::pals_rpc::PALS_TRANSFER_HEARTBEAT_V1,
                    ]),
                ),
                facts("e", "Saved", false, false, None),
            ],
            "a",
        );
        let rows: Vec<(&str, bool, &str)> = targets
            .iter()
            .map(|t| (t.name.as_str(), t.ready, t.reason.as_deref().unwrap_or("")))
            .collect();
        assert_eq!(
            rows,
            [
                ("Desk", true, ""),
                ("Laptop", false, "Update Koko there first"),
                ("Studio", false, "Offline"),
            ]
        );
        // Heartbeat import rides its own feature string
        // and never blocks the move (v1 9f61367).
        assert!(targets[0].heartbeat_import);
        assert!(!targets[1].heartbeat_import && !targets[2].heartbeat_import);
    }

    #[test]
    fn package_says_what_it_brings_and_asks() {
        let summary = seeded_summary();
        assert_eq!(
            package_asks(&summary),
            [
                "Keeps its own memory",
                "Proposes routines for you to approve"
            ]
        );
        assert_eq!(
            package_contents(&summary),
            [
                "1 skill: Find",
                "1 knowledge document: Sources",
                "1 memory",
                "What the Pal knew about the person who exported it",
            ]
        );
        assert_eq!(
            routine_line(&summary.routines[0]),
            "Morning note, every day at 9:00 AM"
        );
    }

    #[test]
    fn gaps_moves_and_updates_read_as_one_line() {
        assert_eq!(gap_summary(&[]), None);
        let gap = PalTransferGap {
            kind: PalGapKind::Skill,
            item: "skills/huge".into(),
            reason: "It is too large.".into(),
        };
        assert_eq!(
            gap_summary(std::slice::from_ref(&gap)).as_deref(),
            Some("Left out skills/huge. It is too large.")
        );
        let moved = PalsMoveResult {
            machine_id: "b".into(),
            machine_name: "Studio".into(),
            pal_id: "p".into(),
            thread_id: None,
            carried_messages: 2,
            kept_thread_id: None,
            gaps: vec![],
        };
        let (title, description) = move_summary("Mira", &moved);
        assert_eq!(title, "Mira now lives on Studio");
        assert_eq!(
            description.as_deref(),
            Some("2 recent messages went along. The earlier conversation stays here as a chat.")
        );
        assert_eq!(
            update_summary(&["soul".into()], &["description".into()], 2).as_deref(),
            Some(
                "1 change applied, 1 edit of yours kept, 2 new routines, off until you turn them on."
            )
        );
        let now = crate::features::parse_iso_unix("2026-12-19T12:00:00Z").unwrap();
        assert_eq!(activity_ago("2026-12-19T10:00:00Z", now), "2h");
        assert_eq!(activity_ago("", now), "");
    }

    #[test]
    fn package_file_cap_is_named() {
        let dir = std::env::temp_dir().join("koko-rune-palstransfer-test");
        std::fs::create_dir_all(&dir).unwrap();
        let small = dir.join("small.kokopal");
        std::fs::write(&small, "{}").unwrap();
        assert_eq!(read_package_file(&small).unwrap(), "{}");
        let missing = dir.join("missing.kokopal");
        assert!(read_package_file(&missing).is_err());
    }
}
