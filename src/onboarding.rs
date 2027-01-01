//! Onboarding redesign (v1 `onboarding/` at `04b022b`,
//! PR #1721): Gargantua hero, Orbital Capture agents,
//! projects/workflow split, style split with live
//! preview, connect panels, visited stepper + step
//! footer. Scenes 0 hero, 1 agents, 2 projects,
//! 3 style, 4 connect (`flow.ts` SCENE_ORDER). The
//! seeded hero is the reduced-motion still the
//! reference captures paint; live, poll advances the
//! B-roll clock at the 12.5fps tick.

use rune::{Color, El, Icon, Key, KeyEvent, col, el, icon, row};

use crate::gargantua::{self, BannerKind};
use crate::gargantua_paint::{self, BackdropMode};
use crate::rest::{ghost, segmented};
use crate::settings::Out;
use crate::settings::{On, select, switch};
use crate::{
    AGENT_KINDS, AGENTS, ARROW_R, CHECK, FOLDER, LOGO, PERMISSION_MODES, PERMISSION_WIRE, State,
    Tokens, font, glyph, hue, label,
};

mod import;

#[cfg(test)]
use import::Engine;
pub(crate) use import::settle;
use import::{
    LATEST_CHATS, RootImport, ScanRow, ScanStatus, engine, engine_cancel_scan, engine_rescan,
    engine_reset, engine_start_import, engine_tick,
};

/// Paint selection state for chips/capsules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Selected {
    Yes,
    No,
}

pub(crate) const STEP_BAR_H: f32 = 52.0;
pub(crate) const STEP_FOOTER_H: f32 = 70.0;
pub(crate) const WIN_W: f32 = 1280.0;
pub(crate) const WIN_H: f32 = 820.0;
const TITLES: [&str; 4] = [
    "Agents & Tools",
    "Projects & Workflow",
    "Look & Feel",
    "Connect",
];
const STEP_IDS: [&str; 4] = ["agents", "projects", "style", "connect"];

static ARROW_L: Icon = glyph(
    "arrow-left",
    r#"<path d="M19.5 12h-15M10 5.5 4.5 12l5.5 6.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
pub(crate) static SERVER: Icon = glyph(
    "server",
    r#"<rect x="3.5" y="4" width="17" height="7" rx="2" fill="currentColor" fill-opacity="0.45" stroke="currentColor" stroke-width="2.1"/><rect x="3.5" y="13" width="17" height="7" rx="2" fill="currentColor" fill-opacity="0.45" stroke="currentColor" stroke-width="2.1"/><circle cx="7" cy="7.5" r="1" fill="currentColor"/><circle cx="7" cy="16.5" r="1" fill="currentColor"/>"#,
);
pub(crate) static PACKAGE: Icon = glyph(
    "package",
    r#"<path d="M12 3 4.5 7v10L12 21l7.5-4V7L12 3Z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/><path d="M4.5 7 12 11l7.5-4M12 11v10" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/>"#,
);
pub(crate) static INFO_SQ: Icon = glyph(
    "information-square",
    r#"<rect x="4" y="4" width="16" height="16" rx="4" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 11v5" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/><circle cx="12" cy="8" r="1.2" fill="currentColor"/>"#,
);
pub(crate) static HOME_G: Icon = glyph(
    "home-01",
    r#"<path d="M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1Z" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/>"#,
);

/// Move scenes, marking the one left visited (v1 `go`).
pub(crate) fn go(s: &mut State, to: usize) {
    if let Some(from) = s.rest.onboard
        && from != to
        && from < 5
    {
        s.rest.onboard_visited[from] = true;
    }
    s.rest.onboard = Some(to);
    // Agents entry probes detection once per run (v1
    // `startDetection`): force-refresh the provider
    // catalog; account summaries already ride the
    // startup limits read the tiles fold from.
    if to == 1 && s.client.is_some() && !s.rest.onboard_detected {
        s.rest.onboard_detected = true;
        s.pending_catalog_refresh = true;
    }
    // Connect entry mints the live pairing QR (v1
    // ConnectScene effect on mount); seeded/offline
    // scenes hold no client and keep the placeholder.
    if to == 4 && s.client.is_some() {
        s.settings.queue_onboarding_invitation();
    }
}

/// One onboarding choice into the daemon settings
/// document (v1 `updateSettings({...})` per scene):
/// record the patch, edit the held whole document at
/// its v1 field (nested `source_control.*` keeps its
/// siblings, v1 ProjectsScene spread), and queue the
/// whole-document `settings.update` the poll drains
/// (`settings::Out::SettingsDoc`, coalesced: the drain
/// reads the document then, so one queued write
/// carries every edit since the last drain). Without a
/// held document (seeded/offline) the patch records
/// locally only and nothing is claimed sent, exactly
/// like `Settings::patch`. Returns whether a daemon
/// write was queued.
pub(crate) fn write_setting(s: &mut State, key: &str, value: serde_json::Value) -> bool {
    let shown = match &value {
        serde_json::Value::Bool(flag) => flag.to_string(),
        serde_json::Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    s.settings.patches.push(format!("{key}={shown}"));
    let Some(doc) = s
        .settings
        .doc
        .as_mut()
        .and_then(serde_json::Value::as_object_mut)
    else {
        return false;
    };
    match key.split_once('.') {
        Some((parent, leaf)) => {
            let section = doc
                .entry(parent.to_owned())
                .or_insert_with(|| serde_json::json!({}));
            if !section.is_object() {
                *section = serde_json::json!({});
            }
            if let Some(section) = section.as_object_mut() {
                section.insert(leaf.to_owned(), value);
            }
        }
        None => {
            doc.insert(key.to_owned(), value);
        }
    }
    if !s.settings.outbox.contains(&Out::SettingsDoc) {
        s.settings.outbox.push(Out::SettingsDoc);
    }
    true
}

/// Leaving Agents writes the default agent (v1
/// `saveDefaultAgent`: `updateSettings({
/// default_provider: kind })`, every ready agent stays
/// usable), then advances. The settings pane field
/// follows so Settings shows the same default.
pub(crate) fn continue_agents(s: &mut State) {
    let agent = crate::orbital::effective_default(s);
    s.agent = agent;
    s.settings.default_provider = agent;
    write_setting(
        s,
        "default_provider",
        serde_json::Value::String(AGENT_KINDS[agent].to_owned()),
    );
    go(s, 2);
}

/// The `sessions.import_all` params v1 `startImport`
/// sends for the checked rows: `{roots: [{root,
/// project_id?, limit}], scan_id}` with the mode limit
/// (All chats `null`, Recent 50 = v1 `LATEST_CHATS`,
/// Projects only 0; v1 `limitFor`). Rune rows are the
/// daemon projects already listed, not scan rows, so
/// only rows carrying a real folder qualify and there
/// is no scan to name (`scan_id: null`, as v1 sends
/// while its scan still runs). Empty roots = nothing
/// to import.
pub(crate) fn import_params(s: &State) -> serde_json::Value {
    let limit = match s.rest.onboard_import_mode {
        1 => serde_json::json!(50),
        2 => serde_json::json!(0),
        _ => serde_json::Value::Null,
    };
    let roots: Vec<serde_json::Value> = s
        .projects
        .iter()
        .zip(&s.rest.onboard_projects)
        .filter(|(project, picked)| **picked && !project.path.is_empty())
        .map(|(project, _)| {
            let mut root = serde_json::json!({ "root": project.path, "limit": limit });
            if !project.id.is_empty() {
                root["project_id"] = serde_json::Value::String(project.id.clone());
            }
            root
        })
        .collect();
    serde_json::json!({ "roots": roots, "scan_id": null })
}

/// Leaving Projects (v1 primary): the picked permission
/// becomes the composer's, a checked import starts,
/// then advance. With scan rows the import is the real
/// `sessions.import_all` (engine below, drained through
/// the sessions seam in `poll`); without them (seeded/
/// offline, no scan ran) the exact params record as an
/// intent and no import is claimed started.
pub(crate) fn continue_projects(s: &mut State) {
    s.permission = s.rest.onboard_permission;
    if !engine_start_import(s) {
        let params = import_params(s);
        if params["roots"]
            .as_array()
            .is_some_and(|roots| !roots.is_empty())
        {
            s.rest.intent(format!("sessions.import_all {params}"));
        }
    }
    go(s, 3);
}

/// v1 completion mark key (`flow.ts` KEY), kept in the
/// device-local store beside the other rune UI prefs
/// (`onboarding.json` next to `notify-prefs.json`):
/// v1 marks it in per-environment local persist
/// (`shell/persist.ts`), never in daemon settings.
const COMPLETED_KEY: &str = "koko.onboarding.completed";

fn completed_path() -> Option<std::path::PathBuf> {
    crate::bundle::data_dir()
        .parent()
        .map(|root| root.join("onboarding.json"))
}

/// Whether the stored mark says the flow already ran
/// (v1 `isCompleted`); missing/unreadable is false.
pub(crate) fn load_completed() -> bool {
    completed_path().is_some_and(|path| load_completed_from(&path))
}

fn load_completed_from(path: &std::path::Path) -> bool {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|doc| doc.get(COMPLETED_KEY).and_then(serde_json::Value::as_bool))
        .unwrap_or(false)
}

/// Mark completed (v1 `markCompleted`), preserving any
/// sibling keys already stored; temp file + rename so
/// a crash mid-write keeps the old file (v1 persist).
fn save_completed_to(path: &std::path::Path) -> Result<(), String> {
    let mut doc = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .filter(serde_json::Value::is_object)
        .unwrap_or_else(|| serde_json::json!({}));
    if let Some(obj) = doc.as_object_mut() {
        obj.insert(COMPLETED_KEY.to_owned(), serde_json::Value::Bool(true));
    }
    let root = path
        .parent()
        .ok_or_else(|| "no app data directory".to_owned())?;
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, doc.to_string()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

/// Editor pick key (v1 `koko.files.editor`), same
/// device-local store as the completion mark.
const EDITOR_KEY: &str = "koko.files.editor";

pub(crate) fn load_editor_pref() -> Option<String> {
    let path = completed_path()?;
    let doc: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    doc.get(EDITOR_KEY)
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
}

pub(crate) fn save_editor_pref(id: &str) {
    let Some(path) = completed_path() else { return };
    let mut doc = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .filter(serde_json::Value::is_object)
        .unwrap_or_else(|| serde_json::json!({}));
    if let Some(obj) = doc.as_object_mut() {
        obj.insert(
            EDITOR_KEY.to_owned(),
            serde_json::Value::String(id.to_owned()),
        );
    }
    let saved = path
        .parent()
        .ok_or_else(|| "no app data directory".to_owned())
        .and_then(|root| {
            std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
            let tmp = path.with_extension("json.tmp");
            std::fs::write(&tmp, doc.to_string()).map_err(|e| e.to_string())?;
            std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
        });
    if let Err(reason) = saved {
        eprintln!("editor preference not saved: {reason}");
    }
}

/// End the flow (v1 `finishFlow`): mark completed
/// locally, land in the workspace. Seeded scenes and
/// tests hold no client and write nothing.
pub(crate) fn finish(s: &mut State) {
    engine_cancel_scan(s);
    if s.client.is_some() {
        match completed_path().ok_or_else(|| "no app data directory".to_owned()) {
            Ok(path) => {
                if let Err(reason) = save_completed_to(&path) {
                    eprintln!("onboarding completion not saved: {reason}");
                }
            }
            Err(reason) => eprintln!("onboarding completion not saved: {reason}"),
        }
    }
    s.rest.onboard = None;
    crate::enter_new_chat(s);
}

/// Restart cleanly at hero (v1 `reopenFlow` /
/// Settings About "Setup Again").
pub(crate) fn reopen(s: &mut State) {
    engine_reset();
    s.rest.onboard_detected = false;
    s.rest.onboard_visited = [false; 5];
    s.rest.onboard_card = None;
    s.rest.onboard_card_dismissed = false;
    s.rest.onboard_still = false;
    s.rest.onboard_elapsed = 0.0;
    s.rest.onboard_phase = 0.0;
    s.rest.onboard_tick = 0;
    s.settings.reset_onboarding_invitation();
    s.settings.open = false;
    s.rest.onboard = Some(0);
}

/// The gate (v1 `model.ts` `shouldOnboard`): brand-new
/// installs only — lists loaded, connected, nothing to
/// open, never finished. `KOKO_ONBOARDING=1` forces it.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1 GateInput fields; a struct would only rename them"
)]
pub(crate) fn should_onboard(
    connected: bool,
    projects: usize,
    threads: usize,
    thread_open: bool,
    completed: bool,
    forced: bool,
) -> bool {
    if !connected {
        return false;
    }
    if forced {
        return true;
    }
    !completed && projects == 0 && threads == 0 && !thread_open
}

/// A window with data and no completion mark is a
/// returning user (v1 `isReturningUser`): record it so
/// deleting everything later does not bring the flow back.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1 GateInput fields; a struct would only rename them"
)]
pub(crate) fn is_returning_user(projects: usize, threads: usize, completed: bool) -> bool {
    !completed && (projects > 0 || threads > 0)
}

/// `KOKO_ONBOARDING_SCENE` start scene (v1 `flow.ts`
/// `resolveStartScene`; `prefs` means style).
fn start_scene(raw: Option<&str>) -> usize {
    match raw {
        Some("agents") => 1,
        Some("projects") => 2,
        Some("style" | "prefs") => 3,
        Some("connect") => 4,
        _ => 0,
    }
}

/// Startup gate (v1 `useOnboardingGate`), run when the
/// project/thread lists land: open the flow for a
/// brand-new install, write the mark for a returning
/// user, settle either way. Seeded scenes hold no
/// client and never gate. Latched once settled or
/// while the flow is open, so importing projects does
/// not close it under the user.
pub(crate) fn startup_gate(s: &mut State, projects: usize, threads: usize) {
    if s.client.is_none() || s.rest.onboard_gate_done || s.rest.onboard.is_some() {
        return;
    }
    let forced = std::env::var("KOKO_ONBOARDING").is_ok_and(|v| v == "1");
    let completed = load_completed();
    let connected = s.conn == crate::daemon::Conn::Connected;
    if should_onboard(
        connected,
        projects,
        threads,
        !s.open_thread.is_empty(),
        completed,
        forced,
    ) {
        s.rest.onboard_gate_done = true;
        let scene = start_scene(std::env::var("KOKO_ONBOARDING_SCENE").ok().as_deref());
        s.rest.onboard = Some(scene);
        if scene == 1 {
            s.rest.onboard_detected = true;
            s.pending_catalog_refresh = true;
        }
    } else if connected && !forced && is_returning_user(projects, threads, completed) {
        s.rest.onboard_gate_done = true;
        if let Some(path) = completed_path()
            && let Err(reason) = save_completed_to(&path)
        {
            eprintln!("onboarding completion not saved: {reason}");
        }
    } else if completed {
        s.rest.onboard_gate_done = true;
    }
}

/// Advance the Gargantua clock (poll, live only):
/// 12.5fps tick, phase step per tick. Returns changed.
pub(crate) fn tick(s: &mut State, dt: f32) -> bool {
    // Scan/import progress polls ride the same tick;
    // the import keeps polling after Continue (v1).
    let engine_busy = engine_tick(s, dt);
    if s.rest.onboard_still || !matches!(s.rest.onboard, Some(0 | 1)) {
        return engine_busy;
    }
    s.rest.onboard_elapsed += dt;
    s.rest.onboard_phase += gargantua::PHASE_STEP * (dt * 1000.0 / gargantua::TICK_MS);
    s.rest.onboard_tick = s.rest.onboard_tick.wrapping_add(1);
    true
}

/// Flow keys (v1 Hero Enter, StepFooter Cmd/Ctrl+Enter,
/// Orbital Capture Escape + D). Dialogs over the welcome
/// keep their keys.
pub(crate) fn key(s: &mut State, ev: &KeyEvent) -> bool {
    let Some(scene) = s.rest.onboard else {
        return false;
    };
    if s.rest.dialog.is_some() {
        return false;
    }
    let command = ev.mods.cmd || ev.mods.ctrl;
    match scene {
        0 if ev.key == Key::Enter && !command => {
            go(s, 1);
            true
        }
        1 if ev.key == Key::Escape => {
            s.rest.onboard_card_dismissed = true;
            true
        }
        1 if !command && matches!(&ev.key, Key::Text(text) if text.eq_ignore_ascii_case("d")) => {
            let selected = s
                .rest
                .onboard_card
                .unwrap_or(s.rest.onboard_agent)
                .min(AGENTS.len() - 1);
            if crate::orbital::agent_ready(s)
                .get(selected)
                .copied()
                .unwrap_or(false)
            {
                s.rest.onboard_agent = selected;
            }
            true
        }
        1..=4 if ev.key == Key::Enter && command => {
            match scene {
                1 => {
                    if crate::orbital::agent_ready(s).iter().any(|r| *r) {
                        continue_agents(s);
                    }
                }
                2 => continue_projects(s),
                3 => go(s, 4),
                _ => finish(s),
            }
            true
        }
        _ => false,
    }
}

pub(crate) fn brand(t: Tokens) -> Color {
    if t.dark {
        hue(0x00D8_F795)
    } else {
        hue(0x0052_6D28)
    }
}

pub(crate) fn canvas(t: Tokens, scene: usize) -> Color {
    match (scene, t.dark) {
        (0 | 1, true) => hue(0x000B_0B0C),
        (_, true) => hue(0x0015_1515),
        (_, false) => hue(0x00F1_F0EA),
    }
}

pub(crate) fn view(s: &State, t: Tokens) -> El {
    let scene = s.rest.onboard.unwrap_or(0).min(4);
    let mut root = col()
        .key("onboarding")
        .w_full()
        .h_full()
        .fill(canvas(t, scene));
    if scene <= 1 {
        let mode = if scene == 0 {
            BackdropMode::Hero
        } else {
            BackdropMode::Agents
        };
        root = root.child(gargantua_paint::backdrop_el(
            mode,
            t,
            WIN_W,
            WIN_H,
            s.rest.onboard_elapsed,
            s.rest.onboard_phase,
        ));
    }
    let body = match scene {
        1 => crate::orbital::agents_scene(s, t),
        2 => projects_scene(s, t),
        3 => crate::onboarding_style::style_scene(s, t),
        4 => crate::onboarding_style::connect_scene(s, t),
        _ => crate::onboarding_hero::hero(s, t),
    }
    .key(format!("onboarding-scene-{scene}"));
    root.child(body).absolute(0.0, 0.0)
}

/// Persistent top step bar (v1 `StepTopBar`).
pub(crate) fn step_bar(s: &State, t: Tokens, scene: usize) -> El {
    let bar_bg = if t.dark {
        hue(0x0011_1113)
    } else {
        hue(0x00E7_E6E0)
    };
    let active_bg = if t.dark {
        hue(0x0023_2B19)
    } else {
        hue(0x00E7_F1FC)
    };
    let active_edge = if t.dark {
        hue(0x0046_582D)
    } else {
        hue(0x00A8_CEF5)
    };
    let active_ink = if t.dark {
        hue(0x00D8_F795)
    } else {
        hue(0x0001_69CC)
    };
    let mut tabs = row().items_center().gap(6.0);
    for (idx, title) in TITLES.iter().enumerate() {
        let step = idx + 1;
        let active = scene == step;
        let done = !active && (s.rest.onboard_visited[step] || scene > step);
        let prefix = if done {
            "✓ ".to_owned()
        } else {
            format!("{} ", idx + 1)
        };
        tabs = tabs.child(
            row()
                .key(format!("onboarding-step-{}", STEP_IDS[idx]))
                .role("tab")
                .label(format!("{prefix}{title}"))
                .a11y_selected(active)
                .h(30.0)
                .items_center()
                .px(12.0)
                .radius(15.0)
                .fill(if active {
                    active_bg
                } else {
                    Color::TRANSPARENT
                })
                .border(
                    1.0,
                    if active {
                        active_edge
                    } else {
                        Color::TRANSPARENT
                    },
                )
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| go(s, step))
                .child(label(
                    &format!("{prefix}{title}"),
                    12.0,
                    if active { 600.0 } else { 500.0 },
                    if active {
                        active_ink
                    } else if done {
                        t.text
                    } else {
                        t.dim(0.45)
                    },
                )),
        );
    }
    row()
        .key("onboarding-chrome")
        .h(STEP_BAR_H)
        .items_center()
        .fill(bar_bg)
        .border(1.0, t.border_light())
        .child(
            row()
                .key("onboarding-home")
                .role("button")
                .label("Back to welcome")
                .items_center()
                .gap(8.0)
                .ml(18.0)
                .pl(4.0)
                .pr(8.0)
                .h(30.0)
                .radius(8.0)
                .hover(t.wash(0.05))
                .on_press(|s: &mut State| go(s, 0))
                .child(icon(&LOGO, 20.0).color(brand(t)))
                .child(label("Koko", 14.0, 600.0, t.text)),
        )
        .child(el().grow(1.0))
        .child(tabs)
        .child(el().grow(1.0))
        .child(row().mr(12.0).child(ghost(
            "onboarding-skip",
            "Skip setup",
            t,
            |s: &mut State| {
                finish(s);
            },
        )))
}

/// Bottom navigation (v1 `StepFooter`): back, summary,
/// primary pill-rect.
pub(crate) fn step_footer(
    back_label: &str,
    back_to: usize,
    summary: String,
    primary_label: String,
    primary_key: &str,
    primary: fn(&mut State),
    t: Tokens,
) -> El {
    let bar_bg = if t.dark {
        hue(0x0011_1113)
    } else {
        hue(0x00EA_E9E3)
    };
    let cta_bg = if t.dark {
        hue(0x00D8_F795)
    } else {
        hue(0x0015_1515)
    };
    let cta_fg = if t.dark {
        hue(0x0014_1414)
    } else {
        Color::WHITE
    };
    row()
        .h(STEP_FOOTER_H)
        .items_center()
        .px(28.0)
        .gap(16.0)
        .fill(bar_bg)
        .border(1.0, t.border_light())
        .child(
            row()
                .key("onboarding-back")
                .role("button")
                .label(back_label.to_owned())
                .h(36.0)
                .items_center()
                .gap(6.0)
                .px(10.0)
                .radius(8.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| go(s, back_to))
                .child(icon(&ARROW_L, 14.0).color(t.dim(0.8)))
                .child(label(back_label, 13.5, 500.0, t.dim(0.8))),
        )
        .child(
            el().grow(1.0)
                .center()
                .child(label(&summary, 12.0, 400.0, t.dim(0.45)).truncate()),
        )
        .child(
            row()
                .key(primary_key.to_owned())
                .role("button")
                .label(primary_label.clone())
                .h(40.0)
                .items_center()
                .justify_center()
                .gap(8.0)
                .pl(20.0)
                .pr(16.0)
                .radius(10.0)
                .fill(cta_bg)
                .hover(cta_bg.alpha(0.88))
                .on_press(move |s: &mut State| primary(s))
                .child(label(&primary_label, 13.5, 600.0, cta_fg))
                .child(icon(&ARROW_R, 14.0).color(cta_fg)),
        )
}

pub(crate) fn scene_header(title: &str, desc: &str, t: Tokens) -> El {
    col()
        .gap(4.0)
        .px(36.0)
        .pt(22.0)
        .pb(14.0)
        .child(label(title, 26.0, 700.0, t.text).font(font(26.0, 700.0).lh(32.0)))
        .child(label(desc, 13.5, 400.0, t.dim(0.62)).font(font(13.5, 400.0).lh(19.0)))
}

pub(crate) fn card_bg(t: Tokens) -> Color {
    if t.dark {
        hue(0x0016_1619)
    } else {
        Color::WHITE
    }
}

// ── Projects & workflow ──────────────────────────────

/// Row subline (v1 `countLine`, or `importLine` once
/// the import reaches the row).
fn scan_row_line(row: &ScanRow, mode: usize, held: Option<&RootImport>) -> String {
    if let Some(held) = held {
        return match held.state.as_str() {
            "queued" => "Waiting".to_owned(),
            "running" if held.total > 0 => {
                format!("Importing {} of {}", held.done, held.total)
            }
            "running" => "Importing…".to_owned(),
            "failed" => "Couldn’t import".to_owned(),
            _ => {
                let mut parts = Vec::new();
                if held.imported > 0 {
                    parts.push(format!("{} imported", held.imported));
                }
                if held.already_imported > 0 {
                    parts.push(format!("{} already imported", held.already_imported));
                }
                if held.skipped_count > 0 {
                    parts.push(format!("{} skipped", held.skipped_count));
                }
                if parts.is_empty() {
                    "Added".to_owned()
                } else {
                    parts.join(" · ")
                }
            }
        };
    }
    if row.added {
        return "No past chats".to_owned();
    }
    if mode == 2 {
        return "Project only".to_owned();
    }
    let line = if mode == 1 && row.session_count > LATEST_CHATS {
        format!("Last {LATEST_CHATS} of {}", row.session_count)
    } else {
        format!(
            "{} {}",
            row.session_count,
            if row.session_count == 1 {
                "chat"
            } else {
                "chats"
            }
        )
    };
    if row.imported_count > 0 {
        format!("{line} · {} already imported", row.imported_count)
    } else {
        line
    }
}

fn project_row(
    key: String,
    name: &str,
    subline: String,
    selected: Selected,
    t: Tokens,
    press: impl Fn(&mut State) + 'static,
) -> El {
    let on = selected == Selected::Yes;
    row()
        .key(key)
        .role("button")
        .label(name.to_owned())
        .a11y_selected(on)
        .h(48.0)
        .items_center()
        .gap(12.0)
        .px(12.0)
        .radius(10.0)
        .fill(card_bg(t))
        .border(1.0, t.wash(0.08))
        .hover(t.wash(0.04))
        .on_press(press)
        .child(
            el().size(20.0, 20.0)
                .radius(6.0)
                .center()
                .fill(if on { t.text } else { Color::TRANSPARENT })
                .border(1.0, t.wash(0.18))
                .child(if on {
                    icon(&CHECK, 13.0).color(t.composer)
                } else {
                    el().size(13.0, 13.0)
                }),
        )
        .child(icon(&FOLDER, 17.0).color(hue(0x00FE_C844)))
        .child(
            col()
                .grow(1.0)
                .child(label(name, 14.5, 500.0, t.text).truncate())
                .child(label(&subline, 12.5, 400.0, t.dim(0.55)).truncate()),
        )
}

/// "Open files in" (v1 ProjectsScene workflow): the
/// installed editors, hidden when none are detected
/// (macOS without a bundle). Press cycles the select
/// like the settings selects; the pick persists.
fn editor_row(s: &State, t: Tokens) -> El {
    let editors = crate::editors::installed_editors();
    if editors.is_empty() {
        return el().size(0.0, 0.0);
    }
    let saved = s.rest.onboard_editor.clone().or_else(load_editor_pref);
    let current = crate::editors::default_editor(&editors, saved.as_deref())
        .map_or("Default app", |editor| editor.name);
    col()
        .gap(14.0)
        .child(el().h(1.0).fill(t.border_light()))
        .child(
            row()
                .items_center()
                .gap(12.0)
                .child(label("Open files in", 13.0, 500.0, t.text).grow(1.0))
                .child(select("onboarding-editor", current, t, |s: &mut State| {
                    let editors = crate::editors::installed_editors();
                    if editors.is_empty() {
                        return;
                    }
                    let saved = s.rest.onboard_editor.clone().or_else(load_editor_pref);
                    let at = crate::editors::default_editor(&editors, saved.as_deref())
                        .and_then(|current| editors.iter().position(|e| e.id == current.id))
                        .unwrap_or(0);
                    let next = &editors[(at + 1) % editors.len()];
                    s.rest.onboard_editor = Some(next.id.to_owned());
                    if s.client.is_some() {
                        save_editor_pref(next.id);
                    }
                })),
        )
}

fn projects_scene(s: &State, t: Tokens) -> El {
    // Engine snapshot; idle (seeded/offline) paints the
    // seeded project rows exactly as before.
    let (active, status, scan_error, failure, hidden, found, rows, imports, job, import_error) = {
        let engine = engine();
        (
            engine.started || !engine.added.is_empty() || engine.job.is_some(),
            engine.status,
            engine.scan_error.clone(),
            engine.failure.clone(),
            engine.hidden,
            engine.sessions_found,
            engine
                .rows()
                .map(|row| (row.clone(), engine.selected.contains(&row.root)))
                .collect::<Vec<_>>(),
            engine.imports.clone(),
            engine.job.clone(),
            engine.import_error.clone(),
        )
    };
    let picked = if active {
        rows.iter().filter(|(_, on)| *on).count()
    } else {
        s.rest.onboard_projects.iter().filter(|flag| **flag).count()
    };
    let mut list = col().gap(6.0);
    if active {
        for (row, on) in &rows {
            let held = imports.iter().find(|held| held.root == row.root);
            let root = row.root.clone();
            list = list.child(project_row(
                format!("onboarding-scan-{root}"),
                &row.name,
                format!(
                    "{} · {}",
                    scan_row_line(row, s.rest.onboard_import_mode, held),
                    row.root
                ),
                if *on { Selected::Yes } else { Selected::No },
                t,
                move |_: &mut State| engine().toggle(&root),
            ));
        }
        if rows.is_empty() && status == ScanStatus::Done {
            list = list.child(label(
                "No past projects found. Scan again, or choose a folder to work in.",
                12.5,
                400.0,
                t.dim(0.55),
            ));
        }
    } else {
        for (i, project) in s.projects.iter().enumerate() {
            let on = s.rest.onboard_projects.get(i).copied().unwrap_or(false);
            list = list.child(project_row(
                format!("onboarding-project-{i}"),
                &project.name,
                format!("{} threads", project.threads.len()),
                if on { Selected::Yes } else { Selected::No },
                t,
                move |s: &mut State| {
                    if let Some(flag) = s.rest.onboard_projects.get_mut(i) {
                        *flag = !*flag;
                    }
                },
            ));
        }
    }
    let mut status_lines: Vec<String> = Vec::new();
    if active {
        match status {
            ScanStatus::Scanning => status_lines.push(if found > 0 {
                format!("Scanning your chat history… {found} chats found")
            } else {
                "Scanning your chat history…".to_owned()
            }),
            ScanStatus::Failed => {
                if let Some(error) = &scan_error {
                    status_lines.push(format!("{error} Or choose a folder to work in."));
                }
            }
            _ => {}
        }
        if let Some(failure) = &failure {
            status_lines.push(failure.clone());
        }
        if hidden > 0 {
            status_lines.push(format!(
                "{hidden} {} whose {} no longer {} hidden.",
                if hidden == 1 { "project" } else { "projects" },
                if hidden == 1 { "folder" } else { "folders" },
                if hidden == 1 {
                    "exists is"
                } else {
                    "exist are"
                },
            ));
        }
        if let Some((_, done)) = &job {
            let progress = {
                let engine = engine();
                engine.progress()
            };
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "percent of clamped progress"
            )]
            let percent = (progress * 100.0) as u32;
            status_lines.push(if *done {
                "Import finished.".to_owned()
            } else {
                format!("Importing… {percent}%")
            });
        }
        if let Some(error) = &import_error {
            status_lines.push(error.clone());
        }
    }
    let mut left = col()
        .grow(1.0)
        .gap(10.0)
        .child(
            row()
                .items_center()
                .gap(10.0)
                .child(label("Projects", 13.0, 600.0, t.text).grow(1.0))
                .child(
                    if active && status != ScanStatus::Scanning && job.is_none() {
                        ghost("projects-rescan", "Scan again", t, |s: &mut State| {
                            engine_rescan(s);
                        })
                    } else {
                        el().size(0.0, 0.0)
                    },
                )
                .child(
                    // v1 `chooseFolder` local arm: native
                    // folder panel, folder joins Suggested
                    // checked. Remote-machine browser arm
                    // still owed (needs the project dialog).
                    row()
                        .key("projects-choose-folder")
                        .role("button")
                        .label("Choose a folder")
                        .h(28.0)
                        .items_center()
                        .px(10.0)
                        .radius(7.0)
                        .hover(t.wash(0.05))
                        .on_press(|_: &mut State, tx: &mut rune::Tx| {
                            let options = rune::FileDialogOptions {
                                title: "Choose a folder".into(),
                                ..Default::default()
                            };
                            tx.open_folder(options, |_: &mut State, result, _| {
                                if let Ok(Some(path)) = result {
                                    engine().add_folder(&path.to_string_lossy());
                                }
                            });
                        })
                        .child(label("Choose a folder", 13.0, 400.0, t.dim(0.8))),
                )
                .child(ghost(
                    "projects-free-chat",
                    "Free chat",
                    t,
                    |s: &mut State| {
                        finish(s);
                    },
                )),
        )
        .child(
            row()
                .items_center()
                .gap(10.0)
                .child(label("Chats to bring in", 12.0, 600.0, t.dim(0.62)))
                .child(segmented(
                    "projects-mode",
                    &[
                        "All chats".to_owned(),
                        "Recent".to_owned(),
                        "Projects only".to_owned(),
                    ],
                    s.rest.onboard_import_mode,
                    t,
                    // v1 `setMode` is flow-local state and
                    // locks once an import starts.
                    |s: &mut State, i: usize| {
                        if !engine().locked() {
                            s.rest.onboard_import_mode = i;
                        }
                    },
                )),
        );
    for line in &status_lines {
        left = left.child(label(line, 12.0, 400.0, t.dim(0.62)).wrap());
    }
    let left = left.child(list.scroll(rune::ScrollSpec::default()).shrink().min_h(0.0));
    let mut permissions = col()
        .gap(10.0)
        .padding(16.0)
        .radius(14.0)
        .fill(card_bg(t))
        .border(1.0, t.wash(0.08))
        .child(label(
            "When an agent wants to change something",
            13.0,
            600.0,
            t.text,
        ));
    for (i, (_, name, desc)) in PERMISSION_MODES.iter().enumerate() {
        let on = s.rest.onboard_permission == i;
        permissions = permissions.child(
            row()
                .key(format!("onboarding-permission-{i}"))
                .role("button")
                .label((*name).to_owned())
                .a11y_selected(on)
                .items_center()
                .gap(12.0)
                .px(10.0)
                .py(6.0)
                .radius(10.0)
                .fill(if on { t.wash(0.05) } else { Color::TRANSPARENT })
                .hover(t.wash(0.04))
                .on_press(move |s: &mut State| {
                    s.rest.onboard_permission = i;
                    s.settings.default_permission = i;
                    write_setting(
                        s,
                        "default_permission_mode",
                        serde_json::Value::String(PERMISSION_WIRE[i].to_owned()),
                    );
                })
                .child(
                    col()
                        .grow(1.0)
                        .child(label(name, 13.0, 500.0, t.text))
                        .child(label(desc, 12.0, 400.0, t.dim(0.55)).wrap()),
                )
                .child(if on {
                    icon(&CHECK, 16.0).color(t.text)
                } else {
                    el().size(16.0, 16.0)
                }),
        );
    }
    let workflow = col()
        .gap(14.0)
        .padding(16.0)
        .radius(14.0)
        .fill(card_bg(t))
        .border(1.0, t.wash(0.08))
        .child(label("Coding workflow", 13.0, 600.0, t.text))
        .child(
            row()
                .items_center()
                .gap(12.0)
                .child(
                    col()
                        .grow(1.0)
                        .gap(2.0)
                        .child(label("Use a worktree for new threads", 13.0, 500.0, t.text))
                        .child(label(
                            "Each thread gets its own branch and folder.",
                            11.5,
                            400.0,
                            t.dim(0.62),
                        )),
                )
                .child(switch(
                    "onboarding-worktrees",
                    On::from(s.settings.worktrees_default),
                    t,
                    |s: &mut State| {
                        s.settings.worktrees_default = !s.settings.worktrees_default;
                        write_setting(
                            s,
                            "worktrees_default",
                            serde_json::Value::Bool(s.settings.worktrees_default),
                        );
                    },
                )),
        )
        .child(editor_row(s, t))
        .child(el().h(1.0).fill(t.border_light()))
        .child(
            row()
                .items_center()
                .gap(10.0)
                .child(label("Commit & PR style", 13.0, 500.0, t.text).grow(1.0))
                .child(segmented(
                    "onboarding-writing-style",
                    &[
                        "Repo".to_owned(),
                        "Conventional".to_owned(),
                        "Custom".to_owned(),
                    ],
                    s.rest.onboard_writing.min(2),
                    t,
                    |s: &mut State, i: usize| {
                        s.rest.onboard_writing = i;
                        write_setting(
                            s,
                            "source_control.writing_style",
                            serde_json::Value::String(
                                ["repository", "conventional", "custom"][i.min(2)].to_owned(),
                            ),
                        );
                    },
                )),
        );
    let primary = if job.is_some() {
        // v1 `ctaLabel`: importing reads Continue.
        "Continue".to_owned()
    } else if picked > 0 {
        format!(
            "Import {picked} {} & continue",
            if picked == 1 { "project" } else { "projects" }
        )
    } else {
        "Continue without importing".to_owned()
    };
    col()
        .grow(1.0)
        .child(step_bar(s, t, 2))
        .child(scene_header(
            "Bring in projects and set coding defaults",
            "Imports run quietly in the background while you finish setup. Change any default later in Settings.",
            t,
        ))
        .child(
            row()
                .grow(1.0)
                .gap(28.0)
                .px(36.0)
                .pb(16.0)
                .child(left)
                .child(col().w(460.0).gap(14.0).child(permissions).child(workflow)),
        )
        .child(step_footer(
            "Agents",
            1,
            if picked > 0 {
                format!("{picked} {}", if picked == 1 { "project" } else { "projects" })
            } else {
                "No projects selected".to_owned()
            },
            primary,
            "projects-primary",
            continue_projects,
            t,
        ))
}

#[expect(
    dead_code,
    reason = "update/network-intro banner host surfaces owed in rune; artwork ported"
)]
pub(crate) fn banner_frame(
    key: &str,
    t: Tokens,
    width: f32,
    height: f32,
    kind: BannerKind,
    elapsed: f32,
    phase: f32,
) -> El {
    el().key(key.to_owned())
        .size(width, height)
        .radius(16.0)
        .fill(gargantua::void_bg(t))
        .border(1.0, gargantua::rim_color(t))
        .child(gargantua_paint::banner_el(
            key, t, width, height, kind, elapsed, phase,
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn live_doc() -> State {
        let mut s = State::default();
        s.settings.apply_doc(serde_json::json!({
            "default_provider": "claude-code",
            "notifications": false,
            "source_control": { "writing_style": "repository", "sign_commits": true },
        }));
        s
    }

    #[test]
    fn write_setting_edits_held_doc_and_queues_one_update() {
        let mut s = live_doc();
        assert!(write_setting(
            &mut s,
            "notifications",
            serde_json::Value::Bool(true)
        ));
        assert!(write_setting(
            &mut s,
            "source_control.writing_style",
            serde_json::Value::String("conventional".to_owned())
        ));
        let doc = s.settings.doc.as_ref().expect("doc");
        assert_eq!(doc["notifications"], serde_json::json!(true));
        assert_eq!(
            doc.pointer("/source_control/writing_style"),
            Some(&serde_json::json!("conventional"))
        );
        // Nested sibling kept (v1 spread), one coalesced
        // whole-document write queued for the drain.
        assert_eq!(
            doc.pointer("/source_control/sign_commits"),
            Some(&serde_json::json!(true))
        );
        assert_eq!(s.settings.outbox, vec![Out::SettingsDoc]);
        assert_eq!(
            s.settings.patches,
            vec![
                "notifications=true".to_owned(),
                "source_control.writing_style=conventional".to_owned()
            ]
        );
        // Base stays the document as received until drain.
        assert_eq!(
            s.settings.base_doc.as_ref().expect("base")["notifications"],
            serde_json::json!(false)
        );
    }

    #[test]
    fn write_setting_without_doc_records_only() {
        let mut s = State::default();
        assert!(!write_setting(
            &mut s,
            "auto_update_harnesses",
            serde_json::Value::Bool(true)
        ));
        assert!(s.settings.outbox.is_empty());
        assert_eq!(s.settings.patches, vec!["auto_update_harnesses=true"]);
    }

    #[test]
    fn continue_agents_writes_default_provider() {
        let mut s = live_doc();
        s.rest.onboard = Some(1);
        s.rest.onboard_agent = 0;
        continue_agents(&mut s);
        assert_eq!(s.rest.onboard, Some(2));
        assert_eq!(s.agent, 0);
        assert_eq!(s.settings.default_provider, 0);
        assert_eq!(
            s.settings.doc.as_ref().expect("doc")["default_provider"],
            serde_json::json!(AGENT_KINDS[0])
        );
        assert_eq!(s.settings.outbox, vec![Out::SettingsDoc]);
    }

    #[test]
    fn import_params_carry_checked_roots_and_mode_limit() {
        let mut s = State::default();
        s.projects[0].path = "/work/alpha".to_owned();
        s.projects[0].id = "p1".to_owned();
        s.projects[1].path = "/work/beta".to_owned();
        s.rest.onboard_projects = vec![true, true, true];
        // Third seed row has no folder: never a root.
        s.rest.onboard_import_mode = 1;
        assert_eq!(
            import_params(&s),
            serde_json::json!({
                "roots": [
                    { "root": "/work/alpha", "project_id": "p1", "limit": 50 },
                    { "root": "/work/beta", "limit": 50 },
                ],
                "scan_id": null,
            })
        );
        s.rest.onboard_import_mode = 0;
        assert_eq!(
            import_params(&s)["roots"][0]["limit"],
            serde_json::Value::Null
        );
        s.rest.onboard_import_mode = 2;
        assert_eq!(import_params(&s)["roots"][0]["limit"], serde_json::json!(0));
        s.rest.onboard_projects = vec![false, false, false];
        assert_eq!(import_params(&s)["roots"], serde_json::json!([]));
    }

    #[test]
    fn continue_projects_records_exact_import_params() {
        let mut s = State::default();
        s.rest.onboard = Some(2);
        s.rest.onboard_permission = 2;
        s.projects[0].path = "/work/alpha".to_owned();
        s.rest.onboard_projects = vec![true, false, false];
        continue_projects(&mut s);
        assert_eq!(s.rest.onboard, Some(3));
        assert_eq!(s.permission, 2);
        assert_eq!(s.rest.intents.len(), 1);
        assert!(s.rest.intents[0].starts_with("sessions.import_all {"));
        assert!(s.rest.intents[0].contains(r#""root":"/work/alpha""#));
    }

    #[test]
    fn startup_gate_rules_match_v1_model() {
        // Brand-new: connected, empty, never finished.
        assert!(should_onboard(true, 0, 0, false, false, false));
        // Any data, a restored thread, or the mark: no.
        assert!(!should_onboard(true, 1, 0, false, false, false));
        assert!(!should_onboard(true, 0, 1, false, false, false));
        assert!(!should_onboard(true, 0, 0, true, false, false));
        assert!(!should_onboard(true, 0, 0, false, true, false));
        // Not connected never opens, even forced.
        assert!(!should_onboard(false, 0, 0, false, false, true));
        // Forced opens on an existing data directory.
        assert!(should_onboard(true, 3, 9, true, true, true));
        assert!(is_returning_user(1, 0, false));
        assert!(is_returning_user(0, 2, false));
        assert!(!is_returning_user(0, 0, false));
        assert!(!is_returning_user(1, 1, true));
        assert_eq!(start_scene(Some("prefs")), 3);
        assert_eq!(start_scene(Some("connect")), 4);
        assert_eq!(start_scene(None), 0);
    }

    #[test]
    fn completed_mark_round_trips_and_keeps_siblings() {
        let dir = std::env::temp_dir().join(format!("koko-onb-r25-{}", std::process::id()));
        let path = dir.join("onboarding.json");
        assert!(!load_completed_from(&path));
        std::fs::create_dir_all(&dir).expect("dir");
        std::fs::write(&path, r#"{"other": 1}"#).expect("seed");
        save_completed_to(&path).expect("save");
        assert!(load_completed_from(&path));
        let doc: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).expect("read")).expect("json");
        assert_eq!(doc["other"], serde_json::json!(1));
        assert_eq!(doc[COMPLETED_KEY], serde_json::json!(true));
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    fn scan_json(state: &str) -> serde_json::Value {
        serde_json::json!({
            "scan_id": "scan1",
            "state": state,
            "sessions_found": 323,
            "providers": [
                { "provider": "claude-code", "instance": "default", "state": "done", "sessions": 300 },
                { "provider": "codex", "instance": "default", "state": "failed", "sessions": 0, "error": "boom" },
                { "provider": "cursor", "instance": "default", "state": "unavailable", "sessions": 0 },
            ],
            "projects": [
                { "root": "/work/alpha", "name": "alpha", "project_id": "p1",
                  "session_count": 323, "imported_count": 3, "recent_count": 9,
                  "last_activity": "2026-12-24T00:00:00Z", "folder_missing": false,
                  "suggested": true },
                { "root": "/work/beta", "name": "beta",
                  "session_count": 4, "imported_count": 0, "recent_count": 0,
                  "last_activity": "2026-11-01T00:00:00Z", "folder_missing": false,
                  "suggested": false },
                { "root": "/gone", "name": "gone",
                  "session_count": 7, "imported_count": 0, "recent_count": 0,
                  "last_activity": "2026-12-20T00:00:00Z", "folder_missing": true,
                  "suggested": true },
            ],
        })
    }

    #[test]
    fn scan_folds_rows_prechecks_suggested_and_names_failure() {
        let mut engine = Engine::default();
        engine.apply_scan(&scan_json("running"));
        assert_eq!(engine.status, ScanStatus::Scanning);
        assert_eq!(engine.suggested.len(), 1);
        assert_eq!(engine.others.len(), 1);
        assert_eq!(engine.hidden, 1);
        assert!(engine.selected.contains("/work/alpha"));
        assert!(!engine.selected.contains("/work/beta"));
        assert_eq!(
            engine.failure.as_deref(),
            Some("Codex history couldn’t be read.")
        );
        // A stale scan id never replaces the live one.
        let mut stale = scan_json("done");
        stale["scan_id"] = serde_json::json!("other");
        engine.apply_scan(&stale);
        assert_eq!(engine.status, ScanStatus::Scanning);
        engine.apply_scan(&scan_json("done"));
        assert_eq!(engine.status, ScanStatus::Done);
        // Unchecking sticks across re-scans (seen set).
        engine.toggle("/work/alpha");
        engine.apply_scan(&scan_json("done"));
        assert!(!engine.selected.contains("/work/alpha"));
    }

    #[test]
    fn added_folder_leads_suggested_and_plans_limit_zero() {
        let mut engine = Engine::default();
        engine.apply_scan(&scan_json("done"));
        engine.add_folder("/work/fresh/");
        assert_eq!(engine.suggested[0].root, "/work/fresh");
        assert!(engine.selected.contains("/work/fresh"));
        let plan = engine.plan(1);
        // Newest first: alpha (activity) before the added
        // folder (no activity); added always limit 0.
        let fresh = plan
            .iter()
            .find(|(row, ..)| row.root == "/work/fresh")
            .expect("fresh planned");
        assert_eq!(fresh.1, Some(0));
        let alpha = plan
            .iter()
            .find(|(row, ..)| row.root == "/work/alpha")
            .expect("alpha planned");
        assert_eq!(alpha.1, Some(50));
        assert_eq!(alpha.2, 50);
        assert_eq!(engine.plan(0)[0].1, None);
        assert_eq!(engine.plan(2)[0].1, Some(0));
    }

    #[test]
    fn import_job_folds_progress_and_never_reopens() {
        let mut engine = Engine::default();
        engine.apply_scan(&scan_json("done"));
        engine.imports = vec![RootImport {
            root: "/work/alpha".to_owned(),
            state: "queued".to_owned(),
            total: 0,
            done: 0,
            imported: 0,
            already_imported: 0,
            skipped_count: 0,
            error: None,
            expected: 50,
        }];
        engine.job = Some((None, false));
        engine.apply_job(&serde_json::json!({
            "job_id": "job1", "state": "running",
            "projects": [{ "root": "/work/alpha", "state": "running",
                           "total": 50, "done": 25, "imported": 20,
                           "already_imported": 4, "skipped_count": 1 }],
        }));
        assert_eq!(engine.job, Some((Some("job1".to_owned()), false)));
        assert!((engine.progress() - 0.5).abs() < f32::EPSILON);
        assert_eq!(
            scan_row_line(&engine.suggested[0], 1, Some(&engine.imports[0])),
            "Importing 25 of 50"
        );
        engine.apply_job(&serde_json::json!({
            "job_id": "job1", "state": "done",
            "projects": [{ "root": "/work/alpha", "state": "done",
                           "total": 50, "done": 50, "imported": 45,
                           "already_imported": 4, "skipped_count": 1 }],
        }));
        assert_eq!(engine.job, Some((Some("job1".to_owned()), true)));
        assert_eq!(
            scan_row_line(&engine.suggested[0], 1, Some(&engine.imports[0])),
            "45 imported · 4 already imported · 1 skipped"
        );
        // A late running reply cannot reopen it (v1).
        engine.apply_job(&serde_json::json!({
            "job_id": "job1", "state": "running", "projects": [],
        }));
        assert_eq!(engine.job, Some((Some("job1".to_owned()), true)));
    }

    #[test]
    fn finish_without_client_writes_nothing_and_lands() {
        let mut s = State::default();
        s.rest.onboard = Some(4);
        finish(&mut s);
        assert_eq!(s.rest.onboard, None);
        assert!(s.new_chat);
        assert!(s.rest.intents.is_empty());
    }
}
