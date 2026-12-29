//! v0.5.2-surface seed for the `v052` fakedaemon profile:
//! the rows the Rune seeded scenes paint (worktree groups,
//! Storage worktrees, Usage Profile, queued tray, skill
//! insert-as-text), answered to v1 at `a29d4c6` so the
//! capture in `tools/refs/capture-v052.ts` records the
//! same surfaces as reference frames. Shapes are the
//! `packages/koko-client` types at `52d4680`; values mirror
//! the Rune scene seeds in `src/main.rs`
//! (`seed_projects_worktrees`, `seed_settings_storage`,
//! `seed_usage_profile`, `seed_queued_tray`,
//! `seed_skill_insert`) so a Δ8 compare is like-for-like.

use serde_json::{Value, json};

use crate::seed::tid;

/// `daemon.info` features the v0.5.2 surfaces gate on:
/// Storage worktrees (#1071) and the queued-tray pause
/// control. Without them v1 paints neither surface.
pub fn features() -> Value {
    json!(["storage.worktrees.v1", "queue.pause.v1"])
}

/// Worktree stamp for a seeded thread row, or `None` for a
/// main-checkout thread. Alpha's retry cluster and Beta's
/// offline cluster, as the Rune scene seeds them.
pub fn thread_worktree(id: &str) -> Option<Value> {
    let (path, branch) = if id == tid(1) || id == tid(2) {
        ("/seed/worktrees/retry-backoff", "koko/retry-backoff")
    } else if id == tid(4) || id == tid(5) {
        ("/seed/worktrees/offline-queue", "koko/offline-queue")
    } else {
        return None;
    };
    Some(json!({ "path": path, "branch": branch }))
}

fn worktree_row(
    path: &str,
    project_id: &str,
    branch: &str,
    health: &str,
    reasons: &[&str],
    threads: &[(&str, &str, bool)],
    bytes: u64,
) -> Value {
    json!({
        "path": path,
        "project_id": project_id,
        "project_name": if project_id == "alpha" { "Alpha Service" } else { "Beta Mobile" },
        "branch": branch,
        "health": health,
        "reasons": reasons,
        "threads": threads.iter().map(|(id, title, archived)| json!({
            "thread_id": id, "title": title, "archived": archived,
        })).collect::<Vec<_>>(),
        "estimated_bytes": bytes,
        "build_output_bytes": bytes / 2,
        "created_at": "2026-12-09T00:00:00Z",
    })
}

/// `storage.worktrees` (#1071): four measured rows across
/// two projects (in-use / safe / dirty / safe), the Rune
/// `settings-storage` scene's rows, sizes pre-measured so
/// no row paints "Measuring…".
pub fn storage_worktrees() -> Value {
    json!({ "worktrees": [
        worktree_row(
            "/seed/worktrees/retry-backoff", "alpha",
            "koko/retry-backoff", "in_use", &[],
            &[(&tid(1), "Fix the flaky checkout test", false)],
            412_000_000,
        ),
        worktree_row(
            "/seed/worktrees/metrics", "alpha",
            "koko/metrics", "safe", &[],
            &[(&tid(3), "Add writer-labelled metrics", true)],
            268_000_000,
        ),
        worktree_row(
            "/seed/worktrees/offline-queue", "beta",
            "koko/offline-queue", "dirty", &["2 files changed."],
            &[(&tid(5), "Offline queue for uploads", false)],
            196_000_000,
        ),
        worktree_row(
            "/seed/worktrees/photo-picker", "beta",
            "koko/photo-picker", "safe", &[],
            &[(&tid(4), "Turn that will fail without a provider", true)],
            154_000_000,
        ),
    ]})
}

/// `storage.stats`: the Rune `settings-storage` scene's
/// figures, so the Storage tab paints above the worktrees
/// section instead of a loading skeleton.
pub fn storage_stats() -> Value {
    json!({
        "database_bytes": 48_200_000u64,
        "files_bytes": 1_240_000_000u64,
        "reclaimable_bytes": 312_000_000u64,
        "reclaimable_files_bytes": 290_000_000u64,
        "compacted_bytes": 0,
        "needed_disk_bytes": 0,
        "free_disk_bytes": 84_000_000_000u64,
        "terminal_scrollback_bytes": 0,
        "media_rewrite": {
            "processed": 0, "total": 0, "done": true,
        },
        // Required at 52d4680 (`StorageStats.reclaim`);
        // absent, v1's `reclaimView` throws on
        // `reclaim.state` and Storage paints the error
        // boundary (refs-v052 52406709283). Idle mirrors
        // the Rune scene's `Reclaim::Idle`.
        "reclaim": { "state": "idle" },
    })
}

fn usage_row(key: &str, turns: u64, input: u64, output: u64, provider: Option<&str>) -> Value {
    let mut row = json!({
        "key": key,
        "turns": turns,
        "usage": {
            "input_tokens": input,
            "output_tokens": output,
            "cache_read_tokens": input / 3,
            "cache_write_tokens": 0,
        },
        "cost_usd": f64::from(u32::try_from(turns).unwrap_or(0)) * 0.42,
    });
    if let Some(provider) = provider {
        row["provider"] = json!(provider);
    }
    row
}

/// `usage.summary` for the Usage Profile (#293) plus the
/// page's own provider grouping. Day rows are generated
/// for the 26 weeks ending 2026-12-28 (the Rune scene's
/// pinned `usage_now`), weekday-ish like that seed; the
/// `day_hour` key shape is `YYYY-MM-DDTHH` local time,
/// which v1's `tokenCalendar` buckets by day.
pub fn usage_summary(params: &Value) -> Value {
    let group = params["group_by"].as_str().unwrap_or("provider");
    let rows: Vec<Value> = match group {
        "project" => vec![
            usage_row("Alpha Service", 388, 9_200_000, 1_150_000, None),
            usage_row("Beta Mobile", 204, 4_600_000, 610_000, None),
            usage_row("Gamma Experiments", 88, 2_100_000, 300_000, None),
        ],
        "model" => vec![
            usage_row(
                "claude-sonnet-4-5",
                412,
                9_800_000,
                1_240_000,
                Some("claude-code"),
            ),
            usage_row("GPT-6.1-Sol", 268, 6_100_000, 820_000, Some("codex")),
        ],
        "day" | "day_hour" => day_rows(group),
        _ => vec![
            usage_row(
                "claude-code",
                412,
                9_800_000,
                1_240_000,
                Some("claude-code"),
            ),
            usage_row("codex", 268, 6_100_000, 820_000, Some("codex")),
        ],
    };
    json!({
        "rows": rows,
        "total": usage_row("", 680, 15_900_000, 2_060_000, None),
        "unreadable_turns": 0,
    })
}

/// 182 day rows ending 2026-12-28, skipping every seventh
/// day like the Rune seed. Dates are computed from the
/// pinned end day, not the wall clock, so a capture is
/// reproducible; v1 renders the last 26 weeks relative to
/// its own `now`, so capture in the same week or the
/// calendar tail slides (docs/seed052-r58.md).
fn day_rows(group: &str) -> Vec<Value> {
    // 2026-12-28 as days since the Unix epoch.
    const END_DAY: i64 = 20_815;
    let mut rows = Vec::new();
    for i in 0..182_i64 {
        if i % 7 == 5 {
            continue;
        }
        let day = END_DAY - 181 + i;
        let (y, m, d) = civil_from_days(day);
        let key = if group == "day_hour" {
            format!("{y:04}-{m:02}-{d:02}T12")
        } else {
            format!("{y:04}-{m:02}-{d:02}")
        };
        let turns = 2 + u64::try_from(i % 5).unwrap_or(0);
        rows.push(usage_row(
            &key,
            turns,
            turns * 24_000,
            turns * 3_100,
            Some("claude-code"),
        ));
    }
    rows
}

/// Days since epoch -> (year, month, day), Howard
/// Hinnant's civil-from-days. No date crate in xtask.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = u32::try_from(doy - (153 * mp + 2) / 5 + 1).unwrap_or(1);
    let m = u32::try_from(if mp < 10 { mp + 3 } else { mp - 9 }).unwrap_or(1);
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// `queue.list` for the transcript fixture thread: three
/// follow-ups, the last paused — the Rune `queued-tray`
/// scene's rows. Other threads answer empty.
pub fn queue_list(params: &Value) -> Value {
    let thread_id = params["thread_id"].as_str().unwrap_or("");
    if thread_id != tid(13) {
        return json!({ "messages": [] });
    }
    let item = |id: &str, text: &str, paused: bool| {
        json!({
            "id": id,
            "thread_id": thread_id,
            "message": { "parts": [{ "type": "text", "text": text }] },
            "paused": paused,
        })
    };
    json!({ "messages": [
        item("a", "also update the changelog", false),
        item("b", "then run the full test suite", false),
        item("c", "and draft the release notes", true),
    ]})
}

/// `skills.list`: the Rune `composer-skill-insert`
/// scene's five-skill catalog. The other-agent row
/// carries a `home`, which is how v1 lists it last.
pub fn skills() -> Value {
    let skill = |name: &str, description: &str, scope: &str, other: bool| {
        let mut row = json!({
            "name": name,
            "description": description,
            "path": format!("/seed/skills/{name}"),
            "scope": scope,
            "enabled": true,
        });
        if other {
            row["home"] = json!({ "kind": "codex" });
        }
        row
    };
    json!({ "skills": [
        skill("changelog", "Draft changelog entries from merged work", "project", false),
        skill("release-notes", "Draft release notes", "user", false),
        skill("review", "Review code for regressions", "repo", false),
        skill("run-tests", "Run the full test suite", "project", false),
        skill("security-audit", "Audit for security issues", "user", true),
    ]})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates() {
        assert_eq!(civil_from_days(20_815), (2026, 12, 28));
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_634), (2026, 6, 30));
    }

    #[test]
    fn storage_stats_carry_reclaim() {
        // v1 52d4680 `reclaimView` reads `reclaim.state`
        // unguarded; absent crashed Storage (52406709283).
        assert_eq!(storage_stats()["reclaim"]["state"], "idle");
        assert_eq!(storage_stats()["media_rewrite"]["done"], true);
    }

    #[test]
    fn day_rows_cover_26_weeks() {
        let rows = day_rows("day_hour");
        assert_eq!(rows.len(), 156);
        assert_eq!(rows[0]["key"], "2026-06-30T12");
        assert_eq!(rows[rows.len() - 1]["key"], "2026-12-28T12");
    }
}
