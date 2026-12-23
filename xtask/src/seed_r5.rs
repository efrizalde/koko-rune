//! R5 seed: rest/projects reference data for the `r5`
//! fakedaemon profile (docs/v1-8e4c057-refs-plan.md). Shapes
//! follow `packages/koko-client` types at 8e4c057:
//! `TaskItem` (tasks.items.list), `ThreadFindHit`
//! (threads.find), `TerminalInfo` (terminals.list/create).
//! The Rune seeded scenes (`src/rest.rs` `seed_scene`, find
//! query `compare-and-swap`) paint the same rows, so Δ8
//! compares like with like.

use serde_json::{Value, json};

use crate::seed::tid;

/// The six seeded tasks from `Rest::seed_scene`, in scene
/// order. `updated_at` carries the scene's relative label
/// (12m/1h/3h/5h/1d/2d before the 2026-12-09T12:00 seed
/// clock); priorities use the v1 Linear order the Rune
/// scene already stores (0 none .. 4 low).
pub fn tasks() -> Value {
    let task = |key: &str,
                title: &str,
                status: &str,
                priority: u64,
                project: &str,
                updated: &str,
                rank: u64| {
        json!({
            "id": format!("task-{key}"), "key": key,
            "scope": "project", "project_id": project,
            "title": title, "body": "", "status": status,
            "priority": priority, "rank": rank,
            "note_ids": [], "runs": [], "revision": 1,
            "created_at": "2026-12-07T12:00:00Z",
            "updated_at": updated,
            "status_changed_at": updated,
        })
    };
    json!({"tasks": [
        task("ALP-14", "Backfill rollout order for the nullable column",
             "running", 2, "alpha", "2026-12-09T11:48:00Z", 0),
        task("ALP-13", "Review the webhook retry diff",
             "needs_review", 1, "alpha", "2026-12-09T11:00:00Z", 0),
        task("BET-7", "Offline queue drains twice after rotation",
             "todo", 2, "beta", "2026-12-09T09:00:00Z", 0),
        task("BET-6", "Photo picker crash on large libraries",
             "todo", 3, "beta", "2026-12-09T07:00:00Z", 1),
        task("GAM-3", "Spike: on-device summarization budget",
             "inbox", 0, "gamma", "2026-12-08T12:00:00Z", 0),
        task("ALP-11", "Pin the p99 dashboard link in the runbook",
             "done", 4, "alpha", "2026-12-07T12:00:00Z", 0),
    ]})
}

/// Find hits for the seeded query on the transcript fixture
/// thread (tid 13): the two assistant rows that carry
/// `compare-and-swap` in the seeded transcript.
pub fn find_hits() -> Value {
    let hit = |seq: u64, snippet: &str, at: &str| {
        json!({
            "seq": seq, "part": "message", "item_id": format!("m{seq}"),
            "offset": 0, "length": 16, "snippet": snippet,
            "role": "assistant", "at": at,
        })
    };
    json!({
        "hits": [
            hit(41, "Make order apply a compare-and-swap on the row version",
                "2026-12-09T09:14:00Z"),
            hit(43, "the compare-and-swap is what makes the retry safe",
                "2026-12-09T09:15:00Z"),
        ],
        "truncated": false, "total": 2, "through_seq": 100,
    })
}

/// The one seeded terminal on the transcript fixture thread.
pub fn terminal() -> Value {
    json!({
        "id": "term-r5", "thread_id": tid(13),
        "cwd": "/seed/alpha", "cols": 100, "rows": 24,
        "title": "alpha-service", "alive": true,
        "exit_code": null, "created_at": "2026-12-09T09:10:00Z",
    })
}

/// Terminal replay lines, identical to `Rest::seed_scene`
/// `term_lines`, CRLF-joined for the VT model.
pub const TERM_REPLAY: &str = "grope@this-computer alpha-service % git status --short\r\n M src/payments/webhook.rs\r\n M tests/webhook_retry.rs\r\ngrope@this-computer alpha-service % cargo test webhook\r\nrunning 14 tests\r\ntest result: ok. 14 passed; 0 failed; finished in 1.82s\r\n";

/// `terminal.output` notification frame for the seeded
/// terminal replay (sent after `terminals.subscribe`).
pub fn terminal_output_frame() -> Vec<u8> {
    use base64::Engine as _;
    json!({
        "jsonrpc": "2.0", "method": "terminal.output",
        "params": {
            "terminal_id": "term-r5",
            "data": base64::engine::general_purpose::STANDARD
                .encode(TERM_REPLAY),
        },
    })
    .to_string()
    .into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_shapes() {
        assert_eq!(tasks()["tasks"].as_array().map(Vec::len), Some(6));
        assert_eq!(find_hits()["total"], 2);
        assert_eq!(terminal()["id"], "term-r5");
        let frame: Value = serde_json::from_slice(&terminal_output_frame()).unwrap();
        assert_eq!(frame["method"], "terminal.output");
    }
}
