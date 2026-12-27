//! Export a thread as a ZIP (v1 7d6028d
//! `dialogs/ExportThread.tsx` + `exportThreadSpoken.ts`):
//! the daemon builds the archive on the thread's own
//! machine (`threads.export`), the dialog says what is
//! inside before anything is written, and Save fetches
//! `/exports/{export_id}` (relay HTTP for a remote
//! machine) into the file the user chooses. Pure core +
//! dialog state here; paint lives in main, wire in daemon
//! via `crate::features::Call` + `Command::ExportFetch`.

use serde_json::Value;

/// `threads.export` result (v1 `ThreadsExportResult`;
/// `through_seq` rides unread — nothing paints it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Built {
    /// Held by the daemon for about an hour, then swept.
    pub export_id: String,
    /// Suggested archive name, from the thread title.
    pub file_name: String,
    /// Archive size in bytes.
    pub size_bytes: u64,
    /// Transcript entries in the archive.
    pub entries: u64,
    /// Attachments included as files.
    pub attachments_included: u64,
    /// Attachments named only (over cap, or missing).
    pub attachments_listed: u64,
}

impl Built {
    /// The summary line under the file name (v1
    /// `summary`): entries, attachments when any, size.
    pub fn summary(&self) -> String {
        let mut parts = vec![format!(
            "{} transcript {}",
            self.entries,
            if self.entries == 1 {
                "entry"
            } else {
                "entries"
            }
        )];
        if self.attachments_included > 0 {
            parts.push(format!(
                "{} attachment{} included",
                self.attachments_included,
                if self.attachments_included == 1 {
                    ""
                } else {
                    "s"
                }
            ));
        }
        if self.attachments_listed > 0 {
            parts.push(format!(
                "{} listed by name only (over the size limit, or missing)",
                self.attachments_listed
            ));
        }
        parts.push(format_bytes(self.size_bytes));
        parts.join(" · ")
    }
}

/// v1 `formatBytes` (`machineUtilities.ts`): GiB/MiB at
/// one decimal, KiB rounded, else raw bytes.
pub fn format_bytes(bytes: u64) -> String {
    // Integer tenths, half-up like v1 `toFixed(1)` /
    // `Math.round`; u128 so the scaling cannot overflow.
    let tenths = |unit: u64| {
        let scaled = u128::from(bytes) * 10 + u128::from(unit / 2);
        let whole = scaled / u128::from(unit);
        format!("{}.{}", whole / 10, whole % 10)
    };
    if bytes >= 1 << 30 {
        format!("{} GiB", tenths(1 << 30))
    } else if bytes >= 1 << 20 {
        format!("{} MiB", tenths(1 << 20))
    } else if bytes >= 1 << 10 {
        format!("{} KiB", (bytes + 512) / 1024)
    } else {
        format!("{bytes} B")
    }
}

/// Parses a `threads.export` result; `None` when the
/// shape is not one this build can paint honestly (no
/// export id / file name to save under).
pub fn parse_built(value: &Value) -> Option<Built> {
    let text = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
    };
    let count = |key: &str| value.get(key).and_then(Value::as_u64).unwrap_or(0);
    Some(Built {
        export_id: text("export_id")?,
        file_name: text("file_name")?,
        size_bytes: count("size_bytes"),
        entries: count("entries"),
        attachments_included: count("attachments_included"),
        attachments_listed: count("attachments_listed"),
    })
}

/// One archive fetch for the daemon client (v1
/// `client.fetch('/exports/{id}')` on the thread's
/// machine; remote rides the hub relay HTTP route).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetch {
    /// Thread the dialog names (stale settles drop).
    pub thread_id: String,
    /// Owning machine; `None` = local daemon.
    pub machine: Option<String>,
    /// Archive id from the built result.
    pub export_id: String,
}

/// An archive waiting for the save panel (v1
/// `saveExportFile`'s choose-then-write half; the bytes
/// arrive whole here where v1 streams — same panel,
/// same file, named in docs/misc-r46.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSave {
    /// Suggested file name from the daemon.
    pub file_name: String,
    /// Archive bytes.
    pub bytes: Vec<u8>,
}

/// The export dialog (v1 `ExportThread` state): built
/// archive or its refusal, Save busy while the fetch /
/// save panel runs (close refused then, v1 `dismiss`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialog {
    /// Thread being exported.
    pub thread_id: String,
    /// Owning machine; `None` = local daemon.
    pub machine: Option<String>,
    /// Thread title for the description (v1 reads the
    /// live row; empty paints "This thread").
    pub title: String,
    /// Built archive, once `threads.export` answers.
    pub built: Option<Built>,
    /// Build refusal line (v1 ProblemLine + Try again).
    pub error: Option<String>,
    /// Save in flight (fetch or save panel).
    pub busy: bool,
    /// Build request id; stale settles drop (retry /
    /// reopen races, v1 effect cleanup).
    request: u64,
}

impl Dialog {
    /// Opens for one thread; the first build queues via
    /// [`Dialog::begin`].
    pub fn new(thread_id: String, machine: Option<String>, title: String) -> Self {
        Self {
            thread_id,
            machine,
            title,
            built: None,
            error: None,
            busy: false,
            request: 0,
        }
    }

    /// Starts a build (open / Try again): clears the
    /// last answer and returns the request id the
    /// settle must name.
    pub fn begin(&mut self) -> u64 {
        self.request += 1;
        self.built = None;
        self.error = None;
        self.request
    }

    /// Folds one build settle; a stale request (the
    /// dialog retried or reopened since) drops.
    pub fn apply(&mut self, request: u64, result: Result<Built, String>) {
        if request != self.request {
            return;
        }
        match result {
            Ok(built) => {
                self.built = Some(built);
                self.error = None;
            }
            Err(reason) => {
                self.built = None;
                self.error = Some(reason);
            }
        }
    }

    /// Dialog description (v1 `DialogHeader` copy).
    pub fn description(&self) -> String {
        let title = if self.title.is_empty() {
            "This thread"
        } else {
            &self.title
        };
        format!(
            "{title} as a ZIP: a readable transcript, a machine-readable thread file, and its attachments. Credential shapes are redacted."
        )
    }

    /// Save paints enabled only with a built archive
    /// and no save already running (v1 `disabled`).
    pub fn can_save(&self) -> bool {
        self.built.is_some() && !self.busy
    }

    /// Close / Escape refuse while saving (v1
    /// `dismiss`); preparing and ready both close.
    pub fn dismissible(&self) -> bool {
        !self.busy
    }

    /// What a screen reader hears (v1
    /// `exportThreadSpoken`): a failed build stays
    /// silent here — the problem line is its single
    /// spoken source.
    pub fn spoken(&self) -> String {
        if self.error.is_some() {
            return String::new();
        }
        match &self.built {
            None => "Preparing export.".to_owned(),
            Some(built) if self.busy => format!("Saving {}.", built.file_name),
            Some(built) => format!("Export ready. {}. {}.", built.file_name, built.summary()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn built() -> Built {
        parse_built(&json!({
            "export_id": "exp-1",
            "file_name": "fix-login.zip",
            "size_bytes": 1536,
            "entries": 1,
            "attachments_included": 2,
            "attachments_listed": 1,
            "through_seq": 42,
        }))
        .expect("built")
    }

    #[test]
    fn summary_and_bytes_match_v1() {
        assert_eq!(
            built().summary(),
            "1 transcript entry · 2 attachments included · \
             1 listed by name only (over the size limit, or missing) · 2 KiB"
        );
        let bare = Built {
            entries: 3,
            attachments_included: 0,
            attachments_listed: 0,
            size_bytes: 900,
            ..built()
        };
        assert_eq!(bare.summary(), "3 transcript entries · 900 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(1024), "1 KiB");
        assert_eq!(format_bytes(1 << 20), "1.0 MiB");
        assert_eq!(format_bytes(3 << 29), "1.5 GiB");
        // No id / no name: nothing honest to save.
        assert!(parse_built(&json!({"file_name": "x.zip"})).is_none());
        assert!(parse_built(&json!({"export_id": "e"})).is_none());
    }

    #[test]
    fn dialog_flow_stale_retry_and_spoken() {
        let mut dialog = Dialog::new("t1".into(), None, String::new());
        assert_eq!(
            dialog.description(),
            "This thread as a ZIP: a readable transcript, a \
             machine-readable thread file, and its attachments. \
             Credential shapes are redacted."
        );
        assert_eq!(dialog.spoken(), "Preparing export.");
        assert!(!dialog.can_save() && dialog.dismissible());
        let first = dialog.begin();
        dialog.apply(first, Err("daemon refused".into()));
        assert_eq!(dialog.error.as_deref(), Some("daemon refused"));
        assert_eq!(dialog.spoken(), "", "problem line speaks alone");
        // Try again clears, and the first settle is stale.
        let second = dialog.begin();
        assert!(dialog.error.is_none() && dialog.built.is_none());
        dialog.apply(first, Ok(built()));
        assert!(dialog.built.is_none(), "stale settle drops");
        dialog.apply(second, Ok(built()));
        assert!(dialog.can_save());
        assert_eq!(
            dialog.spoken(),
            format!("Export ready. fix-login.zip. {}.", built().summary())
        );
        dialog.busy = true;
        assert!(!dialog.can_save() && !dialog.dismissible());
        assert_eq!(dialog.spoken(), "Saving fix-login.zip.");
    }
}
