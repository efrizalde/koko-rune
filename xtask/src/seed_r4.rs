//! R4 seed: settings/requests/schedules reference data for
//! the `r4` fakedaemon profile (docs/v1-8e4c057-refs-plan.md).
//! Shapes follow `packages/koko-client` types at 8e4c057:
//! `ApprovalRequest` (threads.get `pending_approvals`) and
//! `Schedule` (schedules.list). The Rune seeded scenes paint
//! the same rows, so Δ8 compares like with like.

use serde_json::{Value, json};

use crate::seed::tid;

/// Three pending approvals on the selected thread (tid 1,
/// "Fix the flaky checkout test"): command, edit, question.
/// v1 paints only the front card; the queue behind it is
/// what answering advances through.
pub fn pending_approvals() -> Value {
    let approval = |id: &str, tool: &str, input: Value, summary: &str, suggestions: Value| {
        json!({
            "id": id, "thread_id": tid(1), "turn_id": "t-r4",
            "tool_call_id": format!("call-{id}"),
            "tool_name": tool, "input": input, "summary": summary,
            "suggestions": suggestions,
            "created_at": "2026-12-09T12:00:00Z",
        })
    };
    json!([
        approval(
            "r4-approval-1",
            "Bash",
            json!({"command": "cargo test --test checkout -- --nocapture"}),
            "bash: cargo test --test checkout",
            json!([{
                "type": "addRules", "behavior": "allow",
                "destination": "session",
                "rules": [{"toolName": "Bash", "ruleContent": "cargo test:*"}],
            }]),
        ),
        approval(
            "r4-approval-2",
            "Edit",
            json!({
                "file_path": "/seed/alpha/src/checkout.rs",
                "old_string": "retries: 3",
                "new_string": "retries: 5",
            }),
            "edit src/checkout.rs",
            json!([{
                "type": "setMode", "mode": "acceptEdits",
                "destination": "session",
            }]),
        ),
        approval(
            "r4-approval-3",
            "AskUserQuestion",
            json!({"questions": [{
                "question": "Which retry budget should the webhook use?",
                "header": "Retry budget",
                "options": [
                    {"label": "Three retries", "description": "Keep the current budget"},
                    {"label": "Five retries", "description": "More headroom for slow tenants"},
                ],
            }]}),
            "question: retry budget",
            json!([]),
        ),
    ])
}

/// Three schedules on Alpha Service: two enabled, one paused.
/// `created_at` order is the list order (newest first).
pub fn schedules() -> Value {
    let schedule = |id: &str,
                    name: &str,
                    prompt: &str,
                    days: Value,
                    time: &str,
                    enabled: bool,
                    created: &str| {
        json!({
            "id": id, "name": name, "prompt": prompt,
            "project_id": "alpha",
            "provider": {"kind": "claude-code", "instance": "default"},
            "model": null, "effort": null, "permission_mode": null,
            "machine": {"kind": "home"},
            "timing": {"kind": "weekly", "days": days, "time": time},
            "time_zone": "UTC", "thread_policy": "new_each",
            "missed": "run_once", "enabled": enabled,
            "next_run_at": null, "thread_id": null,
            "last_run": null,
            "created_at": created, "updated_at": created,
        })
    };
    json!({"schedules": [
        schedule(
            "morning-triage",
            "Morning triage",
            "Triage overnight failures and summarise what needs attention.",
            json!([1, 2, 3, 4, 5]),
            "09:00",
            true,
            "2026-12-09T03:00:00Z",
        ),
        schedule(
            "dependency-sweep",
            "Dependency sweep",
            "Check for outdated dependencies and open a summary.",
            json!([1]),
            "10:00",
            true,
            "2026-12-09T02:00:00Z",
        ),
        schedule(
            "release-notes-draft",
            "Release notes draft",
            "Draft release notes from the week's merged changes.",
            json!([5]),
            "16:00",
            false,
            "2026-12-09T01:00:00Z",
        ),
    ], "time_zone": "UTC"})
}
