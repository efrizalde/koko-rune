//! R3 dock seed for the fakedaemon (docs/v1-8e4c057-refs-plan.md):
//! one coherent Alpha workspace behind the transcript fixture
//! thread tid(13), so every dock scene views the same repo.

use serde_json::{Value, json};

use crate::seed::tid;

// One coherent Alpha workspace behind the transcript fixture
// thread tid(13): the same files appear in Changes, Explorer,
// the editor tab and commit history, so every dock scene is a
// view of one seeded repo, not seven unrelated fixtures.
// Ported from the dock lane's fakedaemon.py additions when the
// no-JS lane moved parity tooling to this crate.

pub fn dock_files() -> Value {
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

pub const WEBHOOK_RS: &str = r#"//! Payment webhook handler: verify, deduplicate, apply.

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

pub fn dock_diff(params: &Value) -> Value {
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

pub fn dock_git_status(params: &Value) -> Value {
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

pub fn dock_git_log() -> Value {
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

pub fn dock_entry(name: &str, path: &str, kind: &str) -> Value {
    json!({"name": name, "path": path, "kind": kind, "size": null})
}

pub fn dock_tree(path: &str) -> Value {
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

pub fn dock_notes() -> Value {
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

pub fn dock_pulls() -> Value {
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

pub fn dock_artifacts() -> Value {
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
