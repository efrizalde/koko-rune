//! R4 settings + requests + schedules. Recorded from v1
//! `b482d8f` (rust-anything judge): reference snaps in
//! `parity/r4/reference-b482d8f/` (docs/refs-r4-b482d8f.md),
//! geometry/tokens/copy from `apps/gpuix/src/settings/*`,
//! `requests/*`, `schedules/*`:
//!
//! - Settings page replaces sidebar+content inside the card:
//!   256 nav (`fills.panel`, pad 6/8/12) + content pane
//!   (`fills.content`), heading 28/600 + 14 secondary
//!   description over a centred 680 column, pad 26/34/40.
//! - Nav: "Back to workspace" 28, search field, groups
//!   Personal/Coding/System (33 header, 14/500 secondary),
//!   tab rows 28 + 2 gap, radius 6, 16 glyph, 14/21 label,
//!   selected pill `--sidebar-accent-active`; footer machine
//!   dot + name. 17 tabs in v1 order with v1 descriptions.
//! - Section: 14/600 title (pad-left 2, margin-bottom 12),
//!   card radius 12, 1px border, `--app-settings-card-surface`;
//!   rows pad 18/16, gap 20, title 14/21/500, description
//!   14/21.7 secondary max-width 451; sections stack with
//!   30 bottom pad.
//! - Switch: 32x20 track radius 10, on `#0169cc`/lime `#d8f795`,
//!   off `#d4d4d4`/`#4a4a4a`, white 16 thumb travelling 12
//!   (kit/Switch.tsx, kit/controls.ts).
//! - Requests: only the front pending approval paints, over
//!   the composer, with queue slivers + `1 of N` badge when
//!   more wait (transcript/Requests.tsx): header glyph tile
//!   24 r7 + title + badge + folder chip, content well
//!   radius 9, numbered rows min-height 32 radius 10 bled 8
//!   into the gutter (digits follow visible order, Decline
//!   last), hint line + Cancel turn. Titles/rows from
//!   requests/model.ts ("Run this command?", "Run once",
//!   "Decline and tell …").
//! - Schedules is a rail page: list in the sidebar's place
//!   (44 rows, project dot, timing line, Suggested templates)
//!   + choose-a-schedule empty page with starter templates.
//!
//! Daemon wiring (src/daemon.rs): `settings.get` document
//! applied on connect; control changes record the patch and
//! queue a whole-document `settings.update` (v1 store.ts
//! shape, with `base`); `schedules.list` rows replace the
//! seed, enable toggles send `schedules.set_enabled`;
//! `threads.get` pending approvals become the request queue
//! and answers send `approvals.respond`. Without a daemon
//! document (seeded snaps) patches/answers record locally
//! in `patches`/`answered` and nothing is claimed sent.

use rune::{Color, El, Icon, ScrollSpec, TextEdit, col, el, icon, row, text_input};

use crate::{
    AGENT_KINDS, AGENTS, BELL, CALENDAR, CHEV_D, CHEV_R, FOLDER, GEAR, KEYBOARD, Mode,
    PERMISSION_MODES, PERMISSION_WIRE, PLUS, SEARCH, SHIELD, State, Tokens, font, glyph, hue,
    label,
};

static SUN: Icon = glyph(
    "sun",
    r#"<circle cx="12" cy="12" r="4.5" fill="currentColor" stroke="currentColor" stroke-width="2.1"/><path d="M12 2.5v2.5M12 19v2.5M2.5 12H5M19 12h2.5M5 5l1.8 1.8M17.2 17.2 19 19M19 5l-1.8 1.8M6.8 17.2 5 19" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#,
);
static MOON: Icon = glyph(
    "moon",
    r#"<path d="M20 14.5A8.5 8.5 0 1 1 9.5 4a7 7 0 0 0 10.5 10.5Z" fill="currentColor"/>"#,
);
static HALF: Icon = glyph(
    "half",
    r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="2.1"/><path d="M12 3.5v17a8.5 8.5 0 0 0 0-17Z" fill="currentColor"/>"#,
);
static USERS: Icon = glyph(
    "users",
    r##"<circle cx="9" cy="8.5" r="3.5" fill="#FF8DB6" stroke="currentColor" stroke-width="2.1"/><path d="M3 20c.6-3.2 3-5 6-5s5.4 1.8 6 5Z" fill="#FF8DB6" fill-opacity="0.7" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/><path d="M16 5.6a3.5 3.5 0 0 1 0 5.9M17.8 15.4c1.7.7 2.8 2.2 3.2 4.6" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"##,
);
static ROBOT: Icon = glyph(
    "robot",
    r##"<rect x="4.5" y="8" width="15" height="11" rx="2.5" fill="#FFC740" stroke="currentColor" stroke-width="2.1"/><path d="M12 8V4.5M9 4.5h6" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/><circle cx="9.5" cy="13" r="1.1" fill="currentColor"/><circle cx="14.5" cy="13" r="1.1" fill="currentColor"/><path d="M9.5 16.5h5" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"##,
);
static PLUG: Icon = glyph(
    "plug",
    r#"<path d="M9 3v5M15 3v5M6.5 8h11v3a5.5 5.5 0 0 1-11 0Z" fill="currentColor" fill-opacity="0.6" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/><path d="M12 16.5V21" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#,
);
static PUZZLE: Icon = glyph(
    "puzzle",
    r#"<path d="M10 4.5a2.2 2.2 0 1 1 4 0h4.5v5a2.2 2.2 0 1 0 0 4v5h-5a2.2 2.2 0 1 1-4 0H5v-5a2.2 2.2 0 1 0 0-4v-5Z" fill="currentColor" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/>"#,
);
static BOOK: Icon = glyph(
    "book",
    r##"<path d="M12 6c-1.8-1.6-4.2-2.2-7.5-2.2v14c3.3 0 5.7.6 7.5 2.2 1.8-1.6 4.2-2.2 7.5-2.2v-14C16.2 3.8 13.8 4.4 12 6Z" fill="#FFF5EC" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/><path d="M12 6v13.8" stroke="currentColor" stroke-width="2.1"/>"##,
);
static MOUSE: Icon = glyph(
    "mouse",
    r#"<rect x="7" y="3" width="10" height="18" rx="5" fill="currentColor" stroke="currentColor" stroke-width="2.1"/><path d="M12 7v3.5" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#,
);
static SERVER: Icon = glyph(
    "server",
    r#"<rect x="3.5" y="4" width="17" height="7" rx="2" fill="currentColor" fill-opacity="0.45" stroke="currentColor" stroke-width="2.1"/><rect x="3.5" y="13" width="17" height="7" rx="2" fill="currentColor" fill-opacity="0.45" stroke="currentColor" stroke-width="2.1"/><circle cx="7" cy="7.5" r="1" fill="currentColor"/><circle cx="7" cy="16.5" r="1" fill="currentColor"/>"#,
);
static PHONE: Icon = glyph(
    "phone",
    r#"<rect x="7" y="2.5" width="10" height="19" rx="2.5" fill="currentColor" fill-opacity="0.45" stroke="currentColor" stroke-width="2.1"/><path d="M10.5 18.8h3" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#,
);
static TRAY: Icon = glyph(
    "tray",
    r#"<path d="M4 14v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4M12 3v10M7.5 8.5 12 13l4.5-4.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static DISK: Icon = glyph(
    "disk",
    r#"<path d="M5 3.5h11L20.5 8v12a1.5 1.5 0 0 1-1.5 1.5H5A1.5 1.5 0 0 1 3.5 20V5A1.5 1.5 0 0 1 5 3.5Z" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/><rect x="7" y="3.5" width="9" height="6" fill="none" stroke="currentColor" stroke-width="2.1"/><rect x="7.5" y="14" width="9" height="7.5" fill="none" stroke="currentColor" stroke-width="2.1"/>"#,
);
static INFO: Icon = glyph(
    "info",
    r#"<circle cx="12" cy="12" r="9" fill="currentColor" fill-opacity="0.35" stroke="currentColor" stroke-width="2.1"/><path d="M12 11v5.5" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/><circle cx="12" cy="7.8" r="1.1" fill="currentColor"/>"#,
);
static TERM: Icon = glyph(
    "term",
    r#"<rect x="3" y="4.5" width="18" height="15" rx="2" fill="currentColor" fill-opacity="0.3" stroke="currentColor" stroke-width="2.1"/><path d="m7 9.5 3 2.5-3 2.5M12.5 15h4.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static PENCIL: Icon = glyph(
    "pencil",
    r#"<path d="M16.5 4.5a2.1 2.1 0 0 1 3 3L8 19l-4.2 1.2L5 16Z" fill="currentColor" fill-opacity="0.55" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/><path d="m14.5 6.5 3 3" stroke="currentColor" stroke-width="2.1"/>"#,
);
static EYE: Icon = glyph(
    "eye",
    r#"<path d="M2.5 12S6 5 12 5s9.5 7 9.5 7-3.5 7-9.5 7-9.5-7-9.5-7Z" fill="currentColor" fill-opacity="0.35" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/><circle cx="12" cy="12" r="3" fill="none" stroke="currentColor" stroke-width="2.1"/>"#,
);
static ARROW_L: Icon = glyph(
    "arrow-left",
    r#"<path d="M9 5 4.5 10 9 15" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/><path d="M5 10h9a5.5 5.5 0 0 1 0 11h-2.5" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>"#,
);

/// One settings tab (v1 `TABS` order, labels, descriptions).
struct Tab {
    id: &'static str,
    label: &'static str,
    desc: &'static str,
    group: &'static str,
    glyph: &'static Icon,
    keywords: &'static str,
}

const TABS: &[Tab] = &[
    Tab {
        id: "general",
        label: "General",
        desc: "Defaults for new threads and workspace behavior.",
        group: "Personal",
        glyph: &GEAR,
        keywords: "defaults workspace behavior",
    },
    Tab {
        id: "appearance",
        label: "Appearance",
        desc: "Make Koko feel at home on your desktop.",
        group: "Personal",
        glyph: &SUN,
        keywords: "look feel theme icons privacy",
    },
    Tab {
        id: "notifications",
        label: "Notifications",
        desc: "Choose when Koko gets your attention.",
        group: "Personal",
        glyph: &BELL,
        keywords: "alerts badge sound",
    },
    Tab {
        id: "keyboard",
        label: "Keyboard",
        desc: "Record, unassign, and reset keyboard shortcuts.",
        group: "Personal",
        glyph: &KEYBOARD,
        keywords: "shortcuts keybindings hotkeys",
    },
    Tab {
        id: "agents",
        label: "Agent providers",
        desc: "Manage the coding agents on your connected machine.",
        group: "Coding",
        glyph: &ROBOT,
        keywords: "providers harness delegation",
    },
    Tab {
        id: "accounts",
        label: "Accounts",
        desc: "",
        group: "Coding",
        glyph: &USERS,
        keywords: "login sign in email plan",
    },
    Tab {
        id: "integrations",
        label: "Integrations",
        desc: "Plugins and connectors for your agents.",
        group: "Coding",
        glyph: &PLUG,
        keywords: "tools mcp skills authentication",
    },
    Tab {
        id: "tools",
        label: "Tools",
        desc: "MCP servers set up once on this machine and offered to the threads you choose.",
        group: "Coding",
        glyph: &PUZZLE,
        keywords: "mcp gateway servers connectors",
    },
    Tab {
        id: "skills",
        label: "Skills",
        desc: "Your skills on every machine, in the folders each agent reads. Copy one where it’s missing; nothing copies by itself.",
        group: "Coding",
        glyph: &BOOK,
        keywords: "skill.md copy sync",
    },
    Tab {
        id: "plugins",
        label: "Plugins",
        desc: "Your agents’ plugins and marketplaces across machines. Review what they bring, then choose where to install them.",
        group: "Coding",
        glyph: &PUZZLE,
        keywords: "packages marketplaces extensions",
    },
    Tab {
        id: "projects",
        label: "Projects",
        desc: "What happens when a project’s threads settle, and the space its worktrees take.",
        group: "Coding",
        glyph: &FOLDER,
        keywords: "settle worktree disk",
    },
    Tab {
        id: "computer",
        label: "Computer use",
        desc: "Let agents read and use apps on your computer.",
        group: "Coding",
        glyph: &MOUSE,
        keywords: "cursor keyboard apps permission",
    },
    Tab {
        id: "machines",
        label: "Machines",
        desc: "Your network: the machines you code on, and which ones can run agents for you.",
        group: "System",
        glyph: &SERVER,
        keywords: "tailscale network remote",
    },
    Tab {
        id: "devices",
        label: "Paired devices",
        desc: "Phones and other devices that reach all your machines.",
        group: "System",
        glyph: &PHONE,
        keywords: "phone pair qr pair a device",
    },
    Tab {
        id: "background",
        label: "Background activity",
        desc: "Manage idle agents, terminals, and power use.",
        group: "System",
        glyph: &TRAY,
        keywords: "idle power battery",
    },
    Tab {
        id: "storage",
        label: "Storage",
        desc: "The space Koko’s threads and files use on this computer.",
        group: "System",
        glyph: &DISK,
        keywords: "disk database reclaim",
    },
    Tab {
        id: "about",
        label: "About",
        desc: "App version, updates, and connected machine.",
        group: "System",
        glyph: &INFO,
        keywords: "version update cli",
    },
];

/// Index of the Machines tab in `TABS` (v1 order); the
/// machines surface is this settings pane, not a page.
pub const MACHINES_TAB: usize = 12;

/// Index of the Storage tab in `TABS` (v1 order); entering
/// it re-asks the terminal-history total (v1 Storage.tsx
/// `useResource('terminals.history.list', { limit: 1 })`).
pub const STORAGE_TAB: usize = 15;

/// One queued request card (v1 approval/question shapes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// Daemon approval id (`approvals.respond` key); seeded
    /// rows carry the seed ids.
    pub id: String,
    pub title: String,
    /// Folder chip (thread cwd tail, v1 folderLabel).
    pub chip: String,
    /// Content-well body (command / path / question detail).
    pub well: String,
    pub mono_well: bool,
    /// (row label, daemon decision kind); Decline is last.
    pub options: Vec<(String, String)>,
}

/// Seeded queue: command approval, edit approval, question —
/// the three card families the tray stacks (1 of 3 badge).
pub fn seed_requests() -> Vec<Request> {
    vec![
        Request {
            id: "r4-approval-1".to_owned(),
            title: "Run this command?".to_owned(),
            chip: "/seed".to_owned(),
            well: "cargo test --test checkout -- --nocapture".to_owned(),
            mono_well: true,
            options: vec![
                ("Run once".to_owned(), "allow_once".to_owned()),
                (
                    "Allow `cargo test` commands for this session".to_owned(),
                    "allow_always".to_owned(),
                ),
                (
                    "Decline and tell Claude what to do instead".to_owned(),
                    "decline".to_owned(),
                ),
            ],
        },
        Request {
            id: "r4-approval-2".to_owned(),
            title: "Apply this edit?".to_owned(),
            chip: "/seed".to_owned(),
            well: "src/checkout.rs".to_owned(),
            mono_well: true,
            options: vec![
                ("Apply edit".to_owned(), "allow_once".to_owned()),
                (
                    "Allow edits for this session".to_owned(),
                    "allow_always".to_owned(),
                ),
                (
                    "Decline and tell Claude what to do instead".to_owned(),
                    "decline".to_owned(),
                ),
            ],
        },
        Request {
            id: "r4-approval-3".to_owned(),
            title: "Which retry budget should the webhook use?".to_owned(),
            chip: "/seed".to_owned(),
            well: "Three retries · Five retries".to_owned(),
            mono_well: false,
            options: vec![
                ("Three retries".to_owned(), "allow_once".to_owned()),
                ("Five retries".to_owned(), "allow_always".to_owned()),
                (
                    "Decline and tell Claude what to do instead".to_owned(),
                    "decline".to_owned(),
                ),
            ],
        },
    ]
}

/// One schedules-list row (v1 `Schedule` subset the list
/// paints: name, timing/project line, enabled).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleRow {
    /// Schedule id (`schedules.set_enabled` key).
    pub id: String,
    pub name: String,
    /// Second line (listLine: timing · project, or Paused).
    pub line: String,
    pub enabled: bool,
    /// Owning project id; the line names it once lists land.
    pub project_id: String,
}

/// Seeded schedules, same rows the r4 fakedaemon serves.
pub fn seed_schedules() -> Vec<ScheduleRow> {
    vec![
        ScheduleRow {
            id: "morning-triage".to_owned(),
            name: "Morning triage".to_owned(),
            line: "Weekdays at 9:00 AM · Alpha Service".to_owned(),
            enabled: true,
            project_id: "alpha".to_owned(),
        },
        ScheduleRow {
            id: "dependency-sweep".to_owned(),
            name: "Dependency sweep".to_owned(),
            line: "Mondays at 10:00 AM · Alpha Service".to_owned(),
            enabled: true,
            project_id: "alpha".to_owned(),
        },
        ScheduleRow {
            id: "release-notes-draft".to_owned(),
            name: "Release notes draft".to_owned(),
            line: "Paused".to_owned(),
            enabled: false,
            project_id: "alpha".to_owned(),
        },
    ]
}

/// Maps one daemon `ApprovalRequest` to a request card
/// (requests/model.ts subset: command, edit, question,
/// generic). `chip` is the thread cwd folder label.
pub fn request_from_approval(v: &serde_json::Value, chip: &str) -> Request {
    let get = |k: &str| v.get(k).and_then(serde_json::Value::as_str).unwrap_or("");
    let tool = get("tool_name");
    let input = v.get("input").cloned().unwrap_or(serde_json::Value::Null);
    let decline = (
        "Decline and tell Claude what to do instead".to_owned(),
        "decline".to_owned(),
    );
    let (title, well, mono, options) = if tool == "Bash" || tool == "bash" || tool == "shell" {
        let command = input
            .get("command")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_owned();
        let mut options = vec![("Run once".to_owned(), "allow_once".to_owned())];
        // Session rule suggestion names the allowed prefix.
        if let Some(rule) = v
            .pointer("/suggestions/0/rules/0/ruleContent")
            .and_then(serde_json::Value::as_str)
        {
            let prefix = rule.trim_end_matches(":*");
            options.push((
                format!("Allow `{prefix}` commands for this session"),
                "allow_always".to_owned(),
            ));
        }
        options.push(decline);
        ("Run this command?".to_owned(), command, true, options)
    } else if tool == "Edit" || tool == "Write" || tool == "apply_patch" || tool == "edit" {
        let path = input
            .get("file_path")
            .or_else(|| input.get("path"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_owned();
        let title = if tool == "Write" {
            "Create this file?"
        } else {
            "Apply this edit?"
        };
        (
            title.to_owned(),
            path,
            true,
            vec![
                ("Apply edit".to_owned(), "allow_once".to_owned()),
                (
                    "Allow edits for this session".to_owned(),
                    "allow_always".to_owned(),
                ),
                decline,
            ],
        )
    } else if tool == "AskUserQuestion" {
        let q = input.pointer("/questions/0");
        let title = q
            .and_then(|q| q.get("question"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or("A question is waiting")
            .to_owned();
        let labels: Vec<String> = q
            .and_then(|q| q.get("options"))
            .and_then(serde_json::Value::as_array)
            .map(|opts| {
                opts.iter()
                    .filter_map(|o| o.get("label").and_then(serde_json::Value::as_str))
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let mut options: Vec<(String, String)> = labels
            .iter()
            .map(|l| (l.clone(), "allow_once".to_owned()))
            .collect();
        options.push(decline);
        (title, labels.join(" · "), false, options)
    } else {
        (
            if get("summary").is_empty() {
                format!("Allow {tool}?")
            } else {
                get("summary").to_owned()
            },
            tool.to_owned(),
            true,
            vec![("Allow once".to_owned(), "allow_once".to_owned()), decline],
        )
    };
    Request {
        id: get("id").to_owned(),
        title,
        chip: chip.to_owned(),
        well,
        mono_well: mono,
        options,
    }
}

/// A daemon write a control queued; `poll` drains these into
/// daemon commands (no client = recorded only, never faked).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Out {
    /// Whole-document `settings.update` from the stored doc.
    SettingsDoc,
    /// `approvals.respond` for one answered request.
    Respond { id: String, decision: String },
    /// `schedules.set_enabled` for one toggled schedule.
    ScheduleEnabled { id: String, enabled: bool },
    /// One settings-pane call (registry/devices/check).
    Call(Call),
}
/// One settings-pane daemon call (v1 8e4c057 shapes):
/// ACP registry/install, paired-device tokens/exposure,
/// harness update check. Settled via
/// `daemon::Event::SettingsCall`; offline mutations settle
/// named in `poll`, never faked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Call {
    /// `acp.registry.list {}`: agents you can add.
    Registry,
    /// `acp.agents.install {registry_id}`.
    Install(String),
    /// `harness_updates.run {kind}`: check one harness.
    CheckHarness(String),
    /// `access.tokens.list {}`: paired devices.
    Devices,
    /// `access.exposure.get {}`: reachability strip.
    Exposure,
    /// `access.tokens.revoke {token_id}`.
    Revoke(String),
    /// `access.tokens.revoke_all {except_self: true}`.
    RevokeAll,
    /// `access.pairing.create {role, allow_elevated?,
    /// expires_in_secs?}`: mint a pairing invitation.
    PairCreate {
        /// Client role wire word.
        role: String,
        /// Elevated-access approval ticked.
        allow_elevated: bool,
        /// Token expiry seconds; `None` = never.
        expires_in_secs: Option<u64>,
    },
}

impl Call {
    /// Wire method + params, exactly as v1 sends them.
    pub fn rpc(&self) -> (&'static str, serde_json::Value) {
        use serde_json::json;
        match self {
            Self::Registry => ("acp.registry.list", json!({})),
            Self::Install(id) => ("acp.agents.install", json!({ "registry_id": id })),
            Self::CheckHarness(kind) => ("harness_updates.run", json!({ "kind": kind })),
            Self::Devices => ("access.tokens.list", json!({})),
            Self::Exposure => ("access.exposure.get", json!({})),
            Self::Revoke(id) => ("access.tokens.revoke", json!({ "token_id": id })),
            Self::RevokeAll => ("access.tokens.revoke_all", json!({ "except_self": true })),
            Self::PairCreate {
                role,
                allow_elevated,
                expires_in_secs,
            } => {
                let mut params = json!({ "role": role });
                if let Some(obj) = params.as_object_mut() {
                    if *allow_elevated && crate::features::elevated_role(role) {
                        obj.insert("allow_elevated".into(), json!(true));
                    }
                    if let Some(secs) = expires_in_secs {
                        obj.insert("expires_in_secs".into(), json!(secs));
                    }
                }
                ("access.pairing.create", params)
            }
        }
    }

    /// Reads may drop silently offline (next open re-reads);
    /// mutations must settle named.
    pub fn is_mutation(&self) -> bool {
        !matches!(self, Self::Registry | Self::Devices | Self::Exposure)
    }
}

/// One `acp.registry.list` row (AcpRegistryAgent subset
/// the grid/list paints).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryAgent {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    /// Publisher line (authors without e-mail, v1
    /// `publisherName`); empty when unlisted.
    pub publisher: String,
    /// Installable here (`install` present); else the
    /// unavailable reason paints.
    pub installable: bool,
    pub unavailable_reason: String,
    pub looks_like: Option<String>,
}

/// Popular-first registry order (v1 `POPULAR_AGENTS` +
/// `registryOrder`): popular rank, then name; a search
/// matches name, id, description and publisher.
const POPULAR_AGENTS: [&str; 12] = [
    "gemini",
    "github-copilot-cli",
    "goose",
    "qwen-code",
    "cline",
    "opencode",
    "mistral-vibe",
    "kimi-code",
    "amp-acp",
    "auggie",
    "factory-droid",
    "junie",
];

fn registry_order(agents: &[RegistryAgent], query: &str) -> Vec<RegistryAgent> {
    let q = query.trim().to_lowercase();
    let rank = |a: &RegistryAgent| {
        POPULAR_AGENTS
            .iter()
            .position(|id| *id == a.id)
            .unwrap_or(POPULAR_AGENTS.len())
    };
    let mut rows: Vec<RegistryAgent> = agents
        .iter()
        .filter(|a| {
            q.is_empty()
                || format!("{} {} {} {}", a.name, a.id, a.description, a.publisher)
                    .to_lowercase()
                    .contains(&q)
        })
        .cloned()
        .collect();
    rows.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.name.cmp(&b.name)));
    rows
}

/// One paired device (`access.tokens.list` TokenInfo
/// subset; caption precomputed at fold time).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceRow {
    pub id: String,
    pub label: String,
    /// "Operator · used 2h ago · expires Dec 23".
    pub caption: String,
    pub role: String,
    pub revoked: bool,
}

fn device_caption(v: &serde_json::Value, now_secs: i64) -> String {
    let role = match v.get("role").and_then(serde_json::Value::as_str) {
        Some("viewer") => "Viewer",
        Some("agent") => "Agent",
        Some("operator") => "Operator",
        Some("admin") => "Admin",
        Some(other) => other,
        None => "",
    };
    let used = match v.get("last_used_at").and_then(serde_json::Value::as_str) {
        Some(at) => {
            let rel = crate::rest::relative_when(at, now_secs);
            if rel.is_empty() || rel == "now" {
                "used now".to_owned()
            } else {
                format!("used {rel} ago")
            }
        }
        None => "never used".to_owned(),
    };
    let expires = v
        .get("expires_at")
        .and_then(serde_json::Value::as_str)
        .and_then(|at| {
            // "2026-12-23T…" -> "expires Dec 23" (v1 locale
            // short date; month/day are in the wire string).
            let month: usize = at.get(5..7)?.parse().ok()?;
            let day: u32 = at.get(8..10)?.parse().ok()?;
            let name = [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ]
            .get(month.wrapping_sub(1))?;
            Some(format!("expires {name} {day}"))
        });
    [
        Some(role.to_owned()).filter(|r| !r.is_empty()),
        Some(used),
        expires,
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ")
}

fn parse_devices(result: &serde_json::Value, now_secs: i64) -> Vec<DeviceRow> {
    result
        .get("tokens")
        .and_then(serde_json::Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|r| r.get("label").and_then(serde_json::Value::as_str) != Some("bootstrap"))
                .map(|r| DeviceRow {
                    id: r
                        .get("id")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    label: r
                        .get("label")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    caption: device_caption(r, now_secs),
                    role: r
                        .get("role")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    revoked: r
                        .get("revoked")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn parse_registry(result: &serde_json::Value) -> Vec<RegistryAgent> {
    result
        .get("agents")
        .and_then(serde_json::Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|r| {
                    r.get("id")
                        .and_then(serde_json::Value::as_str)
                        .is_some_and(|id| !id.is_empty())
                })
                .map(|r| {
                    let get = |k: &str| {
                        r.get(k)
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or_default()
                            .to_owned()
                    };
                    let publisher = r
                        .get("authors")
                        .and_then(serde_json::Value::as_array)
                        .map(|authors| {
                            authors
                                .iter()
                                .filter_map(serde_json::Value::as_str)
                                .map(|a| a.split('<').next().unwrap_or_default().trim().to_owned())
                                .filter(|a| !a.is_empty() && !a.contains('@'))
                                .collect::<Vec<_>>()
                                .join(", ")
                        })
                        .unwrap_or_default();
                    RegistryAgent {
                        id: get("id"),
                        name: {
                            let name = get("name");
                            if name.is_empty() { get("id") } else { name }
                        },
                        version: get("version"),
                        description: get("description"),
                        publisher,
                        installable: r.get("install").is_some_and(|v| !v.is_null()),
                        unavailable_reason: get("unavailable_reason"),
                        looks_like: r
                            .get("looks_like")
                            .and_then(serde_json::Value::as_str)
                            .filter(|v| !v.is_empty())
                            .map(str::to_owned),
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

/// "Reaches Studio, Laptop and Mini" (v1 `reachText`).
fn reach_text(names: &[String]) -> String {
    match names.len() {
        0 => "this machine".to_owned(),
        1 => names[0].clone(),
        2 | 3 => format!(
            "{} and {}",
            names[..names.len() - 1].join(", "),
            names[names.len() - 1]
        ),
        n => format!("{} and {} other machines", names[0], n - 1),
    }
}

/// Settings + requests + schedules state. Field names track
/// the v1 daemon settings keys they patch.
pub struct Settings {
    pub open: bool,
    pub schedules_open: bool,
    pub requests_open: bool,
    pub tab: usize,
    pub query: TextEdit,
    // General
    pub default_provider: usize,
    pub default_permission: usize,
    pub worktrees_default: bool,
    pub fetch_base_branch: bool,
    pub automatic_worktree_cleanup: bool,
    pub generate_titles: bool,
    pub tell_agents_about_koko: bool,
    pub ask_before_close: bool,
    pub wrap_lines: bool,
    // Appearance
    pub theme: usize, // 0 Light, 1 Dark, 2 System
    pub icon_pack: usize,
    pub mask_sensitive: bool,
    pub typeset_math: bool,
    pub autosave: bool,
    pub composer_style: usize,
    // Notifications
    pub notifications: bool,
    /// `notifications_needs_you_only` (#1480): skip
    /// finished turns, approvals/questions/failures alert.
    pub notifications_needs_you_only: bool,
    pub badge_count: bool,
    pub terminal_notifications: bool,
    /// Local pull-follow prefs (quiet hours + per-event
    /// switches + auto-follow, #1466); device-local file,
    /// loaded live in setup, defaults in seeded scenes.
    pub notify: crate::features::NotifyPrefs,
    /// Last notify-prefs save failure, named in the pane.
    pub notify_error: Option<String>,
    // Agents
    pub auto_update_harnesses: bool,
    pub check_harness_versions: bool,
    pub ask_deadlines: bool,
    pub max_active_children: usize,
    // Accounts / sharing
    pub share_codex: bool,
    pub share_opencode: bool,
    // Background
    pub save_power_on_battery: bool,
    pub keep_awake_while_working: bool,
    /// Generic switch rows on the remaining panes, by table index.
    pub extra: Vec<bool>,
    // Machines (v1 settings/Machines.tsx "Your network")
    /// Sidebar machine filter (v1 nav `machineFilter`):
    /// `None` = all machines. Written by the sidebar menu
    /// (rest `machine_menu`); the lists fold through
    /// `State::thread_on_machine`/`project_on_machine` over
    /// the `crate::machines_rpc` filter core.
    pub machine_filter: Option<String>,
    /// `settings.network.keep_reachable` from the daemon
    /// document; `None` where the document does not report
    /// it (older daemon: the row stays hidden, v1
    /// `reachableRow` null).
    pub keep_reachable: Option<bool>,
    /// `settings.network.keep_network_data` (v1: on unless
    /// explicitly off); `None` where the document has no
    /// network section (the row stays hidden).
    pub keep_network_data: Option<bool>,
    /// `network.status.follow_updates` (v1 Machines >
    /// Updates "Keep all machines on the same version");
    /// `None` until a status answer is folded into this
    /// slot — the switch paints disabled meanwhile, as v1
    /// does while `following` is undefined. Seam owed in
    /// the status fold (docs/machines-rpc.md).
    pub follow_updates: Option<bool>,
    /// Storage > Terminal command history: the clear
    /// confirm is showing (v1 `confirming`).
    pub history_confirming: bool,
    /// A `terminals.history.clear` press is awaiting its
    /// settle (v1 `clearing` busy guard).
    pub history_clearing: bool,
    /// Agent-providers sub-page (v1 AGENT_PAGES): 0 Agents
    /// (opens here), 1 Models, 2 Behavior, 3 Coordinator,
    /// 4 Updates.
    pub agent_page: usize,
    /// Kind whose executable path the chevron revealed.
    pub expanded_path: Option<String>,
    /// `disabled_providers` from the daemon document;
    /// `None` until it lands (switches stay hidden, v1).
    pub disabled_providers: Option<Vec<String>>,
    /// Harness whose update check is in flight / its note.
    pub checking: Option<String>,
    pub check_note: Option<(String, String)>,
    /// ACP registry catalog; `None` = not read yet.
    pub registry: Option<Vec<RegistryAgent>>,
    pub registry_error: Option<String>,
    pub registry_requested: bool,
    pub registry_query: TextEdit,
    pub registry_all: bool,
    /// Registry id awaiting install confirmation / in flight.
    pub install_confirm: Option<String>,
    pub installing: Option<String>,
    /// Registry ids installed this session (Added label
    /// until the re-read lands).
    pub added_agents: Vec<String>,
    // Compaction (Behavior page, settings.compaction)
    pub compaction_idle: String,
    pub compaction_tokens: Vec<(String, u64)>,
    pub compaction_background: Vec<String>,
    pub compaction_start: u64,
    pub compaction_details: bool,
    // Paired devices
    /// `access.tokens.list` rows; `None` = loading.
    pub devices: Option<Vec<DeviceRow>>,
    pub devices_error: Option<String>,
    pub devices_requested: bool,
    pub show_revoked: bool,
    /// `access.exposure.get` tailscale reach; `None` =
    /// unknown/unsupported (strip fact hidden, v1).
    pub exposure_tailscale: Option<bool>,
    // Pair dialog (v1 environments/Dialogs DeviceAccess)
    /// Dialog open over the devices pane.
    pub pair_open: bool,
    /// Selected role index into `features::PAIR_ROLES`.
    pub pair_role: usize,
    /// Selected expiry index into `features::PAIR_EXPIRY`.
    pub pair_expiry: usize,
    /// Elevated-access approval switch.
    pub pair_allow_elevated: bool,
    /// Invitation mint in flight.
    pub pair_busy: bool,
    /// Minted invitation, once the daemon answers.
    pub pair_invitation: Option<crate::features::Invitation>,
    /// Connection address shown/edited beside the code.
    pub pair_address: TextEdit,
    /// Pair dialog error line.
    pub pair_error: Option<String>,
    /// Poll deadlines (frame clock seconds) for the
    /// devices (5s) / exposure (10s) re-reads.
    pub devices_due: f64,
    pub exposure_due: f64,
    pub schedules: Vec<ScheduleRow>,
    pub open_schedule: Option<usize>,
    pub account_sel: usize,
    /// Last daemon `settings.get`/`settings.update` document;
    /// `None` in seeded scenes (patches record locally only).
    pub doc: Option<serde_json::Value>,
    /// Document the held doc was edited from (`base`).
    pub base_doc: Option<serde_json::Value>,
    /// Queued daemon writes for `poll` to drain.
    pub outbox: Vec<Out>,
    /// Daemon-shaped patch log: `key=value` per control change.
    pub patches: Vec<String>,
    pub requests: Vec<Request>,
    /// Decision kinds answered, in order.
    pub answered: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            open: false,
            schedules_open: false,
            requests_open: false,
            tab: 0,
            query: TextEdit::default(),
            default_provider: 1, // Claude Code, v1 fresh-install default
            default_permission: 0,
            worktrees_default: false,
            fetch_base_branch: true,
            automatic_worktree_cleanup: false,
            generate_titles: true,
            tell_agents_about_koko: true,
            ask_before_close: true,
            wrap_lines: true,
            theme: 0,
            icon_pack: 0,
            mask_sensitive: false,
            typeset_math: true,
            autosave: false,
            composer_style: 0,
            notifications: false,
            notifications_needs_you_only: false,
            badge_count: true,
            terminal_notifications: true,
            notify: crate::features::NotifyPrefs::default(),
            notify_error: None,
            auto_update_harnesses: false,
            check_harness_versions: true,
            ask_deadlines: true,
            max_active_children: 4,
            share_codex: true,
            share_opencode: false,
            save_power_on_battery: false,
            keep_awake_while_working: true,
            extra: (0..24).map(|i| i != 9).collect(), // 9: daemon auto-update off
            machine_filter: None,
            keep_reachable: None,
            keep_network_data: None,
            follow_updates: None,
            history_confirming: false,
            history_clearing: false,
            agent_page: 0,
            expanded_path: None,
            disabled_providers: None,
            checking: None,
            check_note: None,
            registry: None,
            registry_error: None,
            registry_requested: false,
            registry_query: TextEdit::default(),
            registry_all: false,
            install_confirm: None,
            installing: None,
            added_agents: Vec::new(),
            compaction_idle: "when_you_return".to_owned(),
            compaction_tokens: Vec::new(),
            compaction_background: Vec::new(),
            compaction_start: 75,
            compaction_details: false,
            devices: None,
            devices_error: None,
            devices_requested: false,
            show_revoked: false,
            exposure_tailscale: None,
            pair_open: false,
            pair_role: 1, // Agent, v1 default
            pair_expiry: 0,
            pair_allow_elevated: false,
            pair_busy: false,
            pair_invitation: None,
            pair_address: TextEdit::default(),
            pair_error: None,
            devices_due: 0.0,
            exposure_due: 0.0,
            schedules: seed_schedules(),
            open_schedule: None,
            account_sel: 0,
            doc: None,
            base_doc: None,
            outbox: Vec::new(),
            patches: Vec::new(),
            requests: Vec::new(),
            answered: Vec::new(),
        }
    }
}

impl Settings {
    pub fn tab_label(&self) -> &'static str {
        TABS[self.tab.min(TABS.len() - 1)].label
    }

    fn patch(&mut self, key: &str, value: &str) {
        self.patches.push(format!("{key}={value}"));
        if let Some(doc) = &mut self.doc {
            apply_patch_to_doc(doc, key, value);
            self.outbox.push(Out::SettingsDoc);
        }
    }

    /// Adopts a daemon settings document: known fields land
    /// in the pane controls, the document itself is kept as
    /// the `settings.update` base for later writes.
    pub fn apply_doc(&mut self, doc: serde_json::Value) {
        let get_bool = |key: &str| doc.get(key).and_then(serde_json::Value::as_bool);
        if let Some(v) = get_bool("worktrees_default") {
            self.worktrees_default = v;
        }
        if let Some(v) = get_bool("generate_titles") {
            self.generate_titles = v;
        }
        if let Some(v) = get_bool("tell_agents_about_koko") {
            self.tell_agents_about_koko = v;
        }
        if let Some(v) = get_bool("notifications") {
            self.notifications = v;
        }
        if let Some(v) = get_bool("notifications_needs_you_only") {
            self.notifications_needs_you_only = v;
        }
        if let Some(v) = get_bool("terminal_notifications") {
            self.terminal_notifications = v;
        }
        if let Some(v) = get_bool("auto_update_harnesses") {
            self.auto_update_harnesses = v;
        }
        if let Some(kind) = doc
            .get("default_provider")
            .and_then(serde_json::Value::as_str)
            && let Some(i) = AGENT_KINDS.iter().position(|k| *k == kind)
        {
            self.default_provider = i;
        }
        if let Some(mode) = doc
            .get("default_permission_mode")
            .and_then(serde_json::Value::as_str)
            && let Some(i) = PERMISSION_WIRE.iter().position(|m| *m == mode)
        {
            self.default_permission = i;
        }
        // Machines "Your network" rows (v1 Machines.tsx):
        // keep-reachable only where the daemon reports it,
        // keep-network-data on unless explicitly off, both
        // hidden without a network section.
        if let Some(network) = doc.get("network").filter(|n| n.is_object()) {
            self.keep_reachable = network
                .get("keep_reachable")
                .and_then(serde_json::Value::as_bool);
            self.keep_network_data =
                Some(network.get("keep_network_data") != Some(&serde_json::Value::Bool(false)));
        }
        if let Some(n) = doc
            .pointer("/orchestration/max_active_children")
            .and_then(serde_json::Value::as_u64)
        {
            self.max_active_children = usize::try_from(n).unwrap_or(4).clamp(1, 16);
        }
        if let Some(list) = doc
            .get("disabled_providers")
            .and_then(serde_json::Value::as_array)
        {
            self.disabled_providers = Some(
                list.iter()
                    .filter_map(serde_json::Value::as_str)
                    .map(str::to_owned)
                    .collect(),
            );
        } else if doc.get("disabled_providers").is_none() && doc.is_object() {
            // Older daemon without the field: v1 still shows
            // switches once settings land (empty = all on).
            self.disabled_providers = Some(Vec::new());
        }
        if let Some(c) = doc.get("compaction").filter(|c| c.is_object()) {
            if let Some(idle) = c.get("idle").and_then(serde_json::Value::as_str) {
                self.compaction_idle = idle.to_owned();
            }
            if let Some(map) = c
                .get("auto_compact_tokens")
                .and_then(serde_json::Value::as_object)
            {
                self.compaction_tokens = map
                    .iter()
                    .filter_map(|(k, v)| v.as_u64().map(|n| (k.clone(), n)))
                    .collect();
            }
            if let Some(list) = c.get("background").and_then(serde_json::Value::as_array) {
                self.compaction_background = list
                    .iter()
                    .filter_map(serde_json::Value::as_str)
                    .map(str::to_owned)
                    .collect();
            }
            if let Some(n) = c
                .get("background_start_percent")
                .and_then(serde_json::Value::as_u64)
            {
                self.compaction_start = n.clamp(50, 95);
            }
        }
        self.base_doc = Some(doc.clone());
        self.doc = Some(doc);
    }

    /// Queues one settings-pane call for `poll` to drain.
    pub fn queue_call(&mut self, call: Call) {
        self.outbox.push(Out::Call(call));
    }

    /// Folds one settled settings-pane call. Errors land as
    /// named lines on their surface; nothing is faked.
    pub fn apply_call(&mut self, call: &Call, result: Result<serde_json::Value, String>) {
        match (call, result) {
            (Call::Registry, Ok(value)) => {
                self.registry = Some(parse_registry(&value));
                self.registry_error = None;
            }
            (Call::Registry, Err(reason)) => {
                self.registry_error = Some(reason);
                self.registry_requested = false;
            }
            (Call::Install(id), Ok(_)) => {
                self.installing = None;
                self.install_confirm = None;
                if !self.added_agents.contains(id) {
                    self.added_agents.push(id.clone());
                }
                self.registry_requested = true;
                self.queue_call(Call::Registry);
            }
            (Call::Install(_), Err(reason)) => {
                self.installing = None;
                self.registry_error = Some(reason);
            }
            (Call::CheckHarness(kind), Ok(_)) => {
                self.checking = None;
                self.check_note = Some((kind.clone(), "Check started".to_owned()));
            }
            (Call::CheckHarness(kind), Err(reason)) => {
                self.checking = None;
                self.check_note = Some((kind.clone(), reason));
            }
            (Call::Devices, Ok(value)) => {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
                self.devices = Some(parse_devices(&value, now));
                self.devices_error = None;
            }
            (Call::Devices, Err(reason)) => {
                self.devices_error = Some(reason);
                self.devices_requested = false;
            }
            (Call::Exposure, Ok(value)) => {
                self.exposure_tailscale =
                    value.get("tailscale").and_then(serde_json::Value::as_bool);
            }
            // Exposure is a strip fact: a daemon without it
            // just keeps the fact hidden (v1 swallows).
            (Call::Exposure, Err(_)) => {}
            (Call::Revoke(id), Ok(_)) => {
                if let Some(rows) = &mut self.devices {
                    for row in rows.iter_mut().filter(|r| &r.id == id) {
                        row.revoked = true;
                    }
                }
            }
            (Call::RevokeAll, Ok(_)) => {
                if let Some(rows) = &mut self.devices {
                    for row in rows.iter_mut() {
                        row.revoked = true;
                    }
                }
            }
            (Call::Revoke(_) | Call::RevokeAll, Err(reason)) => {
                self.devices_error = Some(reason);
            }
            (Call::PairCreate { .. }, Ok(value)) => {
                self.pair_busy = false;
                match crate::features::parse_invitation(&value) {
                    Some(invitation) => {
                        self.pair_address = TextEdit::new(crate::features::suggested_address(
                            &invitation.endpoints,
                        ));
                        self.pair_invitation = Some(invitation);
                        self.pair_error = None;
                        // The new device lands in the list
                        // behind the dialog once claimed.
                        self.queue_call(Call::Devices);
                    }
                    None => {
                        self.pair_error = Some(
                            "The daemon answered pairing in a shape this build cannot read."
                                .to_owned(),
                        );
                    }
                }
            }
            (Call::PairCreate { .. }, Err(reason)) => {
                self.pair_busy = false;
                self.pair_error = Some(format!("Couldn't create the invitation. {reason}"));
            }
        }
    }

    /// Re-read cadence while a pane is open (v1: devices
    /// 5s, exposure 10s; registry once on entry). Called
    /// from `poll` with the frame clock; only connected
    /// panes queue, seeded scenes never fetch.
    pub fn tick(&mut self, now: f64, connected: On) {
        if !self.open || connected == On::No {
            return;
        }
        match TABS[self.tab.min(TABS.len() - 1)].id {
            "agents" if self.agent_page == 0 => {
                if self.registry.is_none() && !self.registry_requested {
                    self.registry_requested = true;
                    self.queue_call(Call::Registry);
                }
            }
            "devices" => {
                if now >= self.devices_due {
                    self.devices_due = now + 5.0;
                    self.devices_requested = true;
                    self.queue_call(Call::Devices);
                }
                if now >= self.exposure_due {
                    self.exposure_due = now + 10.0;
                    self.queue_call(Call::Exposure);
                }
            }
            _ => {}
        }
    }

    /// Seeded providers scene data (settings-agents snap):
    /// installed rows with versions/paths, the registry
    /// catalog (37, v1 fixture count), switches live.
    /// Scene-only; live panes read the daemon.
    pub fn seed_agents(&mut self) {
        self.disabled_providers = Some(Vec::new());
        self.compaction_background = vec!["claude-code".to_owned()];
        self.compaction_tokens = vec![("codex".to_owned(), 200_000)];
        let popular: [(&str, &str, &str, &str); 6] = [
            (
                "gemini",
                "Gemini CLI",
                "Google",
                "Google's open-source AI agent for the terminal.",
            ),
            (
                "github-copilot-cli",
                "GitHub Copilot CLI",
                "GitHub",
                "Copilot in your terminal, with your GitHub context.",
            ),
            (
                "goose",
                "Goose",
                "Block",
                "An open-source agent that runs tasks on your machine.",
            ),
            (
                "qwen-code",
                "Qwen Code",
                "Alibaba",
                "Qwen models for coding in the terminal.",
            ),
            (
                "cline",
                "Cline",
                "Cline",
                "An autonomous coding agent in your editor and terminal.",
            ),
            (
                "opencode",
                "OpenCode",
                "SST",
                "The open-source coding agent for the terminal.",
            ),
        ];
        let mut agents: Vec<RegistryAgent> = popular
            .iter()
            .map(|(id, name, publisher, desc)| RegistryAgent {
                id: (*id).to_owned(),
                name: (*name).to_owned(),
                version: "1.0.0".to_owned(),
                description: (*desc).to_owned(),
                publisher: (*publisher).to_owned(),
                installable: true,
                unavailable_reason: String::new(),
                looks_like: None,
            })
            .collect();
        for i in 7..=37 {
            agents.push(RegistryAgent {
                id: format!("agent-{i}"),
                name: format!("Agent {i}"),
                version: "1.0.0".to_owned(),
                description: "A coding agent from the registry.".to_owned(),
                publisher: String::new(),
                installable: true,
                unavailable_reason: String::new(),
                looks_like: None,
            });
        }
        self.registry = Some(agents);
        self.registry_requested = true;
    }

    /// Seeded paired-devices scene (settings-devices snap):
    /// two active devices, one revoked, Tailscale reach.
    pub fn seed_devices(&mut self) {
        self.devices = Some(vec![
            DeviceRow {
                id: "seed-phone".to_owned(),
                label: "Grope's iPhone".to_owned(),
                caption: "Operator · used 2h ago · expires Jan 22".to_owned(),
                role: "operator".to_owned(),
                revoked: false,
            },
            DeviceRow {
                id: "seed-tablet".to_owned(),
                label: "iPad".to_owned(),
                caption: "Viewer · used 3d ago".to_owned(),
                role: "viewer".to_owned(),
                revoked: false,
            },
            DeviceRow {
                id: "seed-old".to_owned(),
                label: "Old phone".to_owned(),
                caption: "Operator · never used".to_owned(),
                role: "operator".to_owned(),
                revoked: true,
            },
        ]);
        self.devices_requested = true;
        self.exposure_tailscale = Some(true);
    }

    /// Answer the front request with option `i`; the queue
    /// advances and the decision kind is recorded.
    pub fn answer(&mut self, i: usize) {
        if self.requests.is_empty() {
            return;
        }
        let front = self.requests.remove(0);
        let kind = front
            .options
            .get(i)
            .map_or("decline", |(_, kind)| kind.as_str())
            .to_owned();
        self.outbox.push(Out::Respond {
            id: front.id,
            decision: if kind == "decline" {
                "deny".to_owned()
            } else {
                kind.clone()
            },
        });
        self.answered.push(kind);
        if self.requests.is_empty() {
            self.requests_open = false;
        }
    }

    /// Tab indices matching the search query (label + keywords;
    /// v1 also ranks sections/controls — owed).
    pub fn visible_tabs(&self) -> Vec<usize> {
        let q = self.query.text.trim().to_lowercase();
        TABS.iter()
            .enumerate()
            .filter(|(_, tab)| {
                q.is_empty()
                    || tab.label.to_lowercase().contains(&q)
                    || tab.keywords.contains(&q)
                    || tab.desc.to_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect()
    }
}

/// Writes one recorded patch into the settings document at
/// its v1 field. Keys with no daemon field (appearance,
/// icon pack, local rows) stay local records only.
fn apply_patch_to_doc(doc: &mut serde_json::Value, key: &str, value: &str) {
    let Some(obj) = doc.as_object_mut() else {
        return;
    };
    let boolean = |v: &str| serde_json::Value::Bool(v == "true");
    match key {
        "worktrees_default"
        | "generate_titles"
        | "tell_agents_about_koko"
        | "notifications"
        | "notifications_needs_you_only"
        | "terminal_notifications"
        | "auto_update_harnesses" => {
            obj.insert(key.to_owned(), boolean(value));
        }
        "default_provider" => {
            if let Some(i) = AGENTS.iter().position(|a| *a == value) {
                obj.insert(
                    key.to_owned(),
                    serde_json::Value::String(AGENT_KINDS[i].to_owned()),
                );
            }
        }
        "default_permission_mode" => {
            if let Some(i) = PERMISSION_LABELS.iter().position(|m| *m == value) {
                obj.insert(
                    key.to_owned(),
                    serde_json::Value::String(PERMISSION_WIRE[i].to_owned()),
                );
            }
        }
        "network.keep_network_data" => {
            // v1 updateSettings({network: {...network,
            // keep_network_data}}): nested, siblings kept.
            if let Some(network) = obj
                .get_mut("network")
                .and_then(serde_json::Value::as_object_mut)
            {
                network.insert("keep_network_data".to_owned(), boolean(value));
            }
        }
        "max_active_children" => {
            if let Ok(n) = value.parse::<u64>()
                && let Some(orch) = obj
                    .get_mut("orchestration")
                    .and_then(serde_json::Value::as_object_mut)
            {
                orch.insert(key.to_owned(), serde_json::Value::from(n));
            }
        }
        "disabled_providers" => {
            let list: Vec<serde_json::Value> = value
                .split(',')
                .filter(|k| !k.is_empty())
                .map(|k| serde_json::Value::String(k.to_owned()))
                .collect();
            obj.insert(key.to_owned(), serde_json::Value::Array(list));
        }
        "compaction.idle"
        | "compaction.background"
        | "compaction.background_start_percent"
        | "compaction.auto_compact_tokens" => {
            let compaction = obj
                .entry("compaction".to_owned())
                .or_insert_with(|| serde_json::json!({ "idle": "when_you_return" }));
            if let Some(c) = compaction.as_object_mut() {
                match key {
                    "compaction.idle" => {
                        c.insert(
                            "idle".to_owned(),
                            serde_json::Value::String(value.to_owned()),
                        );
                    }
                    "compaction.background" => {
                        let list: Vec<serde_json::Value> = value
                            .split(',')
                            .filter(|k| !k.is_empty())
                            .map(|k| serde_json::Value::String(k.to_owned()))
                            .collect();
                        c.insert("background".to_owned(), serde_json::Value::Array(list));
                    }
                    "compaction.background_start_percent" => {
                        if let Ok(n) = value.parse::<u64>() {
                            c.insert(
                                "background_start_percent".to_owned(),
                                serde_json::Value::from(n),
                            );
                        }
                    }
                    _ => {
                        // value is "kind=tokens" or "kind=".
                        if let Some((kind, tokens)) = value.split_once('=') {
                            let map = c
                                .entry("auto_compact_tokens".to_owned())
                                .or_insert_with(|| serde_json::json!({}));
                            if let Some(map) = map.as_object_mut() {
                                if let Ok(n) = tokens.parse::<u64>() {
                                    map.insert(kind.to_owned(), serde_json::Value::from(n));
                                } else {
                                    map.remove(kind);
                                }
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

/// v1 PERMISSION_LABEL / PERMISSION_HINT (shared/lib/format).
const PERMISSION_LABELS: [&str; 4] = ["Supervised", "Accept edits", "Auto", "Full access"];
const PERMISSION_HINTS: [&str; 4] = [
    "Asks before every edit, command, and network call.",
    "Edits files freely. Asks before commands and network calls.",
    "The agent decides and only asks when unsure.",
    "Never asks. Use in a sandbox or a worktree.",
];

/// v1 settings card fill: ink wash over content (measured
/// 235,234,228 light, 32,32,32 dark), not the white popover
/// card (`t.card` is 32,32,31).
fn card_fill(t: Tokens) -> Color {
    if t.dark {
        hue(0x0020_2020)
    } else {
        hue(0x00EB_EAE4)
    }
}

fn accent(t: Tokens) -> Color {
    t.accent()
}

fn accent_fg(t: Tokens) -> Color {
    t.accent_fg()
}

/// v1 kit Switch: 32x20, 16 thumb (dark on lime), travel 12.
/// Switch position (clippy: no raw bool params in this crate).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum On {
    Yes,
    No,
}

impl From<bool> for On {
    fn from(on: bool) -> Self {
        if on { Self::Yes } else { Self::No }
    }
}

fn switch(key: &str, on: On, t: Tokens, on_press: impl Fn(&mut State) + 'static) -> El {
    let on = on == On::Yes;
    let track = if on {
        accent(t)
    } else if t.dark {
        hue(0x004A_4A4A)
    } else {
        hue(0x00D4_D4D4)
    };
    el().key(key.to_owned())
        .role("switch")
        .label(key.to_owned())
        .a11y_selected(on)
        .size(32.0, 20.0)
        .radius(10.0)
        .fill(track)
        .hover(track)
        .on_press(on_press)
        .child(
            el().size(16.0, 16.0)
                .radius(8.0)
                .fill(if on { t.on_accent() } else { Color::WHITE })
                .border(0.5, Color::BLACK.alpha(0.12))
                .shadow(1.0, 2.0, Color::BLACK.alpha(0.18))
                .absolute(if on { 14.0 } else { 2.0 }, 2.0),
        )
}

/// Select trigger (v1 SelectTrigger): control fill, 14 label,
/// 12 chevron at 50%. First slice cycles on press; the picker
/// menu popover is owed.
fn select(key: &str, value: &str, t: Tokens, on_press: impl Fn(&mut State) + 'static) -> El {
    select_mark(key, value, None, t, on_press)
}

/// Select with a leading provider mark (v1 default-agent
/// trigger carries the agent glyph).
fn select_mark(
    key: &str,
    value: &str,
    mark: Option<(&'static Icon, Color)>,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let mut trigger = row()
        .key(key.to_owned())
        .role("button")
        .label(value.to_owned())
        .h(28.0)
        .items_center()
        .gap(6.0)
        .pl(12.0)
        .pr(10.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.075 } else { 0.05 }))
        .hover(t.wash(0.08))
        .on_press(on_press);
    if let Some((glyph, color)) = mark {
        trigger = trigger.child(icon(glyph, 14.0).color(color));
    }
    trigger
        .child(label(value, 13.5, 400.0, t.text).truncate())
        .child(icon(&CHEV_D, 12.0).color(accent(t)))
}

/// v1 `Intl.NumberFormat()` grouping for the Storage
/// history counts ("1,234 of 5,000 kept").
fn format_count(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Storage > Terminal command history description (v1
/// Storage.tsx `CommandHistory`): the kept-count line once
/// `terminals.history.list` has answered, the plain line
/// while it has not.
fn history_desc(total: Option<(u32, u32)>) -> String {
    match total {
        Some((total, cap)) => format!(
            "{} of {} kept on this computer. Commands run in Koko terminals, with their exit status; secret-looking commands are masked in lists.",
            format_count(total),
            format_count(cap),
        ),
        None => {
            "Commands run in Koko terminals, with their exit status. They stay on this computer."
                .to_owned()
        }
    }
}

/// Whether the clear press is still awaiting its settle:
/// busy from the press until the fold reports zero kept or
/// a named failure (v1 `clearing`, cleared in `finally`).
fn history_clear_busy(clearing: On, total: Option<(u32, u32)>, failed: On) -> bool {
    clearing == On::Yes && failed == On::No && total.is_none_or(|(total, _)| total > 0)
}

impl Settings {
    /// "Clear all" pressed: true when the caller should
    /// queue `terminals.history.clear` (v1 guard: no client
    /// or already clearing = no call).
    fn press_clear_history(&mut self, connected: On) -> bool {
        if connected == On::No || self.history_clearing {
            return false;
        }
        self.history_clearing = true;
        true
    }
}

/// Destructive button (v1 kit Button `destructive`: red
/// tint fill, red 600 label; busy drops to the disabled
/// paint and never reacts).
fn destructive_button(
    key: &str,
    text: &str,
    busy: On,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let busy = busy == On::Yes;
    let (fill, fg) = if busy {
        (t.wash(0.035), t.dim(0.45))
    } else if t.dark {
        (hue(0x00FF_5C54).alpha(0.18), hue(0x00FF_8A83))
    } else {
        (hue(0x00E0_2E2A).alpha(0.10), hue(0x00C4_2520))
    };
    let mut el = row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .px(12.0)
        .radius(8.0)
        .fill(fill)
        .child(label(text, 13.0, 600.0, fg));
    if !busy {
        el = el
            .hover(if t.dark {
                hue(0x00FF_5C54).alpha(0.25)
            } else {
                hue(0x00E0_2E2A).alpha(0.15)
            })
            .on_press(on_press);
    }
    el
}

/// Ghost button (v1 kit Button `ghost`: no fill until
/// hover, secondary label).
fn ghost_button(key: &str, text: &str, t: Tokens, on_press: impl Fn(&mut State) + 'static) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .px(12.0)
        .radius(8.0)
        .hover(t.wash(0.06))
        .on_press(on_press)
        .child(label(text, 13.0, 500.0, t.dim(0.68)))
}

/// Disabled secondary button (v1 kit Button `disabled`:
/// disabled fill + tertiary label, never reacts).
fn disabled_button(key: &str, text: &str, t: Tokens) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .px(12.0)
        .radius(8.0)
        .fill(t.wash(0.035))
        .child(label(text, 13.0, 500.0, t.dim(0.45)))
}

/// Small secondary button (v1 kit Button sm, secondary fill).
fn button(key: &str, text: &str, t: Tokens, on_press: impl Fn(&mut State) + 'static) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .px(12.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.075 } else { 0.05 }))
        .hover(t.wash(0.09))
        .on_press(on_press)
        .child(label(text, 13.0, 500.0, t.text))
}

/// One settings row: title 14/500 + description 14 secondary
/// (max 451, wraps), control trailing. Pad 18/16, gap 20.
fn setting_row(title: &str, desc: &str, control: El, t: Tokens) -> El {
    let mut text_col = col().grow(1.0).shrink().gap(4.0);
    if !title.is_empty() {
        text_col = text_col.child(
            label(title, 14.0, 500.0, t.text)
                .font(font(14.0, 500.0).lh(21.0))
                .wrap(),
        );
    }
    if !desc.is_empty() {
        text_col = text_col.child(
            label(desc, 14.0, 400.0, t.dim(0.62))
                .font(font(14.0, 400.0).lh(22.4))
                .wrap()
                .w(451.0)
                .shrink(),
        );
    }
    row()
        .items_center()
        .gap(20.0)
        .px(18.0)
        .py(16.0)
        .child(text_col)
        .child(control)
}

/// Title-only row at the accounts detail pitch (44, pad
/// 11/18 measured), tighter than `setting_row`.
fn compact_row(title: &str, control: El, t: Tokens) -> El {
    row()
        .items_center()
        .gap(20.0)
        .px(18.0)
        .py(11.0)
        .child(
            label(title, 14.0, 500.0, t.text)
                .font(font(14.0, 500.0).lh(21.0))
                .grow(1.0),
        )
        .child(control)
}

/// Titled card of rows; divider between rows (v1 draws the
/// card per row, same paint).
fn section(title: &str, rows: Vec<El>, t: Tokens) -> El {
    section_trailing(title, None, rows, t)
}

fn section_trailing(title: &str, trailing: Option<El>, rows: Vec<El>, t: Tokens) -> El {
    let mut card = col()
        .radius(12.0)
        .fill(card_fill(t))
        .border(1.0, t.wash(0.09))
        .clip_rounded(12.0);
    for (i, row_el) in rows.into_iter().enumerate() {
        if i > 0 {
            // v1 draws the card per row: the divider is the
            // next row's full-width top border, not an inset rule.
            card = card.child(el().h(1.0).fill(t.wash(0.09)));
        }
        card = card.child(row_el);
    }
    // v1 Section header: min-height 24 + margin-bottom 12
    // (Rune `h` is the border box, padding included).
    let mut header = row()
        .h(36.0)
        .pb(12.0)
        .items_center()
        .child(label(title, 14.0, 600.0, t.text).pl(2.0).grow(1.0));
    if let Some(trailing) = trailing {
        header = header.child(trailing);
    }
    col().pb(30.0).child(header).child(card)
}

/// Switch row bound to a named boolean field via a setter
/// closure index: `field` selects the slot in `apply_toggle`.
fn value_of(st: &Settings, key: &str) -> bool {
    match key {
        "worktrees_default" => st.worktrees_default,
        "fetch_base_branch" => st.fetch_base_branch,
        "automatic_worktree_cleanup" => st.automatic_worktree_cleanup,
        "generate_titles" => st.generate_titles,
        "tell_agents_about_koko" => st.tell_agents_about_koko,
        "ask_before_close" => st.ask_before_close,
        "wrap_lines" => st.wrap_lines,
        "mask_sensitive" => st.mask_sensitive,
        "typeset_math" => st.typeset_math,
        "autosave" => st.autosave,
        "notifications" => st.notifications,
        "notifications_needs_you_only" => st.notifications_needs_you_only,
        "badge_count" => st.badge_count,
        "terminal_notifications" => st.terminal_notifications,
        "auto_update_harnesses" => st.auto_update_harnesses,
        "check_harness_versions" => st.check_harness_versions,
        "ask_deadlines" => st.ask_deadlines,
        "share_codex" => st.share_codex,
        "share_opencode" => st.share_opencode,
        "save_power_on_battery" => st.save_power_on_battery,
        "keep_awake_while_working" => st.keep_awake_while_working,
        _ => false,
    }
}

fn switch_row(title: &str, desc: &str, key: &'static str, st: &Settings, t: Tokens) -> El {
    setting_row(
        title,
        desc,
        switch(
            &format!("settings-{key}"),
            value_of(st, key).into(),
            t,
            move |s: &mut State| {
                apply_toggle(&mut s.settings, key);
            },
        ),
        t,
    )
}

/// Field dispatch for switch rows: one place maps the daemon
/// key to its slot, so rows stay declarative.
fn apply_toggle(st: &mut Settings, key: &str) {
    // Split borrows: take the patch after flipping the slot.
    let value = match key {
        "worktrees_default" => flip(&mut st.worktrees_default),
        "fetch_base_branch" => flip(&mut st.fetch_base_branch),
        "automatic_worktree_cleanup" => flip(&mut st.automatic_worktree_cleanup),
        "generate_titles" => flip(&mut st.generate_titles),
        "tell_agents_about_koko" => flip(&mut st.tell_agents_about_koko),
        "ask_before_close" => flip(&mut st.ask_before_close),
        "wrap_lines" => flip(&mut st.wrap_lines),
        "mask_sensitive" => flip(&mut st.mask_sensitive),
        "typeset_math" => flip(&mut st.typeset_math),
        "autosave" => flip(&mut st.autosave),
        "notifications" => flip(&mut st.notifications),
        "notifications_needs_you_only" => flip(&mut st.notifications_needs_you_only),
        "badge_count" => flip(&mut st.badge_count),
        "terminal_notifications" => flip(&mut st.terminal_notifications),
        "auto_update_harnesses" => flip(&mut st.auto_update_harnesses),
        "check_harness_versions" => flip(&mut st.check_harness_versions),
        "ask_deadlines" => flip(&mut st.ask_deadlines),
        "share_codex" => flip(&mut st.share_codex),
        "share_opencode" => flip(&mut st.share_opencode),
        "save_power_on_battery" => flip(&mut st.save_power_on_battery),
        "keep_awake_while_working" => flip(&mut st.keep_awake_while_working),
        _ => return,
    };
    st.patch(key, value);
}

fn flip(slot: &mut bool) -> &'static str {
    *slot = !*slot;
    if *slot { "true" } else { "false" }
}

/// Generic switch row for panes whose daemon wiring is a
/// later slice; still records its patch locally.
fn extra_row(idx: usize, title: &str, desc: &str, st: &Settings, t: Tokens) -> El {
    let on = st.extra.get(idx).copied().unwrap_or(true);
    setting_row(
        title,
        desc,
        switch(
            &format!("settings-extra-{idx}"),
            on.into(),
            t,
            move |s: &mut State| {
                if let Some(slot) = s.settings.extra.get_mut(idx) {
                    let value = flip(slot);
                    s.settings.patch(&format!("extra_{idx}"), value);
                }
            },
        ),
        t,
    )
}

fn value_row(title: &str, desc: &str, value: &str, t: Tokens) -> El {
    setting_row(title, desc, label(value, 14.0, 400.0, t.dim(0.62)), t)
}

/// Nav glyph hues: v1's icon-pack glyphs paint in colour
/// (the ref nav is not monochrome); nearest hue per tab.
fn tab_hue(id: &str, t: Tokens) -> Color {
    match id {
        "appearance" | "notifications" | "projects" => hue(0x00FF_C740),
        "keyboard" => hue(0x005F_CF8C),
        "plugins" => hue(0x00FF_8DB6),
        "tools" => t.dim(0.75),
        _ => hue(0x004B_A8F5),
    }
}

/// Settings nav column (256, panel fill).
fn nav(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    let col_ = col()
        .key("settings-nav")
        .w(256.0)
        .h_full()
        .px(6.0)
        .pt(8.0)
        .pb(12.0)
        .fill(t.sidebar)
        .corners([12.0, 0.0, 0.0, 12.0])
        .child(
            row()
                .key("settings-back")
                .role("button")
                .label("Back to workspace")
                .h(28.0)
                .items_center()
                .gap(8.0)
                .pl(8.0)
                .radius(8.0)
                .hover(t.wash(0.037))
                .on_press(|s: &mut State| s.settings.open = false)
                .child(icon(&ARROW_L, 17.0).color(t.pack(0x006C_B4EE)))
                .child(label("Back to workspace", 14.0, 400.0, t.text)),
        )
        .child(
            row()
                .key("settings-search")
                .h(28.0)
                .items_center()
                .gap(6.0)
                .pl(8.0)
                .mt(9.0)
                .mb(8.0)
                .radius(8.0)
                .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
                .child(
                    el().size(14.0, 14.0)
                        .center()
                        .child(icon(&SEARCH, 16.0).color(t.pack(0x00FA_CE63))),
                )
                .child(
                    text_input(&st.query, font(14.0, 400.0))
                        .key("settings-search-input")
                        .label("Search settings")
                        .color(t.text)
                        .placeholder("Search settings…".to_owned(), t.dim(0.5))
                        .on_edit(|s: &mut State| &mut s.settings.query)
                        .grow(1.0)
                        .shrink(),
                ),
        );
    let visible = st.visible_tabs();
    let mut list = col().key("settings-tabs").shrink().min_h(0.0);
    let mut last_group = "";
    for i in visible {
        let tab = &TABS[i];
        if st.query.text.trim().is_empty() && tab.group != last_group {
            last_group = tab.group;
            list = list.child(
                label(tab.group, 14.0, 500.0, t.dim(0.62))
                    .pl(8.0)
                    .pt(if i == 0 { 4.0 } else { 16.0 })
                    .h(if i == 0 { 33.0 } else { 45.0 }),
            );
        }
        let selected = i == st.tab;
        list = list.child(
            row()
                .key(format!("settings-tab-{}", tab.id))
                .role("button")
                .label(tab.label.to_owned())
                .a11y_selected(selected)
                .h(28.0)
                .mb(2.0)
                .items_center()
                .gap(8.0)
                .px(8.0)
                .radius(6.0)
                // Selected pill measured 223 light / 38 dark
                // over the 231/30 nav: wash 0.037, not a
                // stronger dark-only fill.
                .fill(if selected {
                    t.wash(0.037)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.037))
                .on_press(move |s: &mut State| {
                    s.settings.tab = i;
                    s.settings.query = TextEdit::default();
                    if i == MACHINES_TAB {
                        // v1 machines-tab fetch on entry.
                        s.rest
                            .queue_machine(crate::machines_rpc::MachineAction::Refresh);
                    }
                    if i == STORAGE_TAB {
                        // v1 Storage mounts CommandHistory:
                        // fresh confirm state + the kept-count
                        // ask (unscoped; the panel re-asks its
                        // own scope when it opens).
                        s.settings.history_confirming = false;
                        s.settings.history_clearing = false;
                        let asked = s
                            .rest
                            .term
                            .outbox
                            .iter()
                            .any(|out| matches!(out, crate::terminal::Out::History { .. }));
                        if s.client.is_some() && !asked {
                            s.rest.term.outbox.push(crate::terminal::Out::History {
                                thread_id: None,
                                query: None,
                                failures_only: false,
                            });
                        }
                    }
                })
                .child(
                    el().size(16.0, 16.0)
                        .center()
                        .child(icon(tab.glyph, 16.0).color(tab_hue(tab.id, t))),
                )
                .child(label(tab.label, 14.0, 400.0, t.text).truncate()),
        );
    }
    if st.visible_tabs().is_empty() {
        list = list.child(
            label(
                &format!("No settings match “{}”.", st.query.text.trim()),
                14.0,
                400.0,
                t.dim(0.62),
            )
            .pl(8.0)
            .pt(8.0)
            .wrap(),
        );
    }
    col_.child(list.scroll(ScrollSpec::default()).shrink().min_h(0.0))
        .child(el().grow(1.0))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .px(8.0)
                .pt(8.0)
                .child(el().size(6.0, 6.0).radius(3.0).fill(t.dim(0.29)))
                .child(label("This computer", 14.0, 400.0, t.dim(0.62))),
        )
}

fn general_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    vec![
        section(
            "New threads",
            vec![
                setting_row(
                    "Default agent",
                    "Used when you start a thread from a project.",
                    select_mark(
                        "settings-default-agent",
                        AGENTS[st.default_provider],
                        Some((&SUN, hue(0x00D9_7757))),
                        t,
                        |s: &mut State| {
                            s.settings.default_provider =
                                (s.settings.default_provider + 1) % AGENTS.len();
                            let name = AGENTS[s.settings.default_provider];
                            s.settings.patch("default_provider", name);
                        },
                    ),
                    t,
                ),
                setting_row(
                    "Default permissions",
                    PERMISSION_HINTS[st.default_permission],
                    select(
                        "settings-permissions",
                        PERMISSION_LABELS[st.default_permission],
                        t,
                        |s: &mut State| {
                            s.settings.default_permission =
                                (s.settings.default_permission + 1) % PERMISSION_MODES.len();
                            let name = PERMISSION_LABELS[s.settings.default_permission];
                            s.settings.patch("default_permission_mode", name);
                        },
                    ),
                    t,
                ),
                switch_row(
                    "Use a worktree for new threads",
                    "Each thread gets its own branch and folder. Projects can override this.",
                    "worktrees_default",
                    st,
                    t,
                ),
            ],
            t,
        ),
        section(
            "Worktrees",
            vec![
                switch_row(
                    "Fetch the base branch for new worktrees",
                    "A new worktree starts from the newest remote commit when the local base branch is only behind it. A slow or unreachable remote never blocks a chat.",
                    "fetch_base_branch",
                    st,
                    t,
                ),
                switch_row(
                    "Remove eligible archived worktrees",
                    "Automatically remove clean, merged worktrees after archiving. Keeps branches and conversation history; continuing restores the folder.",
                    "automatic_worktree_cleanup",
                    st,
                    t,
                ),
            ],
            t,
        ),
        section(
            "Threads",
            vec![
                switch_row(
                    "Generate thread titles",
                    "Names the thread from its first message using the agent.",
                    "generate_titles",
                    st,
                    t,
                ),
                switch_row(
                    "Tell agents about Koko",
                    "Adds a short guide to new agent sessions: how to show images, link notes and tasks, and reach other threads.",
                    "tell_agents_about_koko",
                    st,
                    t,
                ),
                switch_row(
                    "Ask before closing while threads work",
                    "Agents keep going after the window closes. The prompt lists them and offers to stop them.",
                    "ask_before_close",
                    st,
                    t,
                ),
            ],
            t,
        ),
        section(
            "Files",
            vec![switch_row(
                "Wrap lines",
                "Long lines in file tabs wrap at the tab's width. Off, they scroll sideways.",
                "wrap_lines",
                st,
                t,
            )],
            t,
        ),
    ]
}

/// Segmented control (v1 kit Segmented): track wash, thumb
/// accent wash + accent-fg label.
fn segmented(
    key: &str,
    options: &[&'static str],
    selected: usize,
    t: Tokens,
    pick: fn(&mut State, usize),
) -> El {
    let mut track = row()
        .key(key.to_owned())
        .h(28.0)
        .items_center()
        .padding(2.0)
        .gap(2.0)
        .radius(14.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.05 }));
    for (i, name) in options.iter().enumerate() {
        let on = i == selected;
        track = track.child(
            row()
                .key(format!("{key}-{i}"))
                .role("button")
                .label((*name).to_owned())
                .a11y_selected(on)
                .h(24.0)
                .items_center()
                .px(11.0)
                .radius(12.0)
                .fill(if on {
                    accent(t).alpha(if t.dark { 0.16 } else { 0.12 })
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| pick(s, i))
                .child(label(
                    name,
                    12.5,
                    500.0,
                    if on { accent_fg(t) } else { t.dim(0.68) },
                )),
        );
    }
    track
}

fn appearance_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    // Icon pack cards: Anime (default) / Kubai / downloadable.
    let packs: [(&str, &str); 3] = [
        ("Anime", "Default set · 347 glyphs"),
        ("Kubai", "Installed · 347 glyphs"),
        ("More icon packs", "Downloadable sets"),
    ];
    let mut pack_row = row().gap(12.0).px(18.0).py(16.0);
    for (i, (name, note)) in packs.iter().enumerate() {
        let on = i == st.icon_pack;
        pack_row = pack_row.child(
            col()
                .key(format!("icon-pack-{i}"))
                .role("button")
                .label((*name).to_owned())
                .a11y_selected(on)
                .grow(1.0)
                .gap(8.0)
                .padding(14.0)
                .radius(10.0)
                .fill(t.wash(if on { 0.05 } else { 0.025 }))
                .border(
                    1.0,
                    if on {
                        accent(t).alpha(0.55)
                    } else {
                        t.wash(0.09)
                    },
                )
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    s.settings.icon_pack = i;
                    s.settings.patch("icon_set", ["anime", "kubai", "more"][i]);
                })
                .child(
                    row()
                        .gap(10.0)
                        .child(icon(&GEAR, 18.0).color(hue(0x004B_A8F5)))
                        .child(icon(&BELL, 18.0).color(hue(0x00FF_C740)))
                        .child(icon(&FOLDER, 18.0).color(hue(0x00FF_C740)))
                        .child(icon(&SHIELD, 18.0).color(hue(0x005F_CF8C))),
                )
                .child(label(name, 14.0, 500.0, t.text))
                .child(label(note, 12.5, 400.0, t.dim(0.58))),
        );
    }
    // Theme preview cards (v1 Appearance.tsx): 112 high,
    // radius 10, pad 10; sidebar skeleton 28% with divider,
    // content bars 48%/76%, composer box, bottom bar.
    // Frame #f7f7f8/#202023, ink #27272a/#ededf0, System
    // ink #929299 over a split frame (v1 diagonal gradient,
    // approximated by strips under one skeleton).
    let preview = |i: usize| {
        let frame = if i == 1 {
            hue(0x0020_2023)
        } else {
            hue(0x00F7_F7F8)
        };
        let ink = match i {
            1 => hue(0x00ED_EDF0),
            2 => hue(0x0092_9299),
            _ => hue(0x0027_272A),
        };
        let bar = |w: f32, a: f32| el().w(w).h(4.0).radius(2.0).fill(ink.alpha(a));
        let mut card = row()
            .grow(1.0)
            .h(112.0)
            .radius(10.0)
            .clip_rounded(10.0)
            .fill(frame)
            .padding(10.0);
        if i == 2 {
            // v1 diagonal gradient split, approximated with
            // 4px strips under the skeleton (no gradient fill
            // in Rune; a rotated slab pivots on its corner).
            for strip in 0..28_u8 {
                let y = f32::from(strip) * 4.0;
                let x = 103.0 - 30.0 * (y / 112.0);
                card = card.child(
                    el().w(217.0 - x)
                        .h(4.0)
                        .fill(hue(0x0020_2023))
                        .absolute(x, y),
                );
            }
        }
        card.child(
            col()
                .w(55.0)
                .pt(14.0)
                .pr(7.0)
                .gap(9.0)
                .child(bar(48.0, 0.25))
                .child(bar(48.0, 0.25))
                .child(bar(48.0, 0.25)),
        )
        .child(el().w(1.0).fill(ink.alpha(0.25)))
        .child(
            col()
                .grow(1.0)
                .pt(16.0)
                .pl(12.0)
                .child(bar(62.0, 0.6).mb(7.0))
                .child(bar(98.0, 0.25).mb(7.0))
                .child(
                    el().h(24.0)
                        .radius(4.0)
                        .border(1.0, ink.alpha(0.15))
                        .mt(5.0)
                        .mb(12.0),
                )
                .child(bar(98.0, 0.25)),
        )
    };
    let mut theme_cards = row().gap(14.0);
    for (i, name) in ["Light", "Dark", "System"].iter().enumerate() {
        let on = i == st.theme;
        let card = preview(i).border(1.0, if on { accent(t) } else { t.wash(0.10) });
        theme_cards = theme_cards.child(
            col()
                .key(format!("settings-theme-{i}"))
                .role("button")
                .label((*name).to_owned())
                .a11y_selected(on)
                .grow(1.0)
                .on_press(move |s: &mut State| {
                    s.settings.theme = i;
                    s.mode = if i == 1 { Mode::Dark } else { Mode::Light };
                    s.settings
                        .patch("appearance", ["light", "dark", "system"][i]);
                })
                .child(card)
                .child(
                    row()
                        .items_center()
                        .gap(7.0)
                        .pt(15.0)
                        .child(
                            icon(
                                match i {
                                    1 => &MOON,
                                    2 => &HALF,
                                    _ => &SUN,
                                },
                                16.0,
                            )
                            .color(match i {
                                1 => hue(0x00FF_C740),
                                2 => accent(t),
                                _ => hue(0x00FF_C740),
                            }),
                        )
                        .child(label(
                            name,
                            13.0,
                            if on { 600.0 } else { 400.0 },
                            if on { accent(t) } else { t.text },
                        )),
                ),
        );
    }
    let theme_section = col()
        .pb(33.0)
        .child(label("Theme", 14.0, 600.0, t.text).pl(2.0).pb(12.0).h(36.0))
        .child(theme_cards)
        .child(
            label(
                "System follows your device’s light and dark appearance.",
                12.0,
                400.0,
                t.dim(0.62),
            )
            .font(font(12.0, 400.0).lh(19.2))
            .pt(12.0),
        );
    let window_rows = |t: Tokens| {
        vec![
            setting_row(
                "Window",
                "Translucent turns the sidebar, menus and composer to glass. On this system the window itself stays solid.",
                segmented(
                    "settings-window-material",
                    &["Solid", "Translucent"],
                    0,
                    t,
                    |s, i| {
                        s.settings
                            .patch("window_material", ["solid", "translucent"][i]);
                    },
                ),
                t,
            ),
            row()
                .items_center()
                .gap(8.0)
                .px(18.0)
                .py(14.0)
                .child(icon(&CHEV_R, 12.0).color(accent(t)))
                .child(label("Advanced", 14.0, 500.0, t.text).grow(1.0))
                .child(label("Contrast 0%", 13.0, 400.0, t.dim(0.62))),
        ]
    };
    let in_use = |t: Tokens| label("In use now", 13.0, 400.0, t.dim(0.62));
    let use_button = |name: &'static str, t: Tokens| {
        button(
            &format!("settings-use-{name}"),
            &format!("Use {name} theme"),
            t,
            move |s: &mut State| {
                s.mode = if name == "dark" {
                    Mode::Dark
                } else {
                    Mode::Light
                };
                s.settings.patch("appearance", name);
            },
        )
    };
    let light_trailing = if t.dark {
        row()
            .items_center()
            .gap(10.0)
            .child(label(
                "Used when your system switches to light",
                13.0,
                400.0,
                t.dim(0.62),
            ))
            .child(use_button("light", t))
    } else {
        row().child(in_use(t))
    };
    let dark_trailing = if t.dark {
        row().child(in_use(t))
    } else {
        row()
            .items_center()
            .gap(10.0)
            .child(label(
                "Used when your system switches to dark",
                13.0,
                400.0,
                t.dim(0.62),
            ))
            .child(use_button("dark", t))
    };
    // In-use theme section first (v1 orders by current mode).
    let (first, second) = if t.dark {
        (
            section_trailing("Dark theme", Some(dark_trailing), window_rows(t), t),
            section_trailing("Light theme", Some(light_trailing), window_rows(t), t),
        )
    } else {
        (
            section_trailing("Light theme", Some(light_trailing), window_rows(t), t),
            section_trailing("Dark theme", Some(dark_trailing), window_rows(t), t),
        )
    };
    vec![
        theme_section,
        first,
        second,
        section("Icons", vec![pack_row], t),
        section(
            "Privacy",
            vec![switch_row(
                "Mask sensitive details",
                "Hide detected keys, tokens, emails, and pairing codes in drafts, replies, and settings while you share or record your screen. Stored, sent, and copied text is unchanged.",
                "mask_sensitive",
                st,
                t,
            )],
            t,
        ),
        section(
            "Reading",
            vec![switch_row(
                "Typeset math",
                "Render formulas in replies and Markdown previews as math. Off shows the TeX source as plain text.",
                "typeset_math",
                st,
                t,
            )],
            t,
        ),
        section(
            "Composer style",
            vec![setting_row(
                "Composer shape",
                "Attached sits on the thread; flat is the legacy bar.",
                segmented(
                    "settings-composer-style",
                    &["Attached", "Flat"],
                    st.composer_style,
                    t,
                    |s, i| {
                        s.settings.composer_style = i;
                        s.settings.patch("composer_style", ["attached", "flat"][i]);
                    },
                ),
                t,
            )],
            t,
        ),
        section(
            "Editor",
            vec![switch_row(
                "Autosave",
                "Save a file after you stop typing, on this device. A file that changed on disk is never overwritten.",
                "autosave",
                st,
                t,
            )],
            t,
        ),
    ]
}

fn notifications_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    // Pull requests (#1466): local prefs, saved on every
    // change; a failed save names itself under the section.
    let quiet = st.notify.quiet;
    let mut pull_rows = vec![
        setting_row(
            "Follow new pull requests",
            "Pull requests opened from a thread are followed.",
            switch(
                "settings-auto-follow-pulls",
                st.notify.auto_follow.into(),
                t,
                |s: &mut State| {
                    s.settings.notify.auto_follow = !s.settings.notify.auto_follow;
                    save_notify(&mut s.settings);
                },
            ),
            t,
        ),
        setting_row(
            "Quiet hours",
            if quiet.enabled && quiet.start == quiet.end {
                "Pick different start and end hours."
            } else {
                "Followed pull request notices wait until quiet hours end."
            },
            switch(
                "settings-pull-quiet-hours",
                quiet.enabled.into(),
                t,
                |s: &mut State| {
                    s.settings.notify.quiet.enabled = !s.settings.notify.quiet.enabled;
                    save_notify(&mut s.settings);
                },
            ),
            t,
        ),
    ];
    if quiet.enabled {
        pull_rows.push(setting_row(
            "Quiet from",
            "",
            select(
                "settings-pull-quiet-from",
                &format!("{:02}:00", quiet.start),
                t,
                |s: &mut State| {
                    let q = &mut s.settings.notify.quiet;
                    q.start = (q.start + 1) % 24;
                    save_notify(&mut s.settings);
                },
            ),
            t,
        ));
        pull_rows.push(setting_row(
            "Quiet until",
            "",
            select(
                "settings-pull-quiet-until",
                &format!("{:02}:00", quiet.end),
                t,
                |s: &mut State| {
                    let q = &mut s.settings.notify.quiet;
                    q.end = (q.end + 1) % 24;
                    save_notify(&mut s.settings);
                },
            ),
            t,
        ));
    }
    for (i, (kind, title)) in crate::features::FOLLOW_KINDS.iter().enumerate() {
        pull_rows.push(setting_row(
            title,
            "",
            switch(
                &format!("settings-pull-notice-{kind}"),
                st.notify.events[i].into(),
                t,
                move |s: &mut State| {
                    s.settings.notify.events[i] = !s.settings.notify.events[i];
                    save_notify(&mut s.settings);
                },
            ),
            t,
        ));
    }
    if let Some(error) = &st.notify_error {
        pull_rows.push(setting_row(
            "",
            &format!("Couldn't save notification preferences. {error}"),
            el().size(0.0, 0.0),
            t,
        ));
    }
    vec![
        section(
            "Agent activity",
            vec![
                switch_row(
                    "Show agent notifications",
                    "When work finishes, fails, or needs your input.",
                    "notifications",
                    st,
                    t,
                ),
                switch_row(
                    "Only when a thread needs you",
                    "Skip finished turns. Approvals, questions, and failures still alert.",
                    "notifications_needs_you_only",
                    st,
                    t,
                ),
                switch_row(
                    "Show badge count",
                    "Unread threads on the app icon.",
                    "badge_count",
                    st,
                    t,
                ),
            ],
            t,
        ),
        section(
            "Terminal",
            vec![switch_row(
                "Show terminal notifications",
                "When a long command finishes or fails, a program exits, or output stops.",
                "terminal_notifications",
                st,
                t,
            )],
            t,
        ),
        section("Pull requests", pull_rows, t),
        section(
            "System notifications",
            vec![setting_row(
                "Notification access",
                "Koko can ask the system for permission to notify you.",
                button(
                    "settings-notification-access",
                    "Send test notification",
                    t,
                    |s: &mut State| {
                        s.settings.patch("notification_test", "sent");
                    },
                ),
                t,
            )],
            t,
        ),
    ]
}

/// Persists local notify prefs; failure is named in the
/// pane, never silently dropped.
fn save_notify(st: &mut Settings) {
    st.notify_error = st.notify.save().err();
}

/// Pair-a-device dialog (v1 environments/Dialogs
/// DeviceAccess): role + expiry + elevated approval, then
/// `access.pairing.create` mints the single-use code with
/// its reachable address. The QR tile is owed (no QR
/// encoder in the shipped deps); the code + address are
/// the same invitation a phone claims.
pub fn pair_overlay(s: &State, t: Tokens) -> Option<El> {
    let st = &s.settings;
    if !st.pair_open {
        return None;
    }
    let (role, role_label, role_hint) =
        crate::features::PAIR_ROLES[st.pair_role.min(crate::features::PAIR_ROLES.len() - 1)];
    let elevated = crate::features::elevated_role(role);
    let needs_approval = elevated && !st.pair_allow_elevated;
    let mut body = col()
        .key("pair-dialog")
        .w(480.0)
        .gap(12.0)
        .padding(20.0)
        .radius(14.0)
        .fill(t.content)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.18))
        .child(
            row()
                .items_center()
                .child(
                    col()
                        .grow(1.0)
                        .gap(4.0)
                        .child(label("Pair a device", 16.0, 600.0, t.text))
                        .child(
                            label(
                                "Give a phone or another computer access to this machine.",
                                13.0,
                                400.0,
                                t.dim(0.62),
                            )
                            .wrap(),
                        ),
                )
                .child(
                    el().key("pair-close")
                        .role("button")
                        .label("Close")
                        .size(28.0, 28.0)
                        .radius(7.0)
                        .center()
                        .hover(t.wash(0.06))
                        .on_press(|s: &mut State| s.settings.pair_open = false)
                        .child(label("×", 16.0, 400.0, t.dim(0.62))),
                ),
        );
    if let Some(invitation) = &st.pair_invitation {
        // Invitation state: code digits split three/three,
        // address, expiry, change-access back to the form.
        let mut digits = row().key("pairing-code").items_center().gap(4.0);
        for (i, digit) in invitation.code.chars().enumerate() {
            digits = digits.child(
                el().size(26.0, 34.0)
                    .ml(if i == 3 { 6.0 } else { 0.0 })
                    .radius(7.0)
                    .center()
                    .border(1.0, t.wash(0.12))
                    .fill(t.wash(if t.dark { 0.05 } else { 0.03 }))
                    .child(label(&digit.to_string(), 19.0, 500.0, t.text)),
            );
        }
        body = body
            .child(label(
                &format!(
                    "{role_label} · token expires {}",
                    crate::features::PAIR_EXPIRY
                        [st.pair_expiry.min(crate::features::PAIR_EXPIRY.len() - 1)]
                    .0
                    .to_lowercase()
                ),
                12.0,
                600.0,
                t.dim(0.8),
            ))
            .child(label(
                "Enter this code on the other device",
                12.0,
                400.0,
                t.dim(0.62),
            ))
            .child(digits)
            .child(label(
                &format!("Single use, valid until {}", invitation.expires_at),
                12.0,
                400.0,
                t.dim(0.62),
            ));
        if invitation.require_approval {
            body = body.child(label(
                "The device will wait for approval here after it claims the code.",
                12.0,
                400.0,
                t.dim(0.62),
            ));
        }
        body = body
            .child(
                text_input(&st.pair_address, crate::font(13.0, 400.0))
                    .key("pairing-address")
                    .label("Connection address")
                    .color(t.text)
                    .placeholder("https://machine.example.ts.net", t.dim(0.36))
                    .on_edit(|s: &mut State| &mut s.settings.pair_address),
            )
            .child(
                row()
                    .gap(8.0)
                    .child(button(
                        "pairing-new",
                        "Change access",
                        t,
                        |s: &mut State| {
                            s.settings.pair_invitation = None;
                            s.settings.pair_error = None;
                        },
                    ))
                    .child(el().grow(1.0))
                    .child(button("pair-done", "Done", t, |s: &mut State| {
                        s.settings.pair_open = false;
                    })),
            );
    } else {
        // Form state: role segmented, hint, elevated
        // approval, expiry, create.
        let mut roles = row()
            .key("pairing-role")
            .gap(4.0)
            .padding(4.0)
            .radius(10.0)
            .fill(t.wash(0.05));
        for (i, (_, name, _)) in crate::features::PAIR_ROLES.iter().enumerate() {
            let active = i == st.pair_role;
            roles = roles.child(
                row()
                    .key(format!("pairing-role-{i}"))
                    .role("button")
                    .label((*name).to_owned())
                    .a11y_selected(active)
                    .h(28.0)
                    .grow(1.0)
                    .center()
                    .radius(7.0)
                    .fill(if active {
                        t.content
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(t.wash(0.06))
                    .on_press(move |s: &mut State| {
                        s.settings.pair_role = i;
                        if !crate::features::elevated_role(crate::features::PAIR_ROLES[i].0) {
                            s.settings.pair_allow_elevated = false;
                        }
                    })
                    .child(label(name, 13.0, 500.0, t.text)),
            );
        }
        body = body
            .child(label("Access role", 13.0, 500.0, t.text))
            .child(roles)
            .child(label(role_hint, 12.0, 400.0, t.dim(0.62)).wrap());
        if elevated {
            body = body.child(setting_row(
                "Approve elevated access",
                &format!(
                    "I understand this device can run terminal commands{}.",
                    if role == "admin" {
                        " and administer accounts and the network"
                    } else {
                        ""
                    }
                ),
                switch(
                    "pairing-allow-elevated",
                    st.pair_allow_elevated.into(),
                    t,
                    |s: &mut State| {
                        s.settings.pair_allow_elevated = !s.settings.pair_allow_elevated;
                    },
                ),
                t,
            ));
        }
        body = body.child(setting_row(
            "Access expires",
            "",
            select(
                "pairing-expiry",
                crate::features::PAIR_EXPIRY
                    [st.pair_expiry.min(crate::features::PAIR_EXPIRY.len() - 1)]
                .0,
                t,
                |s: &mut State| {
                    s.settings.pair_expiry =
                        (s.settings.pair_expiry + 1) % crate::features::PAIR_EXPIRY.len();
                },
            ),
            t,
        ));
        if needs_approval {
            body = body.child(
                label(
                    "Approve elevated access above to create an invitation with this role.",
                    12.0,
                    400.0,
                    t.dim(0.62),
                )
                .wrap(),
            );
        }
        let create_label = if st.pair_busy {
            "Creating…"
        } else {
            "Create invitation"
        };
        body = body.child(
            row()
                .key("pairing-create")
                .role("button")
                .label(create_label.to_owned())
                .h(36.0)
                .center()
                .radius(9.0)
                .fill(if needs_approval || st.pair_busy {
                    t.wash(0.12)
                } else {
                    t.text
                })
                .hover(t.dim(0.85))
                .on_press(|s: &mut State| {
                    let st = &mut s.settings;
                    let role = crate::features::PAIR_ROLES
                        [st.pair_role.min(crate::features::PAIR_ROLES.len() - 1)]
                    .0;
                    if st.pair_busy
                        || (crate::features::elevated_role(role) && !st.pair_allow_elevated)
                    {
                        return;
                    }
                    st.pair_busy = true;
                    st.pair_error = None;
                    let call = Call::PairCreate {
                        role: role.to_owned(),
                        allow_elevated: st.pair_allow_elevated,
                        expires_in_secs: crate::features::PAIR_EXPIRY
                            [st.pair_expiry.min(crate::features::PAIR_EXPIRY.len() - 1)]
                        .1,
                    };
                    st.queue_call(call);
                })
                .child(label(create_label, 14.0, 500.0, t.content)),
        );
    }
    if let Some(error) = &st.pair_error {
        body = body.child(label(error, 13.0, 400.0, t.red).wrap());
    }
    Some(
        col()
            .key("pair-overlay")
            .w_full()
            .h_full()
            .center()
            .items_center()
            .fill(Color::BLACK.alpha(0.32))
            .child(body)
            .absolute(0.0, 0.0),
    )
}

fn keyboard_pane(_s: &State, t: Tokens) -> Vec<El> {
    let chords: [(&str, &str); 6] = [
        ("New chat", "Ctrl N"),
        ("Search threads", "Ctrl K"),
        ("Open settings", "Ctrl ,"),
        ("Toggle sidebar", "Ctrl B"),
        ("Quote selection", "Ctrl Shift Q"),
        ("Save selection to notes", "Ctrl Shift S"),
    ];
    let rows = chords
        .iter()
        .map(|(name, chord)| {
            setting_row(
                name,
                "",
                row()
                    .h(24.0)
                    .items_center()
                    .px(8.0)
                    .radius(6.0)
                    .fill(t.wash(0.05))
                    .border(1.0, t.wash(0.12))
                    .child(label(chord, 12.0, 500.0, t.dim(0.75))),
                t,
            )
        })
        .collect();
    vec![
        section("Shortcuts", rows, t),
        section(
            "Built-in shortcuts",
            vec![setting_row(
                "",
                "These chords are fixed for now. A custom binding above shadows one while its command's surface is showing; the last matching rule wins.",
                el().size(0.0, 0.0),
                t,
            )],
            t,
        ),
    ]
}

static REFRESH: Icon = glyph(
    "refresh",
    r#"<path d="M20 12a8 8 0 1 1-2.3-5.6M20 3.5v4h-4" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);

/// Primary button (v1 kit Button primary: ink fill, sm).
fn primary_btn(key: &str, text: &str, t: Tokens, on_press: impl Fn(&mut State) + 'static) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .gap(5.0)
        .px(12.0)
        .radius(8.0)
        .fill(t.text)
        .hover(t.dim(0.85))
        .on_press(on_press)
        .child(label(text, 13.0, 500.0, t.content))
}

/// Ghost button (v1 kit Button ghost sm; danger = red).
fn ghost_btn(
    key: &str,
    text: &str,
    color: Color,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .px(10.0)
        .radius(7.0)
        .hover(t.wash(0.05))
        .on_press(on_press)
        .child(label(text, 13.0, 500.0, color))
}

/// Agent tile: brand marks are daemon-served SVGs Rune
/// cannot paint yet, so the tile carries the initial in
/// the agent's hue on a wash (never a fake logo).
fn agent_tile(name: &str, kind: &str, size: f32, t: Tokens) -> El {
    let hue = match kind {
        "claude-code" => hue(0x00D9_7757),
        "codex" => t.text,
        "opencode" => hue(0x004B_A8F5),
        "cursor" => hue(0x005F_CF8C),
        "antigravity" => hue(0x00FF_8DB6),
        "gemini" => hue(0x004B_A8F5),
        "github-copilot-cli" => t.text,
        "goose" => hue(0x00FF_C740),
        "qwen-code" => hue(0x009B_7EDE),
        "cline" => hue(0x005F_CF8C),
        _ => t.dim(0.75),
    };
    let initial = name.chars().next().unwrap_or('A').to_string();
    el().size(size, size)
        .radius(size * 0.25)
        .center()
        .fill(t.wash(if t.dark { 0.07 } else { 0.055 }))
        .child(label(&initial, size * 0.42, 600.0, hue))
}

/// Installed agents (v1 InstalledAgents): version beside
/// the name, status line, aligned check action + enable
/// switch, chevron reveals the executable path. Rows are
/// the live `providers.list` catalog; empty = honest
/// no-information row, never seeded claims.
fn installed_section(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    if s.catalog.is_empty() {
        return section(
            "Installed agents",
            vec![setting_row(
                "No agent information available",
                "Check the connection to this machine.",
                el().size(0.0, 0.0),
                t,
            )],
            t,
        );
    }
    let mut rows = Vec::new();
    for provider in &s.catalog {
        let kind = provider.kind.clone();
        let enabled = st
            .disabled_providers
            .as_ref()
            .map(|disabled| !disabled.contains(&kind));
        let custom_binary = st
            .doc
            .as_ref()
            .and_then(|doc| doc.pointer(&format!("/providers/{kind}/binary")))
            .is_some_and(|v| !v.is_null());
        let checking = st.checking.as_deref() == Some(kind.as_str());
        let note = st
            .check_note
            .as_ref()
            .filter(|(k, _)| k == &kind)
            .map(|(_, text)| text.clone());
        let status = if enabled == Some(false) {
            "Disabled for new work".to_owned()
        } else if !provider.available {
            provider
                .unavailable_reason
                .clone()
                .unwrap_or_else(|| "Not installed".to_owned())
        } else if checking {
            "Checking for updates…".to_owned()
        } else if let Some(note) = note {
            note
        } else {
            "Available".to_owned()
        };
        let expanded = st.expanded_path.as_deref() == Some(kind.as_str());
        let mut head = row().items_center().gap(8.0);
        // Chevron slot is fixed so tiles align whether or
        // not the daemon reported a path (v1 width 24).
        let mut chevron_slot = el().w(24.0).center();
        if provider.binary_path.is_some() {
            let kind2 = kind.clone();
            chevron_slot = chevron_slot.child(
                el().key(format!("agent-path-{kind}"))
                    .role("button")
                    .label(format!(
                        "{} {} executable path",
                        if expanded { "Hide" } else { "Show" },
                        provider.display_name
                    ))
                    .size(24.0, 24.0)
                    .radius(6.0)
                    .center()
                    .hover(t.wash(0.05))
                    .on_press(move |s: &mut State| {
                        s.settings.expanded_path =
                            if expanded { None } else { Some(kind2.clone()) };
                    })
                    .child(icon(if expanded { &CHEV_D } else { &CHEV_R }, 13.0).color(t.dim(0.62))),
            );
        }
        head = head
            .child(chevron_slot)
            .child(agent_tile(&provider.display_name, &kind, 36.0, t));
        let mut name_row =
            row()
                .items_center()
                .gap(8.0)
                .child(label(&provider.display_name, 14.0, 500.0, t.text));
        if let Some(version) = &provider.version {
            name_row = name_row.child(label(version, 12.0, 400.0, t.dim(0.62)).truncate());
        }
        head = head.child(
            col().grow(1.0).shrink().child(name_row).child(
                label(&status, 13.0, 400.0, t.dim(0.62))
                    .font(font(13.0, 400.0).lh(19.0))
                    .truncate(),
            ),
        );
        // Aligned action slot (28) + switch (32): every row
        // reserves both, so switches form one column.
        let mut action_slot = el().w(28.0).center();
        if enabled != Some(false) && provider.available && kind != "cursor" && !custom_binary {
            let kind2 = kind.clone();
            action_slot = action_slot.child(
                el().key(format!("agent-check-{kind}"))
                    .role("button")
                    .label(format!("Check {} for updates", provider.display_name))
                    .size(28.0, 28.0)
                    .radius(7.0)
                    .center()
                    .hover(t.wash(0.05))
                    .on_press(move |s: &mut State| {
                        if s.settings.checking.is_none() {
                            s.settings.checking = Some(kind2.clone());
                            s.settings.check_note = None;
                            s.settings.queue_call(Call::CheckHarness(kind2.clone()));
                        }
                    })
                    .child(icon(&REFRESH, 15.0).color(t.dim(0.7))),
            );
        }
        head = head.child(action_slot);
        if let Some(on) = enabled {
            let kind2 = kind.clone();
            head = head.child(switch(
                &format!("settings-agent-enabled-{kind}"),
                on.into(),
                t,
                move |s: &mut State| {
                    if let Some(disabled) = &mut s.settings.disabled_providers {
                        if disabled.contains(&kind2) {
                            disabled.retain(|k| k != &kind2);
                        } else {
                            disabled.push(kind2.clone());
                        }
                        let value = disabled.join(",");
                        s.settings.patch("disabled_providers", &value);
                    }
                },
            ));
        } else {
            head = head.child(el().w(32.0));
        }
        let mut row_el = col().pl(8.0).pr(18.0).py(12.0).gap(8.0).child(head);
        if expanded && let Some(path) = &provider.binary_path {
            row_el = row_el.child(
                label(path, 12.0, 400.0, t.dim(0.62))
                    .ml(76.0)
                    .font(font(12.0, 400.0).lh(18.0).mono())
                    .truncate(),
            );
        }
        rows.push(row_el);
    }
    section("Installed agents", rows, t)
}

/// Registry search field (v1 SearchField, width 200).
fn registry_search(s: &State, t: Tokens) -> El {
    row()
        .key("acp-registry-search")
        .w(200.0)
        .h(28.0)
        .items_center()
        .gap(6.0)
        .pl(8.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
        .child(icon(&SEARCH, 14.0).color(t.dim(0.62)))
        .child(
            text_input(&s.settings.registry_query, font(13.5, 400.0))
                .key("acp-registry-search-input")
                .label("Search agents")
                .color(t.text)
                .placeholder("Search agents".to_owned(), t.dim(0.5))
                .on_edit(|s: &mut State| &mut s.settings.registry_query)
                .grow(1.0)
                .shrink(),
        )
}

fn install_action(agent: &RegistryAgent, s: &State, t: Tokens) -> El {
    let st = &s.settings;
    if st.added_agents.contains(&agent.id) {
        return label("Added", 13.0, 400.0, t.dim(0.62));
    }
    if !agent.installable {
        return el().size(0.0, 0.0);
    }
    let id = agent.id.clone();
    let busy = st.installing.as_deref() == Some(agent.id.as_str());
    primary_btn(
        &format!("acp-install-{}", agent.id),
        if busy { "Installing…" } else { "Install" },
        t,
        move |s: &mut State| {
            if s.settings.installing.is_none() {
                s.settings.install_confirm = Some(id.clone());
            }
        },
    )
}

fn registry_lines(agent: &RegistryAgent, size: f32, t: Tokens) -> El {
    let compact = size < 13.0;
    let mut col_ = col().gap(2.0).shrink();
    if !agent.description.is_empty() {
        let desc = if compact && agent.description.chars().count() > 64 {
            let cut: String = agent.description.chars().take(64).collect();
            format!("{}…", cut.trim_end())
        } else {
            agent.description.clone()
        };
        col_ = col_.child(
            label(&desc, if compact { 12.0 } else { 13.0 }, 400.0, t.dim(0.62))
                .font(
                    font(if compact { 12.0 } else { 13.0 }, 400.0).lh(if compact {
                        16.0
                    } else {
                        19.5
                    }),
                )
                .wrap(),
        );
    }
    if let Some(looks) = &agent.looks_like {
        col_ = col_.child(
            label(
                &format!("Not {looks}: only its name is similar. Check who publishes it."),
                12.0,
                400.0,
                hue(0x00B4_5309),
            )
            .wrap(),
        );
    }
    if !agent.installable && !agent.unavailable_reason.is_empty() {
        col_ = col_.child(label(&agent.unavailable_reason, 12.0, 400.0, t.dim(0.45)).wrap());
    }
    col_
}

/// "Agents you can add" (v1 Registry): six popular in a
/// 3-column card grid, search + Show all switch to the
/// full list. Catalog is the daemon's `acp.registry.list`;
/// an older daemon gets v1's update row, a failure its
/// named line with Try again.
fn registry_section(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    let Some(agents) = &st.registry else {
        if let Some(error) = &st.registry_error {
            let unsupported = error.to_lowercase().contains("method")
                || error.to_lowercase().contains("not found")
                || error.to_lowercase().contains("unknown");
            if unsupported {
                return vec![section(
                    "More agents",
                    vec![setting_row(
                        "Update Koko on this machine to add more agents",
                        "It runs an older Koko that can't install or run them.",
                        el().size(0.0, 0.0),
                        t,
                    )],
                    t,
                )];
            }
            return vec![section(
                "Agents you can add",
                vec![setting_row(
                    "Couldn't load the agents you can add",
                    error,
                    button("acp-registry-retry", "Try again", t, |s: &mut State| {
                        s.settings.registry_error = None;
                        s.settings.registry_requested = true;
                        s.settings.queue_call(Call::Registry);
                    }),
                    t,
                )],
                t,
            )];
        }
        return vec![section(
            "Agents you can add",
            vec![setting_row("Loading agents…", "", el().size(0.0, 0.0), t)],
            t,
        )];
    };
    let query = st.registry_query.text.clone();
    let searching = !query.trim().is_empty();
    let ordered: Vec<RegistryAgent> = registry_order(agents, &query)
        .into_iter()
        .filter(|a| searching || !st.added_agents.contains(&a.id))
        .collect();
    let heading = if searching {
        format!("Results ({})", ordered.len())
    } else {
        format!("Agents you can add ({})", ordered.len())
    };
    let confirm = st.install_confirm.as_ref().and_then(|id| {
        agents.iter().find(|a| &a.id == id).map(|agent| {
            let id = agent.id.clone();
            section(
                "Install agent",
                vec![setting_row(
                    &agent.name,
                    "Installs on this computer. Updates only when you choose.",
                    row()
                        .items_center()
                        .gap(8.0)
                        .child(ghost_btn(
                            "acp-install-cancel",
                            "Cancel",
                            t.dim(0.8),
                            t,
                            |s: &mut State| {
                                s.settings.install_confirm = None;
                            },
                        ))
                        .child(primary_btn(
                            "acp-install-go",
                            "Install",
                            t,
                            move |s: &mut State| {
                                s.settings.installing = Some(id.clone());
                                s.settings.queue_call(Call::Install(id.clone()));
                            },
                        )),
                    t,
                )],
                t,
            )
        })
    });
    if st.registry_all || searching {
        let mut rows = Vec::new();
        if ordered.is_empty() {
            rows.push(setting_row(
                &if searching {
                    format!("No agents match “{}”.", query.trim())
                } else {
                    "No agents run on this computer yet".to_owned()
                },
                "",
                el().size(0.0, 0.0),
                t,
            ));
        }
        for agent in &ordered {
            let mut text_col = col()
                .grow(1.0)
                .shrink()
                .gap(1.0)
                .child(label(&agent.name, 14.0, 500.0, t.text).truncate());
            if !agent.publisher.is_empty() {
                text_col = text_col.child(label(&agent.publisher, 12.0, 400.0, t.dim(0.45)));
            }
            text_col = text_col.child(registry_lines(agent, 13.0, t));
            rows.push(
                row()
                    .items_center()
                    .gap(12.0)
                    .px(18.0)
                    .py(12.0)
                    .child(agent_tile(&agent.name, &agent.id, 36.0, t))
                    .child(text_col)
                    .child(install_action(agent, s, t)),
            );
        }
        if st.registry_all && !searching {
            rows.push(row().px(8.0).py(6.0).child(ghost_btn(
                "acp-registry-fewer",
                "Show popular agents",
                t.dim(0.8),
                t,
                |s: &mut State| s.settings.registry_all = false,
            )));
        }
        let mut out = vec![section_trailing(
            &heading,
            Some(registry_search(s, t)),
            rows,
            t,
        )];
        if let Some(confirm) = confirm {
            out.push(confirm);
        }
        return out;
    }
    // Popular grid: heading + search, 3-col cards, footer.
    let mut out = Vec::new();
    out.push(
        row()
            .h(36.0)
            .pb(12.0)
            .items_center()
            .child(label(&heading, 14.0, 600.0, t.text).pl(2.0).grow(1.0))
            .child(registry_search(s, t)),
    );
    let shown = &ordered[..ordered.len().min(6)];
    if shown.is_empty() {
        out.push(
            col()
                .radius(13.0)
                .fill(card_fill(t))
                .border(1.0, t.wash(0.09))
                .padding(18.0)
                .mb(30.0)
                .child(label(
                    "No agents run on this computer yet",
                    14.0,
                    400.0,
                    t.dim(0.62),
                )),
        );
    }
    for chunk in shown.chunks(3) {
        let mut row_el = row().gap(10.0).pb(10.0);
        for agent in chunk {
            let mut card = col()
                .grow(1.0)
                .shrink()
                .radius(13.0)
                .fill(card_fill(t))
                .border(1.0, t.wash(0.09))
                .padding(13.0)
                .child(
                    row()
                        .items_center()
                        .child(agent_tile(&agent.name, &agent.id, 44.0, t))
                        .child(el().grow(1.0))
                        .child(install_action(agent, s, t)),
                )
                .child(
                    label(&agent.name, 14.0, 600.0, t.text)
                        .pt(10.0)
                        .font(font(14.0, 600.0).lh(20.0))
                        .truncate(),
                );
            if !agent.publisher.is_empty() {
                card = card.child(label(&agent.publisher, 12.0, 400.0, t.dim(0.45)).truncate());
            }
            card = card.child(
                col()
                    .pt(5.0)
                    .min_h(37.0)
                    .child(registry_lines(agent, 12.0, t)),
            );
            row_el = row_el.child(card);
        }
        for _ in chunk.len()..3 {
            row_el = row_el.child(el().grow(1.0));
        }
        out.push(row_el);
    }
    let mut footer = row().items_center().pb(30.0);
    if ordered.len() > 6 {
        footer = footer.child(ghost_btn(
            "acp-registry-all",
            &format!("Show all {} agents", ordered.len()),
            t.dim(0.8),
            t,
            |s: &mut State| s.settings.registry_all = true,
        ));
    }
    out.push(footer);
    if let Some(confirm) = confirm {
        out.push(confirm);
    }
    out
}

/// Compaction (v1 CompactionSection): idle choice, then
/// one aligned row per available agent — auto-compact
/// threshold select + background switch — token-cost
/// footer with the "How it works" disclosure.
fn compaction_section(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    const IDLE: [(&str, &str, &str); 3] = [
        (
            "when_you_return",
            "When you return",
            "When you come back to a long thread after its cache expired, the agent offers to compact it first.",
        ),
        (
            "before_cache_expires",
            "Before the cache expires",
            "Threads over 200K tokens are compacted about 2 minutes before their prompt cache expires, while the history is still cached.",
        ),
        (
            "never",
            "Never",
            "Long idle threads are left as they are; the next message pays to re-read them.",
        ),
    ];
    const AUTO: [&str; 4] = ["claude-code", "codex", "opencode", "omp"];
    const BACKGROUND: [&str; 5] = ["claude-code", "codex", "opencode", "pi", "omp"];
    const CHOICES: [Option<u64>; 9] = [
        None,
        Some(100_000),
        Some(150_000),
        Some(200_000),
        Some(300_000),
        Some(400_000),
        Some(500_000),
        Some(750_000),
        Some(1_000_000),
    ];
    let idle_idx = IDLE
        .iter()
        .position(|(v, _, _)| *v == st.compaction_idle)
        .unwrap_or(0);
    let mut rows = vec![setting_row(
        "Compact idle threads",
        IDLE[idle_idx].2,
        select(
            "settings-idle-compaction",
            IDLE[idle_idx].1,
            t,
            |s: &mut State| {
                let cur = IDLE
                    .iter()
                    .position(|(v, _, _)| *v == s.settings.compaction_idle)
                    .unwrap_or(0);
                let next = IDLE[(cur + 1) % IDLE.len()].0;
                s.settings.compaction_idle = next.to_owned();
                s.settings.patch("compaction.idle", next);
            },
        ),
        t,
    )];
    let agents: Vec<&crate::daemon::ProviderRow> = s
        .catalog
        .iter()
        .filter(|p| {
            p.available
                && (AUTO.contains(&p.kind.as_str()) || BACKGROUND.contains(&p.kind.as_str()))
        })
        .collect();
    if !agents.is_empty() {
        rows.push(
            row()
                .items_center()
                .px(18.0)
                .py(10.0)
                .child(label("Agent", 12.0, 500.0, t.dim(0.62)).grow(1.0))
                .child(el().w(140.0).center().child(label(
                    "Auto-compact at",
                    12.0,
                    500.0,
                    t.dim(0.62),
                )))
                .child(el().w(116.0).center().child(label(
                    "Background (Labs)",
                    12.0,
                    500.0,
                    t.dim(0.62),
                ))),
        );
    }
    for provider in &agents {
        let kind = provider.kind.clone();
        let tokens = st
            .compaction_tokens
            .iter()
            .find(|(k, _)| k == &kind)
            .map(|(_, n)| *n);
        let limit = if AUTO.contains(&kind.as_str()) {
            let label_text = tokens.map_or_else(
                || "Default".to_owned(),
                |n| {
                    if n >= 1_000_000 {
                        "1M".to_owned()
                    } else {
                        format!("{}K", n / 1000)
                    }
                },
            );
            let kind2 = kind.clone();
            select(
                &format!("settings-auto-compact-{kind}"),
                &label_text,
                t,
                move |s: &mut State| {
                    let cur = s
                        .settings
                        .compaction_tokens
                        .iter()
                        .find(|(k, _)| k == &kind2)
                        .map(|(_, n)| *n);
                    let idx = CHOICES.iter().position(|c| *c == cur).unwrap_or(0);
                    let next = CHOICES[(idx + 1) % CHOICES.len()];
                    s.settings.compaction_tokens.retain(|(k, _)| k != &kind2);
                    if let Some(n) = next {
                        s.settings.compaction_tokens.push((kind2.clone(), n));
                    }
                    let value =
                        next.map_or_else(|| format!("{kind2}="), |n| format!("{kind2}={n}"));
                    s.settings.patch("compaction.auto_compact_tokens", &value);
                },
            )
        } else {
            label("Agent default", 13.0, 400.0, t.dim(0.45))
        };
        let background = if BACKGROUND.contains(&kind.as_str()) {
            let on = st.compaction_background.contains(&kind);
            let kind2 = kind.clone();
            switch(
                &format!("settings-background-compaction-{kind}"),
                on.into(),
                t,
                move |s: &mut State| {
                    if s.settings.compaction_background.contains(&kind2) {
                        s.settings.compaction_background.retain(|k| k != &kind2);
                    } else {
                        s.settings.compaction_background.push(kind2.clone());
                    }
                    let value = s.settings.compaction_background.join(",");
                    s.settings.patch("compaction.background", &value);
                },
            )
        } else {
            el().size(0.0, 0.0)
        };
        rows.push(
            row()
                .items_center()
                .h(46.0)
                .px(18.0)
                .child(
                    row()
                        .items_center()
                        .gap(8.0)
                        .grow(1.0)
                        .shrink()
                        .child(agent_tile(&provider.display_name, &kind, 16.0, t))
                        .child(label(&provider.display_name, 14.0, 500.0, t.text).truncate()),
                )
                .child(el().w(140.0).center().child(limit))
                .child(el().w(116.0).center().child(background)),
        );
    }
    if !agents.is_empty() {
        let mut footer = col().gap(8.0).px(18.0).py(12.0).child(
            row()
                .items_center()
                .gap(12.0)
                .child(
                    label(
                        "Background compaction uses extra tokens to summarize while you work. Changes apply when the agent next starts.",
                        13.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .font(font(13.0, 400.0).lh(19.0))
                    .wrap()
                    .grow(1.0)
                    .shrink(),
                )
                .child(ghost_btn(
                    "settings-compaction-details",
                    if st.compaction_details {
                        "Hide details"
                    } else {
                        "How it works"
                    },
                    t.dim(0.8),
                    t,
                    |s: &mut State| {
                        s.settings.compaction_details = !s.settings.compaction_details;
                    },
                )),
        );
        if st.compaction_details {
            footer = footer.child(
                label(
                    "Default uses the agent’s own token limit. Koko discards a prepared copy if the thread changes. Codex and OpenCode 2.3.1 or later write their own summaries. Custom Codex providers and proxies need remote compaction v2.",
                    13.0,
                    400.0,
                    t.dim(0.62),
                )
                .font(font(13.0, 400.0).lh(19.0))
                .wrap(),
            );
        }
        rows.push(footer);
        if !st.compaction_background.is_empty() {
            rows.push(setting_row(
                "Start preparing at",
                "Start the background summary at this percentage of the auto-compact limit.",
                select(
                    "settings-background-compaction-start",
                    &format!("{}%", st.compaction_start),
                    t,
                    |s: &mut State| {
                        const STARTS: [u64; 8] = [50, 60, 70, 75, 80, 85, 90, 95];
                        let idx = STARTS
                            .iter()
                            .position(|n| *n == s.settings.compaction_start)
                            .unwrap_or(3);
                        let next = STARTS[(idx + 1) % STARTS.len()];
                        s.settings.compaction_start = next;
                        s.settings
                            .patch("compaction.background_start_percent", &next.to_string());
                    },
                ),
                t,
            ));
        }
    }
    section("Compaction", rows, t)
}

fn agents_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    match st.agent_page {
        // Models: OMP profiles (image/audio support owed).
        1 => vec![section(
            "OMP profiles",
            vec![setting_row(
                "Default profile",
                "For new chats.",
                select(
                    "settings-omp-profile",
                    "Use environment",
                    t,
                    |s: &mut State| {
                        s.settings.patch("omp_profile", "default");
                    },
                ),
                t,
            )],
            t,
        )],
        // Behavior: delegation + compaction + questions.
        2 => vec![
            section(
                "Delegation",
                vec![setting_row(
                    "Active agents per thread",
                    "At this limit, the thread waits for an agent to finish before delegating again.",
                    select(
                        "settings-max-agents",
                        &format!("{} agents", st.max_active_children),
                        t,
                        |s: &mut State| {
                            s.settings.max_active_children =
                                s.settings.max_active_children % 16 + 1;
                            let n = s.settings.max_active_children;
                            s.settings.patch("max_active_children", &n.to_string());
                        },
                    ),
                    t,
                )],
                t,
            ),
            compaction_section(s, t),
            section(
                "Questions",
                vec![switch_row(
                    "Let agents answer for you after a deadline",
                    "An agent may set a default and a wait. Koko shows the countdown and picks the default when it ends. Off, questions wait for you.",
                    "ask_deadlines",
                    st,
                    t,
                )],
                t,
            ),
        ],
        // Coordinator defaults are not ported yet; say so
        // rather than painting controls that do nothing.
        3 => vec![section(
            "Coordinator",
            vec![setting_row(
                "Coordinator defaults",
                "Not ported yet. Coordinator settings still live in Koko v1.",
                el().size(0.0, 0.0),
                t,
            )],
            t,
        )],
        // Updates: the pre-redesign section, now its page.
        4 => vec![section(
            "Updates",
            vec![
                switch_row(
                    "Update harnesses automatically",
                    "Check daily on this machine. Install when the agent's turns and background work are finished.",
                    "auto_update_harnesses",
                    st,
                    t,
                ),
                switch_row(
                    "Show when a harness has a new version",
                    "Ask each harness's release feed once a day. Nothing about you is sent.",
                    "check_harness_versions",
                    st,
                    t,
                ),
                setting_row(
                    "",
                    "Uses each CLI's updater or its existing Homebrew package. Custom binaries and version-managed installations stay under your control.",
                    el().size(0.0, 0.0),
                    t,
                ),
                extra_row(
                    9,
                    "Update the daemon automatically",
                    "Check the release feed daily on this machine. Install and restart when nothing is running.",
                    st,
                    t,
                ),
                setting_row(
                    "kokod",
                    "Bundled with the app and updated with it.",
                    label("0.3.2", 13.0, 400.0, t.dim(0.62)),
                    t,
                ),
            ],
            t,
        )],
        // Agents (opens here): installed first, then the
        // registry grid.
        _ => {
            let mut out = vec![installed_section(s, t)];
            out.extend(registry_section(s, t));
            out
        }
    }
}

/// Paired devices (v1 PairedDevices): pair card with the
/// page's one primary action, reach strip, your-devices
/// list with revoke, revoked disclosure, and the
/// empty/loading/offline states.
fn devices_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    let connected = matches!(s.conn, crate::daemon::Conn::Connected);
    // Reach strip: this machine first, then the rest.
    let mut machines: Vec<&crate::rest::Machine> =
        s.rest.machines.iter().filter(|m| m.local).collect();
    machines.extend(s.rest.machines.iter().filter(|m| !m.local));
    let names: Vec<String> = if machines.is_empty() {
        vec!["This computer".to_owned()]
    } else {
        machines.iter().map(|m| m.name.clone()).collect()
    };
    let mut dots = row().items_center().gap(3.0).px(2.0);
    for i in 0u8..5 {
        dots = dots.child(
            el().size(2.0, 2.0)
                .radius(1.0)
                .fill(t.wash(0.18 + f32::from(i) * 0.07)),
        );
    }
    let mut badges = row().items_center().gap(3.0);
    for machine in machines.iter().take(4) {
        badges = badges.child(agent_tile(&machine.name, "", 18.0, t));
    }
    let mut strip = row()
        .items_center()
        .gap(16.0)
        .px(22.0)
        .py(13.0)
        .fill(t.wash(if t.dark { 0.018 } else { 0.012 }))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .grow(1.0)
                .shrink()
                .child(icon(&PHONE, 15.0).color(t.dim(0.62)))
                .child(dots)
                .child(badges)
                .child(
                    label(
                        &format!("Reaches {}", reach_text(&names)),
                        13.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .truncate()
                    .shrink(),
                ),
        );
    if let Some(anywhere) = st.exposure_tailscale {
        strip = strip.child(
            row()
                .items_center()
                .gap(7.0)
                .child(el().size(7.0, 7.0).radius(4.0).fill(if anywhere {
                    hue(0x0022_C55E)
                } else {
                    hue(0x00D9_7706)
                }))
                .child(label(
                    if anywhere {
                        "From anywhere, over Tailscale"
                    } else {
                        "Only on this network"
                    },
                    13.0,
                    400.0,
                    t.dim(0.62),
                )),
        );
    }
    let pair_rows = vec![
        row()
            .items_center()
            .gap(24.0)
            .padding(22.0)
            .child(
                col()
                    .gap(6.0)
                    .grow(1.0)
                    .shrink()
                    .child(label("Bring your workspace to your phone", 16.0, 600.0, t.text))
                    .child(
                        label(
                            "Scan a one-time code with the Koko app. You choose what the phone can do, and you can revoke it here at any time.",
                            14.0,
                            400.0,
                            t.dim(0.62),
                        )
                        .font(font(14.0, 400.0).lh(21.7))
                        .wrap()
                        .w(460.0)
                        .shrink(),
                    ),
            )
            .child(
                row()
                    .key("paired-devices-open")
                    .role("button")
                    .label("Pair a device")
                    .h(32.0)
                    .items_center()
                    .gap(6.0)
                    .px(14.0)
                    .radius(8.0)
                    .fill(if connected { t.text } else { t.wash(0.12) })
                    .hover(t.dim(0.85))
                    .on_press(|s: &mut State| {
                        // v1: opens the pair dialog
                        // (environments/Dialogs DeviceAccess).
                        s.settings.pair_open = true;
                        s.settings.pair_error = None;
                    })
                    .child(icon(&PLUS, 13.0).color(t.content))
                    .child(label("Pair a device", 13.5, 500.0, t.content)),
            ),
        el().h(1.0).fill(t.wash(0.09)),
        strip,
    ];
    let pair_card = section("Pair a device", pair_rows, t);
    // Your devices.
    if !connected && st.devices.is_none() {
        return vec![
            pair_card,
            section(
                "Your devices",
                vec![setting_row(
                    "Not connected",
                    "Connect to this machine to see and manage the devices paired with it.",
                    el().size(0.0, 0.0),
                    t,
                )],
                t,
            ),
        ];
    }
    let devices = st.devices.as_deref().unwrap_or(&[]);
    let active: Vec<&DeviceRow> = devices.iter().filter(|d| !d.revoked).collect();
    let revoked: Vec<&DeviceRow> = devices.iter().filter(|d| d.revoked).collect();
    let mut rows = Vec::new();
    if active.is_empty() {
        rows.push(
            row()
                .items_center()
                .gap(12.0)
                .px(18.0)
                .py(14.0)
                .child(
                    el().size(32.0, 32.0)
                        .radius(9.0)
                        .center()
                        .fill(t.wash(if t.dark { 0.06 } else { 0.05 }))
                        .child(icon(&PHONE, 16.0).color(t.dim(0.62))),
                )
                .child(
                    col()
                        .gap(1.0)
                        .child(label(
                            if st.devices.is_some() {
                                "No devices yet"
                            } else {
                                "Loading…"
                            },
                            14.0,
                            500.0,
                            t.text,
                        ))
                        .child(if st.devices.is_some() {
                            label("Devices you pair show up here.", 13.0, 400.0, t.dim(0.62))
                        } else {
                            el().size(0.0, 0.0)
                        }),
                ),
        );
    }
    for device in &active {
        let id = device.id.clone();
        rows.push(
            row()
                .items_center()
                .gap(12.0)
                .px(18.0)
                .py(14.0)
                .child(
                    el().size(32.0, 32.0)
                        .radius(9.0)
                        .center()
                        .fill(t.wash(if t.dark { 0.06 } else { 0.05 }))
                        .child(icon(&PHONE, 16.0).color(t.dim(0.62))),
                )
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(1.0)
                        .child(label(&device.label, 14.0, 500.0, t.text).truncate())
                        .child(label(&device.caption, 13.0, 400.0, t.dim(0.62)).truncate()),
                )
                .child(ghost_btn(
                    &format!("revoke-{}", device.id),
                    "Revoke",
                    t.red,
                    t,
                    move |s: &mut State| {
                        s.settings.queue_call(Call::Revoke(id.clone()));
                    },
                )),
        );
    }
    if !revoked.is_empty() {
        let mut block = col().gap(6.0).px(18.0).py(14.0).child(
            row()
                .key("paired-devices-revoked")
                .role("button")
                .label(format!("{} revoked", revoked.len()))
                .items_center()
                .gap(6.0)
                .on_press(|s: &mut State| {
                    s.settings.show_revoked = !s.settings.show_revoked;
                })
                .child(
                    icon(if st.show_revoked { &CHEV_D } else { &CHEV_R }, 12.0).color(t.dim(0.62)),
                )
                .child(label(
                    &format!("{} revoked", revoked.len()),
                    13.0,
                    500.0,
                    t.dim(0.62),
                )),
        );
        if st.show_revoked {
            let mut list = col().gap(2.0).pl(16.0);
            for device in &revoked {
                let role = match device.role.as_str() {
                    "viewer" => "Viewer",
                    "agent" => "Agent",
                    "operator" => "Operator",
                    "admin" => "Admin",
                    other => other,
                };
                list = list.child(label(
                    &if role.is_empty() {
                        device.label.clone()
                    } else {
                        format!("{} · {role}", device.label)
                    },
                    13.0,
                    400.0,
                    t.dim(0.45),
                ));
            }
            block = block.child(list);
        }
        rows.push(block);
    }
    if let Some(error) = &st.devices_error {
        rows.push(
            label(
                &format!("Couldn't list the paired devices. {error}"),
                13.0,
                400.0,
                t.red,
            )
            .px(18.0)
            .py(14.0)
            .wrap(),
        );
    }
    let title = if active.is_empty() {
        "Your devices".to_owned()
    } else {
        format!("Your devices · {}", active.len())
    };
    let accessory = if active.len() > 1 {
        Some(ghost_btn(
            "revoke-all",
            "Revoke all",
            t.red,
            t,
            |s: &mut State| {
                s.settings.queue_call(Call::RevokeAll);
            },
        ))
    } else {
        None
    };
    vec![pair_card, section_trailing(&title, accessory, rows, t)]
}

fn accounts_pane(s: &State, t: Tokens) -> Vec<El> {
    // Master-detail (v1 Accounts.tsx): provider groups left,
    // selected account right. Seed: Codex Plus + Claude Max
    // terminal logins signed in, Cursor/Antigravity not.
    let st = &s.settings;
    let groups: [(&str, &str, &str, bool); 4] = [
        ("Codex", "Terminal login", "Plus", true),
        ("Claude Code", "Terminal login", "Max", true),
        ("Cursor", "Not signed in", "Not signed in", false),
        ("Antigravity", "Not signed in", "Not signed in", false),
    ];
    let sel = st.account_sel.min(3);
    // Provider mark hues (v1 brand marks paint in colour).
    let mark = |i: usize| match i {
        1 => hue(0x00D9_7757),
        3 => hue(0x004B_A8F5),
        _ => t.text,
    };
    let mut left = col().w(248.0).padding(12.0).gap(2.0);
    for (i, (provider, name, plan, _)) in groups.iter().enumerate() {
        let on = i == sel;
        left = left
            .child(
                row()
                    .items_center()
                    .gap(6.0)
                    .px(8.0)
                    .pt(if i == 0 { 2.0 } else { 13.0 })
                    .pb(2.0)
                    .child(icon(&GEAR, 13.0).color(mark(i)))
                    .child(label(provider, 13.0, 600.0, t.dim(0.62))),
            )
            .child(
                row()
                    .key(format!("account-row-{i}"))
                    .role("button")
                    .label((*name).to_owned())
                    .a11y_selected(on)
                    .items_center()
                    .gap(10.0)
                    .px(8.0)
                    .py(6.0)
                    .radius(8.0)
                    .fill(if on {
                        accent(t).alpha(0.12)
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(t.wash(0.04))
                    .on_press(move |s: &mut State| {
                        s.settings.account_sel = i;
                    })
                    .child(
                        el().size(32.0, 32.0)
                            .radius(8.0)
                            .center()
                            .fill(t.wash(0.06))
                            .child(icon(&GEAR, 16.0).color(mark(i))),
                    )
                    .child(
                        col()
                            .gap(1.0)
                            .child(label(name, 14.0, 500.0, t.text))
                            .child(label(plan, 12.5, 400.0, t.dim(0.62))),
                    ),
            );
    }
    let (provider, name, plan, signed_in) = groups[sel];
    let mut right = col().grow(1.0).padding(24.0).gap(20.0);
    right = right.child(
        row()
            .items_center()
            .gap(12.0)
            .child(
                el().size(40.0, 40.0)
                    .radius(10.0)
                    .center()
                    .fill(t.wash(0.06))
                    .child(icon(&GEAR, 20.0).color(t.dim(0.62))),
            )
            .child(
                col()
                    .gap(1.0)
                    .child(label(name, 17.0, 600.0, t.text))
                    .child(label(plan, 13.0, 400.0, t.dim(0.62))),
            ),
    );
    if signed_in {
        right = right
            .child(
                col()
                    .gap(12.0)
                    .child(label("Machines", 13.0, 600.0, t.dim(0.62)))
                    .child(
                        row()
                            .items_center()
                            .gap(8.0)
                            .px(14.0)
                            .py(8.0)
                            .radius(10.0)
                            .border(1.0, t.wash(0.09))
                            .child(label("This computer", 13.5, 500.0, t.text))
                            .child(label("This computer", 13.0, 400.0, t.dim(0.45)).grow(1.0))
                            .child(el().size(7.0, 7.0).radius(4.0).fill(hue(0x0022_C55E)))
                            .child(label("Signed in", 13.0, 400.0, t.dim(0.62)))
                            .child(icon(&GEAR, 14.0).color(accent(t))),
                    ),
            )
            .child(
                col()
                    .radius(12.0)
                    .border(1.0, t.wash(0.09))
                    .clip_rounded(12.0)
                    .child(compact_row(
                        &format!("Default for {provider}"),
                        switch("account-default", On::Yes, t, |s: &mut State| {
                            s.settings.patch("account_default", "toggle");
                        }),
                        t,
                    ))
                    .child(el().h(1.0).fill(t.wash(0.07)))
                    .child(compact_row(
                        "Projects",
                        button("account-projects", "Choose…", t, |s: &mut State| {
                            s.settings.patch("account_projects", "choose");
                        }),
                        t,
                    ))
                    .child(el().h(1.0).fill(t.wash(0.07)))
                    .child(compact_row(
                        "Compact idle threads",
                        select("account-compact", "Use default", t, |s: &mut State| {
                            s.settings.patch("account_compact", "default");
                        }),
                        t,
                    )),
            );
    } else {
        right = right.child(label(
            "Sign in to use this agent on this machine.",
            14.0,
            400.0,
            t.dim(0.62),
        ));
    }
    vec![
        row()
            .radius(12.0)
            // v1 card is 419 tall in the refs (141..560)
            // with empty space under the last group.
            .min_h(419.0)
            .fill(card_fill(t))
            .border(1.0, t.wash(0.09))
            .clip_rounded(12.0)
            .child(left)
            .child(el().w(1.0).fill(t.wash(0.09)))
            .child(right),
    ]
}

fn generic_pane(s: &State, t: Tokens, id: &str) -> Vec<El> {
    let st = &s.settings;
    match id {
        "integrations" => vec![section(
            "Connectors",
            vec![
                extra_row(
                    0,
                    "Offer connectors to agents",
                    "Signed-in connectors are available to threads you choose.",
                    st,
                    t,
                ),
                value_row("GitHub", "Connected · This computer", "Connected", t),
                value_row("Linear", "Not connected", "Connect", t),
            ],
            t,
        )],
        "tools" => vec![
            section(
                "MCP gateway",
                vec![extra_row(
                    1,
                    "Offer MCP servers to agents",
                    "Servers set up once on this machine, offered to the threads you choose.",
                    st,
                    t,
                )],
                t,
            ),
            section(
                "Servers",
                vec![
                    value_row("filesystem", "Local command · 14 tools", "On", t),
                    setting_row(
                        "Add server",
                        "A command or address, with its token and headers.",
                        button("tools-add-server", "Add server", t, |s: &mut State| {
                            s.settings.patch("mcp_add", "open")
                        }),
                        t,
                    ),
                ],
                t,
            ),
        ],
        "skills" => vec![section(
            "Skills",
            vec![
                value_row("ohmyrust", "This computer · in sync", "Synced", t),
                value_row("ponytail", "This computer · in sync", "Synced", t),
                extra_row(
                    2,
                    "Copy missing skills",
                    "Copy a skill where it is missing; nothing copies by itself.",
                    st,
                    t,
                ),
            ],
            t,
        )],
        "plugins" => vec![section(
            "Plugins and sources",
            vec![
                value_row(
                    "Marketplaces",
                    "Sources your agents read plugins from.",
                    "2 sources",
                    t,
                ),
                extra_row(
                    3,
                    "Review before installing",
                    "Review what a plugin brings, then choose where to install it.",
                    st,
                    t,
                ),
            ],
            t,
        )],
        "projects" => vec![
            section(
                "When a thread settles",
                vec![
                    extra_row(
                        4,
                        "Stop dev servers",
                        "Stop the thread's dev server and free its port when it settles.",
                        st,
                        t,
                    ),
                    extra_row(
                        5,
                        "Clean build output",
                        "Remove target and node_modules from settled worktrees.",
                        st,
                        t,
                    ),
                ],
                t,
            ),
            section(
                "Worktrees",
                vec![value_row(
                    "Worktree disk space",
                    "Across every project on this machine.",
                    "—",
                    t,
                )],
                t,
            ),
        ],
        "computer" => vec![
            section(
                "Access",
                vec![
                    extra_row(
                        6,
                        "Ask before using an app",
                        "Agents ask first; apps you allow are used without asking.",
                        st,
                        t,
                    ),
                    value_row(
                        "Allowed apps",
                        "Apps agents may use without asking.",
                        "None yet",
                        t,
                    ),
                ],
                t,
            ),
            section(
                "Setup",
                vec![value_row(
                    "Driver",
                    "Accessibility and screen recording for agent control.",
                    "Ready",
                    t,
                )],
                t,
            ),
        ],
        "background" => vec![section(
            "Background",
            vec![
                switch_row(
                    "Save power on battery",
                    "Releases idle agents after a minute and holds harness updates until you plug in.",
                    "save_power_on_battery",
                    st,
                    t,
                ),
                switch_row(
                    "Keep awake while working",
                    "Running and approval-bound threads are never released.",
                    "keep_awake_while_working",
                    st,
                    t,
                ),
            ],
            t,
        )],
        // Storage paints from `storage_pane` (pane dispatch).
        "storage" => Vec::new(),
        _ => vec![
            // About
            section(
                "About",
                vec![
                    value_row("Koko", "App version and update status.", "0.3.2", t),
                    value_row(
                        "Daemon",
                        "Bundled with the app and updated with it.",
                        "kokod",
                        t,
                    ),
                    setting_row(
                        "Update track",
                        "Dev gets new features first and may have rough edges. Stable gets them once they have settled.",
                        select("settings-update-track", "Stable", t, |s: &mut State| {
                            s.settings.patch("update_track", "dev")
                        }),
                        t,
                    ),
                ],
                t,
            ),
            section(
                "Command line",
                vec![value_row(
                    "Terminal command",
                    "The koko command in your terminal.",
                    "Installed",
                    t,
                )],
                t,
            ),
        ],
    }
}

/// Settings > Storage (v1 settings/Storage.tsx): the
/// sizes card in its loading state — `storage.stats` /
/// `storage.reclaim` have no daemon command seam yet, so
/// no sizes or reclaim action are faked (v1 loading paints
/// "…" values, "Reading sizes…", and no button) — then
/// Terminal command history, wired for real: entering the
/// tab asks `terminals.history.list` for the kept count,
/// "Clear history" (disabled at zero/unanswered) swaps to
/// the destructive "Clear all" + ghost "Keep" confirm,
/// and Clear all queues `terminals.history.clear` on the
/// terminal outbox the poll already drains. A refused
/// clear names itself under the description (v1 toasts;
/// no toast surface here) and the confirm stays up.
fn storage_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    let total = s.rest.term.history_total;
    let kept = total.map_or(0, |(total, _)| total);
    let failed = s.rest.term.history_error.clone();
    let busy = history_clear_busy(st.history_clearing.into(), total, failed.is_some().into());
    let control = if st.history_confirming && kept > 0 {
        row()
            .gap(6.0)
            .child(destructive_button(
                "history-clear-confirm",
                "Clear all",
                busy.into(),
                t,
                |s: &mut State| {
                    if s.settings.press_clear_history(s.client.is_some().into()) {
                        s.rest.term.clear_history();
                    }
                },
            ))
            .child(ghost_button(
                "history-clear-keep",
                "Keep",
                t,
                |s: &mut State| {
                    s.settings.history_confirming = false;
                    s.settings.history_clearing = false;
                },
            ))
    } else if kept > 0 {
        button("history-clear", "Clear history", t, |s: &mut State| {
            s.settings.history_confirming = true;
        })
    } else {
        disabled_button("history-clear", "Clear history", t)
    };
    let mut history_text = col()
        .grow(1.0)
        .shrink()
        .gap(4.0)
        .child(
            label("Recorded commands", 14.0, 500.0, t.text)
                .font(font(14.0, 500.0).lh(21.0))
                .wrap(),
        )
        .child(
            label(&history_desc(total), 14.0, 400.0, t.dim(0.62))
                .font(font(14.0, 400.0).lh(22.4))
                .wrap()
                .w(451.0)
                .shrink(),
        );
    if let Some(error) = &failed {
        history_text = history_text.child(
            label(
                error,
                13.0,
                400.0,
                if t.dark {
                    hue(0x00FF_8A83)
                } else {
                    hue(0x00C4_2520)
                },
            )
            .wrap()
            .w(451.0)
            .shrink(),
        );
    }
    vec![
        section(
            "Storage",
            vec![
                value_row("Database", "Threads, their history and settings.", "…", t),
                value_row(
                    "Images and files",
                    "Screenshots, pasted images and documents agents read.",
                    "…",
                    t,
                ),
                setting_row("Reclaim space", "Reading sizes…", el(), t),
            ],
            t,
        ),
        section(
            "Terminal command history",
            vec![
                row()
                    .items_center()
                    .gap(20.0)
                    .px(18.0)
                    .py(16.0)
                    .child(history_text)
                    .child(control),
            ],
            t,
        ),
    ]
}

/// Settings > Machines: the network card + member list
/// (`crate::rest::machines_pane`), then the v1 depth rows
/// with a daemon call behind them, live-only so the seeded
/// missing-Tailscale card (the parity ref) is unchanged:
/// Updates follow row (`network.follow_updates.set`),
/// Your-network keep-reachable (`network.keep_reachable.set`)
/// and keep-network-data (whole-document `settings.update`).
/// Doctor/outbox/update-all/SSH-add stay owed: their
/// answers are not a status (docs/machines-rpc.md).
fn machines_sections(s: &State, t: Tokens) -> Vec<El> {
    let mut sections = crate::rest::machines_pane(s, t);
    let st = &s.settings;
    if !s.rest.machines_live {
        return sections;
    }
    // Updates (v1 settings/Updates.tsx follow row): the
    // switch is disabled until a status answer reports
    // `follow_updates` (v1 `following === undefined`), then
    // queues `network.follow_updates.set`, single-flight
    // like keep-reachable. Update-all / per-machine rows
    // stay owed: their answers are not a status.
    let follow_control = match st.follow_updates {
        Some(on) => switch(
            "machines-follow-updates",
            on.into(),
            t,
            move |s: &mut State| {
                let next = !on;
                if s.rest
                    .queue_machine(crate::machines_rpc::MachineAction::SetFollowUpdates(next))
                {
                    s.settings.follow_updates = Some(next);
                }
            },
        ),
        None => el()
            .key("machines-follow-updates".to_owned())
            .role("switch")
            .label("machines-follow-updates".to_owned())
            .size(32.0, 20.0)
            .radius(10.0)
            .fill(if t.dark {
                hue(0x004A_4A4A)
            } else {
                hue(0x00D4_D4D4)
            })
            .child(
                el().size(16.0, 16.0)
                    .radius(8.0)
                    .fill(Color::WHITE.alpha(0.55))
                    .absolute(2.0, 2.0),
            ),
    };
    sections.push(section(
        "Updates",
        vec![setting_row(
            "Keep all machines on the same version",
            "A machine updates itself, once it is idle, when another one runs a newer version. A deb or rpm install shows the command to run instead.",
            follow_control,
            t,
        )],
        t,
    ));
    if st.keep_reachable.is_none() && st.keep_network_data.is_none() {
        return sections;
    }
    let mut rows = Vec::new();
    if let Some(on) = st.keep_reachable {
        rows.push(setting_row(
            "Keep this machine reachable when Koko is closed",
            if on {
                "Koko starts in the background when you sign in, so your other machines reach this one with the app closed."
            } else {
                "Your other machines reach this one only while Koko is open."
            },
            switch(
                "machines-keep-reachable",
                on.into(),
                t,
                move |s: &mut State| {
                    let next = !on;
                    // Single-flight: a dropped press (another
                    // mutation flying) leaves the switch as
                    // the daemon last reported it.
                    if s.rest.queue_machine(
                        crate::machines_rpc::MachineAction::SetKeepReachable(next),
                    ) {
                        s.settings.keep_reachable = Some(next);
                    }
                },
            ),
            t,
        ));
    }
    if let Some(on) = st.keep_network_data {
        rows.push(setting_row(
            "Keep network data",
            "Keep cached project and thread lists from your other machines on this computer.",
            switch(
                "machines-keep-network-data",
                on.into(),
                t,
                move |s: &mut State| {
                    let next = !on;
                    s.settings.keep_network_data = Some(next);
                    s.settings.patch(
                        "network.keep_network_data",
                        if next { "true" } else { "false" },
                    );
                },
            ),
            t,
        ));
    }
    // Filter trigger label as the section accessory when
    // several machines exist (v1 MachineFilter label; the
    // chosen filter itself is set from the sidebar menu).
    let accessory = if s.rest.machines.len() > 1 {
        let rows: Vec<(&str, &str)> = s
            .rest
            .machines
            .iter()
            .map(|m| (m.id.as_str(), m.name.as_str()))
            .collect();
        Some(label(
            &crate::machines_rpc::filter_label(&rows, st.machine_filter.as_deref()),
            13.0,
            400.0,
            t.dim(0.62),
        ))
    } else {
        None
    };
    sections.push(section_trailing("Your network", accessory, rows, t));
    sections
}

fn pane(s: &State, t: Tokens) -> Vec<El> {
    match TABS[s.settings.tab.min(TABS.len() - 1)].id {
        "general" => general_pane(s, t),
        "appearance" => appearance_pane(s, t),
        "notifications" => notifications_pane(s, t),
        "keyboard" => keyboard_pane(s, t),
        "agents" => agents_pane(s, t),
        "devices" => devices_pane(s, t),
        "accounts" => accounts_pane(s, t),
        "machines" => machines_sections(s, t),
        "storage" => storage_pane(s, t),
        id => generic_pane(s, t, id),
    }
}

/// Agent-providers sub-pages (v1 AGENT_PAGES segmented,
/// fill): Agents / Models / Behavior / Coordinator /
/// Updates. Opens on Agents.
fn agent_pages(s: &State, t: Tokens) -> El {
    const PAGES: [&str; 5] = ["Agents", "Models", "Behavior", "Coordinator", "Updates"];
    let mut track = row()
        .key("agent-page")
        .h(34.0)
        .items_center()
        .padding(3.0)
        .gap(2.0)
        .radius(10.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.05 }));
    for (i, name) in PAGES.iter().enumerate() {
        let on = i == s.settings.agent_page;
        track = track.child(
            row()
                .key(format!("agent-page-{i}"))
                .role("button")
                .label((*name).to_owned())
                .a11y_selected(on)
                .h(28.0)
                .grow(1.0)
                .center()
                .radius(7.0)
                .fill(if on { t.popover } else { Color::TRANSPARENT })
                .shadow(if on { 1.0 } else { 0.0 }, 3.0, Color::BLACK.alpha(0.10))
                .hover(t.wash(0.04))
                .on_press(move |s: &mut State| s.settings.agent_page = i)
                .child(label(
                    name,
                    13.0,
                    if on { 500.0 } else { 400.0 },
                    if on { t.text } else { t.dim(0.68) },
                )),
        );
    }
    track
}

/// Whole settings page inside the card (nav + content pane).
pub fn view(s: &State, t: Tokens) -> El {
    let tab = &TABS[s.settings.tab.min(TABS.len() - 1)];
    let mut column = col().w(680.0).pt(26.0);
    let mut title_row = row()
        .items_center()
        .child(label(tab.label, 28.0, 600.0, t.text).grow(1.0));
    if tab.id == "accounts" {
        // v1 Add account carries the accounts glyph and
        // sits 3px above the title centre line.
        title_row = title_row.child(
            row()
                .key("accounts-add")
                .role("button")
                .label("Add account")
                .h(28.0)
                .items_center()
                .gap(6.0)
                .px(12.0)
                .mb(6.0)
                .radius(8.0)
                .fill(t.wash(if t.dark { 0.075 } else { 0.05 }))
                .hover(t.wash(0.09))
                .on_press(|s: &mut State| s.settings.patch("account_add", "open"))
                .child(icon(&USERS, 14.0).color(t.pack(0x00FF_8DB6)))
                .child(label("Add account", 13.0, 500.0, t.text)),
        );
    }
    let mut heading = col()
        .gap(if tab.id == "agents" { 16.0 } else { 9.0 })
        .pb(if tab.id == "agents" {
            20.0
        } else if tab.desc.is_empty() {
            34.0
        } else {
            38.0
        })
        .child(title_row);
    if tab.id == "agents" {
        // v1 agent-page header: title + fill segmented
        // (Agents opens first), no description line.
        heading = heading.child(agent_pages(s, t));
    } else if !tab.desc.is_empty() {
        heading = heading.child(label(tab.desc, 14.0, 400.0, t.dim(0.62)).wrap());
    }
    column = column.child(heading);
    for section_el in pane(s, t) {
        column = column.child(section_el);
    }
    column = column.child(el().h(64.0));
    let content = col()
        .key("settings-content")
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .items_center()
        .fill(t.content)
        .corners([0.0, 12.0, 12.0, 0.0])
        .child(column.scroll(ScrollSpec::default()).shrink().min_h(0.0));
    row()
        .key("page-settings")
        .grow(1.0)
        .h_full()
        .child(nav(s, t))
        .child(content)
}

/// Requests surface: queue slivers + the front card over the
/// composer column (v1 StackedPanel + ApprovalCard). Only
/// the front request paints; answering advances the queue.
pub fn requests_view(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    let mut column = col().key("requests-column").w(735.0).items_center();
    let Some(front) = st.requests.first() else {
        return column;
    };
    // Sheets peeking above the card while more wait (max 2).
    let sliver = |width: f32, alpha: f32| {
        el().w(width)
            .h(5.0)
            .mb(-1.0)
            .corners([10.0, 10.0, 0.0, 0.0])
            .fill(t.popover.alpha(alpha))
            .border(1.0, t.wash(0.076))
    };
    if st.requests.len() > 2 {
        column = column.child(sliver(735.0 * 0.84, 0.45));
    }
    if st.requests.len() > 1 {
        column = column.child(sliver(735.0 * 0.887, 0.7));
    }
    let mut card = col()
        .key("request-card")
        .w(735.0)
        .radius(13.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.076))
        .child(
            row().mt(4.0).mb(-2.0).mx(6.0).child(el().grow(1.0)).child(
                row()
                    .key("request-hide")
                    .role("button")
                    .label("Hide this request while reading")
                    .h(22.0)
                    .items_center()
                    .px(8.0)
                    .radius(7.0)
                    .hover(t.wash(0.045))
                    .on_press(|s: &mut State| {
                        s.settings.requests_open = false;
                    })
                    .child(label("Hide while I read", 12.0, 500.0, t.dim(0.45))),
            ),
        );
    let mut body = col().px(16.0).pt(14.0).pb(12.0);
    // Header: glyph tile, title, queue badge, folder chip.
    let mut header = row()
        .items_center()
        .gap(10.0)
        .min_h(24.0)
        .child(
            el().size(24.0, 24.0)
                .radius(7.0)
                .center()
                .fill(t.wash(0.06))
                .child(
                    icon(
                        if front.title.contains("edit") {
                            &PENCIL
                        } else if front.mono_well {
                            &TERM
                        } else {
                            &EYE
                        },
                        14.0,
                    )
                    .color(t.dim(0.62)),
                ),
        )
        .child(
            label(&front.title, 14.0, 600.0, t.text)
                .grow(1.0)
                .shrink()
                .truncate(),
        );
    if st.requests.len() > 1 {
        header = header.child(
            row()
                .h(20.0)
                .items_center()
                .px(7.0)
                .radius(10.0)
                .fill(accent(t).alpha(if t.dark { 0.16 } else { 0.10 }))
                .child(label(
                    &format!("1 of {}", st.requests.len()),
                    11.5,
                    600.0,
                    accent_fg(t),
                )),
        );
    }
    header = header.child(
        row()
            .h(22.0)
            .items_center()
            .gap(5.0)
            .pl(7.0)
            .pr(9.0)
            .radius(11.0)
            .fill(t.wash(0.06))
            .child(icon(&FOLDER, 13.0).color(t.pack(0x00FE_C844)))
            .child(label(&front.chip, 12.0, 500.0, t.dim(0.68)).truncate()),
    );
    body = body.child(header);
    // Content well: command mono with $ gutter, else plain.
    let well_text = if front.mono_well {
        row()
            .gap(10.0)
            .child(label("$", 12.0, 400.0, t.dim(0.45)).font(font(12.0, 400.0).mono()))
            .child(
                label(&front.well, 12.0, 400.0, t.dim(0.88))
                    .font(font(12.0, 400.0).mono())
                    .wrap()
                    .grow(1.0)
                    .shrink(),
            )
    } else {
        row().child(
            label(&front.well, 13.0, 400.0, t.dim(0.88))
                .wrap()
                .grow(1.0)
                .shrink(),
        )
    };
    body = body.child(
        col()
            .key("request-well")
            .mt(10.0)
            .pl(10.0)
            .pr(12.0)
            .py(9.0)
            .radius(9.0)
            .fill(if t.dark {
                hue(0x0023_2323)
            } else {
                hue(0x00EA_E9E4)
            })
            .border(1.0, t.wash(0.06))
            .child(well_text),
    );
    // Numbered rows, bled 8 into the gutter, gap 2.
    let mut rows = col().mt(10.0).mx(-8.0).gap(2.0);
    for (i, (name, _kind)) in front.options.iter().enumerate() {
        let highlighted = i == 0;
        let fg = if highlighted { accent_fg(t) } else { t.text };
        rows = rows.child(
            row()
                .key(format!("request-option-{i}"))
                .role("button")
                .label(name.clone())
                .min_h(32.0)
                .items_center()
                .gap(10.0)
                .px(8.0)
                .py(7.0)
                .radius(10.0)
                .fill(if highlighted {
                    accent(t).alpha(if t.dark { 0.16 } else { 0.09 })
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.045))
                .on_press(move |s: &mut State| s.settings.answer(i))
                .child(
                    el().w(24.0).h(18.0).center().child(
                        el().size(18.0, 18.0)
                            .radius(5.0)
                            .center()
                            .border(
                                1.0,
                                if highlighted {
                                    accent(t).alpha(0.6)
                                } else {
                                    t.wash(0.12)
                                },
                            )
                            .child(label(
                                &format!("{}", i + 1),
                                11.0,
                                600.0,
                                if highlighted { fg } else { t.dim(0.62) },
                            )),
                    ),
                )
                .child(
                    option_label(name, fg, if highlighted { 600.0 } else { 500.0 }, t)
                        .grow(1.0)
                        .shrink(),
                )
                .child(if highlighted {
                    label("↵", 13.0, 400.0, fg)
                } else {
                    el().size(13.0, 13.0)
                }),
        );
    }
    body = body.child(rows);
    // Hint line + Cancel turn.
    let kbd = |keys: &str| {
        row()
            .h(18.0)
            .items_center()
            .px(5.0)
            .radius(5.0)
            .fill(t.wash(0.06))
            .border(1.0, t.wash(0.10))
            .child(label(keys, 11.0, 500.0, t.dim(0.62)))
    };
    let hint = |text: &str| label(text, 12.0, 400.0, t.dim(0.45));
    body = body.child(
        row()
            .mt(8.0)
            .min_h(22.0)
            .items_center()
            .gap(5.0)
            .child(kbd("↑ ↓"))
            .child(hint("to move"))
            .child(hint("·"))
            .child(kbd("1"))
            .child(hint("–"))
            .child(kbd(&front.options.len().to_string()))
            .child(hint("or"))
            .child(kbd("↵"))
            .child(hint("to choose"))
            .child(el().grow(1.0))
            .child(
                row()
                    .key("request-cancel")
                    .role("button")
                    .label("Cancel turn")
                    .h(22.0)
                    .items_center()
                    .gap(6.0)
                    .pl(8.0)
                    .pr(6.0)
                    .radius(7.0)
                    .hover(t.wash(0.06))
                    .on_press(|s: &mut State| {
                        s.settings.patch("request_cancel", "turn");
                    })
                    .child(label("Cancel turn", 12.0, 500.0, t.dim(0.62)))
                    .child(kbd("esc")),
            ),
    );
    card = card.child(body);
    column.child(card)
}

/// Option label with `code` parts as mono chips (RowLabel).
fn option_label(name: &str, fg: Color, weight: f32, t: Tokens) -> El {
    if !name.contains('`') {
        return label(name, 13.0, weight, fg).truncate();
    }
    let mut row_el = row().items_center().gap(4.0);
    for (i, part) in name.split('`').enumerate() {
        if part.is_empty() {
            continue;
        }
        if i % 2 == 1 {
            row_el = row_el.child(
                row()
                    .h(20.0)
                    .items_center()
                    .px(5.0)
                    .radius(5.0)
                    .fill(if weight > 500.0 {
                        accent(t).alpha(0.2)
                    } else {
                        t.wash(0.06)
                    })
                    .child(label(part, 11.5, 400.0, fg).font(font(11.5, 400.0).mono())),
            );
        } else {
            row_el = row_el.child(label(part.trim(), 13.0, weight, fg));
        }
    }
    row_el
}

/// Starter templates (v1 SCHEDULE_TEMPLATES): name, blurb,
/// timing line, glyph.
const TEMPLATES: [(&str, &str, &str); 3] = [
    (
        "Nightly test self-healing",
        "Run the tests overnight, fix what broke",
        "Every day at 2:00 AM",
    ),
    (
        "PR gatekeeper",
        "Watch open pull requests for blockers",
        "Weekdays at 9:00 AM",
    ),
    (
        "Dependency watch",
        "Outdated and vulnerable dependencies, weekly",
        "Mondays at 7:30 AM",
    ),
];

/// Schedules rail page: list in the sidebar's place +
/// choose-a-schedule empty page with starter templates.
/// Opening a schedule (editor) is a later slice; rows record
/// the open intent, enable state is the daemon's.
pub fn schedules_view(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    let mut list = col()
        .key("schedules-sidebar")
        .w(256.0)
        .h_full()
        .fill(t.sidebar)
        .corners([12.0, 0.0, 0.0, 12.0])
        .child(
            row()
                .h(48.0)
                .items_center()
                .pl(16.0)
                .pr(10.0)
                .gap(8.0)
                .child(label("Schedules", 15.0, 600.0, t.text).grow(1.0))
                .child(
                    el().key("schedule-new")
                        .role("button")
                        .label("New schedule")
                        .size(28.0, 28.0)
                        .radius(7.0)
                        .center()
                        .hover(t.wash(0.045))
                        .on_press(|s: &mut State| {
                            s.settings.patch("schedule_new", "open");
                        })
                        .child(icon(&PLUS, 16.0).color(t.pack(0x0067_B0EC))),
                ),
        );
    let mut rows = col().grow(1.0).min_h(0.0);
    for (i, sched) in st.schedules.iter().enumerate() {
        rows = rows.child(
            col().px(8.0).child(
                row()
                    .key(format!("schedule-row-{}", sched.id))
                    .role("button")
                    .label(sched.name.clone())
                    .h(44.0)
                    .items_center()
                    .gap(9.0)
                    .px(8.0)
                    .radius(7.0)
                    .hover(t.wash(0.04))
                    .on_press(move |s: &mut State| {
                        s.settings.open_schedule = Some(i);
                    })
                    .child(
                        el().w(16.0)
                            .center()
                            .child(el().size(7.0, 7.0).radius(4.0).fill(hue(0x009A_86CF))),
                    )
                    .child(
                        col()
                            .grow(1.0)
                            .shrink()
                            .gap(1.0)
                            .child(
                                label(
                                    &sched.name,
                                    13.0,
                                    400.0,
                                    if sched.enabled { t.text } else { t.dim(0.62) },
                                )
                                .truncate(),
                            )
                            .child(label(&sched.line, 12.0, 400.0, t.dim(0.45)).truncate()),
                    ),
            ),
        );
    }
    list = list.child(rows.scroll(ScrollSpec::default()).shrink().min_h(0.0));
    // Suggested automations under the list.
    let mut suggested = col().key("schedules-suggested").px(8.0).pb(10.0);
    suggested = suggested.child(
        row()
            .items_center()
            .gap(8.0)
            .pl(8.0)
            .pr(2.0)
            .pt(10.0)
            .pb(4.0)
            .child(label("Suggested", 12.0, 600.0, t.dim(0.62)).grow(1.0))
            .child(
                row()
                    .key("schedules-suggested-not-now")
                    .role("button")
                    .label("Not now")
                    .h(24.0)
                    .items_center()
                    .px(8.0)
                    .radius(6.0)
                    .hover(t.wash(0.045))
                    .on_press(|s: &mut State| {
                        s.settings.patch("schedules_suggestions", "hidden");
                    })
                    .child(label("Not now", 12.0, 500.0, t.dim(0.62))),
            ),
    );
    for (name, blurb, _timing) in TEMPLATES {
        suggested = suggested.child(
            row()
                .min_h(44.0)
                .items_center()
                .gap(9.0)
                .pl(8.0)
                .pr(2.0)
                .radius(7.0)
                .hover(t.wash(0.04))
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(1.0)
                        .child(label(name, 13.0, 400.0, t.text).truncate())
                        .child(label(blurb, 12.0, 400.0, t.dim(0.45)).truncate()),
                ),
        );
    }
    list = list.child(suggested);
    // Empty page: media card, title, description, primary
    // button, starter template cards.
    let mut cards = row().gap(8.0).w(560.0);
    for (name, blurb, timing) in TEMPLATES {
        cards = cards.child(
            col()
                .grow(1.0)
                .gap(2.0)
                .padding(11.0)
                .radius(12.0)
                .fill(card_fill(t))
                .border(1.0, t.wash(0.09))
                .hover(t.wash(0.03))
                .child(
                    el().size(26.0, 26.0)
                        .mb(8.0)
                        .radius(8.0)
                        .center()
                        .fill(t.wash(0.06))
                        .child(icon(&CALENDAR, 15.0).color(t.pack(0x00F8_9EBD))),
                )
                .child(label(name, 13.0, 600.0, t.text).wrap())
                .child(label(blurb, 12.0, 400.0, t.dim(0.62)).wrap())
                .child(label(timing, 12.0, 400.0, t.dim(0.45)).truncate()),
        );
    }
    if let Some(open) = st.open_schedule.filter(|i| *i < st.schedules.len()) {
        let sched = &st.schedules[open];
        let detail = col()
            .key("schedule-detail")
            .grow(1.0)
            .h_full()
            .min_h(0.0)
            .padding(32.0)
            .gap(16.0)
            .fill(t.content)
            .corners([0.0, 12.0, 12.0, 0.0])
            .child(
                row()
                    .items_center()
                    .gap(12.0)
                    .child(label(&sched.name, 20.0, 600.0, t.text).grow(1.0))
                    .child(button(
                        "schedule-toggle",
                        if sched.enabled { "Pause" } else { "Resume" },
                        t,
                        move |s: &mut State| {
                            if let Some(row) = s.settings.schedules.get_mut(open) {
                                row.enabled = !row.enabled;
                                let (id, enabled) = (row.id.clone(), row.enabled);
                                s.settings.outbox.push(Out::ScheduleEnabled { id, enabled });
                            }
                        },
                    )),
            )
            .child(label(&sched.line, 14.0, 400.0, t.dim(0.62)))
            .child(label(
                "The schedule editor lands in a later slice; pause/resume is wired to the daemon.",
                13.0,
                400.0,
                t.dim(0.45),
            ));
        return row()
            .grow(1.0)
            .h_full()
            .min_h(0.0)
            .child(list)
            .child(detail);
    }
    let page = col()
        .key("schedules-empty")
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .items_center()
        .justify_center()
        .gap(24.0)
        .padding(48.0)
        .fill(t.content)
        .corners([0.0, 12.0, 12.0, 0.0])
        .child(
            col()
                .items_center()
                .child(
                    el().size(36.0, 36.0)
                        .mb(24.0)
                        .radius(8.0)
                        .center()
                        .fill(t.card)
                        .border(1.0, t.wash(0.10))
                        .shadow(1.0, 3.0, Color::BLACK.alpha(0.05))
                        .child(icon(&CALENDAR, 18.0).color(t.pack(0x00F8_9EBD))),
                )
                .child(label("Choose a schedule", 20.0, 600.0, t.text))
                .child(
                    label(
                        "An agent runs your prompt at the times you pick.",
                        14.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .mt(4.0),
                ),
        )
        .child(
            col()
                .items_center()
                .gap(16.0)
                .child(
                    row()
                        .key("schedules-create")
                        .role("button")
                        .label("New schedule")
                        .h(32.0)
                        .items_center()
                        .gap(6.0)
                        .px(14.0)
                        .radius(8.0)
                        .fill(accent(t).alpha(0.14))
                        .hover(accent(t).alpha(0.20))
                        .on_press(|s: &mut State| {
                            s.settings.patch("schedule_new", "open");
                        })
                        .child(icon(&PLUS, 14.0).color(accent(t)))
                        .child(label("New schedule", 13.5, 500.0, accent(t))),
                )
                .child(
                    col()
                        .items_center()
                        .gap(8.0)
                        .pt(28.0)
                        .child(label("Start from a template", 12.0, 400.0, t.dim(0.62)))
                        .child(cards),
                ),
        );
    row()
        .key("page-schedules")
        .grow(1.0)
        .h_full()
        .child(list)
        .child(page)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_answers_in_order_decline_last() {
        let mut st = Settings {
            requests: seed_requests(),
            requests_open: true,
            ..Settings::default()
        };
        assert_eq!(st.requests.len(), 3);
        for req in &st.requests {
            assert_eq!(req.options.last().map(|(_, k)| k.as_str()), Some("decline"));
        }
        st.answer(0);
        assert_eq!(st.answered, vec!["allow_once".to_owned()]);
        assert_eq!(st.requests.len(), 2);
        st.answer(2);
        st.answer(1);
        assert_eq!(st.answered.len(), 3);
        assert!(st.requests.is_empty());
        assert!(!st.requests_open, "empty queue closes the tray");
    }

    #[test]
    fn toggles_record_daemon_shaped_patches() {
        let mut st = Settings::default();
        apply_toggle(&mut st, "worktrees_default");
        assert!(st.worktrees_default);
        apply_toggle(&mut st, "fetch_base_branch");
        assert!(!st.fetch_base_branch);
        assert_eq!(
            st.patches,
            vec![
                "worktrees_default=true".to_owned(),
                "fetch_base_branch=false".to_owned()
            ]
        );
    }

    #[test]
    fn doc_apply_and_patch_queue_daemon_write() {
        let mut st = Settings::default();
        // No doc: patch records locally, nothing queued.
        apply_toggle(&mut st, "worktrees_default");
        assert!(st.outbox.is_empty());
        st.apply_doc(serde_json::json!({
            "default_provider": "codex",
            "default_permission_mode": "auto",
            "worktrees_default": true,
            "generate_titles": false,
            "orchestration": {"max_active_children": 8},
        }));
        assert_eq!(st.default_provider, 0);
        assert_eq!(st.default_permission, 2);
        assert!(st.worktrees_default);
        assert!(!st.generate_titles);
        assert_eq!(st.max_active_children, 8);
        apply_toggle(&mut st, "generate_titles");
        assert_eq!(st.outbox, vec![Out::SettingsDoc]);
        assert_eq!(
            st.doc.as_ref().unwrap()["generate_titles"],
            serde_json::json!(true)
        );
        // Answer queues approvals.respond with deny for decline.
        st.requests = seed_requests();
        st.requests_open = true;
        st.answer(2);
        assert_eq!(
            st.outbox.last(),
            Some(&Out::Respond {
                id: "r4-approval-1".to_owned(),
                decision: "deny".to_owned(),
            })
        );
    }

    #[test]
    fn approval_mapping_command_edit_question() {
        let cmd = request_from_approval(
            &serde_json::json!({
                "id": "a1", "tool_name": "Bash",
                "input": {"command": "cargo test"},
                "suggestions": [{"rules": [{"ruleContent": "cargo test:*"}]}],
            }),
            "/seed",
        );
        assert_eq!(cmd.title, "Run this command?");
        assert_eq!(
            cmd.options[1].0,
            "Allow `cargo test` commands for this session"
        );
        assert_eq!(cmd.options.last().unwrap().1, "decline");
        let edit = request_from_approval(
            &serde_json::json!({
                "id": "a2", "tool_name": "Edit",
                "input": {"file_path": "src/x.rs"}, "suggestions": [],
            }),
            "/seed",
        );
        assert_eq!(edit.title, "Apply this edit?");
        assert_eq!(edit.well, "src/x.rs");
    }

    #[test]
    fn machines_tab_index_points_at_machines() {
        assert_eq!(TABS[MACHINES_TAB].id, "machines");
        assert_eq!(TABS[MACHINES_TAB].group, "System");
    }

    #[test]
    fn machines_network_rows_come_from_the_document() {
        let mut st = Settings::default();
        // No network section: both rows hidden (v1).
        st.apply_doc(serde_json::json!({"notifications": true}));
        assert_eq!(st.keep_reachable, None);
        assert_eq!(st.keep_network_data, None);
        // Network section without keep_reachable (older
        // daemon): that row hidden, keep-network-data on
        // unless explicitly off (v1 !== false).
        st.apply_doc(serde_json::json!({"network": {"enabled": true, "port": 4174}}));
        assert_eq!(st.keep_reachable, None);
        assert_eq!(st.keep_network_data, Some(true));
        st.apply_doc(serde_json::json!({"network": {
            "enabled": true, "keep_reachable": true, "keep_network_data": false,
        }}));
        assert_eq!(st.keep_reachable, Some(true));
        assert_eq!(st.keep_network_data, Some(false));
        // Toggling keep-network-data patches the nested
        // field, siblings kept, and queues settings.update.
        st.patch("network.keep_network_data", "true");
        let doc = st.doc.as_ref().unwrap();
        assert_eq!(
            doc.pointer("/network/keep_network_data"),
            Some(&serde_json::json!(true))
        );
        assert_eq!(
            doc.pointer("/network/keep_reachable"),
            Some(&serde_json::json!(true))
        );
        assert_eq!(st.outbox.last(), Some(&Out::SettingsDoc));
    }

    #[test]
    fn storage_tab_index_and_history_copy_match_v1() {
        assert_eq!(TABS[STORAGE_TAB].id, "storage");
        // Unanswered: v1 plain line, button disabled.
        assert_eq!(
            history_desc(None),
            "Commands run in Koko terminals, with their exit status. They stay on this computer."
        );
        assert_eq!(
            history_desc(Some((0, 5000))),
            "0 of 5,000 kept on this computer. Commands run in Koko terminals, with their exit status; secret-looking commands are masked in lists."
        );
        assert_eq!(format_count(1_234_567), "1,234,567");
        assert_eq!(format_count(999), "999");
    }

    #[test]
    fn clear_history_press_guards_like_v1() {
        let mut st = Settings::default();
        // No client: no call, no busy latch (v1 guard).
        assert!(!st.press_clear_history(On::No));
        assert!(!st.history_clearing);
        assert!(st.press_clear_history(On::Yes));
        // Already clearing: twin press dropped.
        assert!(!st.press_clear_history(On::Yes));
        // Busy until the fold reports zero kept or a failure.
        assert!(history_clear_busy(On::Yes, Some((12, 5000)), On::No));
        assert!(history_clear_busy(On::Yes, None, On::No));
        assert!(!history_clear_busy(On::Yes, Some((0, 5000)), On::No));
        assert!(!history_clear_busy(On::Yes, Some((12, 5000)), On::Yes));
        assert!(!history_clear_busy(On::No, Some((12, 5000)), On::No));
    }

    #[test]
    fn search_filters_tabs_by_label_and_keywords() {
        let mut st = Settings::default();
        assert_eq!(st.visible_tabs().len(), TABS.len());
        st.query = TextEdit::new("privacy");
        let visible = st.visible_tabs();
        assert!(visible.iter().any(|&i| TABS[i].id == "appearance"));
        st.query = TextEdit::new("zzzz");
        assert!(st.visible_tabs().is_empty());
    }
    #[test]
    fn registry_order_popular_first_and_search_covers_all() {
        let mut st = Settings::default();
        st.seed_agents();
        let agents = st.registry.as_ref().unwrap();
        assert_eq!(agents.len(), 37);
        let ordered = registry_order(agents, "");
        assert_eq!(ordered[0].id, "gemini");
        assert_eq!(ordered[5].id, "opencode");
        // Search reaches past the popular six.
        let hits = registry_order(agents, "agent 37");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, "agent-37");
        assert!(registry_order(agents, "zzzz").is_empty());
    }

    #[test]
    fn devices_parse_caption_revoke_and_reach_text() {
        let value = serde_json::json!({"tokens": [
            {"id": "boot", "label": "bootstrap", "revoked": false},
            {"id": "t1", "label": "Phone", "role": "operator", "revoked": false,
             "expires_at": "2027-01-22T00:00:00Z"},
        ]});
        let rows = parse_devices(&value, 0);
        assert_eq!(rows.len(), 1, "bootstrap hidden");
        assert_eq!(rows[0].caption, "Operator · never used · expires Jan 22");
        let mut st = Settings {
            devices: Some(rows),
            ..Settings::default()
        };
        st.apply_call(&Call::Revoke("t1".to_owned()), Ok(serde_json::json!({})));
        assert!(st.devices.as_ref().unwrap()[0].revoked);
        assert_eq!(reach_text(&["Studio".to_owned()]), "Studio");
        assert_eq!(
            reach_text(&["Studio".to_owned(), "Laptop".to_owned(), "Mini".to_owned()]),
            "Studio, Laptop and Mini"
        );
        assert_eq!(
            reach_text(&[
                "A".to_owned(),
                "B".to_owned(),
                "C".to_owned(),
                "D".to_owned()
            ]),
            "A and 3 other machines"
        );
    }

    #[test]
    fn compaction_and_disabled_providers_round_trip_doc() {
        let mut st = Settings::default();
        st.apply_doc(serde_json::json!({
            "disabled_providers": ["pi"],
            "compaction": {"idle": "never",
                "auto_compact_tokens": {"codex": 200000},
                "background": ["claude-code"],
                "background_start_percent": 80},
        }));
        assert_eq!(st.disabled_providers, Some(vec!["pi".to_owned()]));
        assert_eq!(st.compaction_idle, "never");
        assert_eq!(st.compaction_tokens, vec![("codex".to_owned(), 200_000)]);
        assert_eq!(st.compaction_background, vec!["claude-code".to_owned()]);
        assert_eq!(st.compaction_start, 80);
        st.patch("compaction.auto_compact_tokens", "codex=");
        st.patch("disabled_providers", "");
        let doc = st.doc.as_ref().unwrap();
        assert_eq!(doc.pointer("/compaction/auto_compact_tokens/codex"), None);
        assert_eq!(
            doc.pointer("/compaction/idle"),
            Some(&serde_json::json!("never"))
        );
        assert_eq!(
            doc.pointer("/disabled_providers"),
            Some(&serde_json::json!([]))
        );
    }
}
