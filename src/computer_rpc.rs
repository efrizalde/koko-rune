//! Settings > Computer use driver status (v1 `6b5042c`
//! `settings/Computer.tsx` + `computerModel.ts` +
//! koko-client `ComputerStatus`): `computer.status {}`
//! asked on tab entry. Pure parse/view logic; the
//! settings pane paints it and `Call` carries the RPC.
//! Before this the live Driver row painted "Checking…"
//! forever — a hardcoded claim with no read behind it.

use serde_json::Value;

/// One doctor check (`ComputerCheck`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComputerCheck {
    pub name: String,
    pub ok: bool,
    pub message: String,
    pub fix: Option<String>,
}

/// One `computer.status` answer (subset the pane paints;
/// `app_path`/`session`/`permission_holder` unpainted).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComputerStatus {
    pub supported: bool,
    pub enabled: bool,
    pub installed: bool,
    pub version: Option<String>,
    pub required_version: String,
    /// `granted` / `missing` / `unknown` (v1
    /// `ComputerPermission`); absent reads `unknown`.
    pub accessibility: String,
    pub screen_recording: String,
    pub ready: bool,
    pub checks: Vec<ComputerCheck>,
    /// `macos` / `windows` / `linux`; absent on older
    /// daemons (v1 falls back to the client's own OS).
    pub platform: Option<String>,
    /// `cua_driver` / `agent_desktop`; absent on older
    /// daemons.
    pub driver: Option<String>,
    /// Drivers this machine offers, default first;
    /// absent on older daemons (v1 `offeredDrivers`).
    pub drivers: Vec<String>,
}

impl ComputerStatus {
    pub fn parse(v: &Value) -> Self {
        let flag = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
        let text = |k: &str| {
            v.get(k)
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        };
        Self {
            supported: flag("supported"),
            enabled: flag("enabled"),
            installed: flag("installed"),
            version: text("version"),
            required_version: text("required_version").unwrap_or_default(),
            accessibility: text("accessibility").unwrap_or_else(|| "unknown".to_owned()),
            screen_recording: text("screen_recording").unwrap_or_else(|| "unknown".to_owned()),
            ready: flag("ready"),
            checks: v
                .get("checks")
                .and_then(Value::as_array)
                .map(|rows| {
                    rows.iter()
                        .map(|row| ComputerCheck {
                            name: row
                                .get("name")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_owned(),
                            ok: row.get("ok").and_then(Value::as_bool).unwrap_or(false),
                            message: row
                                .get("message")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_owned(),
                            fix: row
                                .get("fix")
                                .and_then(Value::as_str)
                                .filter(|s| !s.is_empty())
                                .map(str::to_owned),
                        })
                        .collect()
                })
                .unwrap_or_default(),
            platform: text("platform"),
            driver: text("driver"),
            drivers: v
                .get("drivers")
                .and_then(Value::as_array)
                .map(|rows| {
                    rows.iter()
                        .filter_map(Value::as_str)
                        .filter(|driver| !driver.is_empty())
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
        }
    }

    /// Failing checks worth their own row. `installed` /
    /// `enabled` already speak through the Driver value
    /// (v1 hides both off macOS; the macOS own-row set is
    /// wider, but a failing permission check naming itself
    /// beats hiding it — deviation noted in the lane doc).
    pub fn problems(&self) -> Vec<&ComputerCheck> {
        self.checks
            .iter()
            .filter(|c| !c.ok && c.name != "installed" && c.name != "enabled")
            .collect()
    }
}

/// v1 `DRIVER_NAME`.
pub fn driver_name(driver: Option<&str>) -> Option<&'static str> {
    match driver {
        Some("cua_driver") => Some("CuaDriver"),
        Some("agent_desktop") => Some("agent-desktop"),
        _ => None,
    }
}

/// v1 `computerOs` + `offeredDrivers` + `activeDriver`,
/// as the display name the Pal detail Device tab paints:
/// the status driver wins, else the setting when this
/// machine offers it, else the OS default (CuaDriver on
/// macOS, agent-desktop elsewhere). The client's own OS
/// stands in when the daemon names no platform.
pub fn active_driver_name(status: Option<&ComputerStatus>, setting: Option<&str>) -> &'static str {
    if let Some(name) = status.and_then(|status| driver_name(status.driver.as_deref())) {
        return name;
    }
    let macos = match status.and_then(|status| status.platform.as_deref()) {
        Some("macos") => true,
        Some("windows" | "linux") => false,
        _ => cfg!(target_os = "macos"),
    };
    let offered: Vec<&str> = match status {
        Some(status) if !status.drivers.is_empty() => {
            status.drivers.iter().map(String::as_str).collect()
        }
        _ if macos => vec!["cua_driver"],
        _ => vec!["agent_desktop"],
    };
    let chosen = setting
        .filter(|setting| offered.contains(setting))
        .unwrap_or(offered[0]);
    driver_name(Some(chosen)).unwrap_or("agent-desktop")
}

/// v1 `checkTitle` (known names in words, else the
/// daemon's name in sentence case).
pub fn check_title(name: &str) -> String {
    let known = match name.to_lowercase().as_str() {
        "version" => Some("Version"),
        "verified" => Some("Checksum"),
        "atspi" | "at-spi" | "at_spi" => Some("Accessibility bus (AT-SPI)"),
        "glibc" => Some("C library"),
        "display" => Some("Display server"),
        "desktop" => Some("Desktop"),
        "clipboard" => Some("Clipboard"),
        "session" => Some("Desktop session"),
        "elevation" => Some("Apps run as administrator"),
        "arm64" => Some("Windows on Arm"),
        "uia" => Some("UI Automation"),
        "portal" => Some("Screenshot portal"),
        "accessibility" => Some("Accessibility"),
        "screen_recording" => Some("Screen recording"),
        "signature" => Some("Signature"),
        _ => None,
    };
    if let Some(title) = known {
        return title.to_owned();
    }
    let spaced = name.replace(['_', '-'], " ");
    let mut chars = spaced.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => spaced,
    }
}

/// What the pane holds of the status read.
#[derive(Debug, Clone, Copy)]
pub enum StatusRead<'a> {
    /// Answered (held across later refusals).
    Held(&'a ComputerStatus),
    /// Asked, not answered yet (v1 "Checking…").
    Checking,
    /// Refused with nothing held.
    Failed,
}

/// The Driver row's value + description, live.
pub fn driver_row(read: StatusRead<'_>) -> (String, String) {
    let base = "Accessibility and screen recording for agent control.";
    let status = match read {
        StatusRead::Held(status) => status,
        StatusRead::Checking => return ("Checking…".to_owned(), base.to_owned()),
        StatusRead::Failed => {
            return (
                "Couldn't check".to_owned(),
                "The daemon didn't answer computer.status. Reopen this tab to try again."
                    .to_owned(),
            );
        }
    };
    if !status.supported {
        // v1 unsupported section, folded into the row so
        // the pane keeps its seeded shape.
        return (
            "Not available here".to_owned(),
            "Computer use is not supported on this operating system yet.".to_owned(),
        );
    }
    let who = match (driver_name(status.driver.as_deref()), &status.version) {
        (Some(name), Some(version)) => format!("{name} {version}. {base}"),
        (Some(name), None) => format!("{name}. {base}"),
        _ => base.to_owned(),
    };
    if status.ready {
        return ("Ready".to_owned(), who);
    }
    if !status.installed {
        return ("Not installed".to_owned(), who);
    }
    if status.accessibility == "missing" || status.screen_recording == "missing" {
        // v1 PermissionState missing word.
        return ("Not allowed".to_owned(), who);
    }
    // Installed, not ready, no missing grant named: the
    // first failing check says why (v1 problem rows);
    // with none, say only what is known.
    match status.problems().first() {
        Some(check) if !check.message.is_empty() => ("Not ready".to_owned(), check.message.clone()),
        _ => ("Not ready".to_owned(), who),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn status(extra: Value) -> ComputerStatus {
        let mut base = json!({
            "supported": true, "enabled": true, "installed": true,
            "version": "1.2.3", "required_version": "1.2.3",
            "signed": true, "accessibility": "granted",
            "screen_recording": "granted", "ready": true,
            "checks": [], "platform": "windows",
            "driver": "agent_desktop",
        });
        if let (Some(dst), Some(src)) = (base.as_object_mut(), extra.as_object()) {
            for (k, v) in src {
                dst.insert(k.clone(), v.clone());
            }
        }
        ComputerStatus::parse(&base)
    }

    #[test]
    fn ready_paints_driver_and_version() {
        let (value, desc) = driver_row(StatusRead::Held(&status(json!({}))));
        assert_eq!(value, "Ready");
        assert!(desc.starts_with("agent-desktop 1.2.3. "));
    }

    #[test]
    fn unknown_states_never_claim_ready() {
        assert_eq!(driver_row(StatusRead::Checking).0, "Checking…");
        assert_eq!(driver_row(StatusRead::Failed).0, "Couldn't check");
        let unsupported = status(json!({"supported": false, "ready": false}));
        assert_eq!(
            driver_row(StatusRead::Held(&unsupported)).0,
            "Not available here"
        );
        let missing = status(json!({"installed": false, "ready": false}));
        assert_eq!(driver_row(StatusRead::Held(&missing)).0, "Not installed");
        let denied = status(json!({"ready": false, "accessibility": "missing"}));
        assert_eq!(driver_row(StatusRead::Held(&denied)).0, "Not allowed");
    }

    #[test]
    fn failing_check_names_the_blocker() {
        let blocked = status(json!({
            "ready": false,
            "checks": [
                {"name": "installed", "ok": true, "message": ""},
                {"name": "uia", "ok": false, "message": "UI Automation is off.", "fix": "Turn it on."},
            ],
        }));
        let (value, desc) = driver_row(StatusRead::Held(&blocked));
        assert_eq!(value, "Not ready");
        assert_eq!(desc, "UI Automation is off.");
        let problems = blocked.problems();
        assert_eq!(problems.len(), 1);
        assert_eq!(check_title(&problems[0].name), "UI Automation");
        assert_eq!(check_title("screen_recording"), "Screen recording");
        assert_eq!(check_title("odd_check"), "Odd check");
    }

    #[test]
    fn older_daemon_absent_fields_parse() {
        let old = ComputerStatus::parse(&json!({
            "supported": true, "enabled": false, "installed": false,
            "required_version": "0.9", "signed": false,
            "accessibility": "unknown", "screen_recording": "unknown",
            "ready": false, "checks": [],
        }));
        assert_eq!(old.driver, None);
        assert_eq!(driver_row(StatusRead::Held(&old)).0, "Not installed");
    }
}
