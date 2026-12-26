//! Style + connect scenes (v1 StyleScene.tsx + ConnectScene.tsx at 04b022b).
use crate::orbital::agent_ready;

use rune::{El, col, el, icon, row};

use crate::onboarding::{
    HOME_G, Selected, brand, card_bg, finish, go, scene_header, step_bar, step_footer,
    write_setting,
};
use crate::rest::segmented;
use crate::settings::{On, switch};
use crate::{AGENTS, MARK, State, Tokens, hue, label};

// ── Style ────────────────────────────────────────────

const CURATED: [&str; 8] = [
    "koko",
    "koko-pitch",
    "koko-lime",
    "catppuccin",
    "tokyo-night",
    "nord",
    "dracula",
    "linear",
];

fn chip(
    key: String,
    text: &str,
    selected: Selected,
    t: Tokens,
    press: impl Fn(&mut State) + 'static,
) -> El {
    let selected = selected == Selected::Yes;
    let (bg, edge, ink) = if selected {
        (
            if t.dark {
                hue(0x0023_2B19)
            } else {
                hue(0x00E7_F1FC)
            },
            if t.dark {
                hue(0x0046_582D)
            } else {
                hue(0x00A8_CEF5)
            },
            if t.dark {
                hue(0x00D8_F795)
            } else {
                hue(0x0001_69CC)
            },
        )
    } else {
        (t.wash(0.03), t.border_light(), t.dim(0.62))
    };
    row()
        .key(key)
        .role("button")
        .label(text.to_owned())
        .a11y_selected(selected)
        .h(28.0)
        .items_center()
        .gap(6.0)
        .px(10.0)
        .radius(8.0)
        .fill(bg)
        .border(1.0, edge)
        .hover(t.wash(0.05))
        .on_press(press)
        .child(label(text, 11.5, if selected { 600.0 } else { 500.0 }, ink))
}

pub(crate) fn style_scene(s: &State, t: Tokens) -> El {
    let variant = if t.dark {
        crate::theme::Variant::Dark
    } else {
        crate::theme::Variant::Light
    };
    let active = s.settings.theme_studio.active(variant);
    let mut themes = col().gap(8.0).child(
        row()
            .items_center()
            .child(label("Color theme", 12.0, 600.0, t.dim(0.62)).grow(1.0))
            .child(label("More presets in Settings", 11.5, 400.0, t.dim(0.45))),
    );
    let defs: Vec<_> = CURATED
        .iter()
        .filter_map(|id| {
            crate::theme::list(variant)
                .into_iter()
                .find(|def| def.id == *id)
        })
        .collect();
    for chunk in defs.chunks(3) {
        let mut line = row().gap(8.0);
        for def in chunk {
            let selected = def.id == active.id;
            let id = def.id;
            line = line.child(
                row()
                    .key(format!("onboarding-theme-{id}"))
                    .role("button")
                    .label(def.name.to_owned())
                    .a11y_selected(selected)
                    .w(150.0)
                    .h(46.0)
                    .items_center()
                    .gap(8.0)
                    .px(8.0)
                    .radius(10.0)
                    .fill(t.wash(0.03))
                    .border(
                        if selected { 1.5 } else { 1.0 },
                        if selected {
                            if t.dark {
                                hue(0x00D8_F795)
                            } else {
                                hue(0x0001_69CC)
                            }
                        } else {
                            t.border_light()
                        },
                    )
                    .hover(t.wash(0.05))
                    .on_press(move |s: &mut State| {
                        let variant = if s.mode == crate::Mode::Dark {
                            crate::theme::Variant::Dark
                        } else {
                            crate::theme::Variant::Light
                        };
                        s.settings.theme_studio.select(variant, id);
                    })
                    .child(
                        el().size(34.0, 30.0)
                            .radius(6.0)
                            .fill(hue(def.surface))
                            .border(1.0, t.wash(0.15))
                            .child(
                                el().size(8.0, 8.0)
                                    .radius(4.0)
                                    .fill(hue(def.accent))
                                    .absolute(22.0, 18.0),
                            ),
                    )
                    .child(label(
                        def.name.replace("Catppuccin Mocha", "Catppuccin").as_str(),
                        11.5,
                        if selected { 600.0 } else { 500.0 },
                        if selected { t.text } else { t.dim(0.62) },
                    )),
            );
        }
        themes = themes.child(line);
    }
    let backdrop_labels = [
        "Solid",
        if t.dark {
            "Gradient · Lime"
        } else {
            "Gradient · Mist"
        },
        "Live aurora",
        "Image…",
    ];
    let mut backdrops = row().gap(6.0);
    for (i, name) in backdrop_labels.iter().enumerate() {
        backdrops = backdrops.child(chip(
            format!(
                "onboarding-backdrop-{}",
                ["solid", "gradient", "live", "image"][i]
            ),
            name,
            if s.rest.onboard_backdrop == i {
                Selected::Yes
            } else {
                Selected::No
            },
            t,
            move |s: &mut State| {
                s.rest.onboard_backdrop = i;
                s.rest.intent(format!(
                    "appearance.backdrop = {}",
                    ["solid", "gradient", "live", "image"][i]
                ));
            },
        ));
    }
    let icon_sets = ["Anime", "Kubai", "More icon packs"];
    let mut icons = row().gap(6.0);
    for (i, name) in icon_sets.iter().enumerate() {
        icons = icons.child(
            chip(
                format!("onboarding-icon-set-{i}"),
                name,
                if s.settings.icon_pack == i {
                    Selected::Yes
                } else {
                    Selected::No
                },
                t,
                move |s: &mut State| {
                    s.settings.icon_pack = i;
                    s.rest.intent(format!("appearance.icon_set = {i}"));
                },
            )
            .child(icon(&HOME_G, 13.0).color(t.dim(0.62))),
        );
    }
    let comfort = col()
        .gap(10.0)
        .padding(14.0)
        .radius(12.0)
        .fill(card_bg(t))
        .border(1.0, t.wash(0.08))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(label("Composer style", 12.5, 500.0, t.text).grow(1.0))
                .child(segmented(
                    "onboarding-composer-style",
                    &[
                        "Attached".to_owned(),
                        "Flat".to_owned(),
                        "Legacy".to_owned(),
                    ],
                    s.settings.composer_style.min(2),
                    t,
                    |s: &mut State, i: usize| {
                        s.settings.composer_style = i;
                        s.rest.intent(format!(
                            "appearance.composer_style = {}",
                            ["attached", "flat", "legacy"][i.min(2)]
                        ));
                    },
                )),
        )
        .child(el().h(1.0).fill(t.border_light()))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(label("Tool calls", 12.5, 500.0, t.text).grow(1.0))
                .child(segmented(
                    "onboarding-tool-density",
                    &[
                        "All".to_owned(),
                        "Hide done".to_owned(),
                        "Minimal".to_owned(),
                    ],
                    s.rest.onboard_density.min(2),
                    t,
                    |s: &mut State, i: usize| {
                        s.rest.onboard_density = i;
                        s.rest.intent(format!(
                            "appearance.tool_density = {}",
                            ["all", "hide-successful", "minimal"][i.min(2)]
                        ));
                    },
                )),
        )
        .child(el().h(1.0).fill(t.border_light()))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(label("Default diff layout", 12.5, 500.0, t.text).grow(1.0))
                .child(segmented(
                    "onboarding-diff-layout",
                    &["Unified".to_owned(), "Side by side".to_owned()],
                    s.rest.onboard_diff.min(1),
                    t,
                    |s: &mut State, i: usize| {
                        s.rest.onboard_diff = i;
                        s.rest.intent(format!(
                            "appearance.diff_layout = {}",
                            ["unified", "split"][i.min(1)]
                        ));
                    },
                )),
        );
    let left = col()
        .w(500.0)
        .gap(16.0)
        .child(
            row()
                .items_center()
                .gap(12.0)
                .child(label("Mode", 12.0, 600.0, t.dim(0.62)).grow(1.0))
                .child(segmented(
                    "onboarding-theme-mode",
                    &["Light".to_owned(), "Dark".to_owned(), "System".to_owned()],
                    s.settings.theme.min(2),
                    t,
                    |s: &mut State, i: usize| {
                        s.settings.theme = i;
                        s.settings
                            .patch("appearance", ["light", "dark", "system"][i.min(2)]);
                        s.mode = crate::settings::appearance_mode(i);
                    },
                )),
        )
        .child(themes)
        .child(
            col()
                .gap(8.0)
                .child(label("Backdrop & window", 12.0, 600.0, t.dim(0.62)))
                .child(backdrops),
        )
        .child(
            col()
                .gap(8.0)
                .child(
                    row()
                        .items_center()
                        .gap(8.0)
                        .child(label("Icon set", 12.0, 600.0, t.dim(0.62)).grow(1.0))
                        .child(label("Animate", 11.5, 400.0, t.dim(0.62)))
                        .child(switch(
                            "onboarding-icon-anim",
                            On::from(s.rest.onboard_icon_anim),
                            t,
                            |s: &mut State| {
                                s.rest.onboard_icon_anim = !s.rest.onboard_icon_anim;
                            },
                        )),
                )
                .child(icons),
        )
        .child(comfort);
    let backdrop_name = backdrop_labels[s.rest.onboard_backdrop.min(3)];
    col()
        .grow(1.0)
        .child(step_bar(s, t, 3))
        .child(scene_header(
            "Shape your workbench",
            "Pick a theme, backdrop, icon style, and layout. Every choice updates live.",
            t,
        ))
        .child(
            row()
                .grow(1.0)
                .gap(26.0)
                .px(36.0)
                .pb(14.0)
                .child(left)
                .child(
                    col()
                        .grow(1.0)
                        .items_center()
                        .gap(10.0)
                        .child(live_preview(s, t))
                        .child(label(
                            &format!(
                                "Live preview · {} · {backdrop_name} · {} icons",
                                active.name,
                                icon_sets[s.settings.icon_pack.min(2)]
                            ),
                            11.5,
                            400.0,
                            t.dim(0.45),
                        )),
                ),
        )
        .child(step_footer(
            "Projects",
            2,
            format!(
                "Theme: {} · Backdrop: {backdrop_name} · {} icons",
                active.name,
                icon_sets[s.settings.icon_pack.min(2)]
            ),
            "Continue".to_owned(),
            "onboarding-style-continue",
            |s: &mut State| go(s, 4),
            t,
        ))
}

/// Miniature workbench preview (v1 LiveWorkbenchPreview,
/// simplified paint, same copy).
fn live_preview(s: &State, t: Tokens) -> El {
    let _ = s;
    row()
        .key("onboarding-live-workbench")
        .w(640.0)
        .h(460.0)
        .radius(14.0)
        .fill(card_bg(t))
        .border(1.0, t.wash(0.10))
        .child(
            col()
                .w(190.0)
                .gap(6.0)
                .padding(14.0)
                .fill(t.wash(0.03))
                .child(label("PROJECTS", 9.5, 700.0, t.dim(0.45)))
                .child(label("koko", 11.5, 600.0, t.text))
                .child(label("Onboarding overhaul", 11.0, 500.0, t.text).pl(14.0))
                .child(label("Gargantua ASCII LUT", 11.0, 400.0, t.dim(0.62)).pl(14.0))
                .child(label("toco-app-v2", 11.5, 500.0, t.dim(0.62)))
                .child(label("Checkout promo copy", 11.0, 400.0, t.dim(0.45)).pl(14.0)),
        )
        .child(
            col()
                .grow(1.0)
                .gap(10.0)
                .padding(18.0)
                .child(label("Onboarding overhaul", 13.0, 600.0, t.text))
                .child(
                    label(
                        "Wire Gargantua into Welcome at 12.5 fps.",
                        11.5,
                        400.0,
                        t.dim(0.62),
                    )
                    .wrap(),
                )
                .child(el().grow(1.0))
                .child(
                    row()
                        .h(44.0)
                        .items_center()
                        .px(14.0)
                        .radius(12.0)
                        .border(1.0, t.wash(0.12))
                        .child(label("Ask anything…", 12.0, 400.0, t.dim(0.45)).grow(1.0))
                        .child(icon(&MARK, 14.0).color(crate::CLAUDE)),
                ),
        )
}

// ── Connect ──────────────────────────────────────────

pub(crate) fn connect_scene(s: &State, t: Tokens) -> El {
    let panel = |title: &str, desc: &str| {
        col()
            .grow(1.0)
            .shrink()
            .gap(12.0)
            .padding(20.0)
            .radius(14.0)
            .fill(card_bg(t))
            .border(1.0, t.wash(0.08))
            .child(label(title, 15.0, 600.0, t.text))
            .child(label(desc, 12.5, 400.0, t.dim(0.62)).wrap())
    };
    // Live pairing QR (v1 ConnectScene at 6b5042c): the
    // invitation minted on scene entry paints in the
    // 112 tile (98 QR on white); while it builds the
    // checking line, else the generate copy.
    let qr_tile = match &s.settings.onboard_invite {
        Some(link) => crate::settings::qr_tile(link, 112.0).key("onboarding-pair-qr"),
        None => el()
            .size(112.0, 112.0)
            .radius(10.0)
            .center()
            .fill(t.wash(0.03))
            .border(1.0, t.border_light())
            .child(if s.settings.onboard_invite_busy {
                crate::spinner(s, t, 14.0)
            } else {
                label(
                    "Generate an encrypted pairing code for iOS or Android over LAN or Tailscale.",
                    11.5,
                    400.0,
                    t.dim(0.45),
                )
                .w(92.0)
                .wrap()
            }),
    };
    let mut pair_buttons = row().gap(8.0);
    if let Some(link) = &s.settings.onboard_invite {
        let link = link.clone();
        pair_buttons = pair_buttons.child(
            row()
                .key("onboarding-pair-copy")
                .role("button")
                .label("Copy link".to_owned())
                .grow(1.0)
                .h(28.0)
                .items_center()
                .justify_center()
                .radius(7.0)
                .fill(t.wash(0.05))
                .hover(t.wash(0.09))
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    tx.copy(link.clone());
                    s.rest.notice = Some("Pairing link copied.".to_owned());
                })
                .child(label("Copy link", 13.0, 500.0, t.text)),
        );
    }
    let pair_label = if s.settings.onboard_invite.is_some() {
        "Pairing options"
    } else {
        "Generate pairing code"
    };
    pair_buttons = pair_buttons.child(
        row()
            .key("onboarding-pair-open")
            .role("button")
            .label(pair_label.to_owned())
            .grow(1.0)
            .h(28.0)
            .items_center()
            .justify_center()
            .radius(7.0)
            .hover(t.wash(0.05))
            .on_press(|s: &mut State| {
                s.settings.open = true;
                s.settings.tab = crate::settings::DEVICES_TAB;
                s.rest.onboard = None;
            })
            .child(label(pair_label, 13.0, 400.0, t.dim(0.8))),
    );
    let pair = panel("Pair your phone", "Approve runs and read diffs on mobile.")
        .child(
            col()
                .grow(1.0)
                .items_center()
                .justify_center()
                .gap(12.0)
                .py(8.0)
                .child(qr_tile)
                .child(label(
                    if s.settings.onboard_invite_busy && s.settings.onboard_invite.is_none() {
                        "Checking pairing address\u{2026}"
                    } else {
                        "Scan in Koko Mobile"
                    },
                    12.5,
                    600.0,
                    t.text,
                ))
                .child(label(
                    "End-to-end encrypted via this machine.",
                    11.5,
                    400.0,
                    t.dim(0.45),
                )),
        )
        .child(pair_buttons);
    let peers = s.rest.machines.iter().filter(|m| !m.local).count();
    let network = panel(
        "Koko network",
        "Use agents, terminals, and projects across all your computers in one sidebar.",
    )
    .child(
        row()
            .items_center()
            .gap(10.0)
            .padding(12.0)
            .radius(10.0)
            .fill(t.wash(0.03))
            .border(1.0, t.border_light())
            .child(
                el().size(8.0, 8.0)
                    .radius(4.0)
                    .fill(if s.rest.network_enabled {
                        t.green
                    } else {
                        hue(0x00B7_791F)
                    }),
            )
            .child(
                col()
                    .grow(1.0)
                    .gap(2.0)
                    .child(label(
                        if s.rest.tailscale_missing {
                            "Tailscale not found"
                        } else {
                            "Ready on this machine"
                        },
                        12.5,
                        600.0,
                        t.text,
                    ))
                    .child(label(
                        &if peers > 0 {
                            format!(
                                "{peers} other {} on tailnet",
                                if peers == 1 { "machine" } else { "machines" }
                            )
                        } else {
                            "Turn on Koko network below to sync.".to_owned()
                        },
                        11.5,
                        400.0,
                        t.dim(0.62),
                    )),
            ),
    )
    .child(el().grow(1.0))
    .child(el().h(1.0).fill(t.border_light()))
    .child(
        row()
            .items_center()
            .gap(12.0)
            .child(
                col()
                    .grow(1.0)
                    .gap(2.0)
                    .child(label("Turn on Koko network", 13.0, 600.0, t.text))
                    .child(label(
                        "Syncs machines and encrypted env files.",
                        11.5,
                        400.0,
                        t.dim(0.62),
                    )),
            )
            .child(switch(
                "onboarding-network-toggle",
                On::from(s.rest.network_enabled),
                t,
                |s: &mut State| {
                    let next = !s.rest.network_enabled;
                    s.rest.network_enabled = next;
                    s.rest
                        .queue_machine(crate::machines_rpc::MachineAction::SetEnabled(next));
                },
            )),
    );
    let ready = agent_ready(s);
    let ready_names: Vec<String> = AGENTS
        .iter()
        .enumerate()
        .filter(|(i, _)| ready[*i])
        .map(|(i, name)| {
            if i == s.rest.onboard_agent {
                format!("{name} (default)")
            } else {
                (*name).to_owned()
            }
        })
        .collect();
    let picked = s.rest.onboard_projects.iter().filter(|flag| **flag).count();
    let variant = if t.dark {
        crate::theme::Variant::Dark
    } else {
        crate::theme::Variant::Light
    };
    let active = s.settings.theme_studio.active(variant);
    let alerts = panel(
        "Alerts & focus",
        "Stay undisturbed while agents work, and hear only when your input is needed.",
    )
    .child(
        row()
            .items_center()
            .gap(12.0)
            .child(
                col()
                    .grow(1.0)
                    .gap(2.0)
                    .child(label("Desktop notifications", 13.0, 500.0, t.text))
                    .child(label(
                        "Alert when an agent finishes or fails.",
                        11.5,
                        400.0,
                        t.dim(0.62),
                    )),
            )
            .child(switch(
                "onboarding-notifications",
                On::from(s.settings.notifications),
                t,
                |s: &mut State| {
                    s.settings.notifications = !s.settings.notifications;
                    write_setting(
                        s,
                        "notifications",
                        serde_json::Value::Bool(s.settings.notifications),
                    );
                },
            )),
    )
    .child(el().h(1.0).fill(t.border_light()))
    .child(
        row()
            .items_center()
            .gap(12.0)
            .opacity(if s.settings.notifications { 1.0 } else { 0.55 })
            .child(
                col()
                    .grow(1.0)
                    .gap(2.0)
                    .child(label("Only when a thread needs you", 13.0, 500.0, t.text))
                    .child(label(
                        "Skip finished turns; notify approvals & questions.",
                        11.5,
                        400.0,
                        t.dim(0.62),
                    )),
            )
            .child(switch(
                "onboarding-notifications-needs-you",
                On::from(s.settings.notifications_needs_you_only),
                t,
                |s: &mut State| {
                    if s.settings.notifications {
                        s.settings.notifications_needs_you_only =
                            !s.settings.notifications_needs_you_only;
                        write_setting(
                            s,
                            "notifications_needs_you_only",
                            serde_json::Value::Bool(s.settings.notifications_needs_you_only),
                        );
                    }
                },
            )),
    )
    .child(el().grow(1.0))
    .child(
        col()
            .gap(5.0)
            .padding(14.0)
            .radius(10.0)
            .fill(t.wash(0.03))
            .border(1.0, t.border_light())
            .child(label("Your setup at a glance", 12.0, 600.0, brand(t)))
            .child(
                label(
                    &format!(
                        "Agents: {}",
                        if ready_names.is_empty() {
                            "Set up later".to_owned()
                        } else {
                            ready_names.join(", ")
                        }
                    ),
                    11.5,
                    400.0,
                    t.text,
                )
                .truncate(),
            )
            .child(
                label(
                    &format!(
                        "Projects: {}{}",
                        if picked > 0 {
                            format!("{picked} importing")
                        } else {
                            "Start fresh".to_owned()
                        },
                        if s.settings.worktrees_default {
                            " · Worktrees on"
                        } else {
                            ""
                        }
                    ),
                    11.5,
                    400.0,
                    t.dim(0.62),
                )
                .truncate(),
            )
            .child(
                label(
                    &format!("Style: {} · icons", active.name),
                    11.5,
                    400.0,
                    t.dim(0.62),
                )
                .truncate(),
            ),
    );
    col()
        .grow(1.0)
        .child(step_bar(s, t, 4))
        .child(scene_header(
            "Connect your devices, or launch right in",
            "Everything here is optional. Setting it now replaces post-setup popups so your workspace stays quiet.",
            t,
        ))
        .child(
            row()
                .grow(1.0)
                .gap(18.0)
                .px(36.0)
                .pb(20.0)
                .child(pair)
                .child(network)
                .child(alerts),
        )
        .child(step_footer(
            "Look & Feel",
            3,
            "Change any of these anytime in Settings".to_owned(),
            "Start building".to_owned(),
            "onboarding-done",
            |s: &mut State| finish(s),
            t,
        ))
}
