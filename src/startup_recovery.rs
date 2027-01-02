//! Startup recovery (v1 `a29d4c6`
//! `shell/startupRecovery.ts` + `shell/Connection.tsx`
//! `StartupFailed`, #343): when the bundled kokod cannot
//! start, remember the last version whose background
//! service started here, keep the failed start for the
//! startup surface, and build diagnostics to paste into
//! a report. Nothing here needs the daemon, and the
//! diagnostics carry version, platform and error only,
//! never thread content.
//!
//! Adaptations, named: this app has no updater and no
//! release page of its own, so v1's Update / Get-older
//! buttons stay owed with the update-surface host; the
//! older-started line paints without the download
//! offer. The record file keeps v1's name inside this
//! app's own root (`bundle::app_root`), never v1's.

use std::cmp::Ordering;
use std::path::Path;
use std::sync::Mutex;

const FILE: &str = "desktop-last-started.json";

/// One failed start, for the startup surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    /// The version that failed to start.
    pub version: String,
    /// The startup error as `bundle::ensure` named it.
    /// The surface words it plainly and keeps this text
    /// behind Show details; diagnostics carry it raw.
    pub error: String,
    /// When the start failed, unix milliseconds.
    pub at_ms: i64,
    /// The last version that started here, read when
    /// the start failed; `None` if none is recorded.
    pub last_started: Option<String>,
}

impl Failure {
    /// Capture a failed start against `root`'s record.
    pub fn capture(root: &Path, version: &str, error: String, at_ms: i64) -> Self {
        Self {
            version: version.to_owned(),
            error,
            at_ms,
            last_started: last_started_version(root),
        }
    }

    /// The last-started version when it is older than
    /// the failed one (v1 `older`): a same-or-newer
    /// record says nothing useful on the card.
    pub fn older_started(&self) -> Option<&str> {
        let last = self.last_started.as_deref()?;
        (crate::whats_new::compare_versions(last, &self.version) == Some(Ordering::Less))
            .then_some(last)
    }

    /// Card title (v1 `StartupFailed`).
    pub fn title(&self) -> String {
        format!("Koko {} couldn\u{2019}t start", self.version)
    }

    /// Card body: v1 `describe(error, {action: 'start
    /// Koko'})` words. A daemon that was not found gets
    /// v1's install-and-reconnect line (the 4dcaca7
    /// startup-failed ref); any other failure gets the
    /// internal-problem words. The technical text stays
    /// behind Show details either way.
    pub fn body(&self) -> &'static str {
        if self.error.contains("not found") || self.error.contains("no bundled kokod") {
            "Kokod not found next to the app or on PATH. Install the daemon, then reconnect."
        } else {
            "Try again. If it keeps happening, copy the details and report them."
        }
    }

    /// Older-started line, without v1's download offer
    /// (no release page of this app's own; see module).
    pub fn older_line(&self) -> Option<String> {
        self.older_started()
            .map(|older| format!("Koko {older} started on this computer."))
    }

    /// Seeded snap scene: the v1 ref capture's failure —
    /// a no-daemon launch on an empty data dir, so the
    /// current version, kokod not found, and no
    /// last-started record (reference-4dcaca7).
    pub fn seeded() -> Self {
        Self {
            version: crate::whats_new::APP_VERSION.into(),
            error: "Kokod not found next to the app or on PATH.".into(),
            at_ms: 0,
            last_started: None,
        }
    }

    /// What the card speaks as one status line.
    pub fn spoken(&self) -> String {
        let mut line = format!("{}. {}", self.title(), self.body());
        if let Some(older) = self.older_line() {
            line.push(' ');
            line.push_str(&older);
        }
        line
    }
}

/// The last version whose background service started in
/// this data folder, or `None` (missing/torn file too).
pub fn last_started_version(root: &Path) -> Option<String> {
    let text = std::fs::read_to_string(root.join(FILE)).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let version = value.get("version")?.as_str()?;
    (!version.is_empty()).then(|| version.to_owned())
}

/// Note a successful start. Written only when the
/// version changes, so a normal start costs one small
/// read. Best-effort: a failed note never blocks start.
pub fn record_started(root: &Path, version: &str, now_ms: i64) {
    if last_started_version(root).as_deref() == Some(version) {
        return;
    }
    let body = serde_json::json!({ "version": version, "at": now_ms }).to_string();
    let path = root.join(FILE);
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&path)
        {
            drop(file.write_all(body.as_bytes()));
        }
    }
    #[cfg(not(unix))]
    drop(std::fs::write(&path, body));
}

/// Platform in v1's `process.platform`/`arch` words.
pub fn platform() -> String {
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        other => other,
    };
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
    format!("{os} {arch}")
}

/// The text Copy diagnostics puts on the clipboard
/// (v1 `startupDiagnostics`, byte for byte).
pub fn diagnostics(failure: &Failure, platform: &str) -> String {
    [
        "Koko could not start".to_owned(),
        format!("Version: {}", failure.version),
        format!(
            "Last started: {}",
            failure.last_started.as_deref().unwrap_or("unknown")
        ),
        format!("Platform: {platform}"),
        format!("Time: {}", iso_utc(failure.at_ms)),
        format!("Error: {}", failure.error),
    ]
    .join("\n")
}

/// Unix milliseconds as `Date.toISOString()` (UTC,
/// millisecond precision); civil-from-days, no chrono.
fn iso_utc(at_ms: i64) -> String {
    let days = at_ms.div_euclid(86_400_000);
    let day_ms = at_ms.rem_euclid(86_400_000);
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    let (hour, minute, second, milli) = (
        day_ms / 3_600_000,
        day_ms % 3_600_000 / 60_000,
        day_ms % 60_000 / 1000,
        day_ms % 1000,
    );
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{milli:03}Z")
}

/// The current failed start, for the startup surface.
/// Set by the launch/retry ensure, cleared when a start
/// succeeds; `changed` lets the poll pick it up once.
static CURRENT: Mutex<Option<Failure>> = Mutex::new(None);
static CHANGED: Mutex<bool> = Mutex::new(false);

pub fn set_failure(next: Option<Failure>) {
    if let Ok(mut held) = CURRENT.lock()
        && *held != next
    {
        *held = next;
        if let Ok(mut changed) = CHANGED.lock() {
            *changed = true;
        }
    }
}

/// The failure as it stands now (launch paint).
pub fn current() -> Option<Failure> {
    CURRENT.lock().ok().and_then(|held| held.clone())
}

/// A failure change since the last poll, if any:
/// `Some(None)` is a cleared failure (retry landed).
pub fn take_changed() -> Option<Option<Failure>> {
    let mut changed = CHANGED.lock().ok()?;
    if !*changed {
        return None;
    }
    *changed = false;
    drop(changed);
    Some(current())
}

/// A retry's daemon guard, held for the process: the
/// launch guard lives in `main`, so a daemon spawned by
/// Try again is kept here instead. It is not dropped
/// on window close (statics are not dropped); the next
/// launch reuses the healthy daemon on our data dir,
/// the same path a reused daemon already takes.
static RETRY_GUARD: Mutex<Option<crate::bundle::Guard>> = Mutex::new(None);

pub fn hold_retry_guard(guard: crate::bundle::Guard) {
    if let Ok(mut held) = RETRY_GUARD.lock() {
        *held = Some(guard);
    }
}

/// Crash-offer words (v1 `dialogs/crashOfferSpoken.ts`),
/// shared with the painted card so they cannot drift.
pub const CRASH_OFFER_TITLE: &str = "Koko closed unexpectedly";
pub const CRASH_OFFER_BODY: &str = "Last time, Koko hit a problem and had to close. A report with the crash details and the end of the app log attached would help fix it. You can read exactly what would be sent, with anything personal already removed, before deciding.";

/// Crash-offer spoken input (v1 `crashOfferSpoken`
/// arguments as one struct, spoken.rs precedent).
pub struct CrashOffer {
    pub offered: bool,
    pub answered: bool,
}

/// What a screen reader hears when the crash offer
/// opens: title, offer and the two choices once.
/// Answering first cancels it; the draft never speaks.
pub fn crash_offer_spoken(input: CrashOffer) -> String {
    if !input.offered || input.answered {
        return String::new();
    }
    format!("{CRASH_OFFER_TITLE}. {CRASH_OFFER_BODY} Report a bug, or choose Not now.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct ScratchDir(PathBuf);

    impl ScratchDir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir()
                .join(format!("koko-rune-startup-{name}-{}", std::process::id()));
            drop(std::fs::remove_dir_all(&dir));
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for ScratchDir {
        fn drop(&mut self) {
            drop(std::fs::remove_dir_all(&self.0));
        }
    }

    #[test]
    fn records_last_started_rewriting_only_on_change() {
        let root = ScratchDir::new("record");
        assert_eq!(last_started_version(&root.0), None);
        record_started(&root.0, "0.5.0", 1);
        record_started(&root.0, "0.5.0", 2);
        let text = std::fs::read_to_string(root.0.join(FILE)).unwrap();
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value, serde_json::json!({ "version": "0.5.0", "at": 1 }));
        record_started(&root.0, "0.5.1", 3);
        assert_eq!(last_started_version(&root.0).as_deref(), Some("0.5.1"));
        std::fs::write(root.0.join(FILE), "{torn").unwrap();
        assert_eq!(last_started_version(&root.0), None);
    }

    #[test]
    fn diagnostics_name_version_platform_error_only() {
        let failure = Failure {
            version: "0.5.1".into(),
            error: "kokod exited during startup.".into(),
            at_ms: 0,
            last_started: Some("0.5.0".into()),
        };
        assert_eq!(
            diagnostics(&failure, "darwin arm64"),
            "Koko could not start\nVersion: 0.5.1\nLast started: 0.5.0\nPlatform: darwin arm64\nTime: 1970-01-01T00:00:00.000Z\nError: kokod exited during startup."
        );
        let unknown = Failure {
            last_started: None,
            at_ms: 1_767_225_600_123,
            ..failure
        };
        assert!(diagnostics(&unknown, "win32 x64").contains("Last started: unknown"));
        assert!(diagnostics(&unknown, "win32 x64").contains("Time: 2026-01-01T00:00:00.123Z"));
    }

    #[test]
    fn older_line_only_for_older_record() {
        let base = Failure {
            version: "0.5.2".into(),
            error: "boom".into(),
            at_ms: 0,
            last_started: Some("0.5.1".into()),
        };
        assert_eq!(
            base.older_line().as_deref(),
            Some("Koko 0.5.1 started on this computer.")
        );
        assert_eq!(base.title(), "Koko 0.5.2 couldn\u{2019}t start");
        for last in ["0.5.2", "0.5.3"] {
            let same = Failure {
                last_started: Some(last.into()),
                ..base.clone()
            };
            assert_eq!(same.older_line(), None, "{last}");
        }
        let none = Failure {
            last_started: None,
            ..base
        };
        assert_eq!(none.older_line(), None);
        assert!(none.spoken().starts_with("Koko 0.5.2 couldn"));
    }

    #[test]
    fn body_names_a_missing_daemon_and_seed_matches_ref() {
        let seeded = Failure::seeded();
        assert_eq!(
            seeded.title(),
            format!(
                "Koko {} couldn\u{2019}t start",
                crate::whats_new::APP_VERSION
            )
        );
        assert_eq!(
            seeded.body(),
            "Kokod not found next to the app or on PATH. Install the daemon, then reconnect."
        );
        assert_eq!(seeded.older_line(), None);
        let crashed = Failure {
            error: "bundled kokod exited early".into(),
            ..seeded
        };
        assert!(crashed.body().starts_with("Try again."));
    }

    #[test]
    fn crash_offer_speaks_once_until_answered() {
        assert_eq!(
            crash_offer_spoken(CrashOffer {
                offered: false,
                answered: false
            }),
            ""
        );
        assert_eq!(
            crash_offer_spoken(CrashOffer {
                offered: true,
                answered: true
            }),
            ""
        );
        let line = crash_offer_spoken(CrashOffer {
            offered: true,
            answered: false,
        });
        assert!(line.starts_with("Koko closed unexpectedly. Last time, Koko"));
        assert!(line.ends_with("Report a bug, or choose Not now."));
    }
}
