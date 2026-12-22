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

use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Full,
    Sidebar,
    Composer,
}

impl Profile {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "full" => Some(Self::Full),
            "sidebar" => Some(Self::Sidebar),
            "composer" => Some(Self::Composer),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Sidebar => "sidebar",
            Self::Composer => "composer",
        }
    }
}

fn tid(n: u32) -> String {
    format!("01a2583e-0000-7000-8000-{n:012}")
}

fn project(id: &str, name: &str, path: &str) -> Value {
    json!({
        "id": id, "name": name, "path": path, "is_git": true,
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
    if profile != Profile::Sidebar {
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
        "supports_model_switch": true,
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

// --- R3 dock seed (docs/refs-dock-b482d8f.md) ------------------
// One coherent Alpha workspace behind the transcript fixture
// thread tid(13): the same files appear in Changes, Explorer,
// the editor tab and commit history, so every dock scene is a
// view of one seeded repo, not seven unrelated fixtures.
// Ported from the dock lane's fakedaemon.py additions when the
// no-JS lane moved parity tooling to this crate.

fn dock_files() -> Value {
    json!([
        {"path": "src/payments/webhook.rs", "status": "modified",
         "additions": 42, "deletions": 18, "binary": false},
        {"path": "src/payments/retry.rs", "status": "added",
         "additions": 87, "deletions": 0, "binary": false},
        {"path": "tests/webhook_retry.rs", "status": "modified",
         "additions": 64, "deletions": 6, "binary": false},
        {"path": "Cargo.lock", "status": "modified",
         "additions": 12, "deletions": 12, "binary": false,
         "generated": true},
    ])
}

const WEBHOOK_RS: &str = r#"//! Payment webhook handler: verify, deduplicate, apply.

use crate::payments::retry::{backoff, RetryPolicy};
use crate::store::Orders;

pub struct Webhook {
    orders: Orders,
    policy: RetryPolicy,
}

impl Webhook {
    pub fn new(orders: Orders) -> Self {
        Self { orders, policy: RetryPolicy::default() }
    }

    /// Applies one delivery. A lost compare-and-swap means the
    /// order is already terminal, so the caller answers 200.
    pub async fn handle(&self, event: Event) -> Result<Ack, Error> {
        let order = self.orders.get(event.order_id).await?;
        if order.state.is_terminal() {
            return Ok(Ack::AlreadyApplied);
        }
        match self.orders.apply(event.id, event.kind).await {
            Ok(()) => Ok(Ack::Applied),
            Err(Error::Conflict) => Ok(Ack::AlreadyApplied),
            Err(err) if err.is_transient() => {
                let delay = backoff(self.policy, event.attempt);
                Err(Error::RetryAfter(delay))
            }
            Err(err) => Err(err),
        }
    }
}
"#;

fn dock_diff(params: &Value) -> Value {
    let kind = params["source"]["kind"].as_str().unwrap_or("thread");
    if params["thread_id"].as_str() != Some(tid(13).as_str()) {
        return json!({"from": "", "to": "", "files": [], "patch": ""});
    }
    let files = dock_files();
    let files = files.as_array().map_or_else(Vec::new, |rows| {
        let take = match kind {
            "commit" => 2,
            "staged" => 1,
            _ => rows.len(),
        };
        rows[..take].to_vec()
    });
    json!({"from": "9f31c2a", "to": "working tree",
           "files": files, "patch": ""})
}

fn dock_git_status(params: &Value) -> Value {
    if params["thread_id"].as_str() != Some(tid(13).as_str()) {
        return json!({"is_git": false, "dirty_files": 0,
                      "ahead": 0, "behind": 0, "files": []});
    }
    json!({"is_git": true, "branch": "main", "dirty_files": 3,
    "staged_files": 1, "unstaged_files": 2,
    "conflicted_files": 0, "remote": "origin",
    "ahead": 1, "behind": 0, "upstream": "origin/main",
    "remote_url": "https://github.com/efrizalde/alpha-service",
    "pull_request": null,
    "files": [
        {"path": "src/payments/webhook.rs",
         "staged": true, "unstaged": true},
        {"path": "src/payments/retry.rs",
         "untracked": true},
        {"path": "tests/webhook_retry.rs",
         "unstaged": true},
    ]})
}

fn dock_git_log() -> Value {
    let rows: [(&str, &str, &str, &[&str], bool); 6] = [
        (
            "a41f9c2e8b7d6c5a4f3e2d1c0b9a8f7e6d5c4b3a",
            "Add retry backoff to the payment webhook handler",
            "2026-12-09T08:42:00Z",
            &["main", "origin/main"],
            true,
        ),
        (
            "9f31c2a4b5c6d7e8f90a1b2c3d4e5f60718293a4",
            "Make order apply a compare-and-swap",
            "2026-12-08T16:05:00Z",
            &[],
            false,
        ),
        (
            "77b0d19c2e3f4a5b6c7d8e9f0a1b2c3d4e5f6071",
            "Add orders_cas_conflict_total counter",
            "2026-12-08T11:31:00Z",
            &[],
            false,
        ),
        (
            "51e8a04f3b2c1d0e9f8a7b6c5d4e3f2a1b0c9d8e",
            "Nullable rollout column for payments",
            "2026-12-07T15:54:00Z",
            &[],
            false,
        ),
        (
            "3c6d92b81a0f9e8d7c6b5a4938271605f4e3d2c1",
            "Cover the flaky checkout test with a regression case",
            "2026-12-07T09:12:00Z",
            &[],
            false,
        ),
        (
            "18aa47d5c6b7a8091a2b3c4d5e6f708192a3b4c5",
            "Initial Alpha Service scaffold",
            "2026-12-05T10:00:00Z",
            &[],
            false,
        ),
    ];
    let commits: Vec<Value> = rows
        .iter()
        .enumerate()
        .map(|(i, (hash, subject, date, refs, head))| {
            json!({
                "hash": hash, "author": "Grope", "date": date,
                "subject": subject, "refs": refs, "is_head": head,
                "parents": rows.get(i + 1).map_or_else(Vec::new, |r| vec![r.0]),
                "lane": 0, "lane_count": 1,
                "incoming": if i == 0 { json!([]) } else { json!([0]) },
                "through": [],
                "outgoing": if i + 1 < rows.len() { json!([0]) } else { json!([]) },
            })
        })
        .collect();
    json!({"commits": commits, "branch": "main", "has_more": false})
}

fn dock_entry(name: &str, path: &str, kind: &str) -> Value {
    json!({"name": name, "path": path, "kind": kind, "size": null})
}

fn dock_tree(path: &str) -> Value {
    let entries = match path {
        "" => vec![
            dock_entry("docs", "docs", "directory"),
            dock_entry("src", "src", "directory"),
            dock_entry("tests", "tests", "directory"),
            dock_entry("Cargo.lock", "Cargo.lock", "file"),
            dock_entry("Cargo.toml", "Cargo.toml", "file"),
            dock_entry("README.md", "README.md", "file"),
        ],
        "src" => vec![
            dock_entry("payments", "src/payments", "directory"),
            dock_entry("lib.rs", "src/lib.rs", "file"),
            dock_entry("main.rs", "src/main.rs", "file"),
            dock_entry("orders.rs", "src/orders.rs", "file"),
        ],
        "src/payments" => vec![
            dock_entry("mod.rs", "src/payments/mod.rs", "file"),
            dock_entry("retry.rs", "src/payments/retry.rs", "file"),
            dock_entry("webhook.rs", "src/payments/webhook.rs", "file"),
        ],
        "tests" => vec![dock_entry(
            "webhook_retry.rs",
            "tests/webhook_retry.rs",
            "file",
        )],
        "docs" => vec![dock_entry("rollout.md", "docs/rollout.md", "file")],
        _ => Vec::new(),
    };
    json!({"entries": entries})
}

fn dock_notes() -> Value {
    let note = |id: &str,
                title: &str,
                preview: &str,
                updated: &str,
                pinned: bool,
                done: u32,
                total: u32| {
        json!({"id": id, "scope": "project", "project_id": "alpha",
               "thread_id": null, "title": title, "preview": preview,
               "checklist": {"done": done, "total": total},
               "pinned": pinned, "revision": 1,
               "created_at": "2026-12-05T10:00:00Z",
               "updated_at": updated})
    };
    json!({"notes": [
        note("note-rollout", "Rollout order",
             "Nullable column first, then the compare-and-swap, then the backfill.",
             "2026-12-09T09:20:00Z", true, 0, 0),
        note("note-webhook", "Webhook retry budget",
             "Five attempts over two minutes; a lost CAS is a 200, not a retry.",
             "2026-12-09T08:55:00Z", false, 2, 3),
        note("note-backfill", "Backfill timings",
             "11 minutes for 2.1M rows at 500 per batch with the 50 ms pause.",
             "2026-12-08T17:40:00Z", false, 0, 0),
        note("note-metrics", "Conflict counter watch",
             "orders_cas_conflict_total should stay near zero after rollout.",
             "2026-12-08T12:15:00Z", false, 0, 0),
    ]})
}

fn dock_pulls() -> Value {
    let pr =
        |number: u32, title: &str, head: &str, additions: u32, deletions: u32, extra: Value| {
            let mut row = json!({
                "number": number, "title": title,
                "url": format!("https://github.com/efrizalde/alpha-service/pull/{number}"),
                "state": "OPEN", "head": head, "base": "main",
                "is_draft": false, "author": "efrizalde",
                "updated_at": "2026-12-09T09:05:00Z",
                "created_at": "2026-12-08T14:00:00Z",
                "additions": additions, "deletions": deletions,
            });
            if let (Some(row), Some(extra)) = (row.as_object_mut(), extra.as_object()) {
                row.extend(extra.clone());
            }
            row
        };
    json!({"pull_requests": [
        pr(128, "Add retry backoff to the payment webhook handler",
           "webhook-retry", 193, 24,
           json!({"review_decision": "REVIEW_REQUIRED",
                  "merge_state_status": "BLOCKED"})),
        pr(127, "Nullable rollout column for payments",
           "rollout-column", 86, 12,
           json!({"review_decision": "APPROVED",
                  "merge_state_status": "CLEAN"})),
        pr(126, "Spike: on-device summarization for order notes",
           "summarize-spike", 412, 30, json!({"is_draft": true})),
        pr(124, "Fix the flaky checkout test", "checkout-flake",
           58, 41,
           json!({"checks_summary": {"passed": 9, "failed": 2,
                                     "pending": 0}})),
    ]})
}

fn dock_artifacts() -> Value {
    let artifact = |seq: u32, title: &str, path: &str, output: Value| {
        json!({"seq": seq, "at": "2026-12-09T09:10:00Z",
               "call": {"id": format!("art-{seq}"), "name": "Artifact",
                        "input": {"title": title, "file_path": path}},
               "output": output, "is_error": false})
    };
    json!({"artifacts": [
        artifact(41, "Webhook retry dashboard",
                 "artifacts/retry-dashboard.html",
                 json!({"url": "https://claude.ai/artifacts/webhook-retry-dashboard"})),
        artifact(38, "Rollout checklist",
                 "artifacts/rollout-checklist.html",
                 json!({"status": "completed"})),
    ], "next_before_seq": null})
}

pub fn result(method: &str, params: &Value, profile: Profile) -> Value {
    let empty = json!({});
    let params = if params.is_object() { params } else { &empty };
    match method {
        "daemon.info" => json!({
            "version": "0.3.2", "protocol_version": 1,
            "environment_id": "parity", "hostname": "parity",
            "os": "linux", "arch": "x86_64",
            "data_dir": "/tmp/parity-new/data", "scopes": [],
            "started_at": "2026-12-20T00:00:00Z",
            "machine_id": "127.0.0.1",
        }),
        "projects.list" => projects(),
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
            json!({
                "thread": row, "transcript": entries, "as_of_seq": 100,
                "pending_approvals": [], "notes": null,
            })
        }
        "providers.list" => json!({
            "providers": AGENT_KINDS.iter().map(|k| provider_status(k)).collect::<Vec<_>>(),
        }),
        "providers.accounts.list" => json!({
            "accounts": AGENT_KINDS.iter().map(|k| json!({
                "provider": {"kind": k, "instance": "default"},
                "name": provider_status(k)["display_name"],
                "status": "signed_in", "is_default": true,
            })).collect::<Vec<_>>(),
        }),
        // The result is one ProviderStatus for the requested
        // account's kind, not a {models, efforts} wrapper.
        "providers.accounts.catalog" => {
            provider_status(params["provider"]["kind"].as_str().unwrap_or(""))
        }
        "spaces.list" => json!({"spaces": []}),
        "network.status" => json!({"enabled": false, "machines": []}),
        "schedules.list" => json!({"schedules": []}),
        "notes.list" => dock_notes(),
        "tasks.items.list" => json!({"items": []}),
        "sessions.scan_projects" => json!({"projects": []}),
        // Required Settings fields at b482d8f; {} crashes the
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
        // b482d8f boot RPCs the reference-era seed predates.
        // Generic {} crashes the client; answer the empty
        // shapes from packages/koko-client types at b482d8f.
        "usage.limits" => json!({"providers": [], "accounts": []}),
        "threads.unread.list" => json!([]),
        "requests.progress" => json!({"items": []}),
        "harness_updates.list" => json!({"updates": []}),
        "ports.list" => json!({"forwards": []}),
        // Thread-page RPCs: wrong list keys crash the content
        // page while the sidebar paints fine.
        "queue.list" => json!({"messages": []}),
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
        "skills.list" => json!({"skills": []}),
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
