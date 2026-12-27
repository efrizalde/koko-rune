//! Settings > Storage wire shapes (v1 `04b022b`
//! `settings/Storage.tsx` + koko-client `StorageStats`):
//! `storage.stats {}` sizes, `storage.reclaim {}` ->
//! `StorageReclaimStatus`. Pure parse/view logic; the
//! settings pane paints it and `Call` carries the RPC.

use serde_json::Value;

/// Below this the daemon reports nothing to reclaim
/// (v1 `NOTHING_TO_RECLAIM`, daemon
/// `NOTHING_TO_RECLAIM_BYTES`).
pub const NOTHING_TO_RECLAIM: u64 = 32 * 1024 * 1024;

/// Progress notification method (v1
/// `STORAGE_RECLAIM_PROGRESS_NOTIFICATION`): params are
/// a bare `StorageReclaimStatus`, pushed while a reclaim
/// runs and once at its end.
pub const RECLAIM_PROGRESS_NOTIFICATION: &str = "storage.reclaim.progress";

/// `storage.reclaim` status (v1 `StorageReclaimStatus`);
/// also the progress notification params above.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reclaim {
    Idle,
    Running {
        written_bytes: Option<u64>,
        total_bytes: u64,
        finishing: bool,
    },
    Done {
        freed_bytes: u64,
    },
    Failed,
}

impl Reclaim {
    pub fn parse(v: &Value) -> Self {
        match v.get("state").and_then(Value::as_str) {
            Some("running") => Self::Running {
                written_bytes: v.get("written_bytes").and_then(Value::as_u64),
                total_bytes: v.get("total_bytes").and_then(Value::as_u64).unwrap_or(0),
                finishing: v.get("finishing").and_then(Value::as_bool).unwrap_or(false),
            },
            Some("done") => Self::Done {
                freed_bytes: v.get("freed_bytes").and_then(Value::as_u64).unwrap_or(0),
            },
            Some("failed") => Self::Failed,
            _ => Self::Idle,
        }
    }
}

/// One `storage.stats` answer (v1 `StorageStats` subset
/// the pane paints; `compacted_bytes` is not painted).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageStats {
    pub database_bytes: u64,
    pub files_bytes: u64,
    pub reclaimable_bytes: u64,
    /// Absent from older daemons (v1 `?? 0`).
    pub reclaimable_files_bytes: u64,
    pub needed_disk_bytes: u64,
    /// Absent when the daemon cannot tell.
    pub free_disk_bytes: Option<u64>,
    /// Absent when zero.
    pub terminal_scrollback_bytes: u64,
    pub media_processed: u64,
    pub media_total: u64,
    pub media_done: bool,
    pub reclaim: Reclaim,
}

impl StorageStats {
    pub fn parse(v: &Value) -> Self {
        let n = |k: &str| v.get(k).and_then(Value::as_u64).unwrap_or(0);
        let media = v.get("media_rewrite").unwrap_or(&Value::Null);
        Self {
            database_bytes: n("database_bytes"),
            files_bytes: n("files_bytes"),
            reclaimable_bytes: n("reclaimable_bytes"),
            reclaimable_files_bytes: n("reclaimable_files_bytes"),
            needed_disk_bytes: n("needed_disk_bytes"),
            free_disk_bytes: v.get("free_disk_bytes").and_then(Value::as_u64),
            terminal_scrollback_bytes: n("terminal_scrollback_bytes"),
            media_processed: media.get("processed").and_then(Value::as_u64).unwrap_or(0),
            media_total: media.get("total").and_then(Value::as_u64).unwrap_or(0),
            // Absent on an older daemon reads as done: v1
            // requires the field, and blocking reclaim on a
            // missing rewrite fact would strand the button.
            media_done: media.get("done").and_then(Value::as_bool).unwrap_or(true),
            reclaim: Reclaim::parse(v.get("reclaim").unwrap_or(&Value::Null)),
        }
    }
}

/// Which state the Reclaim row is in (v1 `reclaimView`):
/// running wins, then the last outcome, then what keeps
/// it from starting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReclaimView {
    Loading,
    Idle { free: u64 },
    Moving,
    Reclaiming { written: Option<u64>, total: u64 },
    Done { freed: u64 },
    LowDisk { need: u64, free: u64 },
    Nothing,
    Failed,
}

pub fn reclaim_view(stats: Option<&StorageStats>) -> ReclaimView {
    let Some(stats) = stats else {
        return ReclaimView::Loading;
    };
    match &stats.reclaim {
        Reclaim::Running {
            written_bytes,
            total_bytes,
            finishing,
        } => {
            return ReclaimView::Reclaiming {
                written: if *finishing { None } else { *written_bytes },
                total: *total_bytes,
            };
        }
        Reclaim::Done { freed_bytes } if *freed_bytes > 0 => {
            return ReclaimView::Done {
                freed: *freed_bytes,
            };
        }
        Reclaim::Failed => return ReclaimView::Failed,
        _ => {}
    }
    if !stats.media_done {
        return ReclaimView::Moving;
    }
    let files = stats.reclaimable_files_bytes;
    let compacting = stats.reclaimable_bytes >= NOTHING_TO_RECLAIM;
    if !compacting && files == 0 {
        return ReclaimView::Nothing;
    }
    if compacting
        && let Some(free) = stats.free_disk_bytes
        && free < stats.needed_disk_bytes
    {
        return ReclaimView::LowDisk {
            need: stats.needed_disk_bytes,
            free,
        };
    }
    ReclaimView::Idle {
        free: stats.reclaimable_bytes + files,
    }
}

/// Sizes as Finder and Explorer write them (v1
/// `formatBytes`): decimal units, one decimal under 100.
/// Integer math: tenths of the chosen unit, rounded.
pub fn format_bytes(bytes: u64) -> String {
    if bytes < 1000 {
        return format!("{bytes} bytes");
    }
    let units = ["KB", "MB", "GB", "TB"];
    let mut divisor = 1000u64;
    let mut unit = 0;
    while bytes / divisor >= 1000 && unit < units.len() - 1 {
        divisor *= 1000;
        unit += 1;
    }
    if bytes >= 100 * divisor {
        format!("{} {}", (bytes + divisor / 2) / divisor, units[unit])
    } else {
        let tenths = (bytes * 10 + divisor / 2) / divisor;
        format!("{}.{} {}", tenths / 10, tenths % 10, units[unit])
    }
}

/// Meter fraction `part / whole` clamped to 0..=1, via
/// permille so byte counts never cast straight to f32.
pub fn fraction(part: u64, whole: u64) -> f32 {
    if whole == 0 {
        return 0.0;
    }
    let permille = u32::try_from((part.min(whole) * 1000) / whole).unwrap_or(1000);
    #[expect(clippy::cast_precision_loss, reason = "permille <= 1000")]
    let value = permille as f32 / 1000.0;
    value
}

/// Daemons listing this answer `storage.worktrees` and
/// `storage.worktrees.free` (v1 a29d4c6
/// `STORAGE_WORKTREES_FEATURE`); the Worktrees section
/// paints only then.
pub const WORKTREES_FEATURE: &str = "storage.worktrees.v1";

/// Whether bulk free-up may remove a worktree, and if
/// not, why (v1 `WorktreeHealth`). Unknown words read
/// `Blocked`: kept, never freed on a guess.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorktreeHealth {
    Safe,
    InUse,
    Dirty,
    Unmerged,
    IgnoredFiles,
    New,
    Missing,
    Blocked,
}

impl WorktreeHealth {
    pub fn parse(word: &str) -> Self {
        match word {
            "safe" => Self::Safe,
            "in_use" => Self::InUse,
            "dirty" => Self::Dirty,
            "unmerged" => Self::Unmerged,
            "ignored_files" => Self::IgnoredFiles,
            "new" => Self::New,
            "missing" => Self::Missing,
            _ => Self::Blocked,
        }
    }

    /// Short status word (v1 `HEALTH_LABEL`).
    pub fn label(self) -> &'static str {
        match self {
            Self::Safe => "Can be freed",
            Self::InUse => "In use",
            Self::Dirty => "Uncommitted changes",
            Self::Unmerged => "Not merged",
            Self::IgnoredFiles => "Other ignored files",
            Self::New => "New",
            Self::Missing => "Folder gone",
            Self::Blocked => "Kept",
        }
    }
}

/// One `storage.worktrees` row (v1 `StorageWorktree`
/// subset the section paints; `created_at` unpainted).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
    pub path: String,
    pub project_id: String,
    pub project_name: String,
    pub branch: String,
    pub health: WorktreeHealth,
    /// What keeps it from being safe; empty when safe.
    pub reasons: Vec<String>,
    /// Conversations that used it: (title, archived).
    pub threads: Vec<(String, bool)>,
    /// From the last measurement, when there is one;
    /// filled by `cleanup.worktree.usage` while absent.
    pub estimated_bytes: Option<u64>,
    pub build_output_bytes: Option<u64>,
}

impl Worktree {
    pub fn parse_list(v: &Value) -> Vec<Self> {
        let text = |row: &Value, key: &str| {
            row.get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        v.get("worktrees")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .map(|row| Self {
                        path: text(row, "path"),
                        project_id: text(row, "project_id"),
                        project_name: text(row, "project_name"),
                        branch: text(row, "branch"),
                        health: WorktreeHealth::parse(&text(row, "health")),
                        reasons: row
                            .get("reasons")
                            .and_then(Value::as_array)
                            .map(|reasons| {
                                reasons
                                    .iter()
                                    .filter_map(|r| r.as_str().map(str::to_owned))
                                    .collect()
                            })
                            .unwrap_or_default(),
                        threads: row
                            .get("threads")
                            .and_then(Value::as_array)
                            .map(|threads| {
                                threads
                                    .iter()
                                    .map(|thread| {
                                        (
                                            text(thread, "title"),
                                            thread
                                                .get("archived")
                                                .and_then(Value::as_bool)
                                                .unwrap_or(false),
                                        )
                                    })
                                    .collect()
                            })
                            .unwrap_or_default(),
                        estimated_bytes: row.get("estimated_bytes").and_then(Value::as_u64),
                        build_output_bytes: row.get("build_output_bytes").and_then(Value::as_u64),
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The row's second line (v1 `worktreeDetail`):
    /// status and why, then who used it.
    pub fn detail(&self) -> String {
        let why = if self.reasons.is_empty() {
            self.health.label().to_owned()
        } else {
            format!("{}: {}", self.health.label(), self.reasons.join(" "))
        };
        let used = self
            .threads
            .iter()
            .map(|(title, archived)| {
                if *archived {
                    format!("{title} (archived)")
                } else {
                    title.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        if used.is_empty() {
            why
        } else if why.ends_with(['.', '!', '?', ':']) {
            format!("{why} Used by {used}.")
        } else {
            format!("{why}. Used by {used}.")
        }
    }
}

/// Rows grouped by project, in the daemon's order
/// (v1 `groupWorktrees`): (project id, name, row
/// indices, measured bytes, unmeasured count).
pub fn group_worktrees(rows: &[Worktree]) -> Vec<(String, String, Vec<usize>, u64, usize)> {
    let mut groups: Vec<(String, String, Vec<usize>, u64, usize)> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let at = groups
            .iter()
            .position(|(id, ..)| *id == row.project_id)
            .unwrap_or_else(|| {
                groups.push((
                    row.project_id.clone(),
                    row.project_name.clone(),
                    Vec::new(),
                    0,
                    0,
                ));
                groups.len() - 1
            });
        let group = &mut groups[at];
        group.2.push(i);
        match row.estimated_bytes {
            Some(bytes) => group.3 += bytes,
            None => group.4 += 1,
        }
    }
    groups
}

/// "3 worktrees · about 4.2 GB", with a note while some
/// are still being measured (v1 `totalLine`).
pub fn worktrees_total_line(rows: &[&Worktree]) -> String {
    let count = if rows.len() == 1 {
        "1 worktree".to_owned()
    } else {
        format!("{} worktrees", rows.len())
    };
    let measured: Vec<u64> = rows.iter().filter_map(|row| row.estimated_bytes).collect();
    if measured.is_empty() {
        return if rows.is_empty() {
            "No worktrees".to_owned()
        } else {
            format!("{count} · measuring")
        };
    }
    let bytes: u64 = measured.iter().sum();
    let tail = if measured.len() < rows.len() {
        ", still measuring"
    } else {
        ""
    };
    format!("{count} · about {}{tail}", format_bytes(bytes))
}

/// The free-up button (v1 `freeUpLabel`).
pub fn free_up_label(count: usize) -> String {
    if count == 1 {
        "Free up 1 worktree".to_owned()
    } else {
        format!("Free up {count} worktrees")
    }
}

/// Confirmation body (v1 `freeUpBody`). Names the one
/// thing removal loses that Koko doesn't keep: ignored
/// build output.
pub fn free_up_body(rows: &[&Worktree], scope: &str) -> String {
    let bytes: u64 = rows.iter().filter_map(|row| row.estimated_bytes).sum();
    let size = if bytes > 0 {
        format!(", about {}", format_bytes(bytes))
    } else {
        String::new()
    };
    let checkouts = if rows.len() == 1 {
        "1 checkout".to_owned()
    } else {
        format!("{} checkouts", rows.len())
    };
    format!(
        "Removes {checkouts} in {scope}{size}. Build output inside them, like node_modules or target, goes with them. Branches and conversations stay, and each worktree is checked again just before removal."
    )
}

/// After free-up (v1 `freeUpOutcome` over
/// `StorageWorktreesFreeResult`).
pub fn free_up_outcome(v: &Value) -> String {
    let removed = v
        .get("removed")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let bytes: u64 = removed
        .iter()
        .filter_map(|row| row.get("estimated_bytes").and_then(Value::as_u64))
        .sum();
    let kept = v
        .get("kept")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut parts = Vec::new();
    if !removed.is_empty() {
        let noun = if removed.len() == 1 {
            "1 worktree".to_owned()
        } else {
            format!("{} worktrees", removed.len())
        };
        let size = if bytes > 0 {
            format!(", about {}", format_bytes(bytes))
        } else {
            String::new()
        };
        parts.push(format!("Freed {noun}{size}."));
    }
    if kept.len() == 1 {
        let reason = kept[0]
            .get("reason")
            .and_then(Value::as_str)
            .unwrap_or_default();
        parts.push(format!("Kept 1 that changed since the list: {reason}"));
    } else if kept.len() > 1 {
        parts.push(format!("Kept {} that changed since the list.", kept.len()));
    }
    if parts.is_empty() {
        "Nothing to free.".to_owned()
    } else {
        parts.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn stats(extra: Value) -> StorageStats {
        let mut base = json!({
            "database_bytes": 2_500_000,
            "files_bytes": 512,
            "reclaimable_bytes": 0,
            "compacted_bytes": 2_500_000,
            "needed_disk_bytes": 5_000_000,
            "media_rewrite": {"processed": 3, "total": 3, "done": true},
            "reclaim": {"state": "idle"},
        });
        base.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        StorageStats::parse(&base)
    }

    #[test]
    fn format_bytes_matches_v1() {
        assert_eq!(format_bytes(0), "0 bytes");
        assert_eq!(format_bytes(999), "999 bytes");
        assert_eq!(format_bytes(1000), "1.0 KB");
        assert_eq!(format_bytes(2_500_000), "2.5 MB");
        assert_eq!(format_bytes(150_000_000), "150 MB");
        assert_eq!(format_bytes(1_234_567_890), "1.2 GB");
        assert_eq!(format_bytes(5_000_000_000_000), "5.0 TB");
    }

    #[test]
    fn reclaim_view_states_match_v1() {
        assert_eq!(reclaim_view(None), ReclaimView::Loading);
        assert_eq!(reclaim_view(Some(&stats(json!({})))), ReclaimView::Nothing);
        // Files alone make it idle even under the compact
        // threshold; the freed sum includes both.
        assert_eq!(
            reclaim_view(Some(&stats(json!({"reclaimable_files_bytes": 2048})))),
            ReclaimView::Idle { free: 2048 }
        );
        assert_eq!(
            reclaim_view(Some(&stats(json!({
                "reclaimable_bytes": NOTHING_TO_RECLAIM,
                "free_disk_bytes": 10,
            })))),
            ReclaimView::LowDisk {
                need: 5_000_000,
                free: 10
            }
        );
        // Unknown free disk never blocks (v1 `!= null`).
        assert_eq!(
            reclaim_view(Some(&stats(json!({
                "reclaimable_bytes": NOTHING_TO_RECLAIM,
            })))),
            ReclaimView::Idle {
                free: NOTHING_TO_RECLAIM
            }
        );
        assert_eq!(
            reclaim_view(Some(&stats(json!({
                "media_rewrite": {"processed": 1, "total": 4, "done": false},
                "reclaimable_bytes": NOTHING_TO_RECLAIM,
            })))),
            ReclaimView::Moving
        );
        assert_eq!(
            reclaim_view(Some(&stats(json!({
                "reclaim": {"state": "running", "written_bytes": 5,
                            "total_bytes": 9, "finishing": true},
            })))),
            ReclaimView::Reclaiming {
                written: None,
                total: 9
            }
        );
        assert_eq!(
            reclaim_view(Some(&stats(json!({
                "reclaim": {"state": "done", "freed_bytes": 7},
            })))),
            ReclaimView::Done { freed: 7 }
        );
        // Done with nothing freed falls through to the
        // idle/nothing decision (v1 `freed_bytes > 0`).
        assert_eq!(
            reclaim_view(Some(&stats(json!({
                "reclaim": {"state": "done", "freed_bytes": 0},
            })))),
            ReclaimView::Nothing
        );
        assert_eq!(
            reclaim_view(Some(&stats(json!({
                "reclaim": {"state": "failed", "message": "x"},
            })))),
            ReclaimView::Failed
        );
    }

    #[test]
    fn parse_older_daemon_absent_fields() {
        let parsed = StorageStats::parse(&json!({
            "database_bytes": 10,
            "files_bytes": 20,
            "reclaimable_bytes": 0,
            "needed_disk_bytes": 0,
        }));
        assert_eq!(parsed.reclaimable_files_bytes, 0);
        assert_eq!(parsed.free_disk_bytes, None);
        assert_eq!(parsed.terminal_scrollback_bytes, 0);
        assert!(parsed.media_done);
        assert_eq!(parsed.reclaim, Reclaim::Idle);
    }

    fn worktree(extra: Value) -> Worktree {
        let mut base = json!({
            "path": "/w/a", "project_id": "p1", "project_name": "Alpha",
            "branch": "koko/a", "health": "safe",
            "threads": [{"thread_id": "t1", "title": "Fix login"}],
            "created_at": "2026-12-01T00:00:00Z",
        });
        base.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        Worktree::parse_list(&json!({ "worktrees": [base] }))
            .into_iter()
            .next()
            .unwrap()
    }

    #[test]
    fn worktree_groups_totals_and_wording_match_v1() {
        let rows = vec![
            worktree(json!({ "estimated_bytes": 2_000_000_000u64 })),
            worktree(json!({
                "path": "/w/b", "health": "dirty",
                "estimated_bytes": 1_000_000_000u64,
            })),
            worktree(json!({ "path": "/w/c" })),
            worktree(json!({
                "path": "/w/d", "project_id": "p2", "project_name": "Beta",
                "estimated_bytes": 500_000_000u64,
            })),
        ];
        let groups = group_worktrees(&rows);
        assert_eq!(
            groups
                .iter()
                .map(|g| (g.1.as_str(), g.2.len(), g.3, g.4))
                .collect::<Vec<_>>(),
            vec![("Alpha", 3, 3_000_000_000, 1), ("Beta", 1, 500_000_000, 0)]
        );
        let refs: Vec<&Worktree> = rows.iter().collect();
        assert_eq!(
            worktrees_total_line(&refs[..1]),
            "1 worktree · about 2.0 GB"
        );
        assert_eq!(
            worktrees_total_line(&refs[..3]),
            "3 worktrees · about 3.0 GB, still measuring"
        );
        assert_eq!(worktrees_total_line(&refs[2..3]), "1 worktree · measuring");
        assert_eq!(worktrees_total_line(&[]), "No worktrees");
        assert_eq!(free_up_label(1), "Free up 1 worktree");
        assert_eq!(free_up_label(3), "Free up 3 worktrees");
        let body = free_up_body(&refs[..1], "Alpha");
        assert!(body.starts_with("Removes 1 checkout in Alpha, about 2.0 GB."));
        assert!(body.contains("Build output inside them"));
        assert!(body.contains("Branches and conversations stay"));
        assert_eq!(rows[0].detail(), "Can be freed. Used by Fix login.");
        let dirty = worktree(json!({
            "health": "dirty",
            "reasons": ["It has uncommitted changes."],
            "threads": [{"thread_id": "t", "title": "Old", "archived": true}],
        }));
        assert_eq!(
            dirty.detail(),
            "Uncommitted changes: It has uncommitted changes. Used by Old (archived)."
        );
        // Unknown health is kept, never safe.
        assert_eq!(
            worktree(json!({ "health": "surprise" })).health,
            WorktreeHealth::Blocked
        );
    }

    #[test]
    fn free_up_outcome_matches_v1() {
        assert_eq!(
            free_up_outcome(&json!({
                "removed": [
                    {"path": "/a", "estimated_bytes": 1_000_000_000u64},
                    {"path": "/b"},
                ],
            })),
            "Freed 2 worktrees, about 1.0 GB."
        );
        assert_eq!(
            free_up_outcome(&json!({
                "removed": [],
                "kept": [{
                    "path": "/a", "health": "dirty",
                    "reason": "It has uncommitted changes.",
                }],
            })),
            "Kept 1 that changed since the list: It has uncommitted changes."
        );
        assert_eq!(
            free_up_outcome(&json!({ "removed": [] })),
            "Nothing to free."
        );
    }
}
