//! Bundled `kokod` sidecar: this app is a different app from
//! koko v1, so it ships its own daemon and never touches v1's
//! `~/.koko` data dir, token, or default port 4173.
//!
//! Packaging (CI, `.github/workflows/ci.yml`): kokod is built
//! from the pinned v1 rev (efrizalde/koko `4dcaca7`, package
//! `koko`, bin `kokod`) and handed to `build.rs` via
//! `KOKOD_BUNDLE_PATH`; the payload is embedded in this exe
//! (`include_bytes!`), so the single-exe zip needs nothing
//! beside it. The installer also drops a sibling `kokod.exe`,
//! which is preferred when present. A dev build without the
//! env var embeds an empty payload and needs `KOKO_RUNE_KOKOD`
//! (path to a kokod binary) or the remote override below.
//!
//! Launch: unless `KOKO_URL` + `KOKO_TOKEN` name a remote
//! daemon (that override always wins, nothing is spawned),
//! [`ensure`] reuses a healthy daemon already serving our own
//! data dir, else extracts the payload under our own app root
//! and spawns it with `--port 0 --bind 127.0.0.1
//! --data-dir <own> --desktop-startup-id <id>`. Port 0 means
//! the OS picks a free port (never a clash with a running v1
//! on 4173; the daemon publishes the real port in
//! `daemon.port`/`daemon.listen` and its own generated token
//! in `daemon.token`, all inside our data dir). The desktop
//! startup id marks the daemon desktop-managed in v1 terms:
//! it persists `desktop.port` for a stable port across
//! restarts and never self-updates/replaces the binary we
//! shipped. Health is a real WS `daemon.info` probe with the
//! data-dir token, protocol version checked. A daemon we
//! spawned is killed when the [`Guard`] drops (app exit); a
//! reused one is left running for the next launch.
//!
//! Identity: app root `KokoRune` (`%LOCALAPPDATA%\KokoRune`
//! on Windows), data under `<root>\data`, extracted binary
//! under `<root>\bin`, log at `<root>\daemon.log`.
//! `KOKO_RUNE_HOME` overrides the root (CI isolation/tests).

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::ErrorKind;
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tungstenite::Message;
use tungstenite::client::IntoClientRequest;
use tungstenite::protocol::WebSocketConfig;

use crate::daemon::PROTOCOL_VERSION;

/// Own app-root directory name, distinct from v1's `.koko`.
pub const APP_DIR: &str = "KokoRune";
/// Pinned v1 rev the bundled kokod is built from in CI.
pub const KOKOD_PIN: &str = "4dcaca7d27cb1a14bde82e59d8db4e7be95eefda";

/// Embedded kokod payload; empty in dev builds that did not
/// set `KOKOD_BUNDLE_PATH` (see `build.rs`).
static PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/kokod.payload"));

/// Whether this is a shipped payload build (embedded
/// kokod), as opposed to a dev build. Shipped builds own
/// the `koko://` handler and the notification identity;
/// dev builds take suffixed identities and steal neither.
pub fn shipped() -> bool {
    !PAYLOAD.is_empty()
}

const HEALTH_WAIT: Duration = Duration::from_secs(30);
const PROBE_WAIT: Duration = Duration::from_secs(2);

/// How the daemon for this launch was obtained.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// `KOKO_URL`/`KOKO_TOKEN` remote override; nothing spawned.
    Remote,
    /// A healthy daemon already served our data dir.
    Reused,
    /// Spawned from a sibling/env-provided kokod binary.
    SpawnedSidecar,
    /// Spawned from the payload embedded in this exe.
    SpawnedEmbedded,
}

impl Mode {
    fn label(self) -> &'static str {
        match self {
            Self::Remote => "remote",
            Self::Reused => "reused",
            Self::SpawnedSidecar => "spawned-sidecar",
            Self::SpawnedEmbedded => "spawned-embedded",
        }
    }
}

/// A live (or remote) daemon for this launch. Dropping kills
/// a daemon we spawned; reused/remote daemons are untouched.
#[derive(Debug)]
pub struct Guard {
    mode: Mode,
    root: PathBuf,
    port: Option<u16>,
    hostname: String,
    kokod: Option<PathBuf>,
    child: Option<Child>,
}

impl Guard {
    /// How this launch's daemon was obtained.
    pub fn mode(&self) -> Mode {
        self.mode
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        if let Some(child) = &mut self.child {
            // Abrupt on Windows (TerminateProcess): kokod's
            // store is SQLite/WAL and recovers on next start,
            // the same path a v1 crash takes. A graceful RPC
            // shutdown is a leftover (docs/bundled-kokod.md).
            drop(child.kill());
            drop(child.wait());
        }
    }
}

/// Own app root: `KOKO_RUNE_HOME`, else per-OS app data.
pub fn app_root() -> PathBuf {
    if let Some(root) = std::env::var_os("KOKO_RUNE_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(root);
    }
    platform_root(
        std::env::var_os("LOCALAPPDATA"),
        std::env::var_os("XDG_DATA_HOME"),
        std::env::var_os("HOME"),
        std::env::var_os("USERPROFILE"),
    )
}

fn platform_root(
    local_app_data: Option<std::ffi::OsString>,
    xdg_data_home: Option<std::ffi::OsString>,
    home: Option<std::ffi::OsString>,
    userprofile: Option<std::ffi::OsString>,
) -> PathBuf {
    fn usable(raw: Option<std::ffi::OsString>) -> Option<PathBuf> {
        raw.filter(|v| !v.is_empty()).map(PathBuf::from)
    }
    if cfg!(windows)
        && let Some(base) = usable(local_app_data)
    {
        return base.join(APP_DIR);
    }
    if cfg!(target_os = "macos")
        && let Some(home) = usable(home.clone())
    {
        return home.join("Library/Application Support").join(APP_DIR);
    }
    if let Some(base) = usable(xdg_data_home) {
        return base.join(APP_DIR);
    }
    usable(home).or_else(|| usable(userprofile)).map_or_else(
        || PathBuf::from(APP_DIR),
        |h| h.join(".local/share").join(APP_DIR),
    )
}

/// Our daemon data dir (token/port/db live here, never v1's).
pub fn data_dir() -> PathBuf {
    app_root().join("data")
}

/// Whether the remote override pair is set (client discovery
/// applies the same rule; a lone/invalid half falls through
/// to the bundled daemon, matching `daemon::resolve`).
fn remote_override(url: Option<String>, token: Option<String>) -> bool {
    matches!((url, token), (Some(u), Some(t)) if !u.trim().is_empty() && !t.trim().is_empty())
}

/// Sibling `kokod(.exe)` next to this exe (installer layout),
/// or the `KOKO_RUNE_KOKOD` dev override.
fn sidecar() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("KOKO_RUNE_KOKOD").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(path));
    }
    let exe = std::env::current_exe().ok()?;
    let name = if cfg!(windows) { "kokod.exe" } else { "kokod" };
    let sibling = exe.parent()?.join(name);
    sibling.is_file().then_some(sibling)
}

/// Extracts the embedded payload to `<root>/bin/`, named by
/// length+hash so a new build extracts beside the old one
/// instead of overwriting a possibly-running binary.
fn extract_payload(root: &Path, payload: &[u8]) -> Result<PathBuf, String> {
    let mut hasher = DefaultHasher::new();
    payload.hash(&mut hasher);
    let ext = if cfg!(windows) { ".exe" } else { "" };
    let dir = root.join("bin");
    let path = dir.join(format!(
        "kokod-{:x}-{:016x}{ext}",
        payload.len(),
        hasher.finish()
    ));
    if path.is_file() {
        return Ok(path);
    }
    std::fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let tmp = dir.join(format!(".extract-{}", std::process::id()));
    std::fs::write(&tmp, payload)
        .map_err(|e| format!("cannot extract kokod to {}: {e}", tmp.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        drop(std::fs::set_permissions(
            &tmp,
            std::fs::Permissions::from_mode(0o755),
        ));
    }
    match std::fs::rename(&tmp, &path) {
        Ok(()) => Ok(path),
        // Another launch extracted first; theirs is identical
        // by construction (name carries length+hash).
        Err(_) if path.is_file() => {
            drop(std::fs::remove_file(&tmp));
            Ok(path)
        }
        Err(e) => Err(format!("cannot install kokod at {}: {e}", path.display())),
    }
}

fn read_trimmed(path: &Path) -> Option<String> {
    std::fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

/// Endpoint our data dir currently publishes, if any.
fn published_endpoint(data: &Path) -> Option<(u16, String)> {
    let token = read_trimmed(&data.join("daemon.token"))?;
    let port = read_trimmed(&data.join("daemon.port"))?
        .parse::<u16>()
        .ok()
        .filter(|p| *p != 0)?;
    Some((port, token))
}

/// One WS RPC against our own daemon (data-dir token).
fn rpc_call(port: u16, token: &str, method: &str, wait: Duration) -> Result<Value, String> {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let tcp = TcpStream::connect_timeout(&addr, wait)
        .map_err(|e| format!("kokod unreachable at 127.0.0.1:{port}: {e}"))?;
    drop(tcp.set_read_timeout(Some(Duration::from_millis(500))));
    drop(tcp.set_write_timeout(Some(wait)));
    drop(tcp.set_nodelay(true));
    let mut request = format!("ws://127.0.0.1:{port}/ws")
        .into_client_request()
        .map_err(|e| format!("invalid kokod address: {e}"))?;
    let auth = format!("Bearer {token}")
        .parse()
        .map_err(|_| "daemon token is not a valid header".to_owned())?;
    request
        .headers_mut()
        .insert(tungstenite::http::header::AUTHORIZATION, auth);
    let mut config = WebSocketConfig::default();
    config.max_message_size = Some(16 * 1024 * 1024);
    config.max_frame_size = Some(16 * 1024 * 1024);
    let (mut ws, _response) =
        tungstenite::client::client_with_config(request, tcp, Some(config))
            .map_err(|e| format!("kokod WS upgrade failed at 127.0.0.1:{port}: {e}"))?;
    let frame = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": method,
        "params": {},
    })
    .to_string();
    ws.send(Message::Text(frame.into()))
        .map_err(|e| format!("kokod probe write failed: {e}"))?;
    let deadline = Instant::now() + wait;
    loop {
        if Instant::now() >= deadline {
            return Err(format!(
                "kokod at 127.0.0.1:{port} did not answer daemon.info"
            ));
        }
        match ws.read() {
            Ok(Message::Text(text)) => {
                let Ok(value) = serde_json::from_str::<Value>(&text) else {
                    continue;
                };
                if value.get("id").and_then(Value::as_i64) != Some(1) {
                    continue;
                }
                if let Some(error) = value.get("error") {
                    return Err(format!("{method} rejected: {error}"));
                }
                return Ok(value.get("result").cloned().unwrap_or(Value::Null));
            }
            Ok(_) => {}
            Err(tungstenite::Error::Io(err))
                if matches!(err.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(err) => return Err(format!("kokod probe read failed: {err}")),
        }
    }
}

/// Real health probe: `daemon.info`, protocol must match.
fn probe(port: u16, token: &str, wait: Duration) -> Result<String, String> {
    let result = rpc_call(port, token, "daemon.info", wait)?;
    let version = result
        .get("protocol_version")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if version != PROTOCOL_VERSION {
        return Err(format!(
            "kokod protocol version {version}, expected {PROTOCOL_VERSION}"
        ));
    }
    Ok(result
        .get("hostname")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned())
}

fn spawn(root: &Path, data: &Path, kokod: &Path) -> Result<Child, String> {
    let log_path = root.join("daemon.log");
    let log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .map_err(|e| format!("cannot open {}: {e}", log_path.display()))?;
    let log_err = log
        .try_clone()
        .map_err(|e| format!("cannot open {}: {e}", log_path.display()))?;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let startup_id = format!("koko-rune-{}-{nanos:x}", std::process::id());
    let mut command = Command::new(kokod);
    command
        .arg("--port")
        .arg("0")
        .arg("--bind")
        .arg("127.0.0.1")
        .arg("--data-dir")
        .arg(data)
        .arg("--desktop-startup-id")
        .arg(startup_id)
        // Never inherit a v1-flavoured daemon config from the
        // environment: our port/data dir are ours alone.
        .env_remove("KOKO_PORT")
        .env_remove("KOKO_BIND")
        .env_remove("KOKO_DATA_DIR")
        .env_remove("KOKO_ADVERTISE_URL")
        .env_remove(RESET_ENV)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(log_err));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: double-click must not flash a console.
        command.creation_flags(0x0800_0000);
    }
    command
        .spawn()
        .map_err(|e| format!("cannot start bundled kokod {}: {e}", kokod.display()))
}

/// Whether this launch dials a remote daemon or runs the
/// bundled one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Launch {
    Remote,
    Local,
}

/// Ensures a daemon for this launch (see module docs).
pub fn ensure() -> Result<Guard, String> {
    let launch = if remote_override(
        std::env::var("KOKO_URL").ok(),
        std::env::var("KOKO_TOKEN").ok(),
    ) {
        Launch::Remote
    } else {
        Launch::Local
    };
    ensure_at(&app_root(), sidecar(), launch)
}

fn ensure_at(root: &Path, sidecar: Option<PathBuf>, launch: Launch) -> Result<Guard, String> {
    let data = root.join("data");
    if launch == Launch::Remote {
        return Ok(Guard {
            mode: Mode::Remote,
            root: root.to_path_buf(),
            port: None,
            hostname: String::new(),
            kokod: None,
            child: None,
        });
    }
    std::fs::create_dir_all(&data).map_err(|e| format!("cannot create {}: {e}", data.display()))?;
    // Reuse ours if already healthy (second launch, or one a
    // previous launch left): never spawn a rival on the same
    // data dir, never kill what we did not spawn.
    if let Some((port, token)) = published_endpoint(&data)
        && let Ok(hostname) = probe(port, &token, PROBE_WAIT)
    {
        return Ok(Guard {
            mode: Mode::Reused,
            root: root.to_path_buf(),
            port: Some(port),
            hostname,
            kokod: None,
            child: None,
        });
    }
    let (kokod, mode) = match sidecar {
        Some(path) => (path, Mode::SpawnedSidecar),
        None if !PAYLOAD.is_empty() => (extract_payload(root, PAYLOAD)?, Mode::SpawnedEmbedded),
        None => {
            return Err(
                "no bundled kokod in this build (dev build without KOKOD_BUNDLE_PATH); \
                 set KOKO_RUNE_KOKOD to a kokod binary or KOKO_URL + KOKO_TOKEN for a remote daemon"
                    .to_owned(),
            );
        }
    };
    let mut child = spawn(root, &data, &kokod)?;
    let deadline = Instant::now() + HEALTH_WAIT;
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            return Err(format!(
                "bundled kokod exited early ({status}); see {}",
                root.join("daemon.log").display()
            ));
        }
        if let Some((port, token)) = published_endpoint(&data)
            && let Ok(hostname) = probe(port, &token, PROBE_WAIT)
        {
            return Ok(Guard {
                mode,
                root: root.to_path_buf(),
                port: Some(port),
                hostname,
                kokod: Some(kokod),
                child: Some(child),
            });
        }
        if Instant::now() >= deadline {
            drop(child.kill());
            drop(child.wait());
            return Err(format!(
                "bundled kokod did not become healthy within {}s; see {}",
                HEALTH_WAIT.as_secs(),
                root.join("daemon.log").display()
            ));
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// `koko://` OS protocol registration (prompt links):
/// per-user `HKCU\Software\Classes\koko` pointing at this
/// exe with `"%1"`, so a shared `koko://prompt?…` link
/// opens here and argv prefill takes it (never sends).
/// The installer writes the same keys (scripts/koko.iss);
/// a shipped single exe self-registers on launch so the
/// double-click zip works without installing, and a moved
/// exe re-points the handler on its next launch. Dev builds
/// (empty payload) never steal the handler. Windows only:
/// macOS/Linux registration is owed (no packaged build
/// there yet), named rather than faked.
pub fn register_protocol() {
    if PAYLOAD.is_empty() || !cfg!(windows) {
        return;
    }
    drop(register_protocol_inner());
}

/// `--register-protocol` CLI: force registration and
/// report it (CI verifies the shipped exe points the
/// handler at itself). Exit code, like `--check-bundle`.
pub fn register_protocol_cli() -> i32 {
    match register_protocol_inner() {
        Ok(exe) => {
            println!("protocol=koko");
            println!("handler={}", exe.display());
            0
        }
        Err(reason) => {
            eprintln!("register-protocol failed: {reason}");
            1
        }
    }
}

fn register_protocol_inner() -> Result<PathBuf, String> {
    if !cfg!(windows) {
        return Err("koko:// registration is Windows-only in this build".to_owned());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe_text = exe.display().to_string();
    let command = format!("\"{exe_text}\" \"%1\"");
    let icon = format!("{exe_text},0");
    // reg.exe ships with Windows; no registry crate for
    // four per-user values.
    let writes: [(&str, Option<&str>, &str); 4] = [
        ("HKCU\\Software\\Classes\\koko", None, "URL:Koko Protocol"),
        ("HKCU\\Software\\Classes\\koko", Some("URL Protocol"), ""),
        ("HKCU\\Software\\Classes\\koko\\DefaultIcon", None, &icon),
        (
            "HKCU\\Software\\Classes\\koko\\shell\\open\\command",
            None,
            &command,
        ),
    ];
    for (key, value, data) in writes {
        let mut cmd = Command::new("reg.exe");
        cmd.args(["add", key]);
        match value {
            Some(name) => {
                cmd.args(["/v", name]);
            }
            None => {
                cmd.arg("/ve");
            }
        }
        let status = cmd
            .args(["/t", "REG_SZ", "/d", data, "/f"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err(format!("reg.exe add {key} failed ({status})"));
        }
    }
    Ok(exe)
}

/// Factory reset (v1 `shell/factoryReset.ts` +
/// `factoryResetRun.ts`, Settings > Storage > Reset Koko):
/// the asking window stops our daemon, starts a fresh copy
/// of this exe with a one-use marker, and quits; the fresh
/// copy erases our app root before opening anything, so no
/// held file locks the erase on Windows, then starts at
/// onboarding (empty data dir). Nothing is erased until
/// this process is gone, so every failure before the
/// restart leaves the user's data as it was. Rune's root
/// holds daemon data, device prefs, appearance, extracted
/// kokod and logs in one tree, so that one folder is the
/// whole erase set (v1 spreads over several).
pub const RESET_ENV: &str = "KOKO_FACTORY_RESET";
/// How long a marker stays good (v1 `MARKER_TTL_MS`).
const MARKER_TTL_MS: i64 = 2 * 60_000;

/// Only the Koko on this computer can be reset from here:
/// not a daemon reached through `KOKO_URL` (v1
/// `canFactoryReset`; the Storage section hides then).
pub fn can_factory_reset() -> bool {
    std::env::var("KOKO_URL").map_or(true, |url| url.trim().is_empty())
}

/// Reset run phase for the dialog's busy button (v1
/// `ResetPhase` labels verbatim). Single-instance means no
/// other window can hold data, so `Windows` is named only
/// until the daemon stop begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResetPhase {
    Windows,
    Daemon,
    Restarting,
}

impl ResetPhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Windows => "Closing other windows…",
            Self::Daemon => "Stopping Koko…",
            Self::Restarting => "Restarting…",
        }
    }
}

/// Live reset status the settings dialog polls: current
/// phase, or the failure that kept the dialog open.
static RESET_PHASE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
static RESET_ERROR: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

pub fn reset_status() -> (Option<ResetPhase>, Option<String>) {
    use std::sync::atomic::Ordering;
    let phase = match RESET_PHASE.load(Ordering::SeqCst) {
        1 => Some(ResetPhase::Windows),
        2 => Some(ResetPhase::Daemon),
        3 => Some(ResetPhase::Restarting),
        _ => None,
    };
    let error = RESET_ERROR.lock().ok().and_then(|mut held| held.take());
    (phase, error)
}

fn set_phase(phase: Option<ResetPhase>) {
    use std::sync::atomic::Ordering;
    RESET_PHASE.store(
        match phase {
            None => 0,
            Some(ResetPhase::Windows) => 1,
            Some(ResetPhase::Daemon) => 2,
            Some(ResetPhase::Restarting) => 3,
        },
        Ordering::SeqCst,
    );
}

/// Claim the reset run (v1 running guard): false while
/// one already runs. The caller threads
/// [`factory_reset`] and exits on success.
pub fn claim_reset() -> bool {
    use std::sync::atomic::Ordering;
    if RESET_PHASE.load(Ordering::SeqCst) != 0 {
        return false;
    }
    set_phase(Some(ResetPhase::Windows));
    true
}

/// Settle a failed run into the dialog (v1 catch).
pub fn fail_reset(reason: String) {
    set_phase(None);
    if let Ok(mut held) = RESET_ERROR.lock() {
        *held = Some(reason);
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// Marker file name: v1 `koko-factory-reset-<uuid>.json`
/// shape (36 hex/dash chars), minted from pid + clock.
fn marker_name() -> String {
    let mut hasher = DefaultHasher::new();
    (std::process::id(), now_ms()).hash(&mut hasher);
    let a = hasher.finish();
    a.hash(&mut hasher);
    let b = hasher.finish();
    format!(
        "koko-factory-reset-{:08x}-{:04x}-{:04x}-{:04x}-{:012x}.json",
        a >> 32,
        (a >> 16) & 0xffff,
        a & 0xffff,
        (b >> 48) & 0xffff,
        b & 0xffff_ffff_ffff
    )
}

fn marker_name_ok(name: &str) -> bool {
    let Some(mid) = name
        .strip_prefix("koko-factory-reset-")
        .and_then(|rest| rest.strip_suffix(".json"))
    else {
        return false;
    };
    mid.len() == 36 && mid.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

/// Write the request for the next copy (v1
/// `writeResetMarker`): temp folder, create-new.
fn write_reset_marker(dir: &Path, parent: u32, at: i64) -> Result<PathBuf, String> {
    let file = dir.join(marker_name());
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut handle = options
        .open(&file)
        .map_err(|e| format!("cannot write reset marker: {e}"))?;
    use std::io::Write;
    handle
        .write_all(json!({ "parent": parent, "at": at }).to_string().as_bytes())
        .map_err(|e| format!("cannot write reset marker: {e}"))?;
    Ok(file)
}

/// The request `value` names, used up (v1
/// `takeResetMarker`): only a fresh marker in the temp
/// folder counts; anything else erases nothing.
fn take_reset_marker(value: &str, now: i64, dir: &Path) -> Option<(u32, i64)> {
    let path = Path::new(value);
    if path.parent() != Some(dir) {
        return None;
    }
    if !path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(marker_name_ok)
    {
        return None;
    }
    let marker: Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    drop(std::fs::remove_file(path));
    let parent = u32::try_from(marker.get("parent")?.as_u64()?).ok()?;
    let at = marker.get("at")?.as_i64()?;
    if parent == 0 || at > now || now - at > MARKER_TTL_MS {
        return None;
    }
    Some((parent, at))
}

/// Whether `folder` may be erased (v1 `safeToErase`): an
/// absolute folder that is not a root and holds neither
/// the home folder nor the running app. A misset
/// `KOKO_RUNE_HOME` (`~`, `/`, the install folder) is
/// refused, never emptied.
fn safe_to_erase(folder: &Path, home: &Path, exe: &Path) -> bool {
    if !folder.is_absolute() || folder.parent().is_none() {
        return false;
    }
    let fold = |path: &Path| {
        let text = path
            .to_string_lossy()
            .trim_end_matches(['/', '\\'])
            .to_owned();
        if cfg!(any(windows, target_os = "macos")) {
            text.to_lowercase()
        } else {
            text
        }
    };
    let target = fold(folder);
    let inside = |child: &str, parent: &str| {
        child == parent
            || child
                .strip_prefix(parent)
                .is_some_and(|rest| rest.starts_with(['/', '\\']))
    };
    !inside(&fold(home), &target) && !inside(&fold(exe), &target)
}

/// Remove `folder`, retrying while a just-exited process
/// still holds a file (v1 `eraseFolder`, 12 x 250ms).
fn erase_folder(folder: &Path) -> Option<String> {
    for attempt in 1..=12 {
        match std::fs::remove_dir_all(folder) {
            Ok(()) => return None,
            Err(err) if err.kind() == ErrorKind::NotFound => return None,
            Err(err) => {
                if attempt == 12 {
                    return Some(err.to_string());
                }
                std::thread::sleep(Duration::from_millis(250));
            }
        }
    }
    None
}

/// Whether a pid is still running, std-only: `kill -0`
/// on unix, `tasklist` on Windows. A probe failure reads
/// as gone only where the tool itself is missing.
fn pid_alive(pid: u32) -> bool {
    #[cfg(windows)]
    {
        let out = Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output();
        match out {
            Ok(out) => String::from_utf8_lossy(&out.stdout)
                .split_whitespace()
                .any(|word| word == pid.to_string()),
            Err(_) => false,
        }
    }
    #[cfg(not(windows))]
    {
        Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }
}

fn kill_pid(pid: u32) {
    #[cfg(windows)]
    {
        drop(
            Command::new("taskkill")
                .args(["/PID", &pid.to_string(), "/F"])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status(),
        );
    }
    #[cfg(not(windows))]
    {
        drop(
            Command::new("kill")
                .arg(pid.to_string())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status(),
        );
    }
}

/// Ask our daemon to shut down and wait for it to end
/// (v1 `stopDaemon`): agents and terminals stop with it.
/// A daemon nothing answered for is never acted on; one
/// that answered and still runs after 30s is ended, and
/// if it still will not stop the reset refuses.
fn stop_daemon(data: &Path) -> Result<(), String> {
    let Some((port, token)) = published_endpoint(data) else {
        return Ok(());
    };
    if rpc_call(port, &token, "daemon.info", Duration::from_secs(3)).is_err() {
        return Ok(());
    }
    let pid = read_trimmed(&data.join("daemon.pid"))
        .and_then(|text| text.parse::<u32>().ok())
        .filter(|pid| *pid > 0);
    drop(rpc_call(
        port,
        &token,
        "daemon.shutdown",
        Duration::from_secs(3),
    ));
    let stopped = |wait: Duration| {
        let deadline = Instant::now() + wait;
        loop {
            let gone = match pid {
                Some(pid) => !pid_alive(pid),
                None => !data.join("daemon.port").exists(),
            };
            if gone {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    };
    if stopped(Duration::from_secs(30)) {
        return Ok(());
    }
    if let Some(pid) = pid {
        kill_pid(pid);
    }
    if stopped(Duration::from_secs(5)) {
        Ok(())
    } else {
        Err("Koko’s background service didn’t stop. Quit Koko, then try again.".to_owned())
    }
}

/// Reset Koko on this computer (v1 `factoryReset`): stop
/// the daemon, hand the erase to a fresh copy via the
/// marker; the caller then quits. Failure erases
/// nothing. Saved machine tokens live inside our root, so
/// the erase itself forgets them (v1 keychain leg has no
/// rune counterpart yet).
pub fn factory_reset() -> Result<(), String> {
    if !can_factory_reset() {
        return Err("Only the Koko on this computer can be reset from here.".to_owned());
    }
    set_phase(Some(ResetPhase::Daemon));
    stop_daemon(&data_dir())?;
    set_phase(Some(ResetPhase::Restarting));
    let marker = write_reset_marker(&std::env::temp_dir(), std::process::id(), now_ms())?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let spawned = Command::new(&exe)
        .env(RESET_ENV, &marker)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match spawned {
        // Caller quits this process; the fresh copy waits
        // for it, then erases.
        Ok(_child) => Ok(()),
        Err(err) => {
            drop(std::fs::remove_file(&marker));
            Err(format!(
                "Koko couldn’t restart itself ({err}). Nothing was erased."
            ))
        }
    }
}

/// Run a pending reset before anything opens our root
/// (v1 `runPendingReset`, called first in `main`): wait
/// for the asking window to quit, erase the root, start
/// as a first launch. The marker is one-use and expires,
/// so an inherited `KOKO_FACTORY_RESET` erases nothing;
/// children are spawned without it regardless.
pub fn run_pending_reset() {
    let Some(value) = std::env::var_os(RESET_ENV) else {
        return;
    };
    let value = value.to_string_lossy().into_owned();
    let Some((parent, _at)) = take_reset_marker(&value, now_ms(), &std::env::temp_dir()) else {
        eprintln!("[reset] ignored an expired or unknown reset request");
        return;
    };
    let deadline = Instant::now() + Duration::from_secs(20);
    while parent != std::process::id() && pid_alive(parent) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
    }
    let root = app_root();
    if !root.exists() {
        return;
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map_or_else(|| PathBuf::from("/"), PathBuf::from);
    let exe = std::env::current_exe().unwrap_or_default();
    if !safe_to_erase(&root, &home, &exe) {
        eprintln!(
            "[reset] kept {}: it holds your home folder or the app",
            root.display()
        );
        return;
    }
    match erase_folder(&root) {
        Some(failure) => eprintln!(
            "[reset] could not erase all of {}: {failure}",
            root.display()
        ),
        None => eprintln!("[reset] erased {}", root.display()),
    }
}

/// `--check-bundle` headless smoke: ensure + health, drop
/// (kills a spawned daemon), ensure again (restart or reuse),
/// print machine-readable proof lines. Exit code for `main`.
pub fn check_bundle() -> i32 {
    println!("kokod_pin={KOKOD_PIN}");
    println!("payload_bytes={}", PAYLOAD.len());
    for round in 1..=2 {
        match ensure() {
            Ok(guard) => {
                println!("round={round}");
                println!("mode={}", guard.mode.label());
                println!("app_root={}", guard.root.display());
                println!("data_dir={}", guard.root.join("data").display());
                match guard.port {
                    Some(port) => println!("port={port}"),
                    None => println!("port=remote"),
                }
                println!("protocol_version={PROTOCOL_VERSION}");
                println!("hostname={}", guard.hostname);
                if let Some(kokod) = &guard.kokod {
                    println!("kokod={}", kokod.display());
                }
                drop(guard);
            }
            Err(reason) => {
                eprintln!("check-bundle failed: {reason}");
                return 1;
            }
        }
    }
    println!("check-bundle ok");
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    struct ScratchDir(PathBuf);

    impl ScratchDir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir()
                .join(format!("koko-rune-bundle-{name}-{}", std::process::id()));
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
    fn own_identity_never_v1_paths() {
        let root = platform_root(
            Some(r"C:\Users\g\AppData\Local".into()),
            None,
            Some("/home/g".into()),
            None,
        );
        assert!(root.ends_with(APP_DIR), "{}", root.display());
        assert!(!root.to_string_lossy().contains(".koko"));
        let linux = platform_root(None, Some("/home/g/.local/share".into()), None, None);
        assert!(linux.ends_with(APP_DIR));
    }

    #[test]
    fn remote_pair_wins_only_when_complete() {
        assert!(remote_override(
            Some("https://host".into()),
            Some("tok".into())
        ));
        assert!(!remote_override(Some("https://host".into()), None));
        assert!(!remote_override(Some("  ".into()), Some("tok".into())));
        assert!(!remote_override(None, None));
    }

    #[test]
    fn extract_is_named_by_content_and_idempotent() {
        let scratch = ScratchDir::new("extract");
        let first = extract_payload(&scratch.0, b"fake-kokod-bytes").unwrap();
        let second = extract_payload(&scratch.0, b"fake-kokod-bytes").unwrap();
        assert_eq!(first, second);
        assert_eq!(std::fs::read(&first).unwrap(), b"fake-kokod-bytes");
        let other = extract_payload(&scratch.0, b"other-bytes!").unwrap();
        assert_ne!(first, other);
    }

    #[test]
    fn dev_build_without_payload_or_sidecar_fails_honestly() {
        if !PAYLOAD.is_empty() {
            return; // packaged build: embedded path is CI-proven
        }
        let scratch = ScratchDir::new("nopayload");
        let err = ensure_at(&scratch.0, None, Launch::Local).unwrap_err();
        assert!(err.contains("no bundled kokod"), "{err}");
    }

    #[test]
    fn remote_mode_spawns_nothing() {
        let scratch = ScratchDir::new("remote");
        let guard = ensure_at(&scratch.0, None, Launch::Remote).unwrap();
        assert_eq!(guard.mode, Mode::Remote);
        assert!(guard.child.is_none());
    }

    /// Spawn path against a fake kokod (shell wrapper around
    /// the xtask parity fakedaemon): publishes token/port in the
    /// data dir it is handed, answers `daemon.info`. Proves
    /// spawn args, health wait, reuse, and kill-on-drop
    /// without the real daemon; Windows CI proves the real
    /// binary via `--check-bundle`.
    #[cfg(unix)]
    #[test]
    fn spawn_health_reuse_and_kill() {
        use std::os::unix::fs::PermissionsExt;

        let scratch = ScratchDir::new("spawn");
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        let fake = scratch.0.join("fake-kokod.sh");
        let manifest = env!("CARGO_MANIFEST_DIR");
        // Fake daemon is the Rust xtask (no Python in repo):
        // prefer the workspace-built binary beside this test
        // binary (target/<profile>/xtask), else cargo run it.
        let xtask = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.ancestors().nth(2).map(|d| d.join("xtask")))
            .filter(|path| path.exists())
            .map_or_else(
                || format!("cargo run --quiet --manifest-path {manifest}/Cargo.toml -p xtask --"),
                |path| path.display().to_string(),
            );
        std::fs::write(
            &fake,
            format!(
                "#!/bin/sh\n\
                 data=\"\"\n\
                 while [ $# -gt 0 ]; do\n\
                 case \"$1\" in --data-dir) data=\"$2\"; shift 2;; *) shift;; esac\n\
                 done\n\
                 mkdir -p \"$data\"\n\
                 printf 'fake-token' > \"$data/daemon.token\"\n\
                 printf '{port}' > \"$data/daemon.port\"\n\
                 exec {xtask} fakedaemon {port}\n"
            ),
        )
        .unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();

        let guard = ensure_at(&scratch.0, Some(fake.clone()), Launch::Local).unwrap();
        assert_eq!(guard.mode, Mode::SpawnedSidecar);
        assert_eq!(guard.port, Some(port));
        assert_eq!(guard.hostname, "parity");

        // Second ensure reuses the healthy daemon, spawns no rival.
        let again = ensure_at(&scratch.0, Some(fake), Launch::Local).unwrap();
        assert_eq!(again.mode, Mode::Reused);
        drop(again);

        // Dropping the spawning guard kills the daemon.
        drop(guard);
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if probe(port, "fake-token", Duration::from_millis(300)).is_err() {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "daemon still up after guard drop"
            );
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    #[test]
    fn reset_marker_is_one_use_and_expires() {
        let scratch = ScratchDir::new("marker");
        let file = write_reset_marker(&scratch.0, 4242, 1_000_000).unwrap();
        assert!(marker_name_ok(file.file_name().unwrap().to_str().unwrap()));
        // Fresh marker taken once; the file is used up.
        assert_eq!(
            take_reset_marker(file.to_str().unwrap(), 1_060_000, &scratch.0),
            Some((4242, 1_000_000))
        );
        assert!(!file.exists());
        assert_eq!(
            take_reset_marker(file.to_str().unwrap(), 1_060_000, &scratch.0),
            None
        );
        // Expired, future, and outside-the-temp-folder markers
        // erase nothing.
        let old = write_reset_marker(&scratch.0, 4242, 1_000_000).unwrap();
        assert_eq!(
            take_reset_marker(
                old.to_str().unwrap(),
                1_000_000 + MARKER_TTL_MS + 1,
                &scratch.0
            ),
            None
        );
        let future = write_reset_marker(&scratch.0, 4242, 2_000_000).unwrap();
        assert_eq!(
            take_reset_marker(future.to_str().unwrap(), 1_000_000, &scratch.0),
            None
        );
        let stray = write_reset_marker(&scratch.0, 4242, 1_000_000).unwrap();
        assert_eq!(
            take_reset_marker(stray.to_str().unwrap(), 1_000_000, Path::new("/elsewhere")),
            None
        );
        assert!(!marker_name_ok("koko-factory-reset-nope.json"));
        assert!(!marker_name_ok("other.json"));
    }

    #[test]
    fn safe_to_erase_refuses_home_root_and_app() {
        let home = Path::new("/home/g");
        let exe = Path::new("/opt/koko/koko-rune");
        assert!(safe_to_erase(
            Path::new("/home/g/.local/share/KokoRune"),
            home,
            exe
        ));
        assert!(!safe_to_erase(home, home, exe));
        assert!(!safe_to_erase(Path::new("/home"), home, exe));
        assert!(!safe_to_erase(Path::new("/"), home, exe));
        assert!(!safe_to_erase(Path::new("relative/KokoRune"), home, exe));
        assert!(!safe_to_erase(Path::new("/opt/koko"), home, exe));
        // A sibling sharing a prefix is not inside.
        assert!(safe_to_erase(Path::new("/opt/koko-rune-data"), home, exe));
    }

    #[test]
    fn erase_folder_removes_tree_and_tolerates_absent() {
        let scratch = ScratchDir::new("erase");
        let root = scratch.0.join("KokoRune");
        std::fs::create_dir_all(root.join("data")).unwrap();
        std::fs::write(root.join("data/db"), b"x").unwrap();
        assert_eq!(erase_folder(&root), None);
        assert!(!root.exists());
        assert_eq!(erase_folder(&root), None);
    }
}
