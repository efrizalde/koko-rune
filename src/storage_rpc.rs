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
}
