//! Seeded fake kokod data + RPC results, ported 1:1 from
//! `scripts/refs/fakedaemon.py` (itself copied from koko-v2).
//! Profiles select the reference-era seed per scene: the
//! parity/ references were captured per milestone against a
//! seed that changed between passes, so no single state
//! matches every reference.
//!
//! - `full` (default): every thread, transcript-era Alpha order.
//! - `sidebar`: no approval/streaming/transcript fixture
//!   threads, so Recents is on screen like the M2 reference.
//! - `composer`: Alpha in the M4 draft/model-picker order
//!   (Streaming second), same thread set as `full`.
//! - `r4`: sidebar thread set (no fixtures) + pending
//!   approvals on tid(1) + seeded schedules (seed_r4.rs).
//! - `r5`: full thread set + seeded tasks/find hits/terminal
//!   for the rest+projects refs (seed_r5.rs).
//! - `v052`: full thread set + the v0.5.2 surfaces (worktree
//!   groups, Storage worktrees, Usage Profile, queued tray,
//!   skill insert) for their first refs (seed_v052.rs).

use serde_json::{Value, json};

use crate::seed_dock::{
    WEBHOOK_RS, dock_artifacts, dock_diff, dock_git_log, dock_git_status, dock_notes, dock_pulls,
    dock_tree,
};
use crate::seed_r4::{pending_approvals, schedules};
use crate::seed_r5;
use crate::seed_v052;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Full,
    Sidebar,
    Composer,
    R4,
    R5,
    V052,
}

impl Profile {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "full" => Some(Self::Full),
            "sidebar" => Some(Self::Sidebar),
            "composer" => Some(Self::Composer),
            "r4" => Some(Self::R4),
            "r5" => Some(Self::R5),
            "v052" => Some(Self::V052),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Sidebar => "sidebar",
            Self::Composer => "composer",
            Self::R4 => "r4",
            Self::R5 => "r5",
            Self::V052 => "v052",
        }
    }
}

pub fn tid(n: u32) -> String {
    format!("01a2583e-0000-7000-8000-{n:012}")
}

fn project(id: &str, name: &str, path: &str) -> Value {
    json!({
        "id": id, "name": name, "path": path, "is_git": true,
        "brief_in_all_threads": false,
        "created_at": "2026-12-09T00:00:00Z",
        "updated_at": "2026-12-09T00:00:00Z",
    })
}

fn projects() -> Value {
    json!({"projects": [
        project("alpha", "Alpha Service", "/seed/alpha"),
        project("beta", "Beta Mobile", "/seed/beta"),
        project("gamma", "Gamma Experiments With A Long Project Name", "/seed/gamma"),
    ]})
}

// Seed row builder: positional fields mirror the Python tuple.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "seed row fields mirror the ported Python tuple; pinned is the JSON field name"
)]
// ohmyrust:allow RAW_BOOL_PARAM reason="pinned mirrors the JSON field name in the seed table"
fn thread(
    n: u32,
    proj: &str,
    title: &str,
    status: &str,
    seq: u32,
    pinned: bool,
    updated: &str,
) -> Value {
    json!({
        "id": tid(n), "project_id": proj, "title": title,
        "provider": {"kind": "claude-code", "instance": "default"},
        "status": status, "pinned": pinned,
        "permission_mode": "supervised", "cwd": "/seed",
        "created_at": "2026-12-09T00:00:00Z",
        "updated_at": format!("2026-12-09T{updated}:00Z"),
        "last_seq": seq,
    })
}

fn threads(profile: Profile) -> Value {
    let free = "00000000-0000-0000-0000-000000000001";
    // Sidebar order is pinned, then updated_at, then last_seq.
    // The composer-era Alpha order (Streaming second) is the
    // only profile difference besides the sidebar thread set;
    // Investigate stays first on its pin either way.
    let alpha_updated = |n: u32| -> &str {
        if profile != Profile::Composer {
            return "12:00";
        }
        match n {
            12 => "12:05",
            2 => "12:04",
            1 => "12:03",
            11 => "12:02",
            13 => "12:01",
            _ => "12:00",
        }
    };
    let mut rows = vec![
        thread(
            3,
            "alpha",
            "Investigate p99 latency",
            "idle",
            30,
            true,
            "12:00",
        ),
        thread(
            2,
            "alpha",
            "Add retry backoff to the payment webhook handler and cover it with tests",
            "idle",
            29,
            false,
            alpha_updated(2),
        ),
        thread(
            1,
            "alpha",
            "Fix the flaky checkout test",
            "idle",
            28,
            false,
            alpha_updated(1),
        ),
    ];
    if profile != Profile::Sidebar && profile != Profile::R4 {
        // M3 fixture threads; absent from the M2 sidebar seed,
        // where their rows push Recents off the 820px frame.
        rows.push(thread(
            11,
            "alpha",
            "Approval fixture",
            "awaiting-approval",
            27,
            false,
            alpha_updated(11),
        ));
        rows.push(thread(
            12,
            "alpha",
            "Streaming fixture",
            "running",
            26,
            false,
            alpha_updated(12),
        ));
        rows.push(thread(
            13,
            "alpha",
            "Transcript parity fixture",
            "idle",
            25,
            false,
            alpha_updated(13),
        ));
    }
    rows.extend([
        thread(
            4,
            "beta",
            "Turn that will fail without a provider",
            "failed",
            24,
            false,
            "12:00",
        ),
        thread(
            5,
            "beta",
            "Offline queue for uploads",
            "idle",
            23,
            false,
            "12:00",
        ),
        thread(
            6,
            "beta",
            "Crash on rotation in the photo picker",
            "idle",
            22,
            false,
            "12:00",
        ),
        thread(
            7,
            "gamma",
            "Spike: on-device summarization",
            "idle",
            21,
            false,
            "12:00",
        ),
        thread(
            8,
            "gamma",
            "Prototype the new onboarding flow",
            "idle",
            20,
            false,
            "12:00",
        ),
        // Recents/Continue order in every reference that shows
        // them is Brainstorm before Quick question.
        thread(
            102,
            free,
            "Brainstorm names for the release",
            "idle",
            19,
            false,
            "12:02",
        ),
        thread(
            101,
            free,
            "Quick question about lifetimes",
            "idle",
            18,
            false,
            "12:01",
        ),
    ]);
    if profile == Profile::V052 {
        for row in &mut rows {
            if let Some(worktree) = seed_v052::thread_worktree(row["id"].as_str().unwrap_or("")) {
                row["worktree"] = worktree;
            }
        }
    }
    json!({
        "threads": rows, "activity": [], "head_seq": 100,
        "archived": [{"project_id": "alpha", "count": 1}],
    })
}

fn transcript() -> Value {
    // The rich-bottom reference frames the tail with the
    // previous turn's 9:12 footer at the top; without the
    // first turn the seed shows the date separator there.
    let turns = [
        (
            "What about the rollout order?",
            "Start with the nullable column, then the compare-and-swap, and only then the backfill, so every step can be rolled back on its own if the numbers move.",
            "2026-12-09T09:11:00Z",
            "2026-12-09T09:12:00Z",
        ),
        (
            "Can we ship the column without the code change?",
            "Yes. The column is nullable and unused until the compare-and-swap lands, so the migration can go out first and bake for a day. That also gives the backfill time to finish on the large tenant tables.",
            "2026-12-09T09:12:00Z",
            "2026-12-09T09:13:00Z",
        ),
        (
            "How long does the backfill take?",
            "About 11 minutes for 2.1M rows at 500 rows per batch with the 50 ms pause. Without the pause it finishes in 3 minutes but holds row locks long enough to spike checkout latency, so keep the pause.",
            "2026-12-09T09:13:00Z",
            "2026-12-09T09:14:00Z",
        ),
        (
            "Should the webhook return 200 on a lost CAS?",
            "Yes — a lost compare-and-swap means the order is already in a terminal state, which is a successful delivery from the provider's perspective. Returning 5xx would trigger retries that can never succeed.",
            "2026-12-09T09:14:00Z",
            "2026-12-09T09:15:00Z",
        ),
        (
            "What about metrics?",
            "Added a counter `orders_cas_conflict_total` labelled by writer. If it stays near zero after rollout, the race is gone; a spike would mean a writer we missed.",
            "2026-12-09T09:15:00Z",
            "2026-12-09T09:16:00Z",
        ),
    ];
    let mut out = Vec::new();
    for (i, (q, a, user_at, at)) in turns.iter().enumerate() {
        let seq = i * 3 + 1;
        out.push(json!({
            "role": "user", "id": format!("u{i}"), "turn_id": format!("t{i}"),
            "seq": seq, "at": user_at,
            "message": {"parts": [{"type": "text", "text": q}]},
        }));
        out.push(json!({
            "role": "assistant", "id": format!("a{i}"),
            "turn_id": format!("t{i}"), "seq": seq + 1, "at": at,
            "segment": 0, "text": a, "complete": true,
        }));
        out.push(json!({
            "role": "turn_summary", "turn_id": format!("t{i}"),
            "seq": seq + 2, "at": at, "stop_reason": "end_turn",
            "usage": {}, "duration_ms": 60000,
            "terminal_message_id": format!("a{i}"),
        }));
    }
    Value::Array(out)
}

const CODEX_EFFORTS: [&str; 6] = ["low", "medium", "high", "xhigh", "max", "ultra"];
const CLAUDE_EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "is_default is the JSON field name in the seed table"
)]
// ohmyrust:allow RAW_BOOL_PARAM reason="is_default mirrors the JSON field name in the seed table"
fn model(id: &str, name: &str, description: &str, efforts: &[&str], is_default: bool) -> Value {
    json!({
        "id": id, "display_name": name, "description": description,
        "efforts": efforts,
        "default_effort": efforts.first(),
        "is_default": is_default,
    })
}

/// One ProviderStatus, as providers.list/catalog return it.
/// Agent order and Codex models mirror the model-picker
/// reference; Claude models mirror the M4 new-app capture
/// (Sonnet, then Opus). No Claude model is marked default:
/// the seeded target has no model pick, and a catalog default
/// would rename the chip from Claude Code to that model on
/// every scene, which no reference shows. Other agents carry
/// no models; their catalogs were never captured.
fn provider_status(kind: &str) -> Value {
    let (name, efforts, models): (&str, &[&str], Vec<Value>) = match kind {
        "codex" => (
            "Codex",
            &CODEX_EFFORTS,
            vec![
                model(
                    "gpt-6.1-sol",
                    "GPT-6.1-Sol",
                    "Latest workhorse model for coding",
                    &CODEX_EFFORTS,
                    true,
                ),
                model(
                    "gpt-6-astra",
                    "GPT-6-Astra",
                    "Frontier intelligence for the most demanding work",
                    &CODEX_EFFORTS,
                    false,
                ),
                model(
                    "gpt-6-sol",
                    "GPT-6-Sol",
                    "Previous generation workhorse model",
                    &CODEX_EFFORTS,
                    false,
                ),
                model(
                    "gpt-6-luna",
                    "GPT-6-Luna",
                    "Fast and affordable model for everyday tasks",
                    &CODEX_EFFORTS,
                    false,
                ),
                model(
                    "gpt-5.6-sol",
                    "GPT-5.6-Sol",
                    "Older generation workhorse model",
                    &CODEX_EFFORTS,
                    false,
                ),
                model(
                    "gpt-5.6-terra",
                    "GPT-5.6-Terra",
                    "Older balanced model for straightforward work",
                    &CODEX_EFFORTS,
                    false,
                ),
            ],
        ),
        "claude-code" => (
            "Claude Code",
            &CLAUDE_EFFORTS,
            vec![
                model(
                    "sonnet",
                    "Sonnet",
                    "Balanced model for everyday coding",
                    &CLAUDE_EFFORTS,
                    false,
                ),
                model(
                    "opus",
                    "Opus",
                    "Most capable model for complex work",
                    &CLAUDE_EFFORTS,
                    false,
                ),
            ],
        ),
        "opencode" => ("OpenCode", &[], Vec::new()),
        "pi" => ("pi", &[], Vec::new()),
        "omp" => ("Oh My Pi", &[], Vec::new()),
        "cursor" => ("Cursor", &[], Vec::new()),
        "antigravity" => ("Antigravity", &[], Vec::new()),
        "grok-build" => ("Grok Build", &[], Vec::new()),
        other => (other, &[], Vec::new()),
    };
    json!({
        "kind": kind, "display_name": name, "available": true,
        "supported_permission_modes": ["supervised", "accept-edits", "auto", "full-access"],
        "supports_model_switch": true, "supports_fork": false,
        "supports_effort_switch": true,
        "supported_efforts": efforts, "models": models,
        "instances": ["default"],
    })
}

const AGENT_KINDS: [&str; 8] = [
    "codex",
    "claude-code",
    "opencode",
    "pi",
    "omp",
    "cursor",
    "antigravity",
    "grok-build",
];

pub fn result(method: &str, params: &Value, profile: Profile) -> Value {
    let empty = json!({});
    let params = if params.is_object() { params } else { &empty };
    match method {
        "daemon.info" => json!({
            "version": "0.5.1", "protocol_version": 1,
            "environment_id": "parity", "hostname": "parity",
            "os": "linux", "arch": "x86_64",
            "data_dir": "/tmp/parity-new/data", "scopes": [],
            "started_at": "2026-12-20T00:00:00Z",
            "machine_id": "127.0.0.1",
            "features": if profile == Profile::V052 {
                seed_v052::features()
            } else {
                json!([])
            },
        }),
        "projects.list" => projects(),
        // Idempotent per path in v1; the seed answers the
        // created project row shape projects.add returns.
        "projects.add" => json!({
            "id": "added",
            "name": params["name"].as_str().unwrap_or("added"),
            "path": params["path"].as_str().unwrap_or(""),
        }),
        "projects.browse" => json!({
            "path": "/seed", "parent": "/",
            "directories": [
                {"name": "alpha", "path": "/seed/alpha"},
                {"name": "beta", "path": "/seed/beta"},
                {"name": "gamma", "path": "/seed/gamma"},
            ],
            "has_more": false,
        }),
        "threads.list" => threads(profile),
        "events.subscribe" => json!({"subscription_id": "sub-1", "head_seq": 100}),
        "threads.get" => {
            let want = params["thread_id"].as_str().unwrap_or("");
            let row = threads(profile)["threads"]
                .as_array()
                .and_then(|rows| rows.iter().find(|r| r["id"] == want).cloned())
                .unwrap_or_else(|| json!({"id": want, "title": "", "project_id": "alpha"}));
            let entries = if want == tid(13) {
                transcript()
            } else {
                json!([])
            };
            let pending = if profile == Profile::R4 && want == tid(1) {
                pending_approvals()
            } else {
                json!([])
            };
            json!({
                "thread": row, "transcript": entries, "as_of_seq": 100,
                "pending_approvals": pending, "notes": null,
            })
        }
        "providers.list" => json!({
            "providers": AGENT_KINDS.iter().map(|k| provider_status(k)).collect::<Vec<_>>(),
        }),
        // AccountSummary shape at 4f45f35: projects/managed/
        // can_sign_out are required; missing them crashes the
        // Accounts pane. Claude + Codex signed in (the R4
        // accounts reference), the rest need sign-in.
        "providers.accounts.list" => json!({
            "accounts": AGENT_KINDS.iter().map(|k| {
                let signed_in = matches!(*k, "claude-code" | "codex");
                json!({
                    "provider": {"kind": k, "instance": "default"},
                    "name": provider_status(k)["display_name"],
                    "status": if signed_in { "signed_in" } else { "needs_sign_in" },
                    "is_default": true,
                    "identity": if *k == "claude-code" {
                        json!({"plan": "Max"})
                    } else if *k == "codex" {
                        json!({"plan": "Plus"})
                    } else {
                        json!({})
                    },
                    "projects": [], "managed": false,
                    "can_sign_out": signed_in, "terminal": true,
                })
            }).collect::<Vec<_>>(),
        }),
        // The result is one ProviderStatus for the requested
        // account's kind, not a {models, efforts} wrapper.
        "providers.accounts.catalog" => {
            provider_status(params["provider"]["kind"].as_str().unwrap_or(""))
        }
        "spaces.list" => json!({"spaces": []}),
        "network.status" => json!({
            "enabled": false,
            "self_machine": {
                "machine_id": "127.0.0.1", "name": "This computer",
                "os": "linux", "status": "online", "is_self": true,
                "version": "0.5.1",
            },
            "members": [{
                "machine_id": "127.0.0.1", "name": "This computer",
                "os": "linux", "status": "online", "is_self": true,
                "version": "0.5.1",
            }],
            "found": [],
            "outbox": {"queued": 0, "failed": 0},
            "tailscale": {"installed": false, "running": false},
        }),
        "schedules.list" => {
            if profile == Profile::R4 {
                schedules()
            } else {
                json!({"schedules": []})
            }
        }
        "notes.list" => dock_notes(),
        "tasks.items.list" => {
            if profile == Profile::R5 {
                seed_r5::tasks()
            } else {
                json!({"tasks": []})
            }
        }
        "threads.find" => {
            if profile == Profile::R5 {
                seed_r5::find_hits()
            } else {
                json!({"hits": [], "total": 0, "through_seq": 100})
            }
        }
        "terminals.list" => {
            if profile == Profile::R5 {
                json!({"terminals": [seed_r5::terminal()]})
            } else {
                json!({"terminals": []})
            }
        }
        "terminals.create" => seed_r5::terminal(),
        "terminals.subscribe"
        | "terminals.unsubscribe"
        | "terminals.resize"
        | "terminals.input"
        | "terminals.close" => json!({}),
        "terminals.history.list" => json!({"entries": []}),
        "sessions.scan_projects" => json!({"projects": []}),
        // Required Settings fields at 4f45f35; {} crashes the
        // composer on settings.providers[kind].
        "settings.get" => json!({
            "default_provider": "claude-code",
            "default_permission_mode": "supervised",
            "worktrees_default": false, "generate_titles": true,
            "providers": {}, "notifications": true,
            "auto_update_harnesses": false,
            "auto_update_daemon": false,
            "background": {
                "session_idle_minutes": 30, "max_idle_sessions": 4,
                "terminal_idle_minutes": 30,
                "daemon_idle_exit_minutes": 0,
                "save_power_on_battery": false,
                "prewarm_first_turn": false,
                "keep_awake_while_working": false,
            },
            "access": {"tailscale": false},
            "computer_use": {"enabled": false, "foreground": "ask"},
            "orchestration": {
                "max_active_children": 4, "lead_max_children": 8,
                "max_depth": 2,
            },
            "tell_agents_about_koko": true,
        }),
        // 4f45f35 boot RPCs the reference-era seed predates.
        // Generic {} crashes the client; answer the empty
        // shapes from packages/koko-client types at 4f45f35.
        "usage.limits" => json!({"providers": [], "accounts": []}),
        "threads.unread.list" => json!([]),
        "requests.progress" => json!({"items": []}),
        "harness_updates.list" => json!({"updates": []}),
        "ports.list" => json!({"forwards": []}),
        // Thread-page RPCs: wrong list keys crash the content
        // page while the sidebar paints fine.
        "queue.list" => {
            if profile == Profile::V052 {
                seed_v052::queue_list(params)
            } else {
                json!({"messages": []})
            }
        }
        "tasks.list" => json!({"tasks": []}),
        "threads.messages.list" => json!({"messages": []}),
        "threads.target.get" => json!({
            "target": {"provider": {"kind": "claude-code", "instance": "default"}},
            "account_override": false,
            "effective_permission_mode": "supervised",
        }),
        // R3 dock Changes (and per-turn footer hydration):
        // the seeded Alpha workspace diff for tid(13).
        "threads.diff" => dock_diff(params),
        "threads.checkpoints" => json!({"checkpoints": [
            {"thread_id": tid(13), "turn_id": "t3",
             "before": "9f31c2a", "after": "a41f9c2",
             "created_at": "2026-12-09T09:15:00Z"},
            {"thread_id": tid(13), "turn_id": "t4",
             "before": "a41f9c2", "after": "a41f9c2",
             "created_at": "2026-12-09T09:16:00Z"},
        ]}),
        "git.status" => dock_git_status(params),
        "git.log" => dock_git_log(),
        "files.list" => dock_tree(params["path"].as_str().unwrap_or("")),
        "files.read" | "threads.files.read" => json!({
            "content": WEBHOOK_RS, "truncated": false,
            "binary": false, "size": WEBHOOK_RS.len(),
            "version": "seed-1",
        }),
        "github.pr.list" => dock_pulls(),
        "github.issue.list" => json!({"issues": [], "has_more": false}),
        "threads.artifacts.list" => dock_artifacts(),
        // New-chat scope resolves to Alpha first, so the draft
        // tray loads branches before Free chat is picked;
        // generic {} crashes the page on result.branches.
        "git.branches" => json!({
            "current": "main", "remembered": null,
            "branches": [{"name": "main", "is_current": true, "committed_at": 1765267200}],
        }),
        "threads.search" => json!({"hits": []}),
        "skills.list" => {
            if profile == Profile::V052 {
                seed_v052::skills()
            } else {
                json!({"skills": []})
            }
        }
        "storage.worktrees" => {
            if profile == Profile::V052 {
                seed_v052::storage_worktrees()
            } else {
                json!({"worktrees": []})
            }
        }
        "storage.stats" => {
            if profile == Profile::V052 {
                seed_v052::storage_stats()
            } else {
                json!({})
            }
        }
        "usage.summary" => {
            if profile == Profile::V052 {
                seed_v052::usage_summary(params)
            } else {
                json!({"rows": [], "total": {}})
            }
        }
        "files.search" => json!({"files": []}),
        _ if method.ends_with(".list") => json!({"items": []}),
        _ => json!({}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_thread_sets() {
        let count = |p| {
            result("threads.list", &json!({}), p)["threads"]
                .as_array()
                .unwrap()
                .len()
        };
        assert_eq!(count(Profile::Full), 13);
        assert_eq!(count(Profile::Composer), 13);
        assert_eq!(count(Profile::Sidebar), 10);
        assert_eq!(count(Profile::R4), 10);
        assert_eq!(count(Profile::V052), 13);
        let v052 = result("threads.list", &json!({}), Profile::V052);
        let stamped = v052["threads"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r.get("worktree").is_some())
            .count();
        assert_eq!(stamped, 4);
        assert_eq!(
            result("storage.worktrees", &json!({}), Profile::V052)["worktrees"]
                .as_array()
                .unwrap()
                .len(),
            4
        );
        assert_eq!(
            result("queue.list", &json!({"thread_id": tid(13)}), Profile::V052)["messages"]
                .as_array()
                .unwrap()
                .len(),
            3
        );
        assert_eq!(
            result("skills.list", &json!({}), Profile::V052)["skills"]
                .as_array()
                .unwrap()
                .len(),
            5
        );
        let got = result("threads.get", &json!({"thread_id": tid(1)}), Profile::R4);
        assert_eq!(got["pending_approvals"].as_array().unwrap().len(), 3);
        let listed = result("schedules.list", &json!({}), Profile::R4);
        assert_eq!(listed["schedules"].as_array().unwrap().len(), 3);
        assert_eq!(listed["schedules"][0]["name"], "Morning triage");
        // Composer era: Streaming (tid 12) is second-newest Alpha.
        let rows = result("threads.list", &json!({}), Profile::Composer);
        let streaming = rows["threads"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == tid(12))
            .unwrap();
        assert_eq!(streaming["updated_at"], "2026-12-09T12:05:00Z");
    }

    #[test]
    fn fixture_transcript_and_fallbacks() {
        let got = result("threads.get", &json!({"thread_id": tid(13)}), Profile::Full);
        assert_eq!(got["transcript"].as_array().unwrap().len(), 15);
        assert_eq!(got["thread"]["title"], "Transcript parity fixture");
        let missing = result("threads.get", &json!({"thread_id": "nope"}), Profile::Full);
        assert_eq!(missing["thread"]["project_id"], "alpha");
        assert_eq!(
            result("whatever.list", &json!({}), Profile::Full),
            json!({"items": []})
        );
        assert_eq!(result("whatever.do", &json!([]), Profile::Full), json!({}));
    }

    #[test]
    fn dock_seed_workspace() {
        let diff = result(
            "threads.diff",
            &json!({"thread_id": tid(13)}),
            Profile::Full,
        );
        assert_eq!(diff["files"].as_array().unwrap().len(), 4);
        let staged = result(
            "threads.diff",
            &json!({"thread_id": tid(13),
                    "source": {"kind": "staged"}}),
            Profile::Full,
        );
        assert_eq!(staged["files"].as_array().unwrap().len(), 1);
        let other = result("threads.diff", &json!({"thread_id": tid(1)}), Profile::Full);
        assert_eq!(other["files"].as_array().unwrap().len(), 0);
        let log = result("git.log", &json!({}), Profile::Full);
        assert_eq!(log["commits"].as_array().unwrap().len(), 6);
        assert_eq!(log["commits"][0]["is_head"], true);
        let notes = result("notes.list", &json!({}), Profile::Full);
        assert_eq!(notes["notes"].as_array().unwrap().len(), 4);
        let tree = result(
            "files.list",
            &json!({"path": "src/payments"}),
            Profile::Full,
        );
        assert_eq!(tree["entries"][2]["name"], "webhook.rs");
    }

    #[test]
    fn provider_order_and_catalog() {
        let providers = result("providers.list", &json!({}), Profile::Full);
        let kinds: Vec<&str> = providers["providers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["kind"].as_str().unwrap())
            .collect();
        assert_eq!(kinds, AGENT_KINDS);
        let catalog = result(
            "providers.accounts.catalog",
            &json!({"provider": {"kind": "codex"}}),
            Profile::Full,
        );
        assert_eq!(catalog["models"].as_array().unwrap().len(), 6);
        assert_eq!(catalog["models"][0]["id"], "gpt-6.1-sol");
        assert_eq!(catalog["models"][0]["is_default"], true);
    }
}
