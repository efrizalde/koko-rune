//! Orbital Capture agents scene (v1 OrbitalCapture.tsx + AgentsScene.tsx at 6b5042c).

use rune::{Color, El, Icon, col, el, icon, row};

use crate::gargantua;
use crate::onboarding::{
    INFO_SQ, PACKAGE, SERVER, STEP_BAR_H, STEP_FOOTER_H, Selected, WIN_H, WIN_W, brand,
    continue_agents, step_bar, step_footer, write_setting,
};
use crate::settings::{Call, On};
use crate::{AGENT_KINDS, AGENTS, CHECK, PLUS, State, Tokens, agent_mark_sized, font, hue, label};

// ── Agents: Orbital Capture ──────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ring {
    Inner,
    Outer,
}

#[derive(Debug, Clone, Copy)]
struct Placement {
    agent: usize,
    ring: Ring,
    x: f32,
    y: f32,
    is_default: bool,
}

struct Geo {
    cx: f32,
    cy: f32,
    inner_rx: f32,
    inner_ry: f32,
    outer_rx: f32,
    outer_ry: f32,
}

fn orbital_geo(width: f32, height: f32) -> Geo {
    let w = width.max(460.0);
    let h = height.max(420.0);
    Geo {
        cx: (w / 2.0).round(),
        cy: (h * 0.49).round(),
        inner_rx: (w * 0.21).round().min(248.0),
        inner_ry: (h * 0.28).round().min(182.0),
        outer_rx: (w * 0.34).round().min(410.0),
        outer_ry: (h * 0.39).round().min(258.0),
    }
}

const OUTER_ANGLES: [f32; 7] = [-148.0, -32.0, 172.0, 8.0, 138.0, 42.0, -90.0];

fn inner_angles(count: usize) -> &'static [f32] {
    match count {
        1 => &[-90.0],
        2 => &[-90.0, 90.0],
        3 => &[-90.0, 145.0, 35.0],
        4 => &[-90.0, 152.0, 28.0, 90.0],
        5 => &[-90.0, -150.0, -30.0, 140.0, 40.0],
        6 => &[-90.0, -148.0, -32.0, 150.0, 30.0, 90.0],
        _ => &[-90.0, -142.0, -38.0, 176.0, 4.0, 132.0, 48.0],
    }
}

/// Ready agents on the inner ring, default crowned at
/// 12 o'clock; the rest drift outer (v1 placements).
fn placements(ready: &[bool], default: usize, geo: &Geo) -> Vec<Placement> {
    let mut ordered: Vec<usize> = (0..ready.len())
        .filter(|i| ready[*i] && *i == default)
        .chain((0..ready.len()).filter(|i| ready[*i] && *i != default))
        .collect();
    // Inner ring holds seven; further ready agents drift
    // outer rather than stacking on the crown.
    let overflow: Vec<usize> = ordered.drain(7.min(ordered.len())..).collect();
    let angles = inner_angles(ordered.len());
    let mut out: Vec<Placement> = ordered
        .drain(..)
        .enumerate()
        .map(|(i, agent)| {
            let angle = angles.get(i).copied().unwrap_or(-90.0).to_radians();
            Placement {
                agent,
                ring: Ring::Inner,
                x: (geo.cx + angle.cos() * geo.inner_rx).round(),
                y: (geo.cy + angle.sin() * geo.inner_ry).round(),
                is_default: agent == default,
            }
        })
        .collect();
    for (outer_idx, agent) in overflow
        .into_iter()
        .chain(
            ready
                .iter()
                .enumerate()
                .filter(|(_, r)| !**r)
                .map(|(i, _)| i),
        )
        .enumerate()
    {
        let angle = OUTER_ANGLES
            .get(outer_idx)
            .copied()
            .unwrap_or(0.0)
            .to_radians();
        out.push(Placement {
            agent,
            ring: Ring::Outer,
            x: (geo.cx + angle.cos() * geo.outer_rx).round(),
            y: (geo.cy + angle.sin() * geo.outer_ry).round(),
            is_default: false,
        });
    }
    out
}

/// Tile state (v1 `AgentState`, model.ts `deriveAgent` +
/// agentsStore `agentFor` minus Cursor SDK/waiting/
/// installing overrides, which need their probes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AgentState {
    Checking,
    Ready,
    Signin,
    Unknown,
    Models,
    Missing,
    Update,
    Disabled,
}

impl AgentState {
    /// Tile words (v1 `STATE_WORD`).
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Checking => "Checking\u{2026}",
            Self::Ready => "Ready",
            Self::Signin => "Sign in",
            Self::Unknown => "Check sign-in",
            Self::Models => "No models",
            Self::Missing => "Not installed",
            Self::Update => "Needs an update",
            Self::Disabled => "Disabled",
        }
    }
}

/// Harnesses with an account (v1 `SIGN_IN_KINDS`);
/// omp/OpenCode/pi use provider keys instead.
fn has_sign_in(kind: &str) -> bool {
    matches!(
        kind,
        "claude-code" | "codex" | "cursor" | "antigravity" | "grok-build" | "muse"
    )
}

/// v1 `deriveAgent`: unavailable with a binary is an
/// update, without one missing; no-account harnesses
/// are ready only with a real model listed (omp's
/// on-device Apple model says nothing); account
/// harnesses follow their account probe.
fn derive_agent(
    kind: &str,
    row: Option<&crate::daemon::ProviderRow>,
    account_statuses: &[&str],
    disabled: On,
) -> AgentState {
    if disabled == On::Yes {
        return AgentState::Disabled;
    }
    let Some(row) = row else {
        return AgentState::Checking;
    };
    if !row.available {
        return if row.binary_path.is_some() {
            AgentState::Update
        } else {
            AgentState::Missing
        };
    }
    if !has_sign_in(kind) {
        let lists = row
            .models
            .iter()
            .any(|m| m.provider.as_deref() != Some("apple"));
        return if lists {
            AgentState::Ready
        } else {
            AgentState::Models
        };
    }
    if account_statuses.contains(&"signed_in") {
        AgentState::Ready
    } else if account_statuses
        .iter()
        .any(|st| matches!(*st, "needs_sign_in" | "signed_out"))
    {
        AgentState::Signin
    } else {
        AgentState::Unknown
    }
}

/// Detected state per rail agent; seeded (no catalog
/// yet) every agent paints ready, as the seeded scene
/// has no daemon to probe. Live, accounts come from
/// the limits summaries already held; an unprobed
/// account harness reads Check sign-in, never Ready.
pub(crate) fn agent_states(s: &State) -> Vec<AgentState> {
    if s.catalog.is_empty() {
        return vec![AgentState::Ready; AGENTS.len()];
    }
    let summaries: &[crate::features::LimitAccount] = s
        .features
        .limits
        .as_ref()
        .map_or(&[][..], |limits| &limits.summaries[..]);
    AGENT_KINDS
        .iter()
        .map(|kind| {
            let row = s.catalog.iter().find(|row| row.kind == *kind);
            let statuses: Vec<&str> = summaries
                .iter()
                .filter(|a| a.kind == *kind)
                .map(|a| a.status.as_str())
                .collect();
            let disabled = s
                .settings
                .disabled_providers
                .as_ref()
                .is_some_and(|list| list.iter().any(|k| k == kind));
            derive_agent(kind, row, &statuses, On::from(disabled))
        })
        .collect()
}

/// Agent readiness from the detected states.
pub(crate) fn agent_ready(s: &State) -> Vec<bool> {
    agent_states(s)
        .iter()
        .map(|state| *state == AgentState::Ready)
        .collect()
}

/// v1 `AGENT_ORDER` (onboarding/model.ts, 7d6028d):
/// ranks the default agent; muse sits after grok-build.
/// Cursor is not a v1 tile but keeps its rail slot
/// here, ranked after every v1 kind.
const AGENT_ORDER: [&str; 9] = [
    "claude-code",
    "codex",
    "opencode",
    "grok-build",
    "muse",
    "omp",
    "pi",
    "antigravity",
    "cursor",
];

/// Default agent (v1 `pickDefault`): the user's pick
/// while it is ready, else the first ready agent in
/// `AGENT_ORDER`, by kind so a muse rail slot ranks
/// correctly the day the tile lands.
fn pick_default(kinds: &[&str], ready: &[bool], pick: usize) -> usize {
    if ready.get(pick).copied().unwrap_or(false) {
        return pick;
    }
    AGENT_ORDER
        .iter()
        .filter_map(|kind| kinds.iter().position(|held| held == kind))
        .find(|i| ready.get(*i).copied().unwrap_or(false))
        .unwrap_or(pick)
}

pub(crate) fn effective_default(s: &State) -> usize {
    let pick = s.rest.onboard_agent.min(AGENTS.len() - 1);
    pick_default(&AGENT_KINDS, &agent_ready(s), pick)
}

/// Clean version line (v1 `cleanVersion`): the semver
/// inside whatever the CLI printed, else the string
/// minus a trailing `(Name)`.
fn clean_version(version: Option<&str>, name: &str) -> Option<String> {
    let version = version?;
    let bytes = version.as_bytes();
    for start in 0..bytes.len() {
        if !bytes[start].is_ascii_digit() {
            continue;
        }
        let mut end = start;
        let mut dots = 0;
        while end < bytes.len() && (bytes[end].is_ascii_digit() || bytes[end] == b'.') {
            if bytes[end] == b'.' {
                dots += 1;
            }
            end += 1;
        }
        if dots >= 1 {
            let mut tail = end;
            while tail < bytes.len()
                && (bytes[tail].is_ascii_alphanumeric()
                    || matches!(bytes[tail], b'-' | b'+' | b'.'))
            {
                tail += 1;
            }
            let core = version[start..end].trim_end_matches('.');
            if core.contains('.') {
                return Some(format!("v{core}{}", &version[end..tail]));
            }
        }
    }
    let stripped = version
        .trim()
        .strip_suffix(&format!("({name})"))
        .map_or(version.trim(), str::trim_end);
    (!stripped.is_empty()).then(|| stripped.to_owned())
}

pub(crate) fn agents_scene(s: &State, t: Tokens) -> El {
    let stage_h = WIN_H - STEP_BAR_H - STEP_FOOTER_H;
    let geo = orbital_geo(WIN_W, stage_h);
    let ready = agent_ready(s);
    let ready_count = ready.iter().filter(|r| **r).count();
    let default = effective_default(s);
    let placed = placements(&ready, default, &geo);
    let selected = s.rest.onboard_card.unwrap_or(default);
    let hud_bg = if t.dark {
        hue(0x0014_1417).alpha(0.95)
    } else {
        Color::WHITE.alpha(0.96)
    };
    let mut stage = el()
        .key("onboarding-orbital-stage")
        .size(WIN_W, stage_h)
        .child(
            col()
                .gap(3.0)
                .absolute(28.0, 20.0)
                .child(label("Capture your agents", 19.0, 600.0, t.text))
                .child(label(
                    &format!("{ready_count} in orbit · {} default", AGENTS[default]),
                    12.0,
                    400.0,
                    t.dim(0.45),
                )),
        )
        .child(
            row()
                .items_center()
                .gap(14.0)
                .absolute(28.0, stage_h - 20.0 - 15.0)
                .child(
                    row()
                        .items_center()
                        .gap(6.0)
                        .child(el().size(6.0, 6.0).radius(3.0).fill(brand(t)))
                        .child(label("Active", 11.0, 400.0, t.dim(0.45))),
                )
                .child(
                    row()
                        .items_center()
                        .gap(6.0)
                        .child(el().size(6.0, 6.0).radius(3.0).border(1.0, t.dim(0.45)))
                        .child(label("Outer", 11.0, 400.0, t.dim(0.45))),
                ),
        );
    // Tethers from inner capsules into the core.
    for p in placed.iter().filter(|p| p.ring == Ring::Inner) {
        let glyphs =
            gargantua::tether_glyphs(s.rest.onboard_tick, if p.is_default { 3 } else { 4 });
        for (i, ch) in glyphs.iter().enumerate() {
            #[expect(clippy::cast_precision_loss, reason = "tether glyph count is 3 or 4")]
            let frac = i as f32 / (glyphs.len() - 1) as f32;
            let x = p.x + (geo.cx - p.x) * (0.25 + 0.5 * frac) - 4.0;
            let y = p.y + (geo.cy - p.y) * (0.25 + 0.5 * frac) - 7.0;
            stage = stage.child(
                label(
                    &ch.to_string(),
                    11.0,
                    600.0,
                    if p.is_default {
                        brand(t)
                    } else if t.dark {
                        hue(0x0040_C977)
                    } else {
                        hue(0x0000_8A38)
                    },
                )
                .font(font(11.0, 600.0).mono().lh(13.0))
                .opacity(0.45 + 0.5 * frac)
                .absolute(x, y),
            );
        }
    }
    for p in &placed {
        stage = stage.child(capsule(
            s,
            t,
            *p,
            if selected == p.agent {
                Selected::Yes
            } else {
                Selected::No
            },
        ));
    }
    if !s.rest.onboard_card_dismissed
        && let Some(p) = placed.iter().find(|p| p.agent == selected)
    {
        let (x, y) = card_position(*p, &geo);
        stage = stage.child(agent_card(s, t, selected, hud_bg).absolute(x, y));
    }
    stage = stage
        .child(tools_strip(s, t, hud_bg).absolute(WIN_W - 24.0 - 148.0, stage_h - 18.0 - 32.0));
    let primary = if ready_count == 0 {
        "Continue".to_owned()
    } else if ready_count == 1 {
        "Continue with 1 agent".to_owned()
    } else {
        format!("Continue with {ready_count} agents")
    };
    col()
        .grow(1.0)
        .child(step_bar(s, t, 1))
        .child(stage)
        .child(step_footer(
            "Welcome",
            0,
            format!("{ready_count} in orbit · Default: {}", AGENTS[default]),
            primary,
            "agents-continue",
            continue_agents,
            t,
        ))
}

fn capsule(s: &State, t: Tokens, p: Placement, selected: Selected) -> El {
    let selected = selected == Selected::Yes;
    let size = if p.is_default {
        64.0
    } else if p.ring == Ring::Inner {
        58.0
    } else {
        52.0
    };
    let ring_color = if p.is_default {
        brand(t)
    } else if p.ring == Ring::Inner {
        if t.dark {
            hue(0x0040_C977)
        } else {
            hue(0x0000_8A38)
        }
    } else if t.dark {
        hue(0x002F_2F36)
    } else {
        hue(0x00CF_CFC7)
    };
    let bg = if p.is_default {
        if t.dark {
            hue(0x0020_2717)
        } else {
            hue(0x00EC_F3DD)
        }
    } else if p.ring == Ring::Inner {
        if t.dark {
            hue(0x001A_221D)
        } else {
            Color::WHITE
        }
    } else if t.dark {
        hue(0x0016_1619)
    } else {
        hue(0x00F7_F6F2)
    };
    let agent = p.agent;
    let word = agent_states(s)
        .get(agent)
        .copied()
        .unwrap_or(AgentState::Checking)
        .word();
    let mut capsule = col()
        .w(132.0)
        .items_center()
        .absolute(p.x - 66.0, p.y - size / 2.0);
    if p.is_default {
        capsule = capsule.child(
            el().h(18.0)
                .px(8.0)
                .center()
                .radius(9.0)
                .fill(brand(t))
                .child(label(
                    "DEFAULT",
                    9.5,
                    700.0,
                    if t.dark {
                        hue(0x0014_1414)
                    } else {
                        Color::WHITE
                    },
                ))
                .absolute(66.0 - 34.0, -23.0),
        );
    }
    capsule
        .child(
            el().key(format!("agent-{}", AGENT_KINDS[agent]))
                .role("button")
                .label(format!("{}, {word}", AGENTS[agent]))
                .a11y_selected(selected)
                .size(size, size)
                .radius((size * 0.34).round())
                .center()
                .fill(bg)
                .border(
                    if selected || p.is_default { 1.5 } else { 1.0 },
                    if selected {
                        if t.dark {
                            hue(0x00D8_F795)
                        } else {
                            hue(0x0001_69CC)
                        }
                    } else {
                        ring_color
                    },
                )
                .hover(t.wash(0.04))
                .on_press(move |s: &mut State| {
                    if s.rest.onboard_card == Some(agent) && !s.rest.onboard_card_dismissed {
                        s.rest.onboard_card_dismissed = true;
                    } else {
                        s.rest.onboard_card = Some(agent);
                        s.rest.onboard_card_dismissed = false;
                    }
                })
                .child(agent_mark_sized(
                    agent,
                    t,
                    if size >= 60.0 { 28.0 } else { 24.0 },
                )),
        )
        .child(el().h(7.0))
        .child(label(
            AGENTS[agent],
            if size >= 58.0 { 12.5 } else { 11.5 },
            600.0,
            t.text,
        ))
        .child(
            row()
                .items_center()
                .gap(5.0)
                .pt(2.0)
                .child(el().size(5.0, 5.0).radius(2.5).fill(ring_color))
                .child(label(word, 11.0, 500.0, ring_color)),
        )
        .child(el().size(0.0, 0.0).key(format!("onboarding-agent-{agent}")))
        .child({
            let _ = s;
            el().size(0.0, 0.0)
        })
}

fn card_position(p: Placement, geo: &Geo) -> (f32, f32) {
    let cap_half = if p.is_default {
        36.0
    } else if p.ring == Ring::Inner {
        33.0
    } else {
        30.0
    };
    let (card_w, card_h, gap) = (258.0, 152.0, 12.0);
    let mut x = if p.x < geo.cx - 40.0 {
        p.x - cap_half - gap - card_w
    } else {
        p.x + cap_half + gap
    };
    if x < 20.0 {
        x = p.x + cap_half + gap;
    }
    if x + card_w > WIN_W - 20.0 {
        x = p.x - cap_half - gap - card_w;
    }
    x = x.clamp(16.0, (WIN_W - card_w - 16.0).max(16.0));
    let y_offset = if p.is_default { 56.0 } else { 32.0 };
    let stage_h = WIN_H - STEP_BAR_H - STEP_FOOTER_H;
    let y = (p.y - y_offset).clamp(20.0, (stage_h - card_h - 64.0).max(20.0));
    (x.round(), y.round())
}

fn agent_card(s: &State, t: Tokens, agent: usize, hud_bg: Color) -> El {
    let is_default = effective_default(s) == agent;
    let state = agent_states(s)
        .get(agent)
        .copied()
        .unwrap_or(AgentState::Checking);
    let ready = state == AgentState::Ready;
    let word = state.word();
    // v1 `statusPillTone`: default brand, ready green,
    // sign-in-ish blue, the rest dim.
    let pill_ink = if is_default && ready {
        brand(t)
    } else if ready {
        if t.dark {
            hue(0x0040_C977)
        } else {
            hue(0x0000_8A38)
        }
    } else if matches!(
        state,
        AgentState::Signin | AgentState::Unknown | AgentState::Models
    ) {
        if t.dark {
            hue(0x007E_B4FF)
        } else {
            hue(0x0001_69CC)
        }
    } else {
        t.dim(0.55)
    };
    let kind = AGENT_KINDS[agent];
    let provider_row = s.catalog.iter().find(|row| row.kind == kind);
    let version = clean_version(
        provider_row.and_then(|row| row.version.as_deref()),
        AGENTS[agent],
    );
    // v1 card status note under the header.
    let note: Option<String> = match state {
        AgentState::Update => Some(
            provider_row
                .and_then(|row| row.unavailable_reason.clone())
                .map(|reason| reason.split_whitespace().collect::<Vec<_>>().join(" "))
                .filter(|reason| !reason.is_empty())
                .unwrap_or_else(|| "Update available for this CLI.".to_owned()),
        ),
        AgentState::Missing => Some(
            if kind == "cursor" {
                "Cursor SDK is not installed yet."
            } else {
                "CLI not installed on this machine."
            }
            .to_owned(),
        ),
        AgentState::Signin => Some("Sign in to bring into active orbit.".to_owned()),
        AgentState::Unknown => Some("CLI found. Verify sign-in or mark ready.".to_owned()),
        AgentState::Models => Some("Configure a provider inside this agent.".to_owned()),
        _ => None,
    };
    let accounts: Vec<&crate::features::LimitAccount> = s
        .features
        .limits
        .as_ref()
        .map_or(&[][..], |limits| &limits.summaries[..])
        .iter()
        .filter(|a| a.kind == kind)
        .collect();
    let primary = accounts
        .iter()
        .find(|a| a.status == "signed_in")
        .or_else(|| accounts.first());
    let can_multi = has_sign_in(kind) && kind != "cursor" && kind != "antigravity";
    let show_account = !accounts.is_empty() || (can_multi && state != AgentState::Missing);
    let mut card = col()
        .key("onboarding-agent-hud")
        .w(258.0)
        .radius(12.0)
        .fill(hud_bg)
        .border(1.0, t.wash(0.10))
        .padding(12.0)
        .gap(10.0)
        .child(
            row()
                .items_center()
                .gap(9.0)
                .child(
                    el().size(32.0, 32.0)
                        .radius(8.0)
                        .center()
                        .fill(t.wash(0.04))
                        .border(1.0, t.border_light())
                        .child(agent_mark_sized(agent, t, 18.0)),
                )
                .child({
                    let mut head =
                        col()
                            .grow(1.0)
                            .gap(1.0)
                            .child(label(AGENTS[agent], 13.5, 600.0, t.text));
                    if let Some(version) = &version {
                        head = head.child(label(version, 11.0, 400.0, t.dim(0.45)).truncate());
                    }
                    head
                })
                .child(
                    row()
                        .h(22.0)
                        .items_center()
                        .gap(5.0)
                        .pl(7.0)
                        .pr(8.0)
                        .radius(11.0)
                        .fill(pill_ink.alpha(0.10))
                        .child(el().size(5.0, 5.0).radius(2.5).fill(pill_ink))
                        .child(label(word, 10.5, 600.0, pill_ink)),
                ),
        );
    if show_account {
        let who = primary
            .and_then(|a| a.email.clone().filter(|e| !e.is_empty()))
            .or_else(|| {
                primary
                    .map(|a| a.name.clone())
                    .filter(|name| !name.is_empty())
            })
            .unwrap_or_else(|| "No account connected".to_owned());
        let extra = if accounts.len() > 1 {
            format!("+{}", accounts.len() - 1)
        } else {
            String::new()
        };
        card = card.child(
            row()
                .items_center()
                .gap(7.0)
                .child(label(&who, 12.0, 400.0, t.text).truncate().grow(1.0))
                .child(label(&extra, 10.5, 600.0, t.dim(0.62))),
        );
    }
    if let Some(note) = &note {
        card = card.child(label(note, 11.5, 400.0, t.dim(0.62)).wrap());
    }
    if ready && is_default {
        card = card.child(
            row()
                .key("agent-default-pinned")
                .items_center()
                .gap(7.0)
                .child(icon(&CHECK, 13.0).color(brand(t)))
                .child(label("Default for new chats", 12.0, 500.0, brand(t)).grow(1.0))
                .child(label("Inner orbit", 11.0, 400.0, t.dim(0.45))),
        );
    } else if ready {
        card = card.child(
            row()
                .key("agent-make-default")
                .role("button")
                .label("Set as default")
                .h(26.0)
                .items_center()
                .gap(7.0)
                .px(6.0)
                .radius(6.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| s.rest.onboard_agent = agent)
                .child(label("Set as default", 12.0, 400.0, t.text).grow(1.0))
                .child(
                    el().h(18.0)
                        .px(5.0)
                        .center()
                        .radius(4.0)
                        .border(1.0, t.border_light())
                        .child(label("D", 10.0, 600.0, t.dim(0.45))),
                ),
        );
    }
    card.child(
        row()
            .items_center()
            .gap(6.0)
            .pt(8.0)
            .border(1.0, t.border_light())
            .child(
                label(
                    match state {
                        AgentState::Ready => "Enabled",
                        AgentState::Disabled => "Disabled",
                        AgentState::Checking => "Checking\u{2026}",
                        _ => word,
                    },
                    11.5,
                    500.0,
                    if ready { brand(t) } else { t.dim(0.62) },
                )
                .grow(1.0),
            )
            .child(
                row()
                    .key("agent-recheck")
                    .role("button")
                    .label("Recheck agent")
                    .h(24.0)
                    .items_center()
                    .px(7.0)
                    .radius(6.0)
                    .hover(t.wash(0.05))
                    .on_press(|s: &mut State| {
                        s.pending_catalog_refresh = true;
                    })
                    .child(label("Recheck", 11.5, 500.0, t.dim(0.62))),
            ),
    )
}

fn tools_strip(s: &State, t: Tokens, hud_bg: Color) -> El {
    let auto = s.settings.auto_update_harnesses;
    let tell = s.settings.tell_agents_about_koko;
    let tool = |key: &str, glyph_: &'static Icon, name: &str, on: bool, press: fn(&mut State)| {
        el().key(key.to_owned())
            .role("button")
            .label(name.to_owned())
            .a11y_selected(on)
            .size(24.0, 24.0)
            .radius(6.0)
            .center()
            .fill(if on { t.wash(0.09) } else { Color::TRANSPARENT })
            .hover(t.wash(0.05))
            .on_press(move |s: &mut State| press(s))
            .child(icon(glyph_, 13.0).color(if on { t.text } else { t.dim(0.62) }))
    };
    row()
        .key("onboarding-tools-strip")
        .h(32.0)
        .items_center()
        .gap(2.0)
        .px(6.0)
        .radius(10.0)
        .fill(hud_bg)
        .border(1.0, t.wash(0.10))
        .child(
            row()
                .key("onboarding-mcp-menu")
                .role("button")
                .label("MCP gateway servers")
                .h(24.0)
                .items_center()
                .gap(5.0)
                .px(7.0)
                .radius(6.0)
                .hover(t.wash(0.05))
                .on_press(|s: &mut State| {
                    // v1 AgentsScene asks the gateway what
                    // it found; the settings seam already
                    // drains `mcp_gateway.found {}` and
                    // settles it into the Tools pane.
                    s.settings.queue_call(Call::ToolsFound);
                })
                .child(icon(&SERVER, 13.0).color(t.dim(0.62)))
                .child(label("0", 11.5, 500.0, t.dim(0.62))),
        )
        .child(el().size(1.0, 14.0).mx(3.0).fill(t.border_light()))
        .child(tool(
            "onboarding-auto-update-harnesses",
            &PACKAGE,
            "Auto-update agent CLIs",
            auto,
            |s: &mut State| {
                s.settings.auto_update_harnesses = !s.settings.auto_update_harnesses;
                write_setting(s, "auto_update_harnesses", serde_json::Value::Bool(s.settings.auto_update_harnesses));
            },
        ))
        .child(tool(
            "onboarding-tell-agents",
            &INFO_SQ,
            "Tell agents about Koko",
            tell,
            |s: &mut State| {
                s.settings.tell_agents_about_koko = !s.settings.tell_agents_about_koko;
                write_setting(s, "tell_agents_about_koko", serde_json::Value::Bool(s.settings.tell_agents_about_koko));
            },
        ))
        .child(tool(
            "onboarding-acp-dock",
            &PLUS,
            "Dock ACP agent",
            false,
            |s: &mut State| {
                // v1 toast, same copy, on the notice pill.
                s.rest.notice = Some(
                    "More agents via ACP — add Goose, Gemini CLI, and custom ACP agents anytime in Settings › Agent providers."
                        .to_owned(),
                );
            },
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_default_ranks_muse_after_grok() {
        // v1 AGENT_ORDER with a muse slot present:
        // grok outranks muse, muse outranks omp/pi/agy,
        // cursor last; a ready user pick wins outright.
        let kinds = [
            "codex",
            "claude-code",
            "opencode",
            "pi",
            "omp",
            "cursor",
            "antigravity",
            "grok-build",
            "muse",
        ];
        let ready = |on: &[usize]| {
            let mut ready = [false; 9];
            for i in on {
                ready[*i] = true;
            }
            ready
        };
        assert_eq!(pick_default(&kinds, &ready(&[7, 8, 4]), 0), 7);
        assert_eq!(pick_default(&kinds, &ready(&[8, 4, 3, 6]), 0), 8);
        assert_eq!(pick_default(&kinds, &ready(&[5, 6]), 0), 6);
        assert_eq!(pick_default(&kinds, &ready(&[8, 5]), 5), 5);
        assert_eq!(pick_default(&kinds, &ready(&[]), 2), 2);
    }

    #[test]
    fn default_crowned_inner_others_outer() {
        let geo = orbital_geo(1440.0, 778.0);
        // Codex + Claude + OpenCode ready, Cursor/agy not.
        let ready = [true, true, true, false, false, false, false, false];
        let placed = placements(&ready, 0, &geo);
        let codex = placed.iter().find(|p| p.agent == 0).expect("codex");
        assert_eq!(codex.ring, Ring::Inner);
        assert!(codex.is_default);
        assert_eq!(codex.x, geo.cx);
        assert_eq!(codex.y, geo.cy - geo.inner_ry);
        for agent in [1, 2] {
            let p = placed.iter().find(|p| p.agent == agent).expect("ready");
            assert_eq!(p.ring, Ring::Inner);
            assert!(!p.is_default);
        }
        for agent in [5, 6] {
            let p = placed.iter().find(|p| p.agent == agent).expect("outer");
            assert_eq!(p.ring, Ring::Outer);
        }
    }

    fn provider(
        kind: &str,
        available: On,
        binary: On,
        models: &[Option<&str>],
    ) -> crate::daemon::ProviderRow {
        crate::daemon::ProviderRow {
            kind: kind.to_owned(),
            display_name: kind.to_owned(),
            available: available == On::Yes,
            unavailable_reason: None,
            version: None,
            binary_path: (binary == On::Yes).then(|| "/bin/x".to_owned()),
            supported_efforts: Vec::new(),
            models: models
                .iter()
                .map(|provider| crate::daemon::ModelRow {
                    id: "m".to_owned(),
                    display_name: "m".to_owned(),
                    description: String::new(),
                    provider: provider.map(str::to_owned),
                    efforts: Vec::new(),
                    default_effort: None,
                    is_default: false,
                })
                .collect(),
            instances: Vec::new(),
        }
    }

    #[test]
    fn derive_agent_matches_v1() {
        use AgentState as A;
        assert_eq!(derive_agent("codex", None, &[], On::No), A::Checking);
        assert_eq!(
            derive_agent(
                "codex",
                Some(&provider("codex", On::No, On::No, &[])),
                &[],
                On::No
            ),
            A::Missing
        );
        assert_eq!(
            derive_agent(
                "codex",
                Some(&provider("codex", On::No, On::Yes, &[])),
                &[],
                On::No
            ),
            A::Update
        );
        assert_eq!(
            derive_agent(
                "codex",
                Some(&provider("codex", On::Yes, On::Yes, &[])),
                &["signed_in"],
                On::No
            ),
            A::Ready
        );
        assert_eq!(
            derive_agent(
                "codex",
                Some(&provider("codex", On::Yes, On::Yes, &[])),
                &["signed_out"],
                On::No
            ),
            A::Signin
        );
        assert_eq!(
            derive_agent(
                "codex",
                Some(&provider("codex", On::Yes, On::Yes, &[])),
                &[],
                On::No
            ),
            A::Unknown
        );
        // No-account harness: only the on-device model is not ready.
        assert_eq!(
            derive_agent(
                "omp",
                Some(&provider("omp", On::Yes, On::Yes, &[Some("apple")])),
                &[],
                On::No
            ),
            A::Models
        );
        assert_eq!(
            derive_agent(
                "omp",
                Some(&provider("omp", On::Yes, On::Yes, &[Some("apple"), None])),
                &[],
                On::No
            ),
            A::Ready
        );
        assert_eq!(
            derive_agent(
                "codex",
                Some(&provider("codex", On::Yes, On::Yes, &[])),
                &["signed_in"],
                On::Yes
            ),
            A::Disabled
        );
    }

    #[test]
    fn clean_version_extracts_semver() {
        assert_eq!(
            clean_version(Some("codex-cli 0.42.0"), "Codex").as_deref(),
            Some("v0.42.0")
        );
        assert_eq!(
            clean_version(Some("2.1.3 (Claude Code)"), "Claude Code").as_deref(),
            Some("v2.1.3")
        );
        assert_eq!(clean_version(None, "Codex"), None);
        assert_eq!(
            clean_version(Some("nightly (Codex)"), "Codex").as_deref(),
            Some("nightly")
        );
    }

    #[test]
    fn none_ready_all_outer() {
        let geo = orbital_geo(1280.0, 698.0);
        let placed = placements(&[false; 8], 1, &geo);
        assert!(placed.iter().all(|p| p.ring == Ring::Outer));
        assert!(placed.iter().all(|p| !p.is_default));
    }

    #[test]
    fn card_anchors_inside_bounds() {
        let geo = orbital_geo(1280.0, 698.0);
        let placed = placements(&[true; 8], 1, &geo);
        for p in placed {
            let (x, y) = card_position(p, &geo);
            assert!((16.0..=1280.0 - 258.0 - 16.0).contains(&x));
            assert!(y >= 20.0);
        }
    }
}
